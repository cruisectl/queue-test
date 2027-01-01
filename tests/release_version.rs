//! Which version `scripts/release-version.sh` names to be published.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

fn run(program: &str, folder: &Path, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("should run")
}

/// A folder right after the release of this version was merged.
fn merged(version: &str) -> TempDir {
    let folder = TempDir::new().expect("temp dir");
    let write = |name: &str, text: &str| {
        fs::write(folder.path().join(name), text).expect("a file");
    };
    write(
        "CHANGELOG.md",
        &format!(
            "# Changelog\n\n## Unreleased\n\n## {version} - 2027-02-01\n\n### Added\n\n- More.\n\n## 0.1.0 - 2027-01-10\n\n### Added\n\n- Start.\n"
        ),
    );
    write(
        "Cargo.toml",
        &format!(
            "[workspace]\nmembers = [\"a\"]\n\n[workspace.package]\nversion = \"{version}\"\n\n[package]\nname = \"a\"\n"
        ),
    );
    for args in [
        &["init", "--quiet"][..],
        &["add", "--all"],
        &[
            "-c",
            "user.name=A",
            "-c",
            "user.email=a@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--quiet",
            "-m",
            "a",
        ],
        &["tag", "v0.1.0"],
    ] {
        let output = run("git", folder.path(), args);
        assert!(output.status.success(), "{output:?}");
    }
    folder
}

fn version(folder: &TempDir) -> Output {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/release-version.sh");
    run("bash", folder.path(), &[script])
}

fn said(output: &Output) -> (bool, String, String) {
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
    (
        output.status.success(),
        text(&output.stdout),
        text(&output.stderr),
    )
}

#[test]
fn a_merged_release_is_published() {
    assert_eq!(
        said(&version(&merged("0.2.0"))),
        (true, "0.2.0".into(), String::new())
    );
}

/// Somebody corrected an old line of the changelog.
#[test]
fn a_version_that_is_out_is_not_published_again() {
    let (is_fine, found, why) = said(&version(&merged("0.1.0")));

    assert!(is_fine, "{why}");
    assert_eq!(found, "");
    assert_eq!(why, "Nothing to publish: 0.1.0 is out already.");
}

#[test]
fn a_changelog_without_a_version_publishes_nothing() {
    let folder = merged("0.2.0");
    fs::write(
        folder.path().join("CHANGELOG.md"),
        "# Changelog\n\n## Unreleased\n",
    )
    .expect("a file");

    let (is_fine, found, why) = said(&version(&folder));

    assert!(is_fine, "{why}");
    assert_eq!(found, "");
    assert_eq!(why, "Nothing to publish: CHANGELOG.md names no version.");
}

#[test]
fn a_program_with_another_version_is_refused() {
    let folder = merged("0.2.0");
    let manifest = folder.path().join("Cargo.toml");
    let text = fs::read_to_string(&manifest)
        .expect("a file")
        .replace("0.2.0", "0.1.0");
    fs::write(&manifest, text).expect("a file");

    let (is_fine, found, why) = said(&version(&folder));

    assert!(!is_fine);
    assert_eq!(found, "");
    assert!(why.contains("Cargo.toml says 0.1.0"), "{why}");
}

/// The release would have changes that its notes don't name.
#[test]
fn changes_after_the_release_was_prepared_are_refused() {
    let folder = merged("0.2.0");
    fs::create_dir(folder.path().join("changelog")).expect("a folder");
    fs::write(folder.path().join("changelog/runs.added.md"), "Runs.\n").expect("a file");

    let (is_fine, found, why) = said(&version(&folder));

    assert!(!is_fine);
    assert_eq!(found, "");
    assert!(why.contains("changelog/runs.added.md"), "{why}");
    assert!(why.contains("CONTRIBUTING.md"), "{why}");

    // What CONTRIBUTING.md says to do then.
    let changelog = folder.path().join("CHANGELOG.md");
    let text = fs::read_to_string(&changelog).expect("a file");
    fs::write(&changelog, text.replace("- More.", "- More.\n- Runs.")).expect("a file");
    fs::remove_file(folder.path().join("changelog/runs.added.md")).expect("a file");
    assert_eq!(
        said(&version(&folder)),
        (true, "0.2.0".into(), String::new())
    );
}
