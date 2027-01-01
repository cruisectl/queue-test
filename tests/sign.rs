//! `scripts/sign.sh`, with made-up tools of Apple that write down how they were called.

#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

const MAC: &str = "cruisectl-aarch64-apple-darwin";
const LINUX: &str = "cruisectl-x86_64-unknown-linux-gnu.tar.gz";

/// What each tool does. All of them add a line to `calls` first.
const TOOLS: [(&str, &str); 4] = [
    (
        "security",
        r#"case $1 in
            create-keychain) touch "${@: -1}" ;;
            import) grep -q 'made-up certificate' "$2" ;;
            find-identity) cat "$WORLD/identities" ;;
            delete-keychain) rm "$2" ;;
        esac"#,
    ),
    (
        "codesign",
        r#"case " $* " in
            *" --sign "*) printf ' signed' >>"${@: -1}" ;;
            *) grep -q ' signed' "${@: -1}" ;;
        esac"#,
    ),
    ("ditto", r#"cp "${@: -2:1}" "${@: -1}""#),
    (
        "xcrun",
        r#"case $2 in
            submit) grep -q ' signed' "$3" && grep -q 'made-up key' "$5" && cat "$WORLD/answer" ;;
            log) echo "The signature is too old." ;;
        esac"#,
    ),
];

struct World(TempDir);

impl World {
    fn new() -> Self {
        let world = Self(TempDir::new().expect("temp dir"));
        for folder in ["bin", "tmp", "files", MAC] {
            fs::create_dir(world.path().join(folder)).expect("a folder");
        }
        for (name, does) in TOOLS {
            let tool = world.path().join("bin").join(name);
            let text =
                format!("#!/usr/bin/env bash\necho \"{name} $*\" >>\"$WORLD/calls\"\n{does}\n");
            fs::write(&tool, text).expect("a file");
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).expect("rights");
        }
        world.write("identities", "  1) 0123456789ABCDEF0123456789ABCDEF01234567 \"Developer ID Application: Somebody\"\n     1 identities found\n");
        world.write("answer", r#"{"id": "made-up-id", "status": "Accepted"}"#);
        world.write(&format!("{MAC}/cruisectl"), "the program");
        world.write(&format!("{MAC}/LICENSE"), "MIT");
        world.write(&format!("files/{LINUX}"), "for Linux");
        world.run("chmod", &["755", &format!("{MAC}/cruisectl")]);
        world.run("chmod", &["644", &format!("{MAC}/LICENSE")]);
        world.pack(&[MAC]);
        world.run("sh", &["-c", "cd files && sha256sum *.tar.gz >SHA256SUMS"]);
        world
    }

    fn pack(&self, what: &[&str]) {
        let archive = format!("files/{MAC}.tar.gz");
        self.run("tar", &[&["-czf", &archive], what].concat());
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.path().join(name), text).expect("a file");
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path().join(name)).unwrap_or_default()
    }

    fn run(&self, program: &str, args: &[&str]) -> String {
        let output = Command::new(program)
            .args(args)
            .current_dir(self.path())
            .output()
            .expect("should run");
        assert!(output.status.success(), "{program}: {output:?}");
        String::from_utf8(output.stdout).expect("text")
    }

    fn sign_without(&self, missing: &str) -> Output {
        let path = std::env::var("PATH").expect("a PATH");
        let mut command = Command::new("bash");
        command
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/sign.sh"))
            .arg("files")
            .current_dir(self.path())
            .env("WORLD", self.path())
            .env("TMPDIR", self.path().join("tmp"))
            .env(
                "PATH",
                format!("{}:{path}", self.path().join("bin").display()),
            )
            // "made-up certificate"
            .env("APPLE_CERTIFICATE", "bWFkZS11cCBjZXJ0aWZpY2F0ZQ==")
            .env("APPLE_CERTIFICATE_PASSWORD", "made-up password")
            .env("APPLE_KEY", "made-up key")
            .env("APPLE_KEY_ID", "made-up id")
            .env("APPLE_KEY_ISSUER", "made-up issuer");
        if !missing.is_empty() {
            command.env(missing, "");
        }
        command.output().expect("should run")
    }

    fn sign(&self) -> Output {
        self.sign_without("")
    }
}

fn said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr)
}

#[test]
fn the_mac_version_is_signed_and_everything_else_stays() {
    let world = World::new();
    let sums = world.read("files/SHA256SUMS");

    let output = world.sign();

    assert!(output.status.success(), "{}", said(&output));
    let archive = format!("files/{MAC}.tar.gz");
    let program = world.run("tar", &["-xzOf", &archive, &format!("{MAC}/cruisectl")]);
    assert_eq!(program, "the program signed");
    let license = world.run("tar", &["-xzOf", &archive, &format!("{MAC}/LICENSE")]);
    assert_eq!(license, "MIT");
    world.run(
        "sh",
        &["-c", "cd files && sha256sum --check --strict SHA256SUMS"],
    );
    let signed = world.read("files/SHA256SUMS");
    assert_eq!(signed.lines().count(), 2, "{signed}");
    let linux = sums
        .lines()
        .find(|line| line.ends_with(LINUX))
        .expect("a line");
    assert!(signed.contains(linux), "{signed}");
}

