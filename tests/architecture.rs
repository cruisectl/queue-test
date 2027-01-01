//! What the pages for contributors say about the folders, compared with the folders.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const PAGE: &str = include_str!("../docs/architecture.md");
const GUIDE: &str = include_str!("../AGENTS.md");
const WAY_IN: &str = include_str!("../CONTRIBUTING.md");

fn quoted_in(page: &str) -> impl Iterator<Item = &str> {
    page.lines()
        .flat_map(|line| line.split('`').skip(1).step_by(2))
}

/// What stands between two backticks and begins like a path.
fn paths_in(page: &str) -> BTreeSet<&str> {
    quoted_in(page)
        .filter(|text| {
            ["src/", "crates/", "tests/", "docs/"]
                .iter()
                .any(|top| text.starts_with(top))
        })
        .collect()
}

#[test]
fn everything_that_the_pages_name_is_there() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let named = [PAGE, GUIDE, WAY_IN].map(paths_in);
    assert!(named.iter().all(|paths| paths.len() > 10), "{named:?}");
    let named = named.into_iter().flatten();
    let gone: Vec<_> = named.filter(|path| !root.join(path).exists()).collect();
    assert!(
        gone.is_empty(),
        "docs/architecture.md, AGENTS.md or CONTRIBUTING.md names what isn't there, so correct the page: {gone:?}"
    );
}

/// The commands in the blocks of a page, and those between two backticks.
fn commands_in<'a>(page: &'a str, program: &str) -> Vec<&'a str> {
    let start = format!("{program} ");
    let all = page.lines().chain(quoted_in(page));
    all.filter_map(|text| text.trim_start().strip_prefix(start.as_str()))
        .collect()
}

#[test]
fn the_recipes_of_the_way_in_are_there() {
    let recipes = include_str!("../justfile");
    let named = commands_in(WAY_IN, "just");
    assert!(named.len() > 3, "{named:?}");
    for command in named {
        let name = command.split(' ').next().expect("a recipe");
        let is_there = recipes
            .lines()
            .any(|line| line.split([':', ' ']).next() == Some(name) && line.contains(':'));
        assert!(is_there, "CONTRIBUTING.md names `just {command}`");
    }
}

/// What stands behind an option such as `-p`.
fn option<'a>(command: &'a str, name: &str) -> Option<&'a str> {
    let mut words = command.split(' ');
    words.find(|word| *word == name)?;
    words.next()
}

/// If no test has the name, Cargo runs none and is content.
#[test]
fn the_first_test_of_the_way_in_is_there() {
    let sections = WAY_IN.split("\n## ");
    let mut first = sections.filter(|section| section.starts_with("Your first test\n"));
    let section = first.next().expect("the section");
    let commands = commands_in(section, "cargo test");
    let [command] = commands[..] else {
        panic!("one test to begin with: {commands:?}");
    };
    let name = command.split(' ').next_back().expect("a name");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = paths_in(section).into_iter().map(|path| root.join(path));
    let file = files.into_iter().find(|path| path.is_file());
    let file = file.expect("the file with the test");
    let code = fs::read_to_string(&file).expect("the code");
    let test = code
        .split("#[test]\n")
        .find(|test| test.starts_with(&format!("fn {name}() {{")));
    let test = test.unwrap_or_else(|| panic!("CONTRIBUTING.md names the test {name}"));
    assert!(test.contains("Some(2)"), "CONTRIBUTING.md changes it there");

    let mut folders = file.ancestors().skip(1);
    let its_crate = folders.find_map(|folder| fs::read_to_string(folder.join("Cargo.toml")).ok());
    let package = option(command, "-p").expect("a crate");
    let is_there = its_crate.is_some_and(|its| its.contains(&format!("\nname = \"{package}\"\n")));
    assert!(is_there, "CONTRIBUTING.md looks for {name} in {package}");
}

