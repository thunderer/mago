//! Integration tests for `mago mutate`.

#[cfg(target_os = "linux")]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::process::Output;

use mago_mutator::mutator::AnyMutator;
use serde_json::Value;
use serde_json::json;

const CONFIGURATION: &str = r#"
[source]
paths = ["src"]

[mutate]
excludes = ["src/generated"]
"#;

/// Returns a `[mutate.mutators]` section that enables only the mutators with the given codes.
fn only(codes: &[&str]) -> String {
    let entries = AnyMutator::ALL.iter().map(|mutator| mutator.meta().code);
    let entries: String = entries.map(|code| format!("{code} = {{ enabled = {} }}\n", codes.contains(&code))).collect();

    format!("\n[mutate.mutators]\n{entries}")
}

fn workspace(configuration: &str) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("src");
    std::fs::create_dir_all(source.join("generated")).unwrap();
    std::fs::write(directory.path().join("mago.toml"), configuration).unwrap();
    std::fs::write(source.join("b.php"), "<?php\n\n$b = $x * 2;\n").unwrap();
    std::fs::write(
        source.join("a.php"),
        indoc::indoc! {"
            <?php

            namespace App;

            final class Sum
            {
                public function add(int $a, int $b): int
                {
                    return $a + $b - 1;
                }

                /** @mago-ignore mutate */
                public function ignored(int $a, int $b): int
                {
                    return $a + $b;
                }
            }
        "},
    )
    .unwrap();
    std::fs::write(source.join("generated").join("c.php"), "<?php\n\n$c = $x + 2;\n").unwrap();

    directory
}

fn command(workspace: &Path, arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mago"));
    command
        .args(["--no-version-check", "--colors", "never", "--threads", "2", "mutate"])
        .args(arguments)
        .env("MAGO_LOG", "info")
        .current_dir(workspace);

    command
}

fn run(workspace: &Path, arguments: &[&str]) -> Output {
    command(workspace, arguments).output().unwrap()
}

/// Runs the command without a `php` binary, so static analysis must decide every mutant.
fn run_without_php(workspace: &Path, arguments: &[&str]) -> Output {
    command(workspace, arguments).env("PATH", workspace).output().unwrap()
}

