use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use std::time::SystemTime;

use crate::leftover::Listing;

pub(crate) use server::Observer;
pub(crate) use server::start;

/// The test files that change the entries of a directory, by the path of the directory.
pub(crate) type Writers = BTreeMap<PathBuf, BTreeSet<PathBuf>>;

/// The time in which a file system can give the same time to two changes.
const CLOCK_TICK: Duration = Duration::from_millis(10);

/// The times of the last changes of the directories of a project.
#[derive(Debug)]
pub(crate) struct Changes {
    times: BTreeMap<PathBuf, Option<SystemTime>>,
    writers: Writers,
}

impl Changes {
    pub(crate) fn new(root: &Path) -> Self {
        let times = Listing::create_recursive(root)
            .into_directories()
            .map(|directory| {
                let time = get_time(&directory);

                (directory, time)
            })
            .collect();

        Self { times, writers: Writers::new() }
    }

    /// Finds the directories that have changed since the last call, and adds the test file that changed them.
    pub(crate) fn observe(&mut self, test_file: Option<&Path>) {
        let mut has_changed = false;
        for (directory, time) in &mut self.times {
            let new_time = get_time(directory);
            if new_time != *time {
                *time = new_time;
                has_changed = true;
                if let Some(test_file) = test_file {
                    self.writers.entry(directory.clone()).or_default().insert(test_file.to_path_buf());
                }
            }
        }

        if has_changed {
            std::thread::sleep(CLOCK_TICK);
        }
    }

    pub(crate) fn into_writers(self) -> Writers {
        self.writers
    }
}

fn get_time(directory: &Path) -> Option<SystemTime> {
    std::fs::metadata(directory).and_then(|metadata| metadata.modified()).ok()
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
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::Ordering;
    use std::thread::JoinHandle;
    use std::time::Duration;

    use crate::observer::Changes;
    use crate::observer::Writers;

    const POLL_INTERVAL: Duration = Duration::from_millis(5);

    /// A thread that looks for changes in the directories of a project each time the test process asks for it.
    #[derive(Debug)]
    pub(crate) struct Observer {
        is_stopped: Arc<AtomicBool>,
        thread: JoinHandle<Writers>,
    }

    /// Starts an observer that waits for the test process at a socket. Returns `None` if there is no socket.
    pub(crate) fn start(root: &Path, socket: &Path) -> Option<Observer> {
        let listener = UnixListener::bind(socket).ok()?;
        listener.set_nonblocking(true).ok()?;

        let is_stopped = Arc::new(AtomicBool::new(false));
        let mut changes = Changes::new(root);
        let thread = std::thread::spawn({
            let is_stopped = Arc::clone(&is_stopped);

            move || {
                if let Some(stream) = accept(&listener, &is_stopped) {
                    let _ = answer(stream, &mut changes, &is_stopped);
                }

                changes.into_writers()
            }
        });

        Some(Observer { is_stopped, thread })
    }

    impl Observer {
        /// Stops the thread, and returns the test files that changed a directory.
        pub(crate) fn stop(self) -> Writers {
            self.is_stopped.store(true, Ordering::Relaxed);

            self.thread.join().unwrap_or_default()
        }
    }

    fn accept(listener: &UnixListener, is_stopped: &AtomicBool) -> Option<UnixStream> {
        while !is_stopped.load(Ordering::Relaxed) {
            if let Ok((stream, _)) = listener.accept() {
                return Some(stream);
            }

            std::thread::sleep(POLL_INTERVAL);
        }

        None
    }

    /// Reads the path of a test file from each line, or an empty line before the first test.
    fn answer(stream: UnixStream, changes: &mut Changes, is_stopped: &AtomicBool) -> std::io::Result<()> {
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(POLL_INTERVAL))?;

        let mut channel = BufReader::new(stream);
        let mut line = Vec::new();
        while !is_stopped.load(Ordering::Relaxed) {
            match channel.read_until(b'\n', &mut line) {
                Ok(_) if line.pop() == Some(b'\n') => {
                    let test_file = String::from_utf8_lossy(&line);
                    changes.observe((!line.is_empty()).then(|| Path::new(&*test_file)));
                    channel.get_mut().write_all(b"\n")?;
                    line.clear();
                }
                Ok(_) => break,
                Err(error)
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => {
                }
                Err(error) => return Err(error),
            }
        }

        Ok(())
    }
}

#[cfg(not(unix))]
mod server {
    use std::path::Path;

    use crate::observer::Writers;

    /// The observer does not exist on this platform.
    #[derive(Debug)]
    pub(crate) enum Observer {}

    pub(crate) fn start(_root: &Path, _socket: &Path) -> Option<Observer> {
        None
    }

    impl Observer {
        pub(crate) fn stop(self) -> Writers {
            match self {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::Path;

    use pretty_assertions::assert_eq;

    use crate::observer::Changes;
    use crate::observer::Writers;

    #[test]
    fn observer_finds_the_tests_that_change_a_directory() {
        let project = tempfile::tempdir().unwrap();
        let cache = project.path().join("tests").join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::create_dir_all(project.path().join("vendor")).unwrap();

        let mut changes = Changes::new(project.path());
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(cache.join("bootstrap"), "").unwrap();
        changes.observe(None);
        changes.observe(Some(Path::new("ATest.php")));

        std::fs::write(cache.join("file"), "").unwrap();
        std::fs::remove_file(cache.join("file")).unwrap();
        changes.observe(Some(Path::new("BTest.php")));

        std::fs::write(project.path().join("vendor").join("file"), "").unwrap();
        changes.observe(Some(Path::new("CTest.php")));

        let writers = changes.into_writers();
        assert_eq!(writers, Writers::from([(cache, [Path::new("BTest.php").to_path_buf()].into())]));
    }
}
