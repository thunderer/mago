#![cfg(feature = "build")]

use mago_php_version::PHPVersion;
use mago_prelude::Prelude;

#[test]
fn no_symbol_is_declared_twice_for_one_php_version() {
    let mut overlaps = Vec::new();
    for version in [
        PHPVersion::PHP80,
        PHPVersion::PHP81,
        PHPVersion::PHP82,
        PHPVersion::PHP83,
        PHPVersion::PHP84,
        PHPVersion::PHP85,
        PHPVersion::PHP86,
    ] {
        overlaps.extend(
            Prelude::overlapping_declarations(version).into_iter().map(|overlap| format!("{version}: {overlap}")),
        );
    }

    assert!(overlaps.is_empty(), "{} declarations overlap:\n{}", overlaps.len(), overlaps.join("\n"));
}
