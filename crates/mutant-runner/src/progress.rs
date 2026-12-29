use std::collections::HashMap;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;
use std::time::Instant;

use serde::Deserialize;

use crate::error::RunnerError;
use crate::load::Delay;
use crate::mutant_run::TimeLimit;
use crate::reach::Test;

/// A line that the runtime adds to the progress file when PHPUnit starts or ends a test.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Event {
    /// PHPUnit has loaded the tests and the data providers, and it runs the first test next.
    Started,
    /// The test with this identifier starts.
    Test(String),
    /// A test has ended, and PHPUnit prepares the next one.
    Between,
    /// The last test has ended.
    Finished,
    /// PHP stops, although PHPUnit has not ended the tests or because of a fatal error.
    Stopped(EarlyEnd),
}

/// The reason why PHP stops before PHPUnit can report a result, as PHP knows it when it shuts down.
#[derive(Debug, Clone, Default, Eq, PartialEq, Deserialize)]
pub(crate) struct EarlyEnd {
    /// The message of the fatal error, or `None` if the code exits.
    pub(crate) fatal_error: Option<String>,
    /// The class whose first test has not started, if there is one.
    pub(crate) class: Option<String>,
}

/// The work of a PHPUnit process when it ended.
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum Stop {
    /// No test had started.
    BeforeTests,
    /// The test with this identifier had started and not ended.
    InTest(String),
    /// A test had ended, and no other one had started.
    AfterTest,
}

/// The times of the first run outside the tests.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct OutsideTimes {
    /// The longest time between the end of a test and the start of the next one.
    pub(crate) longest_pause: Duration,
    /// The CPU time before PHPUnit runs the tests.
    pub(crate) loading_cpu_time: Duration,
    /// The CPU time of all pauses between two tests, and of the one before the first test.
    pub(crate) pause_cpu_time: Duration,
}

/// The reason why a process has no more time.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum Overrun {
    /// The process has used so much CPU time that it needs too much time on every machine.
    Certain,
    /// The process has waited, for example in an endless pause or for a free CPU.
    Waiting,
    /// The time is over, and the CPU time is not known.
    Unknown,
}

/// The limits of a part of the work of a process.
#[derive(Debug, Clone, Copy, Default)]
struct Limit {
    time: Duration,
    /// The limit of the CPU time, or `None` if only the other one applies.
    cpu_time: Option<Duration>,
}

/// The work that a PHPUnit process does now.
#[derive(Debug)]
struct Current {
    event: Event,
    start: Instant,
    /// The CPU time of the process when the work started, if it is known.
    cpu_start: Option<Duration>,
}

/// The time limits of the single tests, of the time between two tests, and of the time before the first test.
#[derive(Debug)]
pub(crate) struct TestLimits<'run> {
    limits: HashMap<&'run str, Limit>,
    loading: Limit,
    first_pause: Limit,
    pause: Limit,
}

/// Follows the tests of a PHPUnit process through a file that the process writes.
#[derive(Debug)]
pub(crate) struct Progress<'run> {
    file: BufReader<File>,
    line: Vec<u8>,
    limits: Option<&'run TestLimits<'run>>,
    /// The work since the last event, or `None` while the process loads the tests.
    current: Option<Current>,
    /// The time limit of the process.
    run_limit: Option<Duration>,
    run_start: Instant,
    /// The time that the process can wait for a free CPU. It does not count for the time limits.
    delay: Delay,
    /// The shortest delay with which no part of the work has reached a time limit until now.
    needed_delay: Delay,
    early_end: Option<EarlyEnd>,
    is_stopped: bool,
    overrun: Overrun,
}

impl Limit {
    /// Checks if a part of the work of a process has reached a limit after this time. `delay` is the time that the process
    /// can wait for a free CPU.
    fn check(self, time: Duration, cpu_time: Option<Duration>, delay: Delay) -> Option<Overrun> {
        let Some(cpu_time) = cpu_time else {
            let limit = self.time.saturating_add(delay.without_usual().get(self.time));

            return (time >= limit).then_some(Overrun::Unknown);
        };

        if self.cpu_time.is_some_and(|limit| cpu_time >= limit) || time.min(cpu_time) >= self.time {
            return Some(Overrun::Certain);
        }

        (time >= self.time.saturating_add(delay.get(cpu_time))).then_some(Overrun::Waiting)
    }