fn stdout(output: &Output) -> String {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn dry_run_lists_the_mutants_as_json() {
    let directory = workspace(&format!("{CONFIGURATION}{}", only(&["swap-arithmetic-operator"])));
    let output = stdout(&run(directory.path(), &["--dry-run", "--format", "json"]));
    let mut list: Value = serde_json::from_str(&output).unwrap();

    for mutant in list["mutants"].as_array_mut().unwrap() {
        let id = mutant.as_object_mut().unwrap().remove("id").unwrap();
        let id = id.as_str().unwrap();

        assert!(id.len() == 16 && id.bytes().all(|byte| byte.is_ascii_hexdigit()), "{id}");
    }

    assert_eq!(
        list,
        json!({
            "mutants": [
                {
                    "mutator": "swap-arithmetic-operator",
                    "file": "src/a.php",
                    "line": 9,
                    "start": { "offset": 110, "line": 9, "column": 19 },
                    "symbol": "App\\Sum::add",
                    "original": "+",
                    "replacement": "-",
                },
                {
                    "mutator": "swap-arithmetic-operator",
                    "file": "src/a.php",
                    "line": 9,
                    "start": { "offset": 115, "line": 9, "column": 24 },
                    "symbol": "App\\Sum::add",
                    "original": "-",
                    "replacement": "+",
                },
                {
                    "mutator": "swap-arithmetic-operator",
                    "file": "src/b.php",
                    "line": 3,
                    "start": { "offset": 15, "line": 3, "column": 9 },
                    "symbol": null,
                    "original": "*",
                    "replacement": "/",
                },
            ],
            "summary": {
                "files": 2,
                "mutants": 3,
                "dropped": { "parse": 0, "semantics": 0 },
                "ignored": 1,
            },
        })
    );
}

#[test]
fn dry_run_keeps_the_visibility_that_a_parent_requires() {
    let configuration = "[source]\npaths = [\"src\"]\nincludes = [\"vendor\"]\n";
    let directory = workspace(&format!("{configuration}{}", only(&["reduce-visibility"])));
    std::fs::create_dir(directory.path().join("vendor")).unwrap();
    std::fs::write(
        directory.path().join("vendor").join("Shape.php"),
        "<?php\n\ninterface Shape\n{\n    public function area(): int;\n}\n",
    )
    .unwrap();
    std::fs::write(
        directory.path().join("src").join("Square.php"),
        indoc::indoc! {"
            <?php

            final class Square implements Shape
            {
                public function area(): int
                {
                    return 4;
                }

                public function name(): string
                {
                    return 'square';
                }
            }

            final class Other implements Unknown
            {
                public function name(): string
                {
                    return 'other';
                }
            }
        "},
    )
    .unwrap();
    let arguments = ["--dry-run", "--format", "json", "src/Square.php"];
    let list: Value = serde_json::from_str(&stdout(&run(directory.path(), &arguments))).unwrap();
    let lines: Vec<_> = list["mutants"].as_array().unwrap().iter().map(|mutant| &mutant["line"]).collect();

    assert_eq!(lines, [10]);
    assert_eq!(
        list["summary"]["dropped"],
        json!({ "parse": 0, "semantics": 0, "unknown_parent": 1, "unknown_parent_names": ["Unknown"] })
    );
}

#[test]
fn dry_run_lists_the_mutants_as_text() {
    let directory = workspace(&format!("{CONFIGURATION}{}", only(&["swap-arithmetic-operator"])));
    let output = stdout(&run(directory.path(), &["--dry-run", "src/a.php"]));

    assert!(output.starts_with("src/a.php:9 swap-arithmetic-operator "), "{output}");
    assert!(output.contains(" in App\\Sum::add\nsrc/a.php:9 swap-arithmetic-operator "), "{output}");
    assert!(output.contains("\nFiles: 1\nMutants: 2\nDropped: 0 (parse), 0 (semantics)\nIgnored: 1\n"), "{output}");
}

#[test]
fn tests_need_php() {
    let directory = workspace("[source]\npaths = [\"src\"]\n\n[mutate]\nanalyzer = false\n");
    let output = run_without_php(directory.path(), &[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Failed to run `php`: "));
}

#[test]
fn unknown_mutator_in_the_configuration_is_an_error() {
    let directory = workspace("[mutate.mutators]\nPlsu = { enabled = false }\n");
    let output = run(directory.path(), &["--dry-run"]);
    let error = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(2));
    assert!(error.contains("Invalid `mutate.mutators`: There is no mutator with the code `Plsu`."), "{error}");
}

fn judged_workspace(configuration: &str) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("src");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(directory.path().join("mago.toml"), configuration).unwrap();
    std::fs::write(
        source.join("Counter.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App;

            final class Counter
            {
                private int $count = 0;

                public function increase(int $by): int
                {
                    $this->count = $this->count + $by;

                    return $this->count;
                }

                public function isUsed(int|string $minimum = 0): bool
                {
                    return $minimum !== $this->count;
                }

                public function describe(): string
                {
                    return 'Count: ' . $this->count;
                }
            }
        "},
    )
    .unwrap();
    std::fs::write(
        source.join("main.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App;

            $counter = new Counter();
            $counter->increase(2);
            $counter->isUsed();
            $counter->describe();
        "},
    )
    .unwrap();

    directory
}

const JUDGED_CONFIGURATION: &str = r#"
[source]
paths = ["src"]
"#;

fn kills(list: &Value) -> Vec<String> {
    list["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|mutant| {
            let position = format!("{}:{}", mutant["line"], mutant["mutator"].as_str().unwrap());

            match mutant["killed_by"].as_str() {
                Some(code) => format!("{position} {code}"),
                None => position,
            }
        })
        .collect()
}

#[test]
fn static_analysis_kills_mutants() {
    let directory = judged_workspace(&format!("{JUDGED_CONFIGURATION}{}", only(&["reduce-visibility"])));
    let output = run_without_php(directory.path(), &["--format", "json", "src"]);
    let list: Value = serde_json::from_str(&stdout(&output)).unwrap();

    assert_eq!(
        kills(&list),
        [
            "11:reduce-visibility invalid-method-access",
            "18:reduce-visibility invalid-method-access",
            "23:reduce-visibility invalid-method-access",
        ]
    );
}

#[test]
fn static_analysis_judges_the_whole_project_for_one_file() {
    let directory = judged_workspace(&format!("{JUDGED_CONFIGURATION}{}", only(&["reduce-visibility"])));
    let output = run_without_php(directory.path(), &["src/Counter.php"]);
    let summary = String::from_utf8_lossy(&output.stderr);

    assert!(output.status.success(), "{summary}");
    assert!(summary.contains("\nMutants: 3\n"), "{summary}");
    assert!(summary.contains("\nKilled by the analyzer: 3\n"), "{summary}");
}

#[test]
fn static_analysis_respects_switches_pragmas_and_baselines() {
    let create_workspace = |configuration: &str| {
        let directory = judged_workspace(configuration);
        let path = directory.path().join("src").join("Counter.php");
        let mut contents = std::fs::read_to_string(&path).unwrap();
        for method in ["increase", "describe"] {
            let declaration = format!("public function {method}(");
            contents = contents.replace(&declaration, &format!("/** @mago-ignore mutate */ {declaration}"));
        }
        std::fs::write(&path, contents).unwrap();

        directory
    };
    let is_killed = |directory: &tempfile::TempDir| {
        let output = run_without_php(directory.path(), &["--format", "json"]);
        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            assert!(error.contains("Failed to run `php`: "), "{error}");

            return false;
        }

        let list: Value = serde_json::from_str(&stdout(&output)).unwrap();
        assert_eq!(kills(&list), ["18:reduce-visibility invalid-method-access"]);

        true
    };

    let configuration = format!("{JUDGED_CONFIGURATION}{}", only(&["reduce-visibility"]));
    assert!(is_killed(&create_workspace(&configuration)));
    assert!(!is_killed(&create_workspace(&format!("{configuration}\n[mutate]\nanalyzer = false\n"))));

    let directory = create_workspace(&format!("{configuration}\n[analyzer]\nbaseline = \"baseline.toml\"\n"));
    let path = directory.path().join("src").join("Counter.php");
    let original = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, original.replace("public function isUsed", "protected function isUsed")).unwrap();
    let generated = Command::new(env!("CARGO_BIN_EXE_mago"))
        .args(["--no-version-check", "analyze", "--generate-baseline"])
        .current_dir(directory.path())
        .status()
        .unwrap();
    assert!(generated.success());
    std::fs::write(&path, &original).unwrap();
    assert!(!is_killed(&directory));

    let directory = create_workspace(&configuration);
    let path = directory.path().join("src").join("main.php");
    let original = std::fs::read_to_string(&path).unwrap();
    let call = "$counter->isUsed();";
    let ignored = format!("// @mago-ignore analysis:invalid-method-access\n{call}");
    std::fs::write(&path, original.replace(call, &ignored)).unwrap();
    assert!(!is_killed(&directory));
}

#[test]
fn static_kills_need_no_tests() {
    let directory = judged_workspace(&format!("{JUDGED_CONFIGURATION}{}", only(&["reduce-visibility"])));
    let output = run_without_php(directory.path(), &["--format", "json", "src"]);
    let list: Value = serde_json::from_str(&stdout(&output)).unwrap();

    assert_eq!(list["mutants"][0]["verdict"], json!({ "status": "killed-by-analyzer" }));

    assert_eq!(
        list["summary"]["verdicts"],
        json!({
            "killed_by_tests": 0,
            "killed_by_analyzer": 3,
            "survived": 0,
            "timed_out": 0,
            "unstable": 0,
            "errors": 0,
            "not_covered": 0,
            "mutation_coverage": 100.0,
            "test_strength": 100.0,
            "threads": 2,
        })
    );
}

#[test]
fn a_run_without_survivors_reports_only_the_summary() {
    let directory = judged_workspace(&format!("{JUDGED_CONFIGURATION}{}", only(&["reduce-visibility"])));
    let output = run_without_php(directory.path(), &["src"]);
    assert_eq!(stdout(&output), "");

    let summary = String::from_utf8_lossy(&output.stderr);
    for expected in
        ["\nMutants: 3\n", "\nKilled by the analyzer: 3\n", "\nMutation coverage: 100%\nTest strength: 100%\n"]
    {
        assert!(summary.contains(expected), "{expected}: {summary}");
    }
}

#[test]
fn invalid_result_options_are_errors() {
    let directory = workspace("");
    for (arguments, message) in [
        (&["--min-mutation-coverage", "101"][..], "`min-mutation-coverage` must be a percentage from 0 to 100."),
        (&["--min-mutation-coverage=-1"][..], "`min-mutation-coverage` must be a percentage from 0 to 100."),
        (&["--dry-run", "--min-mutation-coverage", "80"][..], "cannot be used with"),
    ] {
        let output = run(directory.path(), arguments);
        let error = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2));
        assert!(error.contains(message), "{error}");
    }
}

