//! `just release` in a made-up repo, with a made-up `gh`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const SCRIPT: &str = include_str!("../scripts/release.sh");

const MANIFEST: &str = r#"[workspace]
members = ["crates/*"]

[workspace.package]
version = "0.1.0"

[package]
name = "cruisectl"
version.workspace = true
edition = "2024"

[dependencies]
cruisectl-base = { version = "0.1.0", path = "crates/base" }
"#;

const INNER: &str = r#"[package]
name = "cruisectl-base"
version.workspace = true
edition = "2024"
"#;

const CHANGELOG: &str = "# Changelog

All notable changes.

## Unreleased

### Added

- Show the board.
";

/// Writes down how it was called, and fails if the test wants that.
const GH: &str = r#"#!/bin/sh
[ ! -e "$HOME/gh-fails" ] || { echo "not logged in" >&2; exit 1; }
printf '%s\n' "$@" > "$HOME/gh-was-called"
echo https://github.com/example/example/pull/7
"#;

/// A clone, the repo it comes from, and a home with programs.
struct World {
    all: TempDir,
}

impl World {
    fn new() -> Self {
        let world = Self {
            all: TempDir::new().expect("temp dir"),
        };
        for folder in ["home/bin", "clone/src", "clone/crates/base/src"] {
            fs::create_dir_all(world.path(folder)).expect("a folder");
        }
        fs::write(world.path("home/bin/gh"), GH).expect("a program");
        let may_run = fs::Permissions::from_mode(0o755);
        fs::set_permissions(world.path("home/bin/gh"), may_run).expect("its rights");
        world.write("Cargo.toml", MANIFEST);
        world.write("crates/base/Cargo.toml", INNER);
        world.write("src/lib.rs", "");
        world.write("crates/base/src/lib.rs", "");
        world.write("CHANGELOG.md", CHANGELOG);
        world.write(".gitignore", "/target\n");
        world.run("cargo", &["generate-lockfile", "--offline"]);
        world.run("git", &["init", "-q", "--bare", "-b", "main", "../origin"]);
        world.run("git", &["init", "-q", "-b", "main"]);
        let origin = world.path("origin");
        let origin = origin.to_str().expect("a path");
        world.run("git", &["remote", "add", "origin", origin]);
        world.merge("feat: show the board");
        world
    }

    fn path(&self, name: &str) -> PathBuf {
        self.all.path().join(name)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.path("clone").join(name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        fs::write(path, text).expect("a file");
    }

    fn start(&self, program: &str, args: &[&str]) -> Output {
        // The one that runs the tests, because rustup looks for its own in the real home.
        let cargo = PathBuf::from(std::env::var_os("CARGO").expect("Cargo runs the tests"));
        let usual = std::env::var_os("PATH").expect("a path");
        let mut places = vec![self.path("home/bin")];
        places.extend(cargo.parent().map(Path::to_path_buf));
        places.extend(std::env::split_paths(&usual));
        Command::new(program)
            .args(args)
            .current_dir(self.path("clone"))
            .env_clear()
            .env("PATH", std::env::join_paths(places).expect("a path"))
            .env("HOME", self.path("home"))
            .env("TMPDIR", self.all.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "A")
            .env("GIT_AUTHOR_EMAIL", "a@example.com")
            .env("GIT_COMMITTER_NAME", "A")
            .env("GIT_COMMITTER_EMAIL", "a@example.com")
            .output()
            .expect("should run")
    }

    fn run(&self, program: &str, args: &[&str]) -> String {
        let output = self.start(program, args);
        assert!(output.status.success(), "{program} {args:?}: {output:?}");
        String::from_utf8(output.stdout).expect("text")
    }

    /// Brings all files onto `main` of the origin.
    fn merge(&self, title: &str) {
        self.run("git", &["add", "--all"]);
        self.run("git", &["commit", "-q", "--allow-empty", "-m", title]);
        self.run("git", &["push", "-q", "origin", "main"]);
    }

    /// What was published before.
    fn released(&self, version: &str) {
        self.run("git", &["tag", &format!("v{version}")]);
        self.run("git", &["push", "-q", "origin", "--tags"]);
    }

    fn release(&self, args: &[&str]) -> Output {
        let script = self.path("release.sh");
        fs::write(&script, SCRIPT).expect("the script");
        let script = script.to_str().expect("a path").to_string();
        self.start("bash", &[&[script.as_str()], args].concat())
    }

    /// Releases, and returns what it said.
    fn releases(&self, args: &[&str]) -> String {
        let output = self.release(args);
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).expect("text")
    }

