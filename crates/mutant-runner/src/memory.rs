use serde::Deserialize;

const PEAK_FACTOR: u64 = 4;
const SHORTEST_LIMIT: u64 = 256 * 1024 * 1024;

/// The memory of the PHP process that runs the tests once without mutants.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Deserialize)]
pub struct MemoryUse {
    /// Whether the settings of PHP or PHPUnit have a memory limit.
    pub is_limited: bool,
    /// The most memory that PHP allocated, in bytes.
    pub peak: u64,
}

impl MemoryUse {
    /// Returns the memory limit in bytes of the PHP processes that test mutants, or `None` if the project has its own limit.
    ///
    /// The limit is four times the memory of the run without mutants, and at least 256 MB.
    #[must_use]
    pub fn get_limit(self) -> Option<u64> {
        (!self.is_limited).then(|| self.peak.saturating_mul(PEAK_FACTOR).max(SHORTEST_LIMIT))
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::memory::MemoryUse;

    const MEGABYTE: u64 = 1024 * 1024;

    #[test]
    fn limit_depends_on_the_first_run() {
        let get_limit = |peak| MemoryUse { is_limited: false, peak }.get_limit();

        assert_eq!(get_limit(20 * MEGABYTE), Some(256 * MEGABYTE));
        assert_eq!(get_limit(100 * MEGABYTE), Some(400 * MEGABYTE));
    }

    #[test]
    fn limit_of_the_project_comes_first() {
        assert_eq!(MemoryUse { is_limited: true, peak: 100 * MEGABYTE }.get_limit(), None);
    }
}
