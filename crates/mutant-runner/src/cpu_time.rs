use std::time::Duration;

/// Returns the CPU time of a process with its child processes, in user mode and in the kernel.
///
/// A child process counts while it runs, and after its parent process has waited for it. The time has the resolution of
/// the clock ticks of the system.
///
/// Returns `None` if the process does not exist, or if the platform is not Linux.
#[cfg(target_os = "linux")]
pub(crate) fn get_cpu_time(process: u32) -> Option<Duration> {
    // SAFETY: `sysconf` has no memory effects.
    let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    let ticks_per_second = u64::try_from(ticks_per_second).ok().filter(|&ticks| ticks > 0)?;
    let mut ticks = read_ticks(process)?;
    let mut parents = vec![process];
    while let Some(parent) = parents.pop() {
        let children = std::fs::read_to_string(format!("/proc/{parent}/task/{parent}/children")).unwrap_or_default();
        for child in children.split_ascii_whitespace().filter_map(|child| child.parse().ok()) {
            if let Some(child_ticks) = read_ticks(child) {
                ticks += child_ticks;
                parents.push(child);
            }
        }
    }

    Some(
        Duration::from_secs(ticks / ticks_per_second)
            + Duration::from_secs(ticks % ticks_per_second) / u32::try_from(ticks_per_second).ok()?,
    )
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn get_cpu_time(_process: u32) -> Option<Duration> {
    None
}

/// Returns the time of a process and of the child processes that it has waited for, in clock ticks.
#[cfg(target_os = "linux")]
fn read_ticks(process: u32) -> Option<u64> {
    parse_ticks(&std::fs::read(format!("/proc/{process}/stat")).ok()?)
}

/// Reads the four times of a `stat` file. The name of the process comes before them, and can have any characters.
#[cfg(target_os = "linux")]
pub(crate) fn parse_ticks(stat: &[u8]) -> Option<u64> {
    let end = stat.iter().rposition(|&byte| byte == b')')?;
    let fields = std::str::from_utf8(&stat[end + 1..]).ok()?;
    let times: Vec<u64> =
        fields.split_ascii_whitespace().skip(11).take(4).map_while(|time| time.parse().ok()).collect();

    (times.len() == 4).then(|| times.iter().sum())
}

/// Returns the CPU time of the current thread, or `None` if the platform is not Unix.
#[cfg(unix)]
pub(crate) fn get_thread_cpu_time() -> Option<Duration> {
    let mut time = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `time` outlives the call.
    let result = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &raw mut time) };
    if result != 0 {
        return None;
    }

    Some(Duration::new(u64::try_from(time.tv_sec).ok()?, u32::try_from(time.tv_nsec).ok()?))
}

#[cfg(not(unix))]
pub(crate) fn get_thread_cpu_time() -> Option<Duration> {
    None
}

#[cfg(test)]
#[cfg(target_os = "linux")]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::process::Command;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::cpu_time::get_cpu_time;
    use crate::cpu_time::parse_ticks;
    use crate::process::group::ProcessGroup;

    #[test]
    fn times_come_after_the_name_of_the_process() {
        let stat = b"12 (a) 1 2 (b) S 1 12 12 0 -1 4194304 1 2 3 4 100 20 7 5 20 0 1 0 1 1 1";

        assert_eq!(parse_ticks(stat), Some(132));
        assert_eq!(parse_ticks(b"12 (a) S 1 12 12 0 -1 4194304 1 2 3 4 100 20 7"), None);
        assert_eq!(parse_ticks(b""), None);
    }

    #[test]
    fn child_processes_count_and_waiting_does_not() {
        const TIME: Duration = Duration::from_millis(100);

        for (script, is_busy) in [
            ("while :; do :; done", true),
            ("(while :; do :; done) & wait", true),
            ("(i=0; while [ $i -lt 1000000 ]; do i=$((i+1)); done); sleep 60", true),
            ("sleep 60; :", false),
        ] {
            let mut group = ProcessGroup::spawn(Command::new("sh").args(["-c", script])).unwrap();
            let mut time = Duration::ZERO;
            for _ in 0..if is_busy { 2000 } else { 20 } {
                std::thread::sleep(Duration::from_millis(10));
                time = get_cpu_time(group.get_id()).unwrap();
                if time >= TIME {
                    break;
                }
            }

            group.kill().unwrap();
            assert_eq!(time >= TIME, is_busy, "{script}: {time:?}");
            assert_eq!(get_cpu_time(group.get_id()), None);
        }
    }
}
