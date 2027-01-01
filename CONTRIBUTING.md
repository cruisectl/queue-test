# Contributing

Thank you for helping. Please open an issue before you start on a larger change. You usually hear something within a week.

By taking part you agree to the [code of conduct](CODE_OF_CONDUCT.md). Please report security problems [in private](SECURITY.md).

## What is welcome

- Errors: in the program, in a text on the screen or in these pages. A small fix can come as a PR right away.
- Terminals and Linux distributions where something looks wrong or doesn't work
- What the [first release](https://github.com/cruisectl/cruisectl/milestone/1) needs. Write in its issue before you start.

Not planned: a hosted service, a web interface, agents that merge by themselves, and any reporting about how you use cruisectl.

To report an error, run `cruisectl bug-report`, or `cargo run -- bug-report` if you only have the code. It shows you the whole report first, and nothing is sent by itself.

## Your first test

1. Install Git, [rustup](https://rustup.rs) and a C compiler. The tests for agents also need bubblewrap and Perl, and are skipped without them.

   | System | Command |
   |---|---|
   | Arch Linux | `sudo pacman -S --needed git base-devel rustup bubblewrap perl` |
   | Debian 13, Ubuntu 24.04 or newer | `sudo apt install git build-essential rustup bubblewrap perl` |
   | Fedora | `sudo dnf install git gcc rustup bubblewrap perl`, then `rustup-init` and a new terminal |

   With [Nix](https://nixos.org) and its flakes turned on, Git is enough: in step 2, run `nix develop` in the folder `cruisectl` before you use `cargo`.

2. Get the code and look at the demo, which has made-up data and needs no account. The first build takes some minutes. rustup installs the Rust version of this repository by itself.

   ```
   git clone https://github.com/cruisectl/cruisectl.git
   cd cruisectl
   cargo run -- --demo
   ```

   Type `:q` and press Enter to close it. Its engine goes on in the background, so stop it before you try a change of yours:

   ```
   cargo run -- stop --demo
   ```

3. Run one test by its name. It belongs to a small part of the program, so its build takes less than a minute:

   ```
   cargo test --lib -p cruisectl-weakened a_removed_assertion_is_a_finding
   ```

4. Find the test in `crates/weakened/src/tests.rs`, change its `Some(2)` to `Some(3)` and run it again. It fails and shows both values. Change it back, and you are ready for a change of your own.

## Your own change

New behavior needs a test. Write it first, see it fail, and then change the code. To run a test, take the command for its place, with its name or a part of it at the end:

| The test is in | Command | Memory for the first build |
|---|---|---|
| `crates/domain/src` | `cargo test --lib -p cruisectl-domain <name>` | 3 GB |
| `src` | `cargo test --lib -p cruisectl <name>` | 8 GB |
| `crates/window/src` | `cargo test --lib -p cruisectl-window <name>` | 4 GB |
| `crates/demo/src` | `cargo test --lib -p cruisectl-demo <name>` | 3 GB |
| `crates/services/src` | `cargo test --lib -p cruisectl-services <name>` | 4 GB |
| `crates/agents/src` | `cargo test --lib -p cruisectl-agents <name>` | 3 GB |
| `crates/git/src` | `cargo test --lib -p cruisectl-git <name>` | 3 GB |
| `crates/base/src` | `cargo test --lib -p cruisectl-base <name>` | 3 GB |
| `crates/window/tests`, as most tests of the screens | `cargo test --test ui -p cruisectl-window <name>` | 5 GB |

If it says `0 passed`, no test in that place has this name. On four cores, none of the first builds takes much longer than six minutes. With `CARGO_INCREMENTAL=0` in front of `cargo test`, and `-j 1 --config profile.dev.package.cruisectl.debug=0` behind it, the one for `src` needs about 6 GB: then it leaves out debug information, and compiles one thing at a time. If your computer has less memory, let GitHub run the tests in your fork: open **Actions** there, allow it, choose **CI**, and then **Run workflow** with your branch.

To send your change, [fork](https://github.com/cruisectl/cruisectl/fork) the repository, push a branch to your fork and open a draft PR from there. GitHub then checks it, but [without the tests](#quality-gates). For your first PR, one of us may have to allow that first.

## Where a change goes

| What you want to change | Where | Good to know |
|---|---|---|
| A text or the layout of a screen | Search for the words with `git grep`. Screens are in `crates/window/src/ui/screens`, forms in `crates/window/src/ui/forms`, messages, questions and hints in `crates/window/src/ui/app`, and what the engine says in `src/engine` | The tests compare the screens with pictures made of text, most of them in `crates/window/tests/ui/snapshots`. Look at each new one with `cargo insta review`, after `cargo install --locked cargo-insta` |
| A color or a sign | `crates/window/src/ui/theme.rs`, `crates/window/src/ui/signs.rs` | A word near it has to say the same |
| A setting | `crates/base/src/config` | Describe it in `docs/`, on the page of what it changes. `src/problem/settings.rs` decides what a report about a problem says of it |
| The reason that is shown for a failed job | `crates/services/src/github/first_error.rs`, `crates/services/src/github/failed_names.rs` | If the reason isn't clear, show none |
| The stories of the demo | `crates/demo/src/demo/data` | Only made-up names |
| A key, or something new from Jira or GitHub | [Where to look first](docs/architecture.md#where-to-look-first) | |

[How the code fits together](docs/architecture.md) follows one action through the program and explains its words. [AGENTS.md](AGENTS.md) lists the folders and the rules, which hold for people too.

## Quality gates

Install [just](https://just.systems) and run these before you open a PR:

```
just check
just coverage
```

With Nix, `nix develop` opens a shell that has all the tools for this.

`just check` covers the format, Clippy, the oldest supported Rust version, tests, dependencies, spelling and secrets. If a tool is missing, it tells you how to install it. `just coverage` runs the tests again and fails if they reach less than 90 % of the lines. `just` lists the single checks, such as `just lint`. `just unused` is no check: it lists code that the program can't reach.

`cargo fmt` corrects the format.

The tests for agents run in a sandbox. They need Linux, bubblewrap 0.8 or newer, and Perl, and are skipped where the sandbox doesn't work. `just sandbox` tells you whether it does.

GitHub runs the same recipes. It also makes a release build, checks the workflows and scans the code with CodeQL.

A pull request doesn't run the tests. They run in the merge queue, together with the changes that are ahead, while GitHub measures the coverage. If one fails, your pull request leaves the queue and stays open. So run them yourself before. On `main` they run again without the measuring.

## AI tools

Use them if you like. Read, understand and test every line before you open the PR: you are responsible for it.

## Documentation

- Describe what cruisectl does, so that the text stays true until the code changes. Leave out that something is new, what is coming and how often something was tried.
- Only the README says how mature cruisectl is, and only the [milestones](https://github.com/cruisectl/cruisectl/milestones) say what is planned.
- Say how it is, and leave it to users what they make of it.
- Name a limit where users meet it, and change it together with the code.
- The README stays short. Details go into `docs/`.
- Begin a page with what it is for. Then comes the usual way, and after it the special cases, under headings of their own.
- A paragraph has at most five sentences. A test refuses one with more than 100 words.
- Leave out what the program says on the screen anyway, but keep every limit that matters for safety.

## Changelog

The [changelog](CHANGELOG.md) tells users what a new version changes for them. If they notice your change, add a file to the folder `changelog/`, such as `changelog/filter-runs.added.md`:

```
Filter the runs of pipelines by person, such as `/@lena`.
```

- **The name** says what the change is about, as in the name of a branch, and then its kind: `added`, `changed`, `removed`, `fixed` or `security`. Two changes need two files.
- **The text** is one line with one or two sentences. Say what users can do or see now, or what went wrong before. If they have to do something after the update, say what.
- **Leave out** how the code does it, people, and the keys of issues that others can't read.

You need no file if users don't notice the change, as with most refactorings, tests, docs and updates of libraries, or if you repair something that no release has yet.

Don't add lines to `CHANGELOG.md` yourself, because two PRs that do so get in each other's way. The files move there with the next release. But if your change makes a line wrong that isn't released yet, correct it where it is.

## Releases

Maintainers prepare a release with the new version. They need the [GitHub CLI](https://cli.github.com), logged in:

```
just release 0.2.0
```

This takes the newest `main`, sets the version, moves the files of `changelog/` into `CHANGELOG.md` and opens a PR with both. It leaves your own folder as it is, and publishes nothing. Read the changelog in the PR and correct it there. The PR also names the changes that may lack a line. To see all of it first, add `--dry-run`.

The command refuses a version that is too small for a [breaking change](CHANGELOG.md), which it knows by the `!` in the title of a PR. It refuses 1.0.0 too, unless you add `--stable`.

Merging the PR starts [the workflow of a release](.github/workflows/release.yml):

1. It builds the program for each system, runs the tests for the sandbox of macOS, and installs the result on fresh systems.
2. It waits for a maintainer, who approves it on the page of the run.
3. It signs the Mac version, lets Apple check it and installs that on a fresh Mac.
4. It publishes everything, with a proof of where the files come from.

If another change with a file in `changelog/` gets in before the release, the first step refuses it. Then open a PR that moves the line of that file below the version in `CHANGELOG.md` and deletes the file. Merging it starts the workflow again.

If a step fails, nothing is published. If the reason was outside, run the failed jobs again. If it was in the code, take the heading of the version out of `CHANGELOG.md`, repair the fault and prepare the version again.

To try the workflow without publishing, start it by hand in the Actions tab. To try only the program on your computer:

```
scripts/package.sh x86_64-unknown-linux-gnu
scripts/try-release.sh target/release-files
```

## Branches

`<type>/<short-description>`, with lowercase letters, digits and hyphens only:

```
feat/sprint-board
fix/login-crash
```

GitHub rejects other branch names in this repository. In your fork you can name branches as you like.

## Pull requests

PRs are squash-merged and the title becomes the commit message on `main`, so it has to follow [Conventional Commits](https://www.conventionalcommits.org/):

```
feat(board): add sprint view
fix: handle an empty backlog
feat(config)!: rename the config file
```

- Types: `feat`, `fix`, `chore`, `docs`, `refactor`, `test`, `ci`, `build`, `perf`, `style`, `revert`
- The scope is optional; `!` marks a breaking change
- The subject starts with a lowercase letter; only updates of dependencies, `build(deps): Bump ...`, may differ

Keep a PR to one change, and fill in the template. Open it as a draft while you are still working on it.

If a PR changes more than about 1,000 lines, not counting tests and generated files, split it where each part works by itself. If you move or rename a lot of code, do it in a PR of its own, so that other changes don't get lost in it. If a split would make it harder to follow, say why in the description.

`main` only changes through pull requests with passing checks and resolved comments.

## License

cruisectl is licensed under [Apache 2.0](LICENSE). Contributions are too, unless you clearly say otherwise.