    /// The reason why it did nothing.
    fn refuses(&self, args: &[&str]) -> String {
        let output = self.release(args);
        assert!(!output.status.success(), "{output:?}");
        assert_eq!(self.branches(), "main\n");
        assert!(!self.path("home/gh-was-called").exists());
        self.leaves_nothing_behind();
        String::from_utf8(output.stderr).expect("text")
    }

    fn leaves_nothing_behind(&self) {
        let folders = self.run("git", &["worktree", "list"]);
        assert_eq!(folders.lines().count(), 1, "{folders}");
        let mut left: Vec<_> = fs::read_dir(self.all.path())
            .expect("the folder")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        left.sort();
        assert_eq!(left, ["clone", "home", "origin", "release.sh"]);
    }

    fn branches(&self) -> String {
        let format = "--format=%(refname:short)";
        self.run("git", &["-C", "../origin", "branch", format])
    }

    /// A file of the release's branch.
    fn released_file(&self, version: &str, name: &str) -> String {
        let branch = format!("chore/release-{}", version.replace('.', "-"));
        self.run(
            "git",
            &["-C", "../origin", "show", &format!("{branch}:{name}")],
        )
    }
}

/// The text of a changelog without the date of today.
fn undated(changelog: &str) -> String {
    let lines = changelog.lines().map(|line| {
        let Some((version, date)) = line.split_once(" - 20") else {
            return line.to_string();
        };
        let is_date = date.len() == 8 && date.bytes().all(|x| x.is_ascii_digit() || x == b'-');
        assert!(version.starts_with("## ") && is_date, "{line}");
        format!("{version} - DATE")
    });
    lines.collect::<Vec<_>>().join("\n") + "\n"
}

#[test]
fn the_first_release_gets_the_version_that_is_there() {
    let world = World::new();

    let said = world.releases(&["0.1.0"]);

    assert!(
        said.contains("https://github.com/example/example/pull/7"),
        "{said}"
    );
    assert_eq!(world.released_file("0.1.0", "Cargo.toml"), MANIFEST);
    assert_eq!(
        undated(&world.released_file("0.1.0", "CHANGELOG.md")),
        "# Changelog

All notable changes.

## Unreleased

## 0.1.0 - DATE

### Added

- Show the board.
"
    );
    world.leaves_nothing_behind();
}

#[test]
fn all_crates_get_the_new_version() {
    let world = World::new();
    world.released("0.1.0");

    world.releases(&["0.2.0"]);

    let manifest = world.released_file("0.2.0", "Cargo.toml");
    assert_eq!(manifest, MANIFEST.replace("0.1.0", "0.2.0"));
    assert_eq!(
        world.released_file("0.2.0", "crates/base/Cargo.toml"),
        INNER
    );
    let lock = world.released_file("0.2.0", "Cargo.lock");
    assert_eq!(lock.matches("version = \"0.2.0\"").count(), 2, "{lock}");
}

#[test]
fn the_files_become_lines_below_their_kind() {
    let world = World::new();
    let old = "\n## 0.1.0 - 2027-01-10\n\n### Added\n\n- Start.\n";
    world.write("CHANGELOG.md", &format!("{CHANGELOG}{old}"));
    world.write(
        "changelog/filter-runs.added.md",
        "Filter runs, such as `/@lena`.\n",
    );
    world.write(
        "changelog/old-key.removed.md",
        "`x` is gone, use `\\d` & `y`.",
    );
    world.write(
        "changelog/login-crash.fixed.md",
        "Logging in twice works.\n",
    );
    world.merge("feat: filter runs");
    world.released("0.1.0");

    world.releases(&["0.2.0"]);

    assert_eq!(
        undated(&world.released_file("0.2.0", "CHANGELOG.md")),
        "# Changelog

All notable changes.

## Unreleased

## 0.2.0 - DATE

### Added

- Show the board.
- Filter runs, such as `/@lena`.

### Removed

- `x` is gone, use `\\d` & `y`.

### Fixed

- Logging in twice works.

## 0.1.0 - DATE

### Added

- Start.
"
    );
    let tree = ["-C", "../origin", "ls-tree", "-r", "--name-only"];
    let files = world.run("git", &[&tree[..], &["chore/release-0-2-0"]].concat());
    assert!(!files.contains("changelog/"), "{files}");
}

