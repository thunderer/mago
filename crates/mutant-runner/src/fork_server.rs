use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use std::time::Instant;

use serde::Deserialize;
use serde::Serialize;

use crate::isolation::ExecutedCode;
use crate::mutant_run::ProcessEnd;

pub(crate) use server::ForkServer;

/// Whether this platform can start child processes with a copy of the memory of a PHP process.
pub const IS_SUPPORTED: bool = cfg!(unix);

/// The time that the server has for its own work, beside the time limit of the tests.
#[cfg_attr(not(unix), allow(dead_code))]
const GRACE_PERIOD: Duration = Duration::from_secs(20);

/// The longest time limit that PHP can represent.
const LONGEST_LIMIT: Duration = Duration::from_secs(10_000_000);

/// The files that a server loads before it starts child processes.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum Stage {
    /// PHPUnit, and the autoloader and the bootstrap file of the project.
    Project,
    /// Only PHPUnit. Each child process loads the project itself.
    Tools,
}

/// The tests to run in one child process of the server.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub(crate) struct Request<'run> {
    /// The configuration of the runtime.
    run: &'run Path,
    /// The regular expression that selects the tests in the PHPUnit configuration, or `None` to run all of them.
    filter: Option<&'run str>,
    /// The time limit in seconds.
    limit: f64,
    /// The process to prepare for the next runs with the same tests.
    #[serde(skip_serializing_if = "Option::is_none")]
    prepare: Option<Prepare>,
    /// The number of the prepared process that runs the tests.
    #[serde(skip_serializing_if = "Option::is_none")]
    prepared: Option<u32>,
    /// The number of a prepared process to stop.
    #[serde(skip_serializing_if = "Option::is_none")]
    discard: Option<u32>,
}

/// The process that the server keeps before it runs the first test, to start a child process for each later run.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize)]
pub(crate) struct Prepare {
    pub(crate) id: u32,
    /// Whether the process stops before the first data provider.
    pub(crate) is_early: bool,
}

/// The result of a request that prepares a process.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) enum Preparation {
    /// The process waits, and no test has run.
    Prepared,
    /// The process has run the tests, because it cannot run them more than once.
    Ended(ProcessEnd),
}

/// The files and the functions that a server has loaded.
#[derive(Debug, Clone, Default, Eq, PartialEq, Deserialize)]
pub(crate) struct LoadedCode {
    pub(crate) files: BTreeSet<PathBuf>,
    /// The names of the functions, in lower case.
    pub(crate) functions: BTreeSet<String>,
}

/// A line that the server writes.
#[derive(Debug, Clone, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) enum Answer {
    /// The server has loaded this code.
    Ready(LoadedCode),
    /// The process to prepare has run this code, and waits for the decision whether to stay.
    Paused(ExecutedCode),
    /// The identifier of the process group that runs the tests.
    Child(i32),
    /// The exit code of the tests.
    Exited(i32),
    /// The number of the signal that stopped the tests.
    Killed(i32),
    TimedOut,
    /// The server cannot run the tests.
    Failed(String),
}

impl Stage {
    pub(crate) const ALL: [Self; 2] = [Self::Project, Self::Tools];

    /// Returns the name that the runtime uses.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Tools => "tools",
        }
    }
}

impl<'run> Request<'run> {
    pub(crate) fn new(run: &'run Path, filter: Option<&'run str>, limit: Duration) -> Self {
        Self {
            run,
            filter,
            limit: limit.min(LONGEST_LIMIT).as_secs_f64(),
            prepare: None,
            prepared: None,
            discard: None,
        }
    }

    pub(crate) const fn with_prepare(self, prepare: Prepare, discard: Option<u32>) -> Self {
        Self { prepare: Some(prepare), discard, ..self }
    }

    pub(crate) const fn with_prepared(self, id: u32) -> Self {
        Self { prepared: Some(id), ..self }
    }

    /// Returns the time at which the server must have answered, if it starts now.
    #[cfg_attr(not(unix), allow(dead_code))]
    fn get_end(self) -> Instant {
        Instant::now() + Duration::from_secs_f64(self.limit) + GRACE_PERIOD
    }

    #[cfg_attr(not(unix), allow(dead_code))]
    pub(crate) fn to_line(self) -> Result<String, String> {
        let mut line = serde_json::to_string(&self).map_err(|error| error.to_string())?;
        line.push('\n');

        Ok(line)
    }
}

