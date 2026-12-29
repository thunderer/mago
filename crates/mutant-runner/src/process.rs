use std::path::Path;
use std::process::Command;
use std::process::ExitStatus;
use std::process::Stdio;
use std::time::Duration;
use std::time::Instant;

use crate::error::RunnerError;

const POLL_INTERVAL: Duration = Duration::from_millis(5);
const OUTPUT_LINES: usize = 60;

/// Runs a command without input, with its output in a file, until it exits, reaches the time limit, or `is_stopped`
/// returns true for the identifier of its process.
///
/// Then it kills the processes that the command started and left behind. On platforms other than Unix, it kills only the
/// command itself.
///
/// Returns `None` if the command does not exit by itself.
pub(crate) fn run_with_limit(
    command: &mut Command,
    output: &Path,
    limit: Duration,
    mut is_stopped: impl FnMut(u32) -> bool,
) -> Result<Option<ExitStatus>, RunnerError> {
    let create_error = |source| RunnerError::File { path: output.to_path_buf(), source };
    let file = std::fs::File::create(output).map_err(create_error)?;
    let program = Path::new(command.get_program()).to_path_buf();
    command.stdin(Stdio::null()).stdout(file.try_clone().map_err(create_error)?).stderr(file);

    let create_error = |source| RunnerError::Process { program: program.clone(), source };
    let start = Instant::now();
    let mut group = group::ProcessGroup::spawn(command).map_err(create_error)?;

    loop {
        if group.has_exited().map_err(create_error)? {
            return group.kill().map(Some).map_err(create_error);
        }

        if start.elapsed() >= limit || is_stopped(group.get_id()) {
            group.kill().map_err(create_error)?;

            return Ok(None);
        }

        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Reads an output file.
pub(crate) fn read_output(path: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned()
}

/// Reads the last lines of an output file.
pub(crate) fn read_last_output(path: &Path) -> String {
    let output = read_output(path);
    let lines: Vec<&str> = output.trim_end().lines().collect();

    lines[lines.len().saturating_sub(OUTPUT_LINES)..].join("\n")
}

#[cfg(unix)]
#[allow(clippy::fn_to_numeric_cast_any, clippy::multiple_unsafe_ops_per_block)]
pub(crate) mod group {
    use std::io::Error;
    use std::os::unix::process::CommandExt;
    use std::process::Child;
    use std::process::Command;
    use std::process::ExitStatus;
    use std::sync::Once;
    use std::sync::atomic::AtomicI32;
    use std::sync::atomic::Ordering;

    const SIGNALS: [libc::c_int; 3] = [libc::SIGHUP, libc::SIGINT, libc::SIGTERM];

    static GROUPS: [AtomicI32; 1024] = [const { AtomicI32::new(0) }; 1024];
    static PREPARE: Once = Once::new();

    /// A process that leads its own session and its own process group.
    ///
    /// The session has no terminal. A background process that changes the settings of a terminal, as some tests do, would stop
    /// and never continue.
    #[derive(Debug)]
    pub(crate) struct ProcessGroup {
        child: Child,
        id: libc::pid_t,
        slot: Option<&'static AtomicI32>,
    }

    impl ProcessGroup {
        pub(crate) fn spawn(command: &mut Command) -> Result<Self, Error> {
            PREPARE.call_once(|| {
                disable_core_dumps();
                kill_groups_on_signals();
            });

            // SAFETY: `setsid` is safe between `fork` and `exec`, and the closure does nothing else.
            unsafe {
                command.pre_exec(|| if libc::setsid() == -1 { Err(Error::last_os_error()) } else { Ok(()) });
            }

            let child = command.spawn()?;
            let id = child.id() as libc::pid_t;
            let slot = reserve_slot(id);

            Ok(Self { child, id, slot })
        }

        /// Returns the identifier of the process.
        pub(crate) fn get_id(&self) -> u32 {
            self.child.id()
        }

        /// Checks if the process has exited, and keeps its identifier reserved.
        pub(crate) fn has_exited(&mut self) -> Result<bool, Error> {
            // SAFETY: `siginfo_t` is a plain C structure, and zeroes are a valid value of it.
            let mut information: libc::siginfo_t = unsafe { std::mem::zeroed() };
            // SAFETY: `information` outlives the call, and the process is a child that nothing has waited for.
            let result = unsafe {
                libc::waitid(
                    libc::P_PID,
                    self.id as libc::id_t,
                    &raw mut information,
                    libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
                )
            };

            if result == 0 { Ok(information.si_signo != 0) } else { Err(Error::last_os_error()) }
        }

        /// Kills every process of the group, and returns the status of the first one.
        pub(crate) fn kill(&mut self) -> Result<ExitStatus, Error> {
            // SAFETY: The identifier belongs to the group, because nothing has waited for its leader.
            unsafe {
                libc::kill(-self.id, libc::SIGKILL);
            }

            if let Some(slot) = self.slot.take() {
                slot.store(0, Ordering::Relaxed);
            }

            self.child.wait()
        }
    }

    impl Drop for ProcessGroup {
        fn drop(&mut self) {
            if self.slot.is_some() {
                let _ = self.kill();
            }
        }
    }

    /// A process group that another process has started.
    #[derive(Debug)]
    pub(crate) struct ForkedGroup {
        id: libc::pid_t,
        slot: Option<&'static AtomicI32>,
    }

    impl ForkedGroup {
        pub(crate) fn new(id: libc::pid_t) -> Self {
            Self { id, slot: if id > 0 { reserve_slot(id) } else { None } }
        }

        /// Returns the CPU time of the first process of the group and its child processes.
        pub(crate) fn get_cpu_time(&self) -> Option<std::time::Duration> {
            u32::try_from(self.id).ok().filter(|&id| id > 0).and_then(crate::cpu_time::get_cpu_time)
        }

        /// Kills every process of the group. The other process then reports it.
        pub(crate) fn kill(&self) {
            if self.id > 0 {
                // SAFETY: `kill` has no memory effects.
                unsafe {
                    libc::kill(-self.id, libc::SIGKILL);
                }
            }
        }

        /// Leaves the group alone, because the other process has already killed it.
        pub(crate) fn forget(mut self) {
            self.id = 0;
        }
    }

    impl Drop for ForkedGroup {
        fn drop(&mut self) {
            if let Some(slot) = self.slot.take() {
                slot.store(0, Ordering::Relaxed);
            }

            self.kill();
        }
    }

    fn reserve_slot(id: libc::pid_t) -> Option<&'static AtomicI32> {
        GROUPS.iter().find(|slot| slot.compare_exchange(0, id, Ordering::Relaxed, Ordering::Relaxed).is_ok())
    }

    /// Prevents a crash of PHP from writing a `core` file to the project.
    fn disable_core_dumps() {
        let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: `limit` outlives both calls.
        unsafe {
            if libc::getrlimit(libc::RLIMIT_CORE, &raw mut limit) == 0 {
                limit.rlim_cur = 0;
                libc::setrlimit(libc::RLIMIT_CORE, &raw const limit);
            }
        }
    }

    /// Kills the process groups when a signal stops this process. The terminal does not send its signals to them.
    fn kill_groups_on_signals() {
        for signal in SIGNALS {
            let handler = kill_groups as extern "C" fn(libc::c_int);
            // SAFETY: The handler calls only functions that are safe in a signal handler.
            unsafe {
                if libc::signal(signal, handler as libc::sighandler_t) == libc::SIG_IGN {
                    libc::signal(signal, libc::SIG_IGN);
                }
            }
        }
    }

    extern "C" fn kill_groups(signal: libc::c_int) {
        for slot in &GROUPS {
            let id = slot.load(Ordering::Relaxed);
            if id > 0 {
                // SAFETY: `kill` has no memory effects.
                unsafe {
                    libc::kill(-id, libc::SIGKILL);
                }
            }
        }

        // SAFETY: Both functions are safe in a signal handler.
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
    }
}

#[cfg(not(unix))]
pub(crate) mod group {
    use std::io::Error;
    use std::process::Child;
    use std::process::Command;
    use std::process::ExitStatus;

    /// A process. Its child processes are not a part of the group on this platform.
    #[derive(Debug)]
    pub(crate) struct ProcessGroup {
        child: Child,
    }

    impl ProcessGroup {
        pub(crate) fn spawn(command: &mut Command) -> Result<Self, Error> {
            Ok(Self { child: command.spawn()? })
        }

        /// Returns the identifier of the process.
        pub(crate) fn get_id(&self) -> u32 {
            self.child.id()
        }

        pub(crate) fn has_exited(&mut self) -> Result<bool, Error> {
            Ok(self.child.try_wait()?.is_some())
        }

        pub(crate) fn kill(&mut self) -> Result<ExitStatus, Error> {
            if self.child.try_wait()?.is_none() {
                self.child.kill()?;
            }

            self.child.wait()
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::process::Command;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::process::read_last_output;
    use crate::process::run_with_limit;

    fn shell(script: &str, limit: Duration) -> (Option<Option<i32>>, String) {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("output.log");
        let status = run_with_limit(Command::new("sh").arg("-c").arg(script), &output, limit, |_| false).unwrap();

        (status.map(|status| status.code()), read_last_output(&output))
    }

    fn assert_no_late_output(script: &str, limit: Duration, expected: Option<Option<i32>>) {
        let directory = tempfile::tempdir().unwrap();
        let marker = directory.path().join("late");
        let script = script.replace("CHILD", &format!("(sleep 1; echo late > '{}') &", marker.display()));

        assert_eq!(shell(&script, limit).0, expected);
        std::thread::sleep(Duration::from_millis(1500));
        assert!(!marker.exists());
    }

    #[test]
    fn process_returns_its_status_and_output() {
        let limit = Duration::from_secs(30);

        assert_eq!(shell("echo out; echo err >&2; exit 3", limit), (Some(Some(3)), "out\nerr".to_string()));
        assert_eq!(shell("kill -9 $$", limit).0, Some(None));
    }

    #[test]
    fn process_is_killed_with_its_children_at_the_limit() {
        assert_no_late_output("CHILD wait", Duration::from_millis(200), None);
    }

    #[test]
    fn processes_that_a_command_leaves_behind_are_killed() {
        assert_no_late_output("CHILD exit 0", Duration::from_secs(30), Some(Some(0)));
    }

    #[test]
    fn process_is_killed_when_it_is_stopped() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("output.log");
        let mut checks = 0;
        let mut command = Command::new("sh");
        let status =
            run_with_limit(command.args(["-c", "echo out; sleep 60"]), &output, Duration::from_secs(30), |_| {
                checks += 1;

                checks > 20
            });

        assert_eq!(status.unwrap(), None);
        assert_eq!(read_last_output(&output), "out");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn process_has_its_own_session_without_a_terminal() {
        let script = "read -r stat < /proc/$$/stat; set -- $stat; [ $6 = $$ ] && echo $7";

        assert_eq!(shell(script, Duration::from_secs(30)), (Some(Some(0)), "0".to_string()));
    }
}