    /// Returns the shortest delay with which a part of the work has not reached the time limit. It is zero if the CPU time is
    /// not known.
    fn get_needed_delay(self, time: Duration, cpu_time: Option<Duration>) -> Delay {
        cpu_time.map_or(Delay::NONE, |cpu_time| Delay::from_times(time.saturating_sub(self.time), cpu_time))
    }
}

impl<'run> TestLimits<'run> {
    /// Creates the limits from the tests of the first run, and the other limits from its times outside the tests. `cpu_floor`
    /// is the shortest limit of the CPU time.
    ///
    /// The time before the first test has only a limit of its CPU time, because the first run loads every test, and because
    /// a process can wait for another one there.
    pub(crate) fn new(limit: TimeLimit, cpu_floor: Duration, tests: &'run [Test], times: OutsideTimes) -> Self {
        let mut limits: HashMap<&str, Limit> = HashMap::with_capacity(tests.len());
        let cpu_limit = TimeLimit { floor: cpu_floor, ..limit };
        for test in tests {
            let test_limit = limits.entry(&*test.id).or_default();
            test_limit.time = limit.get(test.duration).max(test_limit.time);
            test_limit.cpu_time = test_limit.cpu_time.max(Some(cpu_limit.get(test.cpu_time)));
        }

        let only_cpu_time = |cpu_time: Duration| Limit { time: Duration::MAX, cpu_time: Some(cpu_time) };

        Self {
            limits,
            loading: only_cpu_time(cpu_limit.get(times.loading_cpu_time)),
            first_pause: only_cpu_time(cpu_limit.get(times.pause_cpu_time)),
            pause: Limit { time: limit.get(times.longest_pause), cpu_time: None },
        }
    }

    /// Returns the time limit until the next event, or `None` if only the limit of the whole run applies: after the last
    /// test, and in a test that the first run does not have.
    fn get(&self, event: Option<&Event>) -> Option<Limit> {
        match event {
            None => Some(self.loading),
            Some(Event::Started) => Some(self.first_pause),
            Some(Event::Test(test)) => self.limits.get(&**test).copied(),
            Some(Event::Between) => Some(self.pause),
            Some(Event::Finished | Event::Stopped(_)) => None,
        }
    }
}

impl<'run> Progress<'run> {
    /// Creates an empty progress file for a PHPUnit process that starts after it.
    pub(crate) fn create(path: &Path, limits: Option<&'run TestLimits<'run>>) -> Result<Self, RunnerError> {
        let create_error = |source| RunnerError::File { path: path.to_path_buf(), source };
        File::create(path).map_err(create_error)?;
        let file = File::open(path).map_err(create_error)?;

        Ok(Self {
            file: BufReader::new(file),
            line: Vec::new(),
            limits,
            current: None,
            run_limit: None,
            run_start: Instant::now(),
            delay: Delay::USUAL,
            needed_delay: Delay::NONE,
            early_end: None,
            is_stopped: false,
            overrun: Overrun::Unknown,
        })
    }

    /// Sets the time limit of the process, and the delay that does not count for this limit and the other ones.
    pub(crate) fn with_run_limit(self, limit: Duration, delay: Delay) -> Self {
        Self { run_limit: Some(limit), delay, ..self }
    }

    /// Records that a process starts. Its time limit starts too.
    pub(crate) fn start_run(&mut self) {
        self.run_start = Instant::now();
    }

