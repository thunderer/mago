use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;

use crate::mutant_run::remove_directory;

const SKIPPED_DIRECTORIES: [&str; 3] = [".git", "node_modules", "vendor"];
const MAXIMUM_DIRECTORIES: usize = 5_000;

/// The names of the entries of some directories.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub(crate) struct Listing {
    directories: BTreeMap<PathBuf, BTreeSet<OsString>>,
}

/// The files that the tests left in the project.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Leftovers {
    /// The directory that the runner created for the files that it moved out of the project.
    pub directory: Option<PathBuf>,
    /// The paths in the project from which the runner moved a file or a directory.
    pub moved: BTreeSet<PathBuf>,
    /// The new files and directories that are still in the project.
    pub left: BTreeSet<PathBuf>,
    /// The files and directories that are no longer in the project.
    pub missing: BTreeSet<PathBuf>,
    /// The reason why the runner could not move a file.
    pub error: Option<String>,
}

impl Listing {
    /// Lists the given directories, without their subdirectories.
    pub(crate) fn create<'path>(directories: impl IntoIterator<Item = &'path Path>) -> Self {
        Self {
            directories: directories
                .into_iter()
                .filter_map(|directory| Some((directory.to_path_buf(), list(directory)?)))
                .collect(),
        }
    }

    /// Lists a directory and its subdirectories, without the ones for dependencies.
    pub(crate) fn create_recursive(root: &Path) -> Self {
        let mut directories = BTreeMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(directory) = stack.pop()
            && directories.len() < MAXIMUM_DIRECTORIES
        {
            let Ok(entries) = std::fs::read_dir(&directory) else {
                continue;
            };

            let mut names = BTreeSet::new();
            for entry in entries.flatten() {
                let name = entry.file_name();
                if entry.file_type().is_ok_and(|kind| kind.is_dir())
                    && !SKIPPED_DIRECTORIES.iter().any(|&skipped| name == skipped)
                {
                    stack.push(entry.path());
                }

                names.insert(name);
            }

            directories.insert(directory, names);
        }

        Self { directories }
    }

    pub(crate) fn into_directories(self) -> impl Iterator<Item = PathBuf> {
        self.directories.into_keys()
    }

    /// Returns the entries that are new, and the ones that are missing, in the directories of this listing.
    pub(crate) fn compare(&self) -> (BTreeSet<PathBuf>, BTreeSet<PathBuf>) {
        let (mut new, mut missing) = (BTreeSet::new(), BTreeSet::new());
        for (directory, names) in &self.directories {
            let Some(current) = list(directory) else {
                missing.insert(directory.clone());
                continue;
            };

            new.extend(current.difference(names).map(|name| directory.join(name)));
            missing.extend(names.difference(&current).map(|name| directory.join(name)));
        }

        (new, missing)
    }
}

impl Leftovers {
    /// Moves the entries that are not in a listing to a directory for temporary files. Returns true if there were any.
    pub(crate) fn clean(&mut self, listing: &Listing) -> std::io::Result<bool> {
        let (new, missing) = listing.compare();
        for path in listing.directories.keys().filter(|path| missing.contains(*path)) {
            std::fs::create_dir_all(path)?;
        }

        for path in &new {
            let directory = match &self.directory {
                Some(directory) => directory.clone(),
                None => {
                    let directory = tempfile::Builder::new().prefix("mago-mutate-files-").tempdir()?.keep();

                    self.directory.insert(directory).clone()
                }
            };
            let target = directory.join(format!(
                "{}-{}",
                self.moved.len(),
                path.file_name().unwrap_or_default().to_string_lossy()
            ));

            move_entry(path, &target)?;
            self.moved.insert(path.clone());
        }

        let is_dirty = !new.is_empty() || !missing.is_empty();
        self.missing.extend(missing);

        Ok(is_dirty)
    }

    /// Adds the changes of the whole project since a listing.
    pub(crate) fn finish(&mut self, listing: &Listing) {
        let (new, missing) = listing.compare();
        self.left = new;
        self.missing.extend(missing);
        self.missing.retain(|path| std::fs::symlink_metadata(path).is_err());
    }
}

fn list(directory: &Path) -> Option<BTreeSet<OsString>> {
    Some(std::fs::read_dir(directory).ok()?.flatten().map(|entry| entry.file_name()).collect())
}

fn move_entry(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }

    let is_directory = std::fs::symlink_metadata(from)?.is_dir();
    if is_directory {
        crate::mutant_run::make_accessible(from)?;
    }

    copy_entry(from, to)?;
    if is_directory { remove_directory(from) } else { std::fs::remove_file(from) }
}

fn copy_entry(from: &Path, to: &Path) -> std::io::Result<()> {
    let kind = std::fs::symlink_metadata(from)?.file_type();
    if kind.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy_entry(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else if kind.is_symlink() {
        std::fs::write(to, std::fs::read_link(from)?.to_string_lossy().as_bytes())?;
    } else if from.is_file() {
        make_readable(from)?;
        std::fs::copy(from, to)?;
    }

    Ok(())
}

#[cfg(unix)]
fn make_readable(file: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn make_readable(_file: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::leftover::Leftovers;
    use crate::leftover::Listing;

    #[test]
    fn leftovers_move_out_of_the_watched_directories() {
        let project = tempfile::tempdir().unwrap();
        let cache = project.path().join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("kept"), "").unwrap();
        let listing = Listing::create([cache.as_path(), project.path().join("absent").as_path()]);
        let mut leftovers = Leftovers::default();

        assert!(!leftovers.clean(&listing).unwrap());
        assert_eq!(leftovers, Leftovers::default());

        std::fs::create_dir_all(cache.join("new")).unwrap();
        std::fs::write(cache.join("new").join("file"), "text").unwrap();
        std::fs::write(project.path().join("other"), "").unwrap();
        assert!(leftovers.clean(&listing).unwrap());

        let directory = leftovers.directory.clone().unwrap();
        assert!(cache.join("kept").exists() && !cache.join("new").exists() && project.path().join("other").exists());
        assert_eq!(leftovers.moved.iter().collect::<Vec<_>>(), [&cache.join("new")]);
        assert_eq!(std::fs::read_to_string(directory.join("0-new").join("file")).unwrap(), "text");
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn leftovers_restore_a_watched_directory() {
        let project = tempfile::tempdir().unwrap();
        let cache = project.path().join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        let listing = Listing::create([cache.as_path()]);
        std::fs::remove_dir_all(&cache).unwrap();

        let mut leftovers = Leftovers::default();
        assert!(leftovers.clean(&listing).unwrap());
        assert!(cache.is_dir());

        leftovers.finish(&Listing::default());
        assert_eq!(leftovers, Leftovers::default());
    }

    #[test]
    fn leftovers_name_the_changes_of_the_project() {
        let project = tempfile::tempdir().unwrap();
        let sources = project.path().join("src").join("vendor");
        std::fs::create_dir_all(&sources).unwrap();
        std::fs::write(project.path().join("old"), "").unwrap();
        let listing = Listing::create_recursive(project.path());

        std::fs::remove_file(project.path().join("old")).unwrap();
        std::fs::write(project.path().join("src").join("new"), "").unwrap();
        std::fs::write(sources.join("ignored"), "").unwrap();

        let mut leftovers = Leftovers::default();
        leftovers.finish(&listing);
        assert_eq!(leftovers.left.iter().collect::<Vec<_>>(), [&project.path().join("src").join("new")]);
        assert_eq!(leftovers.missing.iter().collect::<Vec<_>>(), [&project.path().join("old")]);
    }
}