#[test]
fn the_pull_request_has_a_title_that_main_accepts() {
    let world = World::new();

    world.releases(&["0.1.0"]);

    let called = fs::read_to_string(world.path("home/gh-was-called")).expect("the call");
    let called: Vec<_> = called.lines().collect();
    for pair in [
        ["--base", "main"],
        ["--head", "chore/release-0-1-0"],
        ["--title", "chore: release 0.1.0"],
    ] {
        assert!(called.windows(2).any(|words| words == pair), "{called:?}");
    }
}

#[test]
fn work_in_the_folder_stays_out_and_as_it_is() {
    let world = World::new();
    world.run("git", &["switch", "-q", "-c", "feat/half"]);
    world.write("src/lib.rs", "// half\n");
    world.write("changelog/half.added.md", "Half.\n");

    world.releases(&["0.1.0"]);

    assert_eq!(world.released_file("0.1.0", "src/lib.rs"), "");
    assert!(
        !world
            .released_file("0.1.0", "CHANGELOG.md")
            .contains("Half")
    );
    let status = world.run("git", &["status", "--short", "--branch"]);
    assert_eq!(status, "## feat/half\n M src/lib.rs\n?? changelog/\n");
}

#[test]
fn something_else_than_a_version_is_refused() {
    let world = World::new();
    for args in [
        &[][..],
        &["v0.1.0"],
        &["0.1"],
        &["0.01.0"],
        &["0.1.0", "now"],
    ] {
        let reason = world.refuses(args);
        assert!(reason.contains("just release 0.2.0"), "{args:?}: {reason}");
    }
}

#[test]
fn only_a_newer_version_is_released() {
    let world = World::new();
    world.released("0.9.1");
    world.released("0.10.1");
    world.released("0.11.0-trial");

    for version in ["0.10.1", "0.10.0", "0.9.2"] {
        let reason = world.refuses(&[version]);
        assert!(reason.contains("isn't newer than 0.10.1"), "{reason}");
    }
    world.releases(&["0.10.2"]);
}

#[test]
fn a_breaking_change_needs_more_than_a_repair() {
    let world = World::new();
    world.merge("feat!: before the last release");
    world.released("0.1.0");
    world.merge("fix: a small thing");
    world.releases(&["0.1.1"]);
    world.run("git", &["push", "-q", "origin", ":chore/release-0-1-1"]);
    fs::remove_file(world.path("home/gh-was-called")).expect("the call");

    world.merge("feat(config)!: rename the file");

    let reason = world.refuses(&["0.1.1"]);
    assert!(
        reason.contains("feat(config)!: rename the file"),
        "{reason}"
    );
    assert!(reason.contains("just release 0.2.0"), "{reason}");
    world.releases(&["0.2.0"]);
}

#[test]
fn version_1_comes_only_on_request() {
    let world = World::new();
    world.released("0.9.0");

    let reason = world.refuses(&["1.0.0"]);

    assert!(reason.contains("just release 1.0.0 --stable"), "{reason}");
    world.releases(&["1.0.0", "--stable"]);
}

#[test]
fn a_wrong_file_is_named_and_nothing_is_released() {
    for (name, text) in [
        ("changelog/filter.new.md", "Filter.\n"),
        ("changelog/filter.md", "Filter.\n"),
        ("changelog/filter.added.txt", "Filter.\n"),
        ("changelog/filter.added.md", ""),
        ("changelog/filter.added.md", "\n"),
        ("changelog/filter.added.md", "- Filter.\n"),
        ("changelog/filter.added.md", "Filter.\nAnd sort.\n"),
    ] {
        let world = World::new();
        world.write(name, text);
        world.merge("feat: filter");

        let reason = world.refuses(&["0.1.0"]);

        assert!(reason.contains(name), "{text:?}: {reason}");
    }
}

#[test]
fn a_changelog_that_it_cannot_read_is_not_changed() {
    for (from, to, names) in [
        ("## Unreleased", "## Next", "Unreleased"),
        ("### Added", "### News", "### News"),
        ("### Added\n\n- Show the board.\n", "", "nothing"),
        ("### Added\n\n", "", "- Show the board."),
    ] {
        let world = World::new();
        world.write("CHANGELOG.md", &CHANGELOG.replace(from, to));
        world.merge("docs: change the changelog");

        let reason = world.refuses(&["0.1.0"]);

        assert!(reason.contains(names), "{to:?}: {reason}");
    }
}