    /// Checks if the current test, the time outside the tests, or the process has reached one of its limits. `get_cpu_time`
    /// returns the CPU time of the process until now.
    pub(crate) fn is_overdue(&mut self, now: Instant, get_cpu_time: impl Fn() -> Option<Duration>) -> bool {
        if self.limits.is_none() && self.run_limit.is_none() {
            return false;
        }

        self.update(now);
        let cpu_time = get_cpu_time();
        let (time, cpu_start) = match &mut self.current {
            Some(current) => (
                now.saturating_duration_since(current.start),
                cpu_time.map_or(Duration::ZERO, |cpu_time| *current.cpu_start.get_or_insert(cpu_time)),
            ),
            None => (Duration::ZERO, Duration::ZERO),
        };
        let event = self.current.as_ref().map(|current| &current.event);
        let work_limit = self.limits.and_then(|limits| limits.get(event));
        let work_cpu_time = cpu_time.map(|cpu_time| cpu_time.saturating_sub(cpu_start));
        let run_limit = self.run_limit.map(|time| Limit { time, cpu_time: None });
        let run_time = now.saturating_duration_since(self.run_start);
        for (limit, time, cpu_time) in [(work_limit, time, work_cpu_time), (run_limit, run_time, cpu_time)] {
            let needed_delay = limit.map_or(Delay::NONE, |limit| limit.get_needed_delay(time, cpu_time));
            self.needed_delay = self.needed_delay.max(needed_delay);
        }

        let work = work_limit.and_then(|limit| limit.check(time, work_cpu_time, self.delay));
        let overrun = if work.is_some() && !self.update(now) {
            work
        } else {
            run_limit.and_then(|limit| limit.check(run_time, cpu_time, self.delay))
        };
        if let Some(overrun) = overrun {
            self.overrun = overrun;
        }

        overrun.is_some()
    }

    /// Returns the reason why the process has no more time, if it has none.
    pub(crate) fn get_overrun(&self) -> Overrun {
        self.overrun
    }

    pub(crate) fn get_needed_delay(&self) -> Delay {
        self.needed_delay
    }

    /// Records that the process ends because of a limit.
    pub(crate) fn stop(&mut self) {
        self.is_stopped = true;
    }

    pub(crate) fn is_stopped(&self) -> bool {
        self.is_stopped
    }

    /// Returns the reason that PHP reports if it stopped early.
    pub(crate) fn get_early_end(&mut self) -> Option<EarlyEnd> {
        self.update(Instant::now());

        self.early_end.clone()
    }

    /// Returns the last work of the process.
    pub(crate) fn into_stop(mut self) -> Stop {
        self.update(Instant::now());

        match self.current {
            Some(Current { event: Event::Test(test), .. }) => Stop::InTest(test),
            Some(Current { event: Event::Started, .. }) | None => Stop::BeforeTests,
            Some(_) => Stop::AfterTest,
        }
    }