/// The keychain remembers by this name which program may read the tokens.
#[test]
fn the_name_in_the_signature_is_always_the_same() {
    let world = World::new();

    world.sign();

    let calls = world.read("calls");
    assert!(
        calls.contains("--identifier dev.cruisectl.cruisectl "),
        "{calls}"
    );
    assert!(calls.contains("--options runtime "), "{calls}");
    assert!(calls.contains("--timestamp "), "{calls}");
}

#[test]
fn a_program_that_apple_refuses_is_not_packed() {
    let world = World::new();
    let before = fs::read(world.path().join(format!("files/{MAC}.tar.gz"))).expect("a file");
    for answer in [
        r#"{"id": "made-up-id", "status": "Invalid"}"#,
        r#"{"id": "made-up-id", "status": "In Progress"}"#,
        "",
        "{}",
    ] {
        world.write("answer", answer);

        let output = world.sign();

        assert!(!output.status.success(), "{answer}");
        let after = fs::read(world.path().join(format!("files/{MAC}.tar.gz"))).expect("a file");
        assert!(before == after, "{answer}");
    }
    world.write("answer", r#"{"id": "made-up-id", "status": "Invalid"}"#);
    assert!(said(&world.sign()).contains("The signature is too old."));
}

#[test]
fn nothing_secret_is_shown_or_left_behind() {
    let world = World::new();
    for answer in [
        r#"{"id": "made-up-id", "status": "Accepted"}"#,
        r#"{"id": "made-up-id", "status": "Invalid"}"#,
    ] {
        world.write("answer", answer);

        let output = world.sign();

        let said = said(&output);
        assert!(
            !said.contains("made-up password") && !said.contains("made-up key"),
            "{said}"
        );
        let left = fs::read_dir(world.path().join("tmp"))
            .expect("a folder")
            .count();
        assert_eq!(left, 0, "{answer}");
        assert!(world.read("calls").contains("delete-keychain"), "{answer}");
    }
}

#[test]
fn a_missing_secret_is_named() {
    let world = World::new();
    for name in [
        "APPLE_CERTIFICATE",
        "APPLE_CERTIFICATE_PASSWORD",
        "APPLE_KEY",
        "APPLE_KEY_ID",
        "APPLE_KEY_ISSUER",
    ] {
        let output = world.sign_without(name);

        assert!(!output.status.success(), "{name}");
        assert!(
            said(&output).contains(&format!("{name} is missing")),
            "{}",
            said(&output)
        );
    }
    assert_eq!(world.read("calls"), "");
}

/// With two of them, nobody knows which one signs. The tool lists each one twice.
#[test]
fn only_one_certificate_may_be_in_the_file() {
    let world = World::new();
    let line = |start: &str| {
        let hash = start.repeat(20);
        format!("  1) {hash} \"Developer ID Application: Somebody\"\n").repeat(2)
    };
    world.write("identities", &line("0A"));
    assert!(world.sign().status.success());

    for identities in [String::new(), line("0A") + &line("0B")] {
        world.write("identities", &identities);

        let output = world.sign();

        assert!(!output.status.success(), "{identities}");
        assert!(said(&output).contains("exactly one"), "{}", said(&output));
    }
}

/// The archive comes from a job that runs the code of all libraries.
#[test]
fn an_archive_with_links_is_refused_before_a_secret_is_there() {
    for ln in [
        format!("ln -s {MAC}/NOTE key.p8"),
        format!("ln -s ../certificate.p12 {MAC}/LICENSES"),
        format!("ln {MAC}/LICENSE {MAC}/COPY"),
    ] {
        let world = World::new();
        world.run("sh", &["-c", &ln]);
        let is_beside = ln.ends_with("key.p8");
        world.pack(if is_beside { &["key.p8", MAC] } else { &[MAC] });

        let output = world.sign();

        assert!(!output.status.success(), "{ln}");
        assert!(said(&output).contains("unexpected"), "{}", said(&output));
        assert_eq!(world.read("calls"), "", "{ln}");
    }
}

#[test]
fn an_archive_with_other_files_is_refused() {
    let world = World::new();
    world.write("other", "");
    world.pack(&["other", MAC]);

    let output = world.sign();

    assert!(!output.status.success());
    assert!(said(&output).contains("unexpected"), "{}", said(&output));
}

/// Somebody may install it for all users.
#[test]
fn everybody_may_start_the_signed_program() {
    let world = World::new();

    assert!(world.sign().status.success());

    let list = world.run("tar", &["-tvzf", &format!("files/{MAC}.tar.gz")]);
    let rights = |name: &str| {
        let line = list.lines().find(|line| line.ends_with(name));
        line.expect("a line")[..10].to_owned()
    };
    assert_eq!(rights(&format!("{MAC}/")), "drwxr-xr-x", "{list}");
    assert_eq!(rights("/cruisectl"), "-rwxr-xr-x", "{list}");
    assert_eq!(rights("/LICENSE"), "-rw-r--r--", "{list}");
}