#[test]
fn the_other_tests_of_the_way_in_are_found() {
    // A command that doesn't fit its folder runs no test, and Cargo calls that fine.
    let package = env!("CARGO_PKG_NAME");
    for (folder, kind, package) in [
        ("src", "--lib", package),
        ("crates/domain/src", "--lib", "cruisectl-domain"),
        ("crates/base/src", "--lib", "cruisectl-base"),
        ("crates/demo/src", "--lib", "cruisectl-demo"),
        ("crates/git/src", "--lib", "cruisectl-git"),
        ("crates/agents/src", "--lib", "cruisectl-agents"),
        ("crates/services/src", "--lib", "cruisectl-services"),
        ("crates/window/src", "--lib", "cruisectl-window"),
        ("crates/window/tests", "--test ui", "cruisectl-window"),
    ] {
        let row = WAY_IN
            .lines()
            .find(|line| line.starts_with(&format!("| `{folder}`")) && line.contains("cargo test"))
            .unwrap_or_else(|| panic!("CONTRIBUTING.md has no command for the tests in {folder}"));
        let command = format!("`cargo test {kind} -p {package} <name>`");
        assert!(row.contains(&command), "{row} should have {command}");
    }
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("crates/window/tests/ui.rs")
            .is_file()
    );
}

#[test]
fn every_part_of_the_code_is_in_the_table() {
    let (_, table) = GUIDE.split_once("| Part | ").expect("the table");
    let rows = table.lines().take_while(|line| !line.is_empty());
    let known: BTreeSet<_> = rows.flat_map(paths_in).map(module).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = names_in(&root.join("crates")).into_iter();
    let crates = crates.map(|name| format!("crates/{name}"));
    // One with a row for the whole of it has no parts that others use.
    let crates = crates.filter(|its| !known.contains(its.as_str()));
    let sources = crates.map(|its| format!("{its}/src"));
    let parts = sources.chain(["src".to_string()]).flat_map(|source| {
        let names = names_in(&root.join(&source)).into_iter();
        let names = names.filter(|name| !["lib.rs", "main.rs"].contains(&name.as_str()));
        names.map(move |name| module(&format!("{source}/{name}")).to_string())
    });
    let parts: BTreeSet<_> = parts.collect();
    assert!(parts.len() > 30, "{parts:?}");
    let missing: Vec<_> = parts
        .iter()
        .filter(|part| !known.contains(part.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "add to the table in AGENTS.md what these parts of the code are for: {missing:?}"
    );
}

fn names_in(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).expect("a folder");
    let names = entries.map(|entry| entry.expect("an entry").file_name());
    let names = names.map(|name| name.display().to_string());
    // An editor keeps files of its own there, which begin with a dot.
    names.filter(|name| !name.starts_with('.')).collect()
}

/// A module can have a file, a folder or both.
fn module(path: &str) -> &str {
    path.strip_suffix(".rs").unwrap_or(path)
}

/// What is behind it plays Jira, GitHub or the keyring, and none of that belongs in the
/// program that users get.
#[test]
fn only_tests_turn_on_what_is_for_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = fs::read_dir(root.join("crates")).expect("the crates");
    let crates = crates.map(|its| its.expect("a crate").path().join("Cargo.toml"));
    let mut uses = 0;
    for file in crates.chain([root.join("Cargo.toml")]) {
        let manifest = fs::read_to_string(&file).expect("a manifest");
        let mut part = "";
        for line in manifest.lines() {
            if line.starts_with('[') {
                part = line;
            } else if line.contains("testing") {
                let is_for_tests = part == "[dev-dependencies]"
                    || part == "[features]" && line.starts_with("testing = [");
                assert!(is_for_tests, "{}: {part} {line}", file.display());
                uses += 1;
            }
        }
    }
    assert!(uses > 0, "the feature has another name now");
}

/// Jira, GitHub and programs in a terminal hear the version of the crate that talks to them,
/// and the window compares its own with that of the engine. A release changes only one line.
#[test]
fn all_crates_have_the_version_of_the_program() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = fs::read_dir(root.join("crates")).expect("the crates");
    let crates = crates.map(|its| its.expect("a crate").path());
    for folder in crates.chain([root.to_path_buf()]) {
        let file = folder.join("Cargo.toml");
        let manifest = fs::read_to_string(&file).expect("a manifest");
        let takes_it = manifest.contains("\nversion.workspace = true\n");
        assert!(takes_it, "{}", file.display());
    }
}

