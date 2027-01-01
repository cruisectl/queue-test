//! `scripts/install.sh` with a made-up release in a folder and a made-up `curl`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

use tempfile::TempDir;

const SCRIPT: &str = include_str!("../scripts/install.sh");
const SYSTEMS: [(&str, &str, &str); 4] = [
    ("Linux", "x86_64", "x86_64-unknown-linux-gnu"),
    ("Linux", "aarch64", "aarch64-unknown-linux-gnu"),
    ("Linux", "arm64", "aarch64-unknown-linux-gnu"),
    ("Darwin", "arm64", "aarch64-apple-darwin"),
];

/// Takes the files from the folder `release`, and writes down what was asked for.
const CURL: &str = r#"#!/bin/sh
for word in "$@"; do
    case $word in https://*) url=$word ;; esac
    last=$word
done
echo "$url" >> "$HOME/asked"
cp "$HOME/../release/${url##*/}" "$last" 2>/dev/null || { echo "curl: 404" >&2; exit 22; }
"#;

struct World {
    all: TempDir,
}

impl World {
    /// A release for all systems, and a computer with this one.
    fn new(system: &str, machine: &str) -> Self {
        let world = Self {
            all: TempDir::new().expect("temp dir"),
        };
        for folder in ["home", "tools", "release"] {
            fs::create_dir_all(world.path(folder)).expect("a folder");
        }
        world.program("tools/curl", CURL);
        world.computer(system, machine);
        world.release("0.1.0", "");
        world
    }

    fn linux() -> Self {
        Self::new("Linux", "x86_64")
    }

    fn path(&self, name: &str) -> PathBuf {
        self.all.path().join(name)
    }

    fn program(&self, name: &str, text: &str) {
        let path = self.path(name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        fs::write(&path, text).expect("a program");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("its rights");
    }

    fn computer(&self, system: &str, machine: &str) {
        let text = format!(
            "#!/bin/sh\n[ \"$1\" = -s ] && echo {system}\n[ \"$1\" = -m ] && echo {machine}\nexit 0\n"
        );
        self.program("tools/uname", &text);
    }

    /// The program of each system says its version and its system, or does something else first.
    fn release(&self, version: &str, first: &str) {
        let mut sums = String::new();
        for target in [
            "x86_64-unknown-linux-gnu",
            "aarch64-unknown-linux-gnu",
            "aarch64-apple-darwin",
        ] {
            let folder = format!("cruisectl-{target}");
            let said = format!("#!/bin/sh\n{first}\necho cruisectl {version} for {target}\n");
            self.program(&format!("{folder}/cruisectl"), &said);
            let archive = self.path(&format!("release/{folder}.tar.gz"));
            let archive = archive.to_str().expect("a path");
            self.run("tar", &["-C", "..", "-czf", archive, &folder]);
            sums += &self
                .run("sha256sum", &[archive])
                .replace(archive, &format!("{folder}.tar.gz"));
        }
        fs::write(self.path("release/SHA256SUMS"), sums).expect("the checksums");
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        let usual = std::env::var("PATH").expect("a path");
        command
            .current_dir(self.path("home"))
            .env_clear()
            .env("PATH", format!("{}:{usual}", self.path("tools").display()))
            .env("HOME", self.path("home"))
            .env("TMPDIR", self.all.path());
        command
    }

    fn run(&self, program: &str, args: &[&str]) -> String {
        let output = self
            .command(program)
            .args(args)
            .output()
            .expect("should run");
        assert!(output.status.success(), "{program} {args:?}: {output:?}");
        String::from_utf8(output.stdout).expect("text")
    }

    fn install_with(&self, more: &[(&str, &str)]) -> Output {
        let mut command = self.command("sh");
        command.args(["-c", SCRIPT]).envs(more.iter().copied());
        let output = command.output().expect("should run");
        let mut left: Vec<_> = fs::read_dir(self.all.path())
            .expect("the folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .into_string()
                    .expect("text")
            })
            .filter(|name| !name.starts_with("cruisectl-"))
            .collect();
        left.sort();
        assert_eq!(left, ["home", "release", "tools"]);
        output
    }

    fn installs(&self) -> String {
        let output = self.install_with(&[]);
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).expect("text")
    }

    /// The reason why nothing was installed.
    fn refuses(&self) -> String {
        let output = self.install_with(&[]);
        assert!(!output.status.success(), "{output:?}");
        String::from_utf8(output.stderr).expect("text")
    }

    fn installed(&self) -> String {
        let program = self.path("home/.local/bin/cruisectl");
        self.run(program.to_str().expect("a path"), &["--version"])
    }

    fn has_program(&self) -> bool {
        self.path("home/.local/bin/cruisectl").exists()
    }
}

#[test]
fn each_system_gets_its_program() {
    for (system, machine, target) in SYSTEMS {
        let world = World::new(system, machine);

        let said = world.installs();

        assert!(said.contains("cruisectl 0.1.0"), "{said}");
        assert!(said.contains("cruisectl --demo"), "{said}");
        assert_eq!(world.installed(), format!("cruisectl 0.1.0 for {target}\n"));
        let asked = fs::read_to_string(world.path("home/asked")).expect("the questions");
        let from = "https://github.com/cruisectl/cruisectl/releases/latest/download";
        let archive = format!("{from}/cruisectl-{target}.tar.gz\n{from}/SHA256SUMS\n");
        assert_eq!(asked, archive);
    }
}