#[test]
fn a_release_that_is_being_prepared_is_not_begun_again() {
    let world = World::new();
    world.releases(&["0.1.0"]);

    let output = world.release(&["0.1.0"]);

    assert!(!output.status.success());
    let reason = String::from_utf8(output.stderr).expect("text");
    assert!(reason.contains("chore/release-0-1-0"), "{reason}");
}

#[test]
fn without_a_pull_request_it_says_how_to_open_one() {
    let world = World::new();
    fs::write(world.path("home/gh-fails"), "").expect("a file");

    let output = world.release(&["0.1.0"]);

    assert!(!output.status.success());
    let reason = String::from_utf8(output.stderr).expect("text");
    assert!(reason.contains("not logged in"), "{reason}");
    assert!(
        reason.contains("branch chore/release-0-1-0 is there"),
        "{reason}"
    );
    world.leaves_nothing_behind();
}

#[test]
fn the_pull_request_names_changes_that_have_no_line() {
    let world = World::new();
    world.merge("feat: before the last release");
    world.released("0.1.0");
    world.merge("fix(ui): close the form (#8)");
    world.merge("refactor!: rename the file (#9)");
    world.merge("docs: say more (#10)");
    world.write("changelog/filter.added.md", "Filter.\n");
    world.merge("feat: filter (#11)");
    world.write("CHANGELOG.md", &CHANGELOG.replace("the board", "a board"));
    world.merge("feat: show more boards (#12)");

    world.releases(&["0.2.0"]);

    let called = fs::read_to_string(world.path("home/gh-was-called")).expect("the call");
    let (_, missing) = called
        .split_once("no line in the changelog:\n\n")
        .expect("a list");
    let missing: Vec<_> = missing
        .lines()
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(
        missing,
        [
            "- fix(ui): close the form (#8)",
            "- refactor!: rename the file (#9)"
        ]
    );
}

#[test]
fn without_such_changes_the_pull_request_says_nothing_of_them() {
    let world = World::new();

    world.releases(&["0.1.0"]);

    let called = fs::read_to_string(world.path("home/gh-was-called")).expect("the call");
    assert!(!called.contains("no line in the changelog"), "{called}");
}

#[test]
fn a_dry_run_shows_the_release_and_sends_nothing() {
    let world = World::new();
    world.released("0.1.0");
    world.merge("fix: close the form");

    for args in [
        &["0.2.0", "--dry-run"][..],
        &["1.0.0", "--dry-run", "--stable"],
    ] {
        let said = world.releases(args);

        let version = format!("+version = \"{}\"", args[0]);
        for part in [&version, "+## ", "- fix: close the form"] {
            assert!(said.contains(part), "{part}: {said}");
        }
        assert_eq!(world.branches(), "main\n");
        assert!(!world.path("home/gh-was-called").exists());
        world.leaves_nothing_behind();
    }
}

#[test]
fn a_release_that_waits_for_its_publishing_comes_first() {
    let world = World::new();
    let prepared = CHANGELOG.replace(
        "## Unreleased\n",
        "## Unreleased\n\n## 0.1.0 - 2027-01-10\n",
    );
    world.write("CHANGELOG.md", &prepared);
    world.merge("chore: release 0.1.0");
    world.merge("feat!: a breaking change");

    for version in ["0.0.1", "0.1.0", "0.1.1", "0.2.0"] {
        let reason = world.refuses(&[version]);
        assert!(reason.contains("0.1.0 isn't published yet"), "{reason}");
        assert!(reason.contains("CHANGELOG.md"), "{reason}");
    }
    world.released("0.1.0");
    world.write("changelog/filter.added.md", "Filter.\n");
    world.merge("feat: filter");
    world.releases(&["0.2.0"]);
}

/// There, a breaking change would stay hidden.
#[test]
fn a_clone_without_older_commits_is_refused() {
    let world = World::new();
    world.released("0.1.0");
    world.merge("feat!: a breaking change");
    world.merge("fix: a small thing");
    let origin = format!("file://{}", world.path("origin").display());
    fs::remove_dir_all(world.path("clone")).expect("the clone");
    fs::create_dir(world.path("clone")).expect("a folder");
    world.run("git", &["clone", "-q", "--depth", "1", &origin, "."]);

    let reason = world.refuses(&["0.1.1"]);

    assert!(reason.contains("git fetch --unshallow"), "{reason}");
}