fn list(output: &Output) -> Vec<(String, u64)> {
    let list: Value = serde_json::from_str(&stdout(output)).unwrap();

    list["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|mutant| (mutant["file"].as_str().unwrap().to_string(), mutant["line"].as_u64().unwrap()))
        .collect()
}

#[test]
fn paths_select_the_files() {
    let directory = workspace(&format!("{CONFIGURATION}{}", only(&["swap-arithmetic-operator"])));
    let list = |path: &str| list(&run(directory.path(), &["--dry-run", "--format", "json", path]));
    let a = ("src/a.php".to_string(), 9);

    assert_eq!(list("src/a.php"), [a.clone(), a]);
    assert_eq!(list("src/b.php"), [("src/b.php".to_string(), 3)]);
    assert_eq!(list("src/none.php"), []);
}

#[test]
fn other_commands_know_the_section() {
    let directory = workspace(&format!("{CONFIGURATION}min-mutation-coverage = 80\n"));
    let execute = |arguments: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_mago"))
            .args(["--no-version-check", "--colors", "never", "--workspace"])
            .arg(directory.path())
            .args(arguments)
            .current_dir(std::env::temp_dir())
            .output()
            .unwrap();

        stdout(&output)
    };

    let section: Value = serde_json::from_str(&execute(&["config", "--show", "mutate"])).unwrap();
    assert_eq!(section["min-mutation-coverage"], json!(80.0));
    assert_eq!(section["phpunit-config"], Value::Null);
    assert!(execute(&["config", "--schema", "--show", "mutate"]).contains("min-mutation-coverage"));

    assert!(execute(&["list-files"]).contains("c.php"));
    let files = execute(&["list-files", "--command", "mutate"]);
    assert!(files.contains("a.php") && !files.contains("c.php"), "{files}");
}