/// Whether a module or a part of the path of a file is named like tests.
fn is_name_of_tests(name: &str) -> bool {
    let mut parts = name.split('/').map(|part| part.trim_end_matches(".rs"));
    parts.any(|part| part == "tests" || part.ends_with("_tests"))
}

/// Whether users never get what stands below this line.
fn is_only_for_tests(line: &str) -> bool {
    line.starts_with("#[cfg(test)]")
        || line.starts_with("#[cfg(all(test,")
        || line.starts_with("#[cfg(any(test, feature = \"testing\"))]")
}

/// The Rust files in a folder that aren't named like tests, with what is in them.
fn read_program(folder: &Path, files: &mut Vec<(PathBuf, String)>) {
    for entry in fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        let name = path.file_stem().expect("a name").to_string_lossy();
        if is_name_of_tests(&name) {
            continue;
        }
        if path.is_dir() {
            read_program(&path, files);
        } else if path.extension().is_some_and(|ending| ending == "rs") {
            let code = fs::read_to_string(&path).expect("code");
            files.push((path, code));
        }
    }
}

/// The modules and files that are named like tests, although the program has them too.
fn misnamed(code: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut is_for_tests = false;
    let mut file = None;
    for line in code.lines().map(str::trim) {
        if line.starts_with("#[") {
            is_for_tests |= is_only_for_tests(line);
            let path = line.split_once("path = \"");
            file = path.and_then(|(_, rest)| rest.split('"').next()).or(file);
        } else if !line.starts_with("//") {
            let words: Vec<_> = line.split([' ', ';', '{']).collect();
            let module = words.iter().position(|word| *word == "mod");
            let module = module.and_then(|at| words.get(at + 1)).copied();
            let names = module.into_iter().chain(file.take());
            found.extend(names.filter(|name| !is_for_tests && is_name_of_tests(name)));
            is_for_tests = false;
        }
    }
    found
}

/// The package that users get leaves out what is named like tests.
#[test]
fn only_tests_are_named_like_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for folder in ["src", "crates"] {
        read_program(&root.join(folder), &mut files);
    }
    assert!(files.len() > 1000, "{}", files.len());
    let wrong = files.iter().flat_map(|(path, code)| {
        let names = misnamed(code).into_iter();
        names.map(|name| format!("{} in {}", name, path.display()))
    });
    let wrong: Vec<_> = wrong.collect();
    assert!(wrong.is_empty(), "give these another name: {wrong:#?}");
}

#[test]
fn a_part_of_the_program_that_is_named_like_tests_is_found() {
    for code in [
        "mod old_tests;",
        "#[cfg(test)]\nmod tests;\npub(crate) mod old_tests;",
        "/// Their names.\n#[cfg(unix)]\npub mod old_tests;",
        "mod old_tests {",
        "#[cfg(not(test))]\nmod old_tests;",
        "#[cfg(any(test, unix))]\nmod old_tests;",
        "#[cfg(feature = \"latest\")]\nmod old_tests;",
    ] {
        assert_eq!(misnamed(code), ["old_tests"], "{code}");
    }
    for file in ["old_tests.rs", "tests/old.rs", "../old/tests.rs"] {
        let code = format!("#[path = \"{file}\"]\n#[cfg(unix)]\nmod old;");
        assert_eq!(misnamed(&code), [file], "{code}");
    }
    for code in [
        "#[cfg(test)]\nmod tests {",
        "#[cfg(all(test, unix))]\nmod old_tests;",
        "#[cfg(test)]\n#[path = \"tests/old.rs\"]\nmod old;",
        "#[path = \"latest.rs\"]\nmod old;",
        "#[cfg(any(test, feature = \"testing\"))]\n#[doc(hidden)]\npub mod old_tests;",
        "#[cfg(test)]\n#[path = \"old_tests.rs\"]\n// Why.\nmod old_tests;",
        "mod latest;",
        "use tests::a;",
    ] {
        assert!(misnamed(code).is_empty(), "{code}");
    }
}