    /// Reads the new events, and returns whether there is one.
    fn update(&mut self, now: Instant) -> bool {
        let mut has_changed = false;
        while self.file.read_until(b'\n', &mut self.line).is_ok() && self.line.ends_with(b"\n") {
            match serde_json::from_slice(&self.line) {
                Ok(Event::Stopped(end)) => self.early_end = Some(end),
                Ok(event) => {
                    self.current = Some(Current { event, start: now, cpu_start: None });
                    has_changed = true;
                }
                Err(_) => {}
            }

            self.line.clear();
        }

        has_changed
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::Duration;
    use std::time::Instant;

    use pretty_assertions::assert_eq;

    use crate::load::Delay;
    use crate::mutant_run::TimeLimit;
    use crate::progress::EarlyEnd;
    use crate::progress::OutsideTimes;
    use crate::progress::Overrun;
    use crate::progress::Progress;
    use crate::progress::Stop;
    use crate::progress::TestLimits;
    use crate::reach::Test;
    use crate::reach::TestStatus;

    fn test(id: &str, milliseconds: u64) -> Test {
        Test {
            id: id.to_string(),
            file: PathBuf::from("T.php"),
            class: None,
            method: None,
            depends: Vec::new(),
            duration: Duration::from_millis(milliseconds),
            cpu_time: Duration::from_millis(milliseconds),
            status: TestStatus::Passed,
            leaves_files: false,
        }
    }

    fn check(lines: &str, seconds: f64) -> (bool, Stop) {
        let tests = [test("T::fast", 1), test("T::slow", 1000), test("T::slow", 10), test("T::a#x\ny", 1)];
        let limit = TimeLimit { factor: 10.0, floor: Duration::from_secs(2) };
        let limits = TestLimits::new(
            limit,
            Duration::MAX,
            &tests,
            OutsideTimes { longest_pause: Duration::from_millis(500), ..OutsideTimes::default() },
        );
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.log");
        std::fs::write(&path, "{\"test\":\"T::old\"}\n").unwrap();

        let mut progress = Progress::create(&path, Some(&limits)).unwrap();
        std::fs::File::options().append(true).open(&path).unwrap().write_all(lines.as_bytes()).unwrap();

        let start = Instant::now();
        assert!(!progress.is_overdue(start, || None));

        (progress.is_overdue(start + Duration::from_secs_f64(seconds), || None), progress.into_stop())
    }

    fn started(test: &str) -> Stop {
        Stop::InTest(test.to_string())
    }

    #[test]
    fn test_limit_has_a_factor_and_a_floor() {
        assert_eq!(check("{\"test\":\"T::fast\"}\n", 1.9), (false, started("T::fast")));
        assert_eq!(check("{\"test\":\"T::fast\"}\n", 2.0), (true, started("T::fast")));
        assert_eq!(check("{\"test\":\"T::slow\"}\n", 9.9), (false, started("T::slow")));
        assert_eq!(check("{\"test\":\"T::slow\"}\n", 10.0), (true, started("T::slow")));
        assert_eq!(check("{\"test\":\"T::a#x\\ny\"}\n", 2.0), (true, started("T::a#x\ny")));
    }

    #[test]
    fn time_between_tests_has_the_limit_of_the_longest_pause() {
        assert_eq!(check("{\"test\":\"T::fast\"}\n\"between\"\n", 4.9), (false, Stop::AfterTest));
        assert_eq!(check("{\"test\":\"T::fast\"}\n\"between\"\n", 5.0), (true, Stop::AfterTest));
    }

    #[test]
    fn only_the_run_has_a_limit_outside_the_known_tests() {
        for lines in ["", "?\n", "{\"test\":\"T::fa"] {
            assert_eq!(check(lines, 1000.0), (false, Stop::BeforeTests));
        }

        assert_eq!(check("\"between\"\n\"finished\"\n", 1000.0), (false, Stop::AfterTest));

        assert_eq!(check("{\"test\":\"T::new\"}\n", 1000.0), (false, started("T::new")));
    }

    #[test]
    fn each_test_has_its_own_time() {
        let tests = [test("T::a", 1), test("T::b", 1)];
        let limit = TimeLimit { factor: 10.0, floor: Duration::from_secs(2) };
        let limits = TestLimits::new(limit, Duration::MAX, &tests, OutsideTimes::default());
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.log");
        let mut progress = Progress::create(&path, Some(&limits)).unwrap();
        let mut file = std::fs::File::options().append(true).open(&path).unwrap();
        let start = Instant::now();
        let mut is_overdue = |lines: &str, seconds: f64| {
            file.write_all(lines.as_bytes()).unwrap();

            progress.is_overdue(start + Duration::from_secs_f64(seconds), || None)
        };

        assert!(!is_overdue("{\"test\":\"T::a\"}\n", 0.0));
        assert!(!is_overdue("\"between\"\n{\"test\":", 1.5));
        assert!(!is_overdue("\"T::b\"}\n", 3.0));
        assert!(!is_overdue("", 4.9));
        assert!(is_overdue("", 5.0));
    }

    #[test]
    fn tests_without_limits_are_never_overdue() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.log");
        let mut progress = Progress::create(&path, None).unwrap();
        std::fs::write(&path, "{\"test\":\"T::a\"}\n").unwrap();

        assert!(!progress.is_overdue(Instant::now(), || None));
        assert!(!progress.is_overdue(Instant::now() + Duration::from_secs(1000), || None));
        assert_eq!(progress.into_stop(), started("T::a"));
    }

    #[test]
    fn cpu_time_has_a_limit_from_the_start_of_the_test() {
        let tests = [test("T::a", 1), Test { cpu_time: Duration::from_millis(300), ..test("T::b", 1000) }];
        let limit = TimeLimit { factor: 10.0, floor: Duration::from_secs(20) };
        let times = OutsideTimes {
            loading_cpu_time: Duration::from_millis(400),
            pause_cpu_time: Duration::from_millis(50),
            ..OutsideTimes::default()
        };
        let limits = TestLimits::new(limit, Duration::from_secs(1), &tests, times);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.log");
        let mut progress = Progress::create(&path, Some(&limits)).unwrap();
        let mut file = std::fs::File::options().append(true).open(&path).unwrap();
        let start = Instant::now();
        let mut is_overdue = |lines: &str, cpu_seconds: f64| {
            file.write_all(lines.as_bytes()).unwrap();

            progress.is_overdue(start, || Some(Duration::from_secs_f64(cpu_seconds)))
        };

        assert!(!is_overdue("", 3.9));
        assert!(is_overdue("", 4.0));
        assert!(!is_overdue("\"started\"\n", 50.0));
        assert!(!is_overdue("", 50.9));
        assert!(is_overdue("", 51.0));
        assert!(!is_overdue("{\"test\":\"T::a\"}\n", 60.0));
        assert!(!is_overdue("", 60.9));
        assert!(is_overdue("", 61.0));
        assert!(!is_overdue("\"between\"\n", 62.0));
        assert!(!is_overdue("", 90.0));
        assert!(!is_overdue("{\"test\":\"T::b\"}\n", 100.0));
        assert!(!is_overdue("", 102.9));
        assert!(is_overdue("", 103.0));
    }