#[cfg(target_os = "linux")]
const TESTED_VERDICTS: [&str; 32] = [
    "9:reduce-visibility killed-by-tests",
    "11:negate-comparison killed-by-tests",
    "11:shift-comparison-boundary survived",
    "11:increment-number killed-by-tests",
    "12:remove-return killed-by-tests",
    "12:decrement-number killed-by-tests",
    "12:increment-number killed-by-tests",
    "15:negate-returned-number killed-by-tests",
    "15:swap-arithmetic-operator killed-by-tests",
    "15:unwrap-call killed-by-tests",
    "15:swap-arithmetic-operator killed-by-tests",
    "15:decrement-number killed-by-tests",
    "15:increment-number killed-by-tests",
    "18:reduce-visibility killed-by-tests",
    "20:negate-comparison killed-by-tests",
    "20:shift-comparison-boundary survived",
    "20:increment-number survived",
    "23:reduce-visibility not-covered",
    "25:negate-returned-number not-covered",
    "25:swap-arithmetic-operator not-covered",
    "25:decrement-number not-covered",
    "25:increment-number not-covered",
    "28:reduce-visibility killed-by-tests",
    "30:decrement-number killed-by-tests",
    "30:increment-number killed-by-tests",
    "31:skip-loop killed-by-tests",
    "31:negate-comparison killed-by-tests",
    "31:shift-comparison-boundary killed-by-tests",
    "31:increment-number killed-by-tests",
    "32:swap-increment timed-out",
    "33:swap-increment killed-by-tests",
    "36:negate-returned-number killed-by-tests",
];

