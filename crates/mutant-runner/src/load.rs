use std::time::Duration;
use std::time::Instant;

use crate::cpu_time::get_thread_cpu_time;
use crate::mutant_run::TestResult;
use crate::progress::Overrun;

/// The CPU time of a measurement. It is long enough for several periods of a CPU limit of a container.
const MEASUREMENT: Duration = Duration::from_millis(200);
/// The time to find that a process has reached its time limit.
const CHECK_TIME: Duration = Duration::from_secs(1);
const REPEATS: usize = 3;
/// The factor between the measured delay and the one that the next run can have, because the load can grow.
const MARGIN: f64 = 2.0;
/// The longest time in which a run that ends because of its CPU time does not need a new measurement.
const LIFETIME: Duration = Duration::from_secs(30);

/// The time that a process waits for a free CPU, as a multiple of its CPU time.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub(crate) struct Delay(f64);

/// The delay that a worker has measured last. The first run of its next tests can have it too.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KnownDelay {
    allowed: Delay,
    /// The time of the measurement, if there was one.
    time: Option<Instant>,
}

#[allow(clippy::float_arithmetic)]
impl Delay {
    pub(crate) const NONE: Self = Self(0.0);
    /// The delay that a run can always have.
    pub(crate) const USUAL: Self = Self(0.5);

    #[cfg(test)]
    pub(crate) const fn new(delay: f64) -> Self {
        Self(delay)
    }

    /// Measures the delay of this thread while it computes. It is zero if the platform does not know the CPU time.
    pub(crate) fn measure() -> Self {
        let start = Instant::now();
        let Some(cpu_start) = get_thread_cpu_time() else {
            return Self(0.0);
        };

        loop {
            for _ in 0..1000 {
                std::hint::spin_loop();
            }

            let cpu_time = get_thread_cpu_time().unwrap_or(Duration::MAX).saturating_sub(cpu_start);
            if cpu_time >= MEASUREMENT {
                return Self(start.elapsed().saturating_sub(cpu_time).div_duration_f64(cpu_time));
            }
        }
    }

    /// Measures the delay of two threads that compute at the same time, and returns the longer one.
    pub(crate) fn measure_pair() -> Self {
        std::thread::scope(|scope| {
            let thread = scope.spawn(Self::measure);
            let delay = Self::measure();

            delay.max(thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
        })
    }

    /// Returns the delay of a process that has waited for this time.
    pub(crate) fn from_times(waited: Duration, cpu_time: Duration) -> Self {
        if waited.is_zero() { Self::NONE } else { Self(waited.div_duration_f64(cpu_time)) }
    }

    pub(crate) fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }

    /// Returns the time that a process with this CPU time can wait for a free CPU.
    pub(crate) fn get(self, cpu_time: Duration) -> Duration {
        Duration::try_from_secs_f64(cpu_time.as_secs_f64() * self.0).unwrap_or(Duration::MAX)
    }

    /// Returns the part of the delay that is not usual.
    pub(crate) fn without_usual(self) -> Self {
        Self((self.0 - Self::USUAL.0).max(0.0))
    }

    /// Returns the longest time of a process with this time limit, with some time to check the limit.
    pub(crate) fn get_longest_time(self, limit: Duration) -> Duration {
        limit.saturating_add(self.get(limit)).saturating_add(CHECK_TIME)
    }

    fn with_margin(self) -> Self {
        Self(self.0.mul_add(MARGIN, Self::USUAL.0))
    }
}

impl Default for KnownDelay {
    fn default() -> Self {
        Self { allowed: Delay::USUAL, time: None }
    }
}

impl KnownDelay {
    #[cfg(test)]
    pub(crate) const fn new(allowed: Delay, time: Option<Instant>) -> Self {
        Self { allowed, time }
    }

    #[cfg(test)]
    pub(crate) const fn get(self) -> Delay {
        self.allowed
    }