#[cfg_attr(not(unix), allow(dead_code))]
impl Answer {
    pub(crate) fn from_line(line: &str) -> Result<Self, String> {
        serde_json::from_str(line).map_err(|_| format!("The server wrote an unknown answer: {}", line.trim()))
    }

    pub(crate) fn into_end(self) -> Result<ProcessEnd, String> {
        match self {
            Self::Exited(code) => Ok(ProcessEnd::Exited(code)),
            Self::Killed(signal) => Ok(ProcessEnd::Killed(Some(signal))),
            Self::TimedOut => Ok(ProcessEnd::TimedOut),
            Self::Failed(message) => Err(message),
            Self::Ready(_) | Self::Paused(_) | Self::Child(_) => {
                Err("The server wrote an answer that does not fit.".to_string())
            }
        }
    }
}

#[cfg(unix)]
mod server {

    use std::io::BufRead;
    use std::io::BufReader;
    use std::io::ErrorKind;
    use std::io::Write;
    use std::os::unix::net::UnixListener;
    use std::os::unix::net::UnixStream;
    use std::path::Path;

    use std::process::Command;
    use std::process::Stdio;
    use std::time::Duration;
    use std::time::Instant;

    use crate::fork_server::Answer;
    use crate::fork_server::GRACE_PERIOD;
    use crate::fork_server::LONGEST_LIMIT;
    use crate::fork_server::LoadedCode;
    use crate::fork_server::Preparation;
    use crate::fork_server::Request;
    use crate::isolation::ExecutedCode;
    use crate::mutant_run::ProcessEnd;
    use crate::process::group::ForkedGroup;
    use crate::process::group::ProcessGroup;
    use crate::progress::Progress;

    const POLL_INTERVAL: Duration = Duration::from_millis(1);

    /// The longest time between two checks of the time limit of a test.
    const CHECK_INTERVAL: Duration = Duration::from_millis(50);

    /// A PHP process that has loaded the project, and that runs the tests of each request in a child process.
    #[derive(Debug)]
    pub(crate) struct ForkServer {
        group: ProcessGroup,
        channel: BufReader<UnixStream>,
        /// The child process that works now, or that waits for a decision.
        child: Option<ForkedGroup>,
    }

    impl ForkServer {
        /// Starts the server with a command that gets the path of a socket. The server connects to it.
        pub(crate) fn start(command: &mut Command, socket: &Path, output: &Path) -> Result<Self, String> {
            let _ = std::fs::remove_file(socket);
            let listener = UnixListener::bind(socket).map_err(|error| error.to_string())?;
            listener.set_nonblocking(true).map_err(|error| error.to_string())?;

            clear(output)?;
            let file = std::fs::File::options().append(true).open(output).map_err(|error| error.to_string())?;
            command.stdin(Stdio::null()).stdout(file.try_clone().map_err(|error| error.to_string())?).stderr(file);

            let mut group = ProcessGroup::spawn(command).map_err(|error| error.to_string())?;
            let end = Instant::now() + GRACE_PERIOD;
            loop {
                match listener.accept() {
                    Ok((stream, _)) => {
                        stream.set_nonblocking(false).map_err(|error| error.to_string())?;

                        return Ok(Self { group, channel: BufReader::new(stream), child: None });
                    }
                    Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                    Err(error) => return Err(error.to_string()),
                }

                if group.has_exited().map_err(|error| error.to_string())? {
                    return Err("The server stopped.".to_string());
                }

                if Instant::now() >= end {
                    return Err("The server did not start in time.".to_string());
                }

                std::thread::sleep(POLL_INTERVAL);
            }
        }

        /// Runs tests in a child process of the server, with the output of the child in `output`.
        /// Kills the child when `progress` reports that a test has reached its time limit.
        ///
        /// The server must not be used again after an error.
        pub(crate) fn run(
            &mut self,
            request: Request<'_>,
            output: &Path,
            progress: &mut Progress<'_>,
        ) -> Result<ProcessEnd, String> {
            match self.start_child(request, output, progress)? {
                Answer::Killed(_) if progress.is_stopped() => Ok(ProcessEnd::TimedOut),
                answer => answer.into_end(),
            }
        }