#[cfg(target_os = "linux")]
fn has_php(arguments: &[&str]) -> bool {
    Command::new("php").args(arguments).output().is_ok_and(|output| output.status.success())
}

#[cfg(target_os = "linux")]
fn tested_workspace() -> Option<tempfile::TempDir> {
    let phpunit = Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/bin/phpunit");
    let is_available = phpunit.is_file() && has_php(&["--version"]);
    assert!(
        is_available || std::env::var_os("MAGO_REQUIRE_PHP_SDK_TESTS").is_none(),
        "PHP and vendor dependencies are required for the tests of the mutants"
    );
    if !is_available {
        return None;
    }

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("tests")).unwrap();
    std::fs::write(
        root.join("mago.toml"),
        format!("[source]\npaths = [\"src\"]\n\n[mutate]\nphpunit = \"{}\"\n", phpunit.display()),
    )
    .unwrap();
    std::fs::write(root.join("bootstrap.php"), "<?php\n\nrequire __DIR__ . '/src/Price.php';\n").unwrap();
    std::fs::write(
        root.join("phpunit.xml"),
        indoc::indoc! {r#"
            <?xml version="1.0"?>
            <phpunit bootstrap="bootstrap.php">
                <testsuites>
                    <testsuite name="all">
                        <directory>tests</directory>
                    </testsuite>
                </testsuites>
            </phpunit>
        "#},
    )
    .unwrap();
    std::fs::write(
        root.join("src/Price.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App;

            final class Price
            {
                public static function discount(int $amount, int $percent): int
                {
                    if ($percent > 100) {
                        return 0;
                    }

                    return $amount - intdiv($amount * $percent, 100);
                }

                public static function isLarge(int $amount): bool
                {
                    return $amount > 10;
                }

                public static function triple(int $amount): int
                {
                    return $amount * 3;
                }

                public static function countDown(int $from): int
                {
                    $steps = 0;
                    while ($from > 0) {
                        $from--;
                        $steps++;
                    }

                    return $steps;
                }
            }
        "},
    )
    .unwrap();
    std::fs::write(
        root.join("tests/PriceTest.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App\\Tests;

            use App\\Price;
            use PHPUnit\\Framework\\Attributes\\DataProvider;
            use PHPUnit\\Framework\\TestCase;

            final class PriceTest extends TestCase
            {
                public static function discounts(): iterable
                {
                    yield [200, 10, 180];
                    yield [200, 100, 0];
                    yield [200, 101, 0];
                }

                #[DataProvider('discounts')]
                public function testDiscount(int $amount, int $percent, int $expected): void
                {
                    self::assertSame($expected, Price::discount($amount, $percent));
                }

                public function testIsLarge(): void
                {
                    self::assertTrue(Price::isLarge(50));
                }

                public function testCountDown(): void
                {
                    self::assertSame(3, Price::countDown(3));
                }
            }
        "},
    )
    .unwrap();

    Some(directory)
}

#[cfg(target_os = "linux")]
const WITHOUT_STATIC_ANALYSIS: &str = "analyzer = false\n";

/// Adds keys to the `[mutate]` section of a tested workspace.
#[cfg(target_os = "linux")]
fn configure(workspace: &Path, keys: &str) {
    let path = workspace.join("mago.toml");
    let configuration = std::fs::read_to_string(&path).unwrap();
    std::fs::write(path, format!("{configuration}{keys}")).unwrap();
}

#[cfg(target_os = "linux")]
fn run_tested(workspace: &Path, arguments: &[&str]) -> (Vec<String>, Value) {
    read_verdicts(&run(workspace, &[&["--format", "json"], arguments].concat()))
}

#[cfg(target_os = "linux")]
fn read_verdicts(output: &Output) -> (Vec<String>, Value) {
    let list: Value = serde_json::from_str(&stdout(output)).unwrap();
    let verdicts = list["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|mutant| {
            let (mutator, status) =
                (mutant["mutator"].as_str().unwrap(), mutant["verdict"]["status"].as_str().unwrap());

            format!("{}:{mutator} {status}", mutant["line"])
        })
        .collect();

    (verdicts, list["summary"]["verdicts"].clone())
}

#[cfg(target_os = "linux")]
#[test]
fn mutants_have_their_own_process_if_php_cannot_fork() {
    let Some(directory) = tested_workspace() else {
        return;
    };
    let php = directory.path().join("php");
    std::fs::write(&php, "#!/bin/sh\nPATH=${PATH#*:}\nexec php -d disable_functions=pcntl_fork \"$@\"\n").unwrap();
    std::fs::set_permissions(&php, std::fs::Permissions::from_mode(0o755)).unwrap();
    configure(directory.path(), WITHOUT_STATIC_ANALYSIS);

    let path = format!("{}:{}", directory.path().display(), std::env::var("PATH").unwrap());
    let output = command(directory.path(), &["--format", "json"]).env("PATH", path).output().unwrap();
    let (verdicts, _) = read_verdicts(&output);

    assert_eq!(verdicts, TESTED_VERDICTS);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains(
            "A PHP process that waits with PHPUnit in memory does not work, so some mutants had their own PHP process."
        ),
        "{error}"
    );
    assert!(error.contains("27 mutants had their own PHP process in place of a child process: no-server."), "{error}");
}