    /// Records a measurement. A delay that is usual has no effect on the next runs.
    fn update(&mut self, delay: Delay) {
        self.allowed = if delay > Delay::USUAL { delay.with_margin() } else { Delay::USUAL };
        self.time = Some(Instant::now());
    }

    fn is_old(self) -> bool {
        self.time.is_none_or(|time| time.elapsed() >= LIFETIME)
    }
}

/// Runs tests, and runs them again if they reach a time limit while their process waits: the reason can be a busy machine.
///
/// `run` gets the delay that does not count for the limits: for the first run the one of `known`. `measure` returns the
/// current one. The time limit stands if a repeated run reaches it too and if the delay after this run is not longer than the
/// one that did not count.
///
/// A result that needs more than the usual delay stands only if the current delay allows it too, because the load can have
/// ended since the last measurement.
///
/// If the CPU time of the process is not known, each endless loop looks like a process that waits. The tests then run again
/// only if the machine is busy, and `known` does not change.
pub(crate) fn run_until_certain<E>(
    known: &mut KnownDelay,
    mut run: impl FnMut(Delay) -> Result<TestResult, E>,
    mut measure: impl FnMut() -> Delay,
) -> Result<TestResult, E> {
    let mut allowed = known.allowed;
    let mut result = run(allowed)?;
    if allowed > Delay::USUAL
        && result.needed_delay > Delay::USUAL
        && (result.overrun.is_none() || (result.overrun == Some(Overrun::Certain) && known.is_old()))
    {
        let delay = measure();
        known.update(delay);
        allowed = delay.with_margin();
        if result.overrun.is_none() && result.needed_delay > allowed {
            tracing::debug!(
                "Tests needed a longer delay than the current one ({delay:?}). They run again with {allowed:?}."
            );
            result = run(allowed)?;
        }
    }

    for repeat in 0..REPEATS {
        let is_known = match result.overrun {
            Some(Overrun::Waiting) => true,
            Some(Overrun::Unknown) => false,
            Some(Overrun::Certain) | None => break,
        };

        let delay = measure();
        if is_known {
            known.update(delay);
        }

        let is_enough = if repeat > 0 { delay <= allowed } else { !is_known && delay <= Delay::USUAL };
        if is_enough {
            break;
        }

        allowed = delay.with_margin();
        tracing::debug!("Tests reached a time limit while they waited ({delay:?}). They run again with {allowed:?}.");
        result = run(allowed)?;
    }

    Ok(result)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::cell::RefCell;
    use std::convert::Infallible;
    use std::time::Duration;
    use std::time::Instant;

    use pretty_assertions::assert_eq;

    use crate::load::Delay;
    use crate::load::KnownDelay;
    use crate::load::run_until_certain;
    use crate::mutant_run::MutantStatus;
    use crate::mutant_run::TestResult;
    use crate::progress::Overrun;
    use crate::progress::Stop;

    fn end(overrun: Option<Overrun>) -> TestResult {
        let status = match overrun {
            Some(_) => MutantStatus::TimedOut { test: None },
            None => MutantStatus::Survived,
        };

        TestResult {
            status,
            executed_tests: None,
            stop: Stop::AfterTest,
            issue_test: None,
            overrun,
            needed_delay: Delay::NONE,
        }
    }

    /// Runs tests with these ends on a machine with these delays. Returns the last end and the delays that did not count.
    fn run(ends: &[Option<Overrun>], delays: &[f64]) -> (Option<Overrun>, Vec<Delay>) {
        let ends: Vec<_> = ends.iter().map(|&overrun| (overrun, 0.0)).collect();

        run_with(&mut KnownDelay::default(), &ends, delays)
    }

    /// Does the same as [`run`] after another measurement, with the delay that each run needs.
    fn run_with(
        known: &mut KnownDelay,
        ends: &[(Option<Overrun>, f64)],
        delays: &[f64],
    ) -> (Option<Overrun>, Vec<Delay>) {
        let allowed = RefCell::new(Vec::new());
        let mut ends = ends.iter();
        let mut delays = delays.iter();
        let result = run_until_certain(
            known,
            |delay| {
                allowed.borrow_mut().push(delay);
                let &(overrun, needed_delay) = ends.next().unwrap();

                Ok::<_, Infallible>(TestResult { needed_delay: Delay::new(needed_delay), ..end(overrun) })
            },
            || Delay::new(*delays.next().unwrap()),
        )
        .unwrap();
        assert_eq!((ends.next(), delays.next()), (None, None));

        (result.overrun, allowed.into_inner())
    }

    #[test]
    fn a_result_without_a_doubt_needs_one_run() {
        assert_eq!(run(&[None], &[]), (None, vec![Delay::USUAL]));
        assert_eq!(run(&[Some(Overrun::Certain)], &[]), (Some(Overrun::Certain), vec![Delay::USUAL]));
    }

    #[test]
    fn a_process_that_waits_on_a_busy_machine_has_another_run() {
        let delays = vec![Delay::USUAL, Delay::new(14.5)];

        assert_eq!(run(&[Some(Overrun::Waiting), None], &[7.0]), (None, delays.clone()));
        assert_eq!(
            run(&[Some(Overrun::Waiting), Some(Overrun::Certain)], &[7.0]),
            (Some(Overrun::Certain), delays.clone())
        );
        assert_eq!(run(&[Some(Overrun::Unknown), None], &[7.0]), (None, delays));
    }

    #[test]
    fn a_process_that_waits_has_another_run_when_the_machine_is_no_longer_busy() {
        assert_eq!(run(&[Some(Overrun::Waiting), None], &[0.0]), (None, vec![Delay::USUAL; 2]));
    }

    #[test]
    fn a_process_that_waits_again_has_no_more_time() {
        let waiting = Some(Overrun::Waiting);

        assert_eq!(run(&[waiting; 2], &[0.0, 0.25]), (waiting, vec![Delay::USUAL; 2]));
        assert_eq!(run(&[waiting; 2], &[7.0, 14.0]), (waiting, vec![Delay::USUAL, Delay::new(14.5)]));
    }

    #[test]
    fn a_growing_load_needs_more_runs_but_not_an_endless_number() {
        let waiting = Some(Overrun::Waiting);

        assert_eq!(
            run(&[waiting, waiting, None], &[1.0, 3.0]),
            (None, vec![Delay::USUAL, Delay::new(2.5), Delay::new(6.5)])
        );
        assert_eq!(run(&[waiting; 4], &[1.0, 3.0, 10.0]).0, waiting);
    }

    #[test]
    fn an_endless_loop_with_an_unknown_cpu_time_has_one_run_on_a_quiet_machine() {
        let unknown = Some(Overrun::Unknown);

        assert_eq!(run(&[unknown], &[0.5]), (unknown, vec![Delay::USUAL]));
        assert_eq!(run(&[unknown; 2], &[1.0, 1.0]), (unknown, vec![Delay::USUAL, Delay::new(2.5)]));
    }

    #[test]
    fn an_endless_loop_needs_one_run_on_a_machine_that_stays_busy() {
        let mut known = KnownDelay::default();
        let (waiting, certain) = (Some(Overrun::Waiting), Some(Overrun::Certain));

        run_with(&mut known, &[(waiting, 0.5), (certain, 7.0)], &[7.0]);
        assert_eq!(run_with(&mut known, &[(certain, 7.0)], &[]), (certain, vec![Delay::new(14.5)]));
    }

    #[test]
    fn a_process_that_waits_has_another_run_also_with_a_known_delay() {
        let mut known = KnownDelay::new(Delay::new(14.5), Some(Instant::now()));
        let waiting = Some(Overrun::Waiting);

        assert_eq!(
            run_with(&mut known, &[(waiting, 14.5); 2], &[7.0, 7.0]),
            (waiting, vec![Delay::new(14.5), Delay::new(14.5)])
        );
    }

    #[test]
    fn a_worker_forgets_the_delay_when_the_machine_is_no_longer_busy() {
        let mut known = KnownDelay::new(Delay::new(14.5), Some(Instant::now()));
        let waiting = Some(Overrun::Waiting);

        assert_eq!(
            run_with(&mut known, &[(waiting, 14.5), (waiting, 0.5)], &[0.0, 0.0]),
            (waiting, vec![Delay::new(14.5), Delay::USUAL])
        );
        assert_eq!(known.get(), Delay::USUAL);
    }

    #[test]
    fn a_result_after_a_long_wait_stands_only_if_the_machine_is_still_busy() {
        let known = KnownDelay::new(Delay::new(14.5), Some(Instant::now()));
        let waiting = Some(Overrun::Waiting);

        let mut busy = known;
        assert_eq!(run_with(&mut busy, &[(None, 5.0)], &[3.0]), (None, vec![Delay::new(14.5)]));
        assert_eq!(busy.get(), Delay::new(6.5));

        let mut quiet = known;
        assert_eq!(
            run_with(&mut quiet, &[(None, 5.0), (waiting, 0.5), (waiting, 0.5)], &[0.0, 0.0, 0.0]),
            (waiting, vec![Delay::new(14.5), Delay::USUAL, Delay::USUAL])
        );
        assert_eq!(quiet.get(), Delay::USUAL);
    }

    #[test]
    fn a_known_delay_that_is_not_needed_costs_no_measurement() {
        let mut known = KnownDelay::new(Delay::new(14.5), None);

        for overrun in [None, Some(Overrun::Certain)] {
            assert_eq!(run_with(&mut known, &[(overrun, 0.25)], &[]), (overrun, vec![Delay::new(14.5)]));
        }
    }

    #[test]
    fn an_endless_loop_needs_another_measurement_after_some_time() {
        let mut known = KnownDelay::new(Delay::new(14.5), None);
        let certain = Some(Overrun::Certain);

        assert_eq!(run_with(&mut known, &[(certain, 5.0)], &[0.0]), (certain, vec![Delay::new(14.5)]));
        assert_eq!(known.get(), Delay::USUAL);
    }

    #[test]
    fn a_worker_does_not_keep_a_delay_if_the_cpu_time_is_not_known() {
        let mut known = KnownDelay::default();
        let unknown = Some(Overrun::Unknown);

        run_with(&mut known, &[(unknown, 0.0); 2], &[7.0, 7.0]);
        assert_eq!(known.get(), Delay::USUAL);
    }

    #[test]
    fn a_usual_delay_has_no_effect_on_the_next_tests() {
        let mut known = KnownDelay::default();
        let waiting = Some(Overrun::Waiting);

        run_with(&mut known, &[(waiting, 0.5); 2], &[0.25, 0.25]);
        assert_eq!(known.get(), Delay::USUAL);
    }

    #[test]
    fn delay_is_a_multiple_of_the_cpu_time() {
        let second = Duration::from_secs(1);

        assert_eq!(Delay::new(7.0).get(second), 7 * second);
        assert_eq!(Delay::new(7.0).get(Duration::MAX), Duration::MAX);
        assert_eq!(Delay::new(7.0).get_longest_time(3 * second), 25 * second);
        assert_eq!(Delay::from_times(7 * second, second), Delay::new(7.0));
        assert_eq!(Delay::from_times(Duration::ZERO, Duration::ZERO), Delay::NONE);
        assert_eq!(Delay::USUAL.without_usual(), Delay::new(0.0));
        assert_eq!(Delay::new(0.0).without_usual(), Delay::new(0.0));
        assert!(Delay::measure() >= Delay::new(0.0));
    }
}