    #[test]
    fn an_event_during_the_check_starts_a_new_limit() {
        let tests = [test("T::a", 1)];
        let limit = TimeLimit { factor: 10.0, floor: Duration::from_secs(20) };
        let limits = TestLimits::new(limit, Duration::from_secs(1), &tests, OutsideTimes::default());
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.log");
        let mut progress = Progress::create(&path, Some(&limits)).unwrap();
        let start = Instant::now();

        assert!(!progress.is_overdue(start, || {
            std::fs::write(&path, "\"started\"\n{\"test\":\"T::a\"}\n").unwrap();

            Some(Duration::from_secs(5))
        }));
        assert!(!progress.is_overdue(start, || Some(Duration::from_secs(6))));
        assert!(progress.is_overdue(start, || Some(Duration::from_secs(7))));
    }

    #[test]
    fn an_early_end_keeps_the_last_work() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.log");
        let mut progress = Progress::create(&path, None).unwrap();
        std::fs::write(
            &path,
            "\"started\"\n{\"test\":\"T::a\"}\n{\"stopped\":{\"fatal_error\":\"Oops\",\"class\":null}}\n",
        )
        .unwrap();

        assert_eq!(
            progress.get_early_end(),
            Some(EarlyEnd { fatal_error: Some("Oops".to_string()), ..EarlyEnd::default() })
        );
        assert_eq!(progress.into_stop(), started("T::a"));