#[cfg(target_os = "linux")]
#[test]
fn child_processes_give_the_same_verdicts() {
    let Some(directory) = tested_workspace() else {
        return;
    };
    if !has_php(&["-r", "exit(extension_loaded('pcntl') ? 0 : 1);"]) {
        return;
    }

    configure(directory.path(), WITHOUT_STATIC_ANALYSIS);
    let output = run(directory.path(), &["--format", "json"]);
    let (verdicts, _) = read_verdicts(&output);
    let error = String::from_utf8_lossy(&output.stderr);

    assert_eq!(verdicts, TESTED_VERDICTS);
    assert!(!error.contains("had their own PHP process"), "{error}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_static_kill_replaces_the_verdict_of_the_tests() {
    let Some(directory) = tested_workspace() else {
        return;
    };
    let (verdicts, _) = run_tested(directory.path(), &[]);
    let changed: Vec<&str> = verdicts
        .iter()
        .zip(TESTED_VERDICTS)
        .filter(|(verdict, tested)| verdict != tested)
        .map(|(verdict, _)| verdict.as_str())
        .collect();

    assert_eq!(verdicts.len(), TESTED_VERDICTS.len());
    assert_eq!(
        changed,
        ["15:swap-arithmetic-operator killed-by-analyzer", "25:swap-arithmetic-operator killed-by-analyzer"]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_mutant_survives_only_after_the_whole_test_files() {
    let Some(directory) = tested_workspace() else {
        return;
    };
    let root = directory.path();
    std::fs::write(root.join("bootstrap.php"), "<?php\n\nrequire __DIR__ . '/src/Limit.php';\n").unwrap();
    std::fs::remove_file(root.join("tests/PriceTest.php")).unwrap();
    std::fs::write(
        root.join("src/Limit.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App;

            final class Mode
            {
                private static bool $isStrict = false;

                public static function beStrict(): void
                {
                    self::$isStrict = true;
                }

                public static function isStrict(): bool
                {
                    return self::$isStrict;
                }
            }

            final class Limit
            {
                public static function apply(int $value): int
                {
                    if ($value > 10) {
                        return 10;
                    }

                    if (Mode::isStrict() && $value > 10) {
                        throw new \\RangeException();
                    }

                    return $value;
                }
            }
        "},
    )
    .unwrap();
    std::fs::write(
        root.join("tests/LimitTest.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App\\Tests;

            use App\\Limit;
            use App\\Mode;
            use PHPUnit\\Framework\\TestCase;

            final class LimitTest extends TestCase
            {
                public function testStrict(): void
                {
                    Mode::beStrict();

                    self::assertTrue(Mode::isStrict());
                }

                public function testLimit(): void
                {
                    Limit::apply(50);

                    $this->addToAssertionCount(1);
                }
            }
        "},
    )
    .unwrap();

    configure(root, WITHOUT_STATIC_ANALYSIS);
    let (verdicts, _) = run_tested(root, &["src/Limit.php"]);

    assert!(verdicts.contains(&"27:remove-return killed-by-tests".to_string()), "{verdicts:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_php_warning_kills_a_mutant_unless_the_project_allows_warnings() {
    let Some(directory) = tested_workspace() else {
        return;
    };
    let root = directory.path();
    std::fs::write(root.join("bootstrap.php"), "<?php\n\nrequire __DIR__ . '/src/Lookup.php';\n").unwrap();
    std::fs::remove_file(root.join("tests/PriceTest.php")).unwrap();
    std::fs::write(
        root.join("src/Lookup.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App;

            final class Lookup
            {
                public static function get(array $items, string $key): ?int
                {
                    if (!array_key_exists($key, $items)) {
                        return null;
                    }

                    return $items[$key];
                }
            }
        "},
    )
    .unwrap();
    std::fs::write(
        root.join("tests/LookupTest.php"),
        indoc::indoc! {"
            <?php

            declare(strict_types=1);

            namespace App\\Tests;

            use App\\Lookup;
            use PHPUnit\\Framework\\TestCase;

            final class LookupTest extends TestCase
            {
                public function testGet(): void
                {
                    self::assertNull(Lookup::get(['a' => 1], 'b'));
                    self::assertSame(1, Lookup::get(['a' => 1], 'a'));
                }
            }
        "},
    )
    .unwrap();

    configure(root, &format!("{WITHOUT_STATIC_ANALYSIS}{}", only(&["remove-return"])));
    assert_eq!(run_tested(root, &["src/Lookup.php"]).0, ["12:remove-return killed-by-tests"]);

    let path = root.join("phpunit.xml");
    let configuration = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, configuration.replace("<phpunit ", "<phpunit failOnWarning=\"false\" ")).unwrap();
    assert_eq!(run_tested(root, &["src/Lookup.php"]).0, ["12:remove-return survived"]);
}

#[cfg(target_os = "linux")]
#[test]
fn survivors_are_issues_and_only_the_minimum_mutation_coverage_fails() {
    let Some(directory) = tested_workspace() else {
        return;
    };
    let mutators = only(&["shift-comparison-boundary"]);
    configure(directory.path(), &format!("{WITHOUT_STATIC_ANALYSIS}min-mutation-coverage = 33.34\n{mutators}"));

    let output = run(directory.path(), &["--min-mutation-coverage", "33.33"]);
    let issues = stdout(&output);
    let issue = "warning[shift-comparison-boundary]: No test fails when `>` becomes `>=` in `App\\Price::isLarge`";
    assert!(issues.contains(issue), "{issues}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("\nMutation coverage: 33.33%\n"));

    let output = run(directory.path(), &["--format", "json"]);
    let list: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(list["summary"]["verdicts"]["survived"], 2);
}