#[test]
fn another_system_hears_how_to_build_it() {
    for (system, machine) in [
        ("Darwin", "x86_64"),
        ("Linux", "riscv64"),
        ("FreeBSD", "amd64"),
    ] {
        let world = World::new(system, machine);

        let reason = world.refuses();

        assert!(reason.contains(&format!("{system} {machine}")), "{reason}");
        assert!(
            reason.contains("cargo install --locked --git https://github.com/cruisectl/cruisectl"),
            "{reason}"
        );
        assert!(!world.has_program());
    }
}

#[test]
fn an_update_takes_the_place_of_the_version_before() {
    let world = World::linux();
    world.installs();
    world.release("0.2.0", "");

    let said = world.installs();

    assert_eq!(
        world.installed(),
        "cruisectl 0.2.0 for x86_64-unknown-linux-gnu\n"
    );
    assert!(said.contains("cruisectl stop"), "{said}");
    let folder = fs::read_dir(world.path("home/.local/bin")).expect("the folder");
    assert_eq!(folder.count(), 1);
}

#[test]
fn a_program_that_differs_from_its_checksum_is_not_installed() {
    let world = World::linux();
    world.installs();
    let sums = world.path("release/SHA256SUMS");
    let good = fs::read_to_string(&sums).expect("the checksums");
    world.release("0.2.0", "");
    let without = good.replace("x86_64-unknown-linux-gnu", "other");

    for text in [&good, &without, ""] {
        fs::write(&sums, text).expect("the checksums");

        let reason = world.refuses();

        assert!(reason.contains("checksum"), "{reason}");
        assert_eq!(
            world.installed(),
            "cruisectl 0.1.0 for x86_64-unknown-linux-gnu\n"
        );
    }
}

#[test]
fn a_failed_download_changes_nothing() {
    for missing in ["SHA256SUMS", "cruisectl-x86_64-unknown-linux-gnu.tar.gz"] {
        let world = World::linux();
        fs::remove_file(world.path("release").join(missing)).expect("the file");

        let reason = world.refuses();

        assert!(reason.contains(missing), "{reason}");
        assert!(!world.has_program());
    }
}

#[test]
fn a_program_that_does_not_start_here_is_not_installed() {
    let world = World::linux();
    world.installs();
    world.release(
        "0.2.0",
        "echo \"libc.so.6: version GLIBC_2.36 not found\" >&2; exit 1",
    );

    let reason = world.refuses();

    assert!(reason.contains("GLIBC_2.36 not found"), "{reason}");
    assert!(reason.contains("cargo install --locked"), "{reason}");
    assert_eq!(
        world.installed(),
        "cruisectl 0.1.0 for x86_64-unknown-linux-gnu\n"
    );
}

#[test]
fn a_version_and_a_folder_can_be_chosen() {
    let world = World::linux();
    let folder = world.path("home/my programs");
    let folder = folder.to_str().expect("a path");

    let output =
        world.install_with(&[("CRUISECTL_VERSION", "0.1.0"), ("CRUISECTL_FOLDER", folder)]);

    assert!(output.status.success(), "{output:?}");
    assert!(world.path("home/my programs/cruisectl").exists());
    assert!(!world.has_program());
    let asked = fs::read_to_string(world.path("home/asked")).expect("the questions");
    let from = "https://github.com/cruisectl/cruisectl/releases/download/v0.1.0/";
    assert!(asked.lines().all(|line| line.starts_with(from)), "{asked}");
}

#[test]
fn it_says_what_the_shell_does_not_find() {
    let world = World::linux();
    let bin = world.path("home/.local/bin").display().to_string();

    let said = world.installs();
    assert!(
        said.contains(&format!("export PATH=\"{bin}:$PATH\"")),
        "{said}"
    );

    let path = |first: &str| {
        format!(
            "{first}:{}",
            world
                .command("sh")
                .get_envs()
                .find_map(|(name, value)| (name == "PATH").then_some(value?.to_str()?))
                .expect("a path")
        )
    };
    let output = world.install_with(&[("PATH", &path(&bin))]);
    let said = String::from_utf8(output.stdout).expect("text");
    assert!(!said.contains("PATH"), "{said}");

    world.program("tools/cruisectl", "#!/bin/sh\n");
    let said = world.installs();
    let other = world.path("tools/cruisectl").display().to_string();
    assert!(said.contains(&other), "{said}");
}

#[test]
fn a_full_disk_leaves_nothing_behind() {
    let world = World::linux();
    world.program(
        "tools/cp",
        r#"#!/bin/sh
case $2 in */.cruisectl-*) echo part >"$2"; echo "No space left on device" >&2; exit 1 ;; esac
exec /bin/cp "$@"
"#,
    );

    let output = world.install_with(&[]);

    assert!(!output.status.success());
    let folder = world.path("home/.local/bin");
    let left = fs::read_dir(folder).expect("the folder").count();
    assert_eq!(left, 0);
}