        let mut progress = Progress::create(&path, None).unwrap();
        std::fs::write(&path, "\"started\"\n").unwrap();
        assert_eq!((progress.get_early_end(), progress.into_stop()), (None, Stop::BeforeTests));
    }

    /// Follows a process with this progress and with a time limit of 20 s. Returns why it has no more time after these seconds of
    /// time and of CPU time, if it has none. A test has a limit of 3 s of time and of 1 s of CPU time, a pause one of 3 s.
    fn get_overrun(lines: &str, seconds: f64, cpu_seconds: Option<f64>, delay: Delay) -> Option<Overrun> {
        follow(lines, seconds, cpu_seconds, delay).0
    }

    /// Does the same as [`get_overrun`], and returns the delay that the process needs too.
    fn follow(lines: &str, seconds: f64, cpu_seconds: Option<f64>, delay: Delay) -> (Option<Overrun>, Delay) {
        let tests = [test("T::a", 10)];
        let limit = TimeLimit { factor: 10.0, floor: Duration::from_secs(3) };
        let limits = TestLimits::new(limit, Duration::from_secs(1), &tests, OutsideTimes::default());
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("progress.log");
        let mut progress =
            Progress::create(&path, Some(&limits)).unwrap().with_run_limit(Duration::from_secs(20), delay);
        std::fs::write(&path, lines).unwrap();

        let start = Instant::now();
        assert!(!progress.is_overdue(start, || cpu_seconds.map(|_| Duration::ZERO)));

        let is_overdue =
            progress.is_overdue(start + Duration::from_secs_f64(seconds), || cpu_seconds.map(Duration::from_secs_f64));

        (is_overdue.then(|| progress.get_overrun()), progress.get_needed_delay())
    }

    const IN_TEST: &str = "{\"test\":\"T::a\"}\n";
    const IN_PAUSE: &str = "{\"test\":\"T::a\"}\n\"between\"\n";
    const IN_NEW_TEST: &str = "{\"test\":\"T::new\"}\n";

    #[test]
    fn the_time_that_a_process_waits_for_a_free_cpu_does_not_count() {
        let delay = Delay::new(14.5);

        assert_eq!(get_overrun(IN_TEST, 3.0, Some(0.5), delay), None);
        assert_eq!(get_overrun(IN_TEST, 10.2, Some(0.5), delay), None);
        assert_eq!(get_overrun(IN_TEST, 10.3, Some(0.5), delay), Some(Overrun::Waiting));
        assert_eq!(get_overrun(IN_PAUSE, 10.2, Some(0.5), delay), None);
        assert_eq!(get_overrun(IN_PAUSE, 10.3, Some(0.5), delay), Some(Overrun::Waiting));
        assert_eq!(get_overrun(IN_NEW_TEST, 92.0, Some(5.0), delay), None);
        assert_eq!(get_overrun(IN_NEW_TEST, 93.0, Some(5.0), delay), Some(Overrun::Waiting));
    }

    #[test]
    fn a_process_needs_the_delay_after_its_time_limit() {
        let get_needed_delay = |lines, seconds, cpu_seconds| follow(lines, seconds, cpu_seconds, Delay::new(14.5)).1;

        assert_eq!(get_needed_delay(IN_TEST, 3.0, Some(0.5)), Delay::NONE);
        assert_eq!(get_needed_delay(IN_TEST, 5.0, Some(0.5)), Delay::new(4.0));
        assert_eq!(get_needed_delay(IN_PAUSE, 5.0, Some(0.5)), Delay::new(4.0));
        let delay = get_needed_delay(IN_NEW_TEST, 24.0, Some(2.0));
        assert!(delay >= Delay::new(2.0) && delay < Delay::new(2.5));
        assert_eq!(get_needed_delay(IN_TEST, 5.0, None), Delay::NONE);
    }

    #[test]
    fn a_process_that_only_waits_has_the_same_limit_on_a_busy_machine() {
        for delay in [Delay::USUAL, Delay::new(14.5)] {
            assert_eq!(get_overrun(IN_TEST, 2.9, Some(0.0), delay), None);
            assert_eq!(get_overrun(IN_TEST, 3.0, Some(0.0), delay), Some(Overrun::Waiting));
            assert_eq!(get_overrun(IN_PAUSE, 3.0, Some(0.0), delay), Some(Overrun::Waiting));
            assert_eq!(get_overrun(IN_NEW_TEST, 19.9, Some(0.0), delay), None);
            assert_eq!(get_overrun(IN_NEW_TEST, 20.0, Some(0.0), delay), Some(Overrun::Waiting));
        }
    }

    #[test]
    fn a_process_that_computes_too_long_has_no_time_on_any_machine() {
        for delay in [Delay::USUAL, Delay::new(14.5)] {
            assert_eq!(get_overrun(IN_TEST, 1.0, Some(1.0), delay), Some(Overrun::Certain));
            assert_eq!(get_overrun(IN_TEST, 8.0, Some(1.0), delay), Some(Overrun::Certain));
            assert_eq!(get_overrun(IN_PAUSE, 3.0, Some(3.0), delay), Some(Overrun::Certain));
            assert_eq!(get_overrun(IN_NEW_TEST, 20.0, Some(20.0), delay), Some(Overrun::Certain));
        }
    }

    #[test]
    fn processes_that_compute_at_the_same_time_do_not_reach_a_limit_early() {
        assert_eq!(get_overrun(IN_PAUSE, 2.0, Some(8.0), Delay::USUAL), None);
        assert_eq!(get_overrun(IN_NEW_TEST, 10.0, Some(40.0), Delay::USUAL), None);
    }

    #[test]
    fn limits_are_longer_on_a_busy_machine_when_the_cpu_time_is_not_known() {
        assert_eq!(get_overrun(IN_TEST, 2.9, None, Delay::USUAL), None);
        assert_eq!(get_overrun(IN_TEST, 3.0, None, Delay::USUAL), Some(Overrun::Unknown));
        assert_eq!(get_overrun(IN_NEW_TEST, 20.0, None, Delay::USUAL), Some(Overrun::Unknown));
        assert_eq!(get_overrun(IN_TEST, 44.9, None, Delay::new(14.5)), None);
        assert_eq!(get_overrun(IN_TEST, 45.0, None, Delay::new(14.5)), Some(Overrun::Unknown));
    }
}