        /// Starts a child process that stops before it runs a test, or before it loads the file of the mutant. If `accept`
        /// agrees to the code that it has run, it waits there and runs the tests of later requests in its own child
        /// processes. If not, it runs the tests itself.
        ///
        /// The server must not be used again after an error.
        pub(crate) fn prepare(
            &mut self,
            request: Request<'_>,
            output: &Path,
            progress: &mut Progress<'_>,
            accept: impl FnOnce(&ExecutedCode) -> bool,
        ) -> Result<Preparation, String> {
            let end = match self.start_child(request, output, progress)? {
                Answer::Paused(code) => {
                    let is_accepted = accept(&code);
                    let _ = self.channel.get_mut().write_all(format!("{{\"accepted\":{is_accepted}}}\n").as_bytes());
                    if is_accepted {
                        if let Some(child) = self.child.take() {
                            child.forget();
                        }

                        return Ok(Preparation::Prepared);
                    }

                    self.wait_for_child(request, progress)?
                }
                answer => answer,
            };

            match end {
                Answer::Killed(_) if progress.is_stopped() => Ok(Preparation::Ended(ProcessEnd::TimedOut)),
                answer => answer.into_end().map(Preparation::Ended),
            }
        }

        fn start_child(
            &mut self,
            request: Request<'_>,
            output: &Path,
            progress: &mut Progress<'_>,
        ) -> Result<Answer, String> {
            clear(output)?;
            let line = request.to_line()?;
            progress.start_run();
            let _ = self.channel.get_mut().write_all(line.as_bytes());

            match self.read(request.get_end(), || {})? {
                Answer::Child(id) => {
                    self.child = Some(ForkedGroup::new(id));

                    self.wait_for_child(request, progress)
                }
                answer => Ok(answer),
            }
        }

        fn wait_for_child(&mut self, request: Request<'_>, progress: &mut Progress<'_>) -> Result<Answer, String> {
            let child = self.child.take();
            let answer = self.read(request.get_end(), || {
                let get_cpu_time = || child.as_ref().and_then(ForkedGroup::get_cpu_time);
                if !progress.is_stopped() && progress.is_overdue(Instant::now(), get_cpu_time) {
                    progress.stop();
                    if let Some(child) = &child {
                        child.kill();
                    }
                }
            })?;
            match (&answer, child) {
                (Answer::Paused(_), child) => self.child = child,
                (_, Some(child)) => child.forget(),
                _ => {}
            }

            Ok(answer)
        }

        /// Makes the server load its files, and returns them.
        pub(crate) fn load(&mut self, limit: Duration) -> Result<LoadedCode, String> {
            let _ = self.channel.get_mut().write_all(b"\n");

            match self.read(Instant::now() + limit.min(LONGEST_LIMIT) + GRACE_PERIOD, || {})? {
                Answer::Ready(code) => Ok(code),
                answer => answer.into_end().and_then(|_| Err("The server is not ready.".to_string())),
            }
        }

        fn read(&mut self, end: Instant, mut on_wait: impl FnMut()) -> Result<Answer, String> {
            let mut line = Vec::new();
            loop {
                let rest = end.saturating_duration_since(Instant::now());
                if rest.is_zero() {
                    return Err("The server does not answer.".to_string());
                }

                self.channel
                    .get_ref()
                    .set_read_timeout(Some(rest.min(CHECK_INTERVAL)))
                    .map_err(|error| error.to_string())?;
                match self.channel.read_until(b'\n', &mut line) {
                    Ok(_) if line.ends_with(b"\n") => return Answer::from_line(&String::from_utf8_lossy(&line)),
                    Ok(_) => return Err("The server stopped.".to_string()),
                    Err(error)
                        if matches!(
                            error.kind(),
                            ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                        ) =>
                    {
                        on_wait();
                    }
                    Err(error) => return Err(error.to_string()),
                }
            }
        }
    }

    impl Drop for ForkServer {
        fn drop(&mut self) {
            let _ = self.group.kill();
        }
    }

    /// Empties the output file in place. The server and its children add their output to its end.
    fn clear(output: &Path) -> Result<(), String> {
        std::fs::File::create(output).map(drop).map_err(|error| error.to_string())
    }
}

#[cfg(not(unix))]
mod server {

    use std::path::Path;

    use std::process::Command;
    use std::time::Duration;

