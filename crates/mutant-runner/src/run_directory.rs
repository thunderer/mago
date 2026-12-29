use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use serde::Serialize;
use tempfile::TempDir;

use crate::error::RunnerError;
use crate::runtime::FILES;
use crate::runtime::PREPEND_FILE;

/// A temporary directory with the PHP runtime and the files of the test runs.
///
/// - `runtime/`: the PHP files of the runtime
/// - `ini/`: the settings for the PHP processes that PHPUnit starts, for the versions that do not transfer them
/// - `sources/`: the instrumented source files, named by their position in the run
/// - `phpunit.xml`: the PHPUnit configuration of the project, with the extension of the runtime
/// - `phpunit-mutant.xml`: the same for the mutants, without test files
/// - `run.json`: the files that the file wrapper replaces, and the paths of the files below
/// - `temporary/`: the directory for the temporary files of the first run
/// - `children.log`: the probes that the child processes of the tests reach
/// - `report.json`: the tests, and the probes that each of them reaches
/// - `output.log`: the output of PHPUnit
/// - `0/`, `1/`, ...: the files of each worker thread that tests mutants
#[derive(Debug)]
pub struct RunDirectory {
    _directory: TempDir,
    path: PathBuf,
}

/// The configuration of the PHP runtime.
#[derive(Debug, Default, Serialize)]
pub(crate) struct RunConfiguration {
    /// The files to load in place of other files, by the path of the original.
    pub(crate) includes: BTreeMap<PathBuf, PathBuf>,
    /// The files to read in place of other files, by the path of the original.
    pub(crate) reads: BTreeMap<PathBuf, PathBuf>,
    pub(crate) report: PathBuf,
    /// The file for the test that runs, if the run tests a mutant.
    pub(crate) progress: PathBuf,
    /// The file for the probes that the child processes reach, or `None` if the run tests a mutant.
    pub(crate) children: Option<PathBuf>,
    /// The socket of the observer of the project directories, if the run records the tests.
    pub(crate) observer: Option<PathBuf>,
    /// Whether the file wrapper works only for autoloaded classes after PHPUnit starts.
    pub(crate) narrow: bool,
    /// The connection to another process that runs the same tests at the same time.
    pub(crate) barrier: Option<Barrier>,
    /// The memory limit in bytes, if the project has none and the run tests a mutant.
    pub(crate) memory_limit: Option<u64>,
}

/// The connection between two processes that start each test at the same time.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Barrier {
    pub(crate) socket: PathBuf,
    /// Whether the process creates the socket.
    pub(crate) leads: bool,
    /// Whether one of the processes has reached a time limit, so that the other one stops too.
    #[serde(skip)]
    pub(crate) is_stopped: Arc<AtomicBool>,
}

impl RunConfiguration {
    pub(crate) fn write(&self, path: &Path) -> Result<(), RunnerError> {
        let json = serde_json::to_vec(self).map_err(|source| RunnerError::Json { path: path.to_path_buf(), source })?;

        write_file(path, json)
    }
}

impl RunDirectory {
    /// Creates the directory and writes the PHP runtime to it. The directory is deleted when the value is dropped.
    ///
    /// # Errors
    ///
    /// Returns an error if the directory or its files cannot be written.
    pub fn create() -> Result<Self, RunnerError> {
        let directory = tempfile::Builder::new()
            .prefix("mago-mutate-")
            .tempdir()
            .map_err(|source| RunnerError::File { path: std::env::temp_dir(), source })?;
        let path = canonicalize(directory.path())?;
        let run_directory = Self { _directory: directory, path };

        for subdirectory in ["runtime", "ini", "sources"] {
            let path = run_directory.path.join(subdirectory);
            std::fs::create_dir_all(&path).map_err(|source| RunnerError::File { path, source })?;
        }

        for (name, contents) in FILES {
            write_file(&run_directory.runtime_file(name), contents)?;
        }

        write_file(
            &run_directory.path.join("ini").join("mago-mutate.ini"),
            format!(
                "auto_prepend_file=\"{}\"\nopcache.enable_cli=0\npcov.enabled=0\nxdebug.mode=off\n",
                run_directory.runtime_file(PREPEND_FILE).display()
            ),
        )?;

        Ok(run_directory)
    }

    #[inline]
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn runtime_file(&self, name: &str) -> PathBuf {
        self.path.join("runtime").join(name)
    }

    #[must_use]
    pub(crate) fn configuration_file(&self) -> PathBuf {
        self.path.join("phpunit.xml")
    }

    #[must_use]
    pub(crate) fn mutant_configuration_file(&self) -> PathBuf {
        self.path.join("phpunit-mutant.xml")
    }

    /// The list of the files whose code a fork server does not keep in its cache.
    #[must_use]
    pub(crate) fn uncached_files_file(&self) -> PathBuf {
        self.path.join("uncached-files.txt")
    }

    #[must_use]
    pub(crate) fn source_file(&self, index: usize) -> PathBuf {
        self.path.join("sources").join(format!("{index}.php"))
    }
}

pub(crate) fn write_file(path: &Path, contents: impl AsRef<[u8]>) -> Result<(), RunnerError> {
    std::fs::write(path, contents).map_err(|source| RunnerError::File { path: path.to_path_buf(), source })
}

pub(crate) fn canonicalize(path: &Path) -> Result<PathBuf, RunnerError> {
    std::fs::canonicalize(path).map_err(|source| RunnerError::File { path: path.to_path_buf(), source })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::run_directory::RunDirectory;
    use crate::runtime::FILES;

    #[test]
    fn run_directory_has_the_runtime_and_is_temporary() {
        let run_directory = RunDirectory::create().unwrap();
        for (name, contents) in FILES {
            assert_eq!(std::fs::read_to_string(run_directory.runtime_file(name)).unwrap(), contents);
        }

        let settings = std::fs::read_to_string(run_directory.path().join("ini/mago-mutate.ini")).unwrap();
        let prepend_file = run_directory.runtime_file("prepend.php");
        assert!(settings.starts_with(&format!("auto_prepend_file=\"{}\"\n", prepend_file.display())), "{settings}");

        let path = run_directory.path().to_path_buf();
        drop(run_directory);

        assert!(!path.exists());
    }
}
