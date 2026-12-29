/// The PHP file that starts the other runtime files, for the `auto_prepend_file` setting.
pub const PREPEND_FILE: &str = "prepend.php";

/// The PHP file that finds the PHPUnit configuration of a project.
pub const DISCOVER_FILE: &str = "discover.php";

/// The PHP file that starts the server, which has a child process for each mutant.
pub const SERVE_FILE: &str = "serve.php";

/// The environment variable with the path of the file that configures the runtime.
pub const RUN_VARIABLE: &str = "MAGO_MUTATE_RUN";

/// The fully qualified name of the PHP function that records that a test reaches a probe.
pub const HIT_FUNCTION: &str = "\\Mago\\Mutate\\Runtime\\hit";

/// The names and the contents of the PHP files of the runtime.
pub const FILES: [(&str, &str); 19] = [
    (PREPEND_FILE, include_str!("../runtime/prepend.php")),
    ("file_wrapper.php", include_str!("../runtime/file_wrapper.php")),
    ("directories.php", include_str!("../runtime/directories.php")),
    ("barrier.php", include_str!("../runtime/barrier.php")),
    ("probe.php", include_str!("../runtime/probe.php")),
    ("run.php", include_str!("../runtime/run.php")),
    ("replacement.php", include_str!("../runtime/replacement.php")),
    ("preparation.php", include_str!("../runtime/preparation.php")),
    ("classes.php", include_str!("../runtime/classes.php")),
    ("loader.php", include_str!("../runtime/loader.php")),
    ("temporary_files.php", include_str!("../runtime/temporary_files.php")),
    ("mutant.php", include_str!("../runtime/mutant.php")),
    ("extension.php", include_str!("../runtime/extension.php")),
    ("names.php", include_str!("../runtime/names.php")),
    ("issues.php", include_str!("../runtime/issues.php")),
    (SERVE_FILE, include_str!("../runtime/serve.php")),
    ("server.php", include_str!("../runtime/server.php")),
    ("empty.php", include_str!("../runtime/empty.php")),
    (DISCOVER_FILE, include_str!("../runtime/discover.php")),
];