    use crate::fork_server::LoadedCode;
    use crate::fork_server::Preparation;
    use crate::fork_server::Request;
    use crate::isolation::ExecutedCode;
    use crate::mutant_run::ProcessEnd;
    use crate::progress::Progress;

    /// The server does not exist on this platform.
    #[derive(Debug)]
    pub(crate) enum ForkServer {}

    impl ForkServer {
        pub(crate) fn start(_command: &mut Command, _socket: &Path, _output: &Path) -> Result<Self, String> {
            Err("This platform cannot fork processes.".to_string())
        }

        pub(crate) fn run(
            &mut self,
            _request: Request<'_>,
            _output: &Path,
            _progress: &mut Progress<'_>,
        ) -> Result<ProcessEnd, String> {
            match *self {}
        }

        pub(crate) fn prepare(
            &mut self,
            _request: Request<'_>,
            _output: &Path,
            _progress: &mut Progress<'_>,
            _accept: impl FnOnce(&ExecutedCode) -> bool,
        ) -> Result<Preparation, String> {
            match *self {}
        }

        pub(crate) fn load(&mut self, _limit: Duration) -> Result<LoadedCode, String> {
            match *self {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::path::PathBuf;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::fork_server::Answer;
    use crate::fork_server::LoadedCode;
    use crate::fork_server::Prepare;
    use crate::fork_server::Request;
    use crate::mutant_run::ProcessEnd;

    #[test]
    fn request_is_one_line_of_json() {
        let request = Request::new(Path::new("/run.json"), Some("/^(?:A\\\\B::a)\\z/s\n"), Duration::from_millis(1500));
        assert_eq!(
            request.to_line().unwrap(),
            "{\"run\":\"/run.json\",\"filter\":\"/^(?:A\\\\\\\\B::a)\\\\z/s\\n\",\"limit\":1.5}\n"
        );

        let request = Request::new(Path::new("/run.json"), None, Duration::MAX);
        assert_eq!(request.to_line().unwrap(), "{\"run\":\"/run.json\",\"filter\":null,\"limit\":10000000.0}\n");

        let prepare = Prepare { id: 3, is_early: true };
        assert_eq!(
            request.with_prepare(prepare, Some(1)).to_line().unwrap(),
            "{\"run\":\"/run.json\",\"filter\":null,\"limit\":10000000.0,\"prepare\":{\"id\":3,\"is_early\":true},\"discard\":1}\n"
        );
        assert_eq!(
            request.with_prepared(3).to_line().unwrap(),
            "{\"run\":\"/run.json\",\"filter\":null,\"limit\":10000000.0,\"prepared\":3}\n"
        );
    }

    #[test]
    fn answer_is_one_line_of_json() {
        assert_eq!(
            Answer::from_line("{\"ready\":{\"files\":[\"/a.php\"],\"functions\":[\"a\"]}}\n"),
            Ok(Answer::Ready(LoadedCode {
                files: BTreeSet::from([PathBuf::from("/a.php")]),
                functions: BTreeSet::from(["a".to_string()])
            }))
        );
        assert_eq!(Answer::from_line("{\"child\":12}\n"), Ok(Answer::Child(12)));
        assert_eq!(Answer::from_line("{\"exited\":255}\n"), Ok(Answer::Exited(255)));
        assert_eq!(Answer::from_line("{\"killed\":11}\n"), Ok(Answer::Killed(11)));
        assert_eq!(Answer::from_line("\"timed-out\"\n"), Ok(Answer::TimedOut));
        assert_eq!(Answer::from_line("{\"failed\":\"a\"}\n"), Ok(Answer::Failed("a".to_string())));
        assert_eq!(
            Answer::from_line("PHP Warning\n"),
            Err("The server wrote an unknown answer: PHP Warning".to_string())
        );
    }

    #[test]
    fn only_the_end_of_the_tests_is_a_result() {
        assert_eq!(Answer::Exited(1).into_end(), Ok(ProcessEnd::Exited(1)));
        assert_eq!(Answer::Killed(11).into_end(), Ok(ProcessEnd::Killed(Some(11))));
        assert_eq!(Answer::TimedOut.into_end(), Ok(ProcessEnd::TimedOut));
        assert_eq!(Answer::Failed("a".to_string()).into_end(), Err("a".to_string()));
        Answer::Ready(LoadedCode::default()).into_end().unwrap_err();
        Answer::Child(1).into_end().unwrap_err();
    }

    #[cfg(unix)]
    mod server {
        use std::io::BufRead;
        use std::io::BufReader;
        use std::io::Write;
        use std::os::unix::net::UnixStream;
        use std::os::unix::process::CommandExt;
        use std::path::Path;
        use std::process::Command;
        use std::time::Duration;

        use pretty_assertions::assert_eq;

        use crate::fork_server::ForkServer;
        use crate::fork_server::Preparation;
        use crate::fork_server::Prepare;
        use crate::fork_server::Request;
        use crate::mutant_run::ProcessEnd;
        use crate::mutant_run::TimeLimit;
        use crate::progress::OutsideTimes;
        use crate::progress::Progress;
        use crate::progress::Stop;
        use crate::progress::TestLimits;
        use crate::reach::Test;
        use crate::reach::TestStatus;

        /// Runs one request for each list of answers, and closes the connection after the last one.
        fn run(answers: &'static [&'static str]) -> Vec<Result<ProcessEnd, String>> {
            let directory = tempfile::tempdir().unwrap();
            let (socket, output) = (directory.path().join("server.sock"), directory.path().join("output.log"));
            let address = socket.clone();
            let server = std::thread::spawn(move || {
                let stream = loop {
                    match UnixStream::connect(&address) {
                        Ok(stream) => break stream,
                        Err(_) => std::thread::sleep(Duration::from_millis(1)),
                    }
                };
                let mut requests = BufReader::new(stream.try_clone().unwrap()).lines();
                for answer in answers {
                    assert_eq!(requests.next().unwrap().unwrap(), r#"{"run":"/run.json","filter":null,"limit":1.0}"#);
                    (&stream).write_all(answer.as_bytes()).unwrap();
                }
            });

            let mut client = ForkServer::start(Command::new("sleep").arg("60"), &socket, &output).unwrap();
            let request = Request::new(Path::new("/run.json"), None, Duration::from_secs(1));
            let progress = directory.path().join("progress.log");
            let results = answers
                .iter()
                .map(|_| client.run(request, &output, &mut Progress::create(&progress, None).unwrap()))
                .collect();
            server.join().unwrap();

            results
        }

        #[test]
        fn server_gives_the_end_of_each_child_process() {
            assert_eq!(
                run(&[
                    "{\"child\":0}\n{\"exited\":1}\n",
                    "{\"child\":0}\n\"timed-out\"\n",
                    "{\"child\":0}\n{\"killed\":11}\n"
                ]),
                [Ok(ProcessEnd::Exited(1)), Ok(ProcessEnd::TimedOut), Ok(ProcessEnd::Killed(Some(11)))]
            );
        }

        #[test]
        fn server_that_fails_gives_no_result() {
            assert_eq!(run(&["{\"failed\":\"a\"}\n"]), [Err("a".to_string())]);
            assert_eq!(run(&["{\"child\":0}\n{\"exi"]), [Err("The server stopped.".to_string())]);
            assert_eq!(
                run(&["{\"ready\":{\"files\":[],\"functions\":[]}}\n"]),
                [Err("The server wrote an answer that does not fit.".to_string())]
            );
        }

        #[test]
        fn server_that_stops_or_cannot_start_is_an_error() {
            let directory = tempfile::tempdir().unwrap();
            let (socket, output) = (directory.path().join("server.sock"), directory.path().join("output.log"));
            let start = |command: &mut Command| ForkServer::start(command, &socket, &output).map(drop);

            assert_eq!(
                start(Command::new("sh").args(["-c", "echo oops >&2; exit 1"])),
                Err("The server stopped.".to_string())
            );
            assert_eq!(std::fs::read_to_string(&output).unwrap(), "oops\n");
            start(&mut Command::new("./no-php")).unwrap_err();
        }

        #[test]
        fn test_that_reaches_its_limit_is_killed() {
            let directory = tempfile::tempdir().unwrap();
            let (socket, output) = (directory.path().join("server.sock"), directory.path().join("output.log"));
            let path = directory.path().join("progress.log");
            let (address, log) = (socket.clone(), path.clone());
            let server = std::thread::spawn(move || {
                let stream = loop {
                    match UnixStream::connect(&address) {
                        Ok(stream) => break stream,
                        Err(_) => std::thread::sleep(Duration::from_millis(1)),
                    }
                };
                let mut requests = BufReader::new(stream.try_clone().unwrap()).lines();
                requests.next().unwrap().unwrap();

                let mut child = Command::new("sleep").arg("60").process_group(0).spawn().unwrap();
                (&stream).write_all(format!("{{\"child\":{}}}\n", child.id()).as_bytes()).unwrap();
                std::fs::File::options().append(true).open(log).unwrap().write_all(b"{\"test\":\"T::a\"}\n").unwrap();
                let code = child.wait().unwrap().code();
                (&stream).write_all(b"{\"killed\":9}\n").unwrap();

                code
            });

            let tests = [Test {
                id: "T::a".to_string(),
                file: path.clone(),
                class: None,
                method: None,
                depends: Vec::new(),
                duration: Duration::from_millis(1),
                cpu_time: Duration::from_millis(1),
                status: TestStatus::Passed,
                leaves_files: false,
            }];
            let limit = TimeLimit { factor: 10.0, floor: Duration::from_millis(100) };
            let limits = TestLimits::new(limit, Duration::MAX, &tests, OutsideTimes::default());
            let mut progress = Progress::create(&path, Some(&limits)).unwrap();
            let mut client = ForkServer::start(Command::new("sleep").arg("60"), &socket, &output).unwrap();
            let end =
                client.run(Request::new(Path::new("/run.json"), None, Duration::from_secs(60)), &output, &mut progress);

            assert_eq!(end, Ok(ProcessEnd::TimedOut));
            assert_eq!(progress.into_stop(), Stop::InTest("T::a".to_string()));
            assert_eq!(server.join().unwrap(), None);
        }

        /// Prepares a process with a server that writes these answers, and returns the result with the line of the decision.
        fn prepare(first: &'static str, second: &'static str, accepts: bool) -> (Result<Preparation, String>, String) {
            let directory = tempfile::tempdir().unwrap();
            let (socket, output) = (directory.path().join("server.sock"), directory.path().join("output.log"));
            let address = socket.clone();
            let server = std::thread::spawn(move || {
                let stream = loop {
                    match UnixStream::connect(&address) {
                        Ok(stream) => break stream,
                        Err(_) => std::thread::sleep(Duration::from_millis(1)),
                    }
                };
                let mut requests = BufReader::new(stream.try_clone().unwrap()).lines();
                requests.next().unwrap().unwrap();
                (&stream).write_all(first.as_bytes()).unwrap();
                let decision = if first.contains("paused") { requests.next().unwrap().unwrap() } else { String::new() };
                (&stream).write_all(second.as_bytes()).unwrap();

                decision
            });

            let mut client = ForkServer::start(Command::new("sleep").arg("60"), &socket, &output).unwrap();
            let request = Request::new(Path::new("/run.json"), None, Duration::from_secs(1))
                .with_prepare(Prepare { id: 1, is_early: false }, None);
            let progress = directory.path().join("progress.log");
            let result = client.prepare(request, &output, &mut Progress::create(&progress, None).unwrap(), |code| {
                assert_eq!(code.files, [Path::new("/a.php")]);
                assert_eq!(code.methods, ["A::a"]);

                accepts
            });

            (result, server.join().unwrap())
        }

        #[test]
        fn process_waits_only_after_an_agreement() {
            const PAUSED: &str =
                "{\"child\":0}\n{\"paused\":{\"files\":[\"/a.php\"],\"methods\":[\"A::a\"],\"classes\":[\"A\"]}}\n";

            assert_eq!(prepare(PAUSED, "", true), (Ok(Preparation::Prepared), "{\"accepted\":true}".to_string()));
            assert_eq!(
                prepare(PAUSED, "{\"exited\":1}\n", false),
                (Ok(Preparation::Ended(ProcessEnd::Exited(1))), "{\"accepted\":false}".to_string())
            );
            assert_eq!(
                prepare("{\"child\":0}\n{\"exited\":0}\n", "", true),
                (Ok(Preparation::Ended(ProcessEnd::Exited(0))), String::new())
            );
            assert_eq!(prepare("{\"failed\":\"a\"}\n", "", true), (Err("a".to_string()), String::new()));
        }
    }
}
