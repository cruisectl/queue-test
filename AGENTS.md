# Guide for coding agents

## Commands

```
cargo run -- --demo          # try it, without an account
cargo run -- stop --demo     # end the engine of the demo
cargo nextest run <name>     # run some tests
just lint                    # run Clippy
cargo fmt                    # format the code
just check                   # every gate, before you finish
```

Branch names, PR titles and the other gates are in [CONTRIBUTING.md](CONTRIBUTING.md).

## How it fits together

One program, two processes. The engine in the background owns all state and talks to Jira. The UI only draws and sends actions, so closing it stops nothing. [docs/architecture.md](docs/architecture.md) follows one action through the code, and has the layers and a list of words.

Each crate has its files in a folder of its own, and uses only those below it:

| Crate | Folder | What is in it |
|---|---|---|
| `cruisectl` | `src` | The program: its commands and the engine |
| `cruisectl-window` | `crates/window` | The UI |
| `cruisectl-demo` | `crates/demo` | The made-up sprint of `--demo` |
| `cruisectl-services` | `crates/services` | Jira, GitHub and the database |
| `cruisectl-agents` | `crates/agents` | The agents, and questions to an AI |
| `cruisectl-git` | `crates/git` | Git |
| `cruisectl-base` | `crates/base` | What all of these stand on, such as settings, tokens, files and programs in terminals |
| `cruisectl-domain` | `crates/domain` | Types and rules |
| `cruisectl-weakened` | `crates/weakened` | The check for weakened tests, used as `domain::weakened` |

| Part | What it does |
|---|---|
| `src/cli.rs`, `src/commands` | Arguments. What each command does, such as `login` |
| `src/engine` | Syncs, applies actions and undoes them |
| `src/problem` | The report about a problem, without anything of the user |
| `crates/window/src/ui` | Screens, keys and mouse |
| `crates/base/src/protocol` | Messages between the UI and the engine |
| `crates/base/src/running_engine` | What others know about a running engine: its lock, its socket and the end of its log |
| `crates/services/src/store` | The database: a cache and the action log |
| `crates/base/src/story_draft` | Templates, and drafts of new stories, changes of stories, comments and logged time, on disk until Jira has them |
| `crates/base/src/ports` | What we need from Jira, GitHub and agents, as traits |
| `crates/services/src/jira`, `crates/services/src/github` | The services behind these traits |
| `crates/base/src/adf` | The format of long texts in Jira, from and to Markdown |
| `crates/base/src/http` | What the clients of Jira and GitHub share |
| `crates/git/src/git` | A branch and a work folder for each story |
| `crates/agents/src/agent` | Lets a coding agent do one step of a story by itself, in the sandbox |
| `crates/agents/src/ai` | Asks an AI program for one answer, such as a draft of a story |
| `crates/agents/src/ready`, `crates/agents/src/replies` | What the AI is asked about a story, and about comments of colleagues |
| `crates/base/src/pty`, `crates/base/src/terminal` | Programs in terminals, and their screens |
| `crates/base/src/config` | The settings file and the setup |
| `crates/base/src/secrets.rs` | Tokens |
| `crates/demo/src/demo` | The made-up sprint of `--demo` |
| `crates/base/src/crash.rs` | The last crash of the window, kept for the report |
| `crates/base/src/paths.rs`, `crates/base/src/files.rs` | Profiles and their folders. Files that only the user can read |
| `crates/base/src/family.rs`, `crates/base/src/blocking.rs` | Processes that a program started. Calls that may hang |
| `crates/base/src/pandoc.rs` | Makes a PowerPoint file of the slides for a demo |
| `crates/base/src/clock.rs`, `crates/base/src/host_names.rs`, `crates/base/src/service.rs` | Time that passed. Host names, and which addresses belong to the internet. What cruisectl logs in to |
| `crates/domain/src/domain` | Types and rules. No I/O, no clock |
| `scripts/licenses.sh` | Lists the licenses of the libraries that are in the program |
| `scripts/release.sh` | Opens the pull request of a release |
| `scripts/release-version.sh`, `scripts/release-notes.sh` | Which version a commit publishes, and the text on its page |
| `scripts/package.sh`, `scripts/sign.sh`, `scripts/try-release.sh` | Pack the program for one system, sign it for macOS, and try it as somebody new would |
| `scripts/install.sh` | Installs a published version, or updates to it |
| `crates/weakened` | Notices when a change weakens the tests or checks |
| `crates/domain/src/clean.rs`, `crates/domain/src/columns.rs` | Text from outside, made safe for the terminal. The width of a text |

## Rules

- Text from Jira, GitHub, Git or an agent is untrusted. Pass it through `crates/domain/src/clean.rs` before it reaches the terminal, and never run it.
- A token never gets into a file, a log, an error or `Debug`. See `crates/base/src/secrets.rs`.
- Before a change in Jira, check that nobody else changed the same thing. If that isn't clear, change nothing and say so.
- Never show something we couldn't read as empty or as fine.
- Every action works with a key and with the mouse.
- Messages for users are short, plain and say what to do next.
- If users notice your change, add a file to `changelog/`. [CONTRIBUTING.md](CONTRIBUTING.md#changelog) says how, and when none is needed.
- The name of a new type says whose it is: `BranchPlace`, not one more `Place`.
- `App` and `State` get no new loose fields. Put what belongs together into a type of its own.
- What is new in the window is no new `impl App`, but a type like `Sprints` in `crates/window/src/ui/app/sprints.rs`. `tests/app_size.rs` stops `App` from growing.

## Easy to get wrong

- The engine keeps running after the UI closes. Stop it before you try a new build.
- If a message between the UI and the engine changes, a test shows the new `crates/base/src/protocol/sample.json`. `PROTOCOL` comes from that file, so there is no number to raise. If a message keeps its shape but means something else, no test notices: add a line to `new_meanings` in the test and in the sample.
- What other crates use has to be `pub`, and sample data for the tests of other crates needs `#[cfg(any(test, feature = "testing"))]`.
- Never change an existing migration, add a new one. Old entries of the action log must stay readable.
- Keys are in `crates/window/src/ui/actions.rs`, and a test compares `docs/keys.md` and `docs/terminals.md` with them.
- The README stays short. Details for users go into `docs/`, without notes that go out of date, such as "this is new" or "only tried on". The rules are in [CONTRIBUTING.md](CONTRIBUTING.md#documentation).
- The ruleset on `main` knows the CI jobs by name. Don't rename them, and add a new one to the `needs` of Quality gate.
- After changes to committing, merging or undoing in `crates/git/src/git`, run `just crashes`. The usual tests only crash at some of the steps.
- Without bubblewrap, the tests for agents are skipped, not failed. `just sandbox` tells you whether it works.

## Tests

- Write the test first and see it fail. Its name says what happens: `a_change_happens_only_once`.
- Tests never talk to the real Jira or GitHub, never start a real AI program, and never touch the user's settings, keyring or running engine.
- Screens have snapshots. Look at every changed one before you accept it with `cargo insta review`.
- Don't weaken a test or silence a lint to get a green check.

## Leave out

- Plans, notes and reports about your work
- Comments that tell what changed. Say why the code is as it is.
- Real names, email addresses, company data and private paths, also in test data
