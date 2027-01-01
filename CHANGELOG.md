# Changelog

All notable changes for people who use cruisectl. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), the versions follow [Semantic Versioning](https://semver.org/). Below 1.0, a change that breaks something raises the second number, such as from 0.2.1 to 0.3.0.

## Unreleased

## 0.1.2 - 2027-01-01

### Added

- Try one more update, to 0.1.2.

## 0.1.1 - 2027-01-01

### Added

- Try an update to 0.1.1.

## 0.1.0 - 2027-01-01

### Added

- Move, rank and plan issues of Jira Cloud on a board and in a backlog. Create, start and complete sprints, or use a Kanban board.
- Write and edit issues with your own editor and with templates, comment on them and log time. What Jira doesn't have yet is kept as a draft.
- Use issues on GitHub instead of Jira, also those of a Project, but without agents. [What else doesn't work](docs/github-issues.md#what-doesnt-work) has a list of its own.
- Take back a move or an edit of an issue with `u`. `:log` lists your latest actions.
- See for each pull request on GitHub whose turn it is and what is missing, and with `W` why an issue is stuck.
- Read the changes of a pull request, write notes on lines, send a review, and answer and resolve comments.
- Open pull requests, send them to your team and merge them.
- Follow the runs of GitHub Actions, and see why a job failed. Start, repeat and cancel runs, and approve deployments.
- Run shells side by side in panes and tabs. They keep running when you close cruisectl.
- Hand an issue to an agent that works by itself. It plans and builds the change, cruisectl runs your tests and opens a draft pull request, and a second agent reviews it. Agents never merge. Several can work at once, each on its own branch and in its own folder.
- See for each acceptance criterion what shows that it is met. Before a push, cruisectl looks for weakened tests and other checks, and asks you if it finds any.
- Follow the steps of an agent with their time and cost. Pause it, tell it what to change, or take over its work by hand.
- Let an agent start your app and try each criterion in it.
- Work on an issue together with an agent in a terminal.
- Use Antigravity CLI, Claude Code, Codex, GitHub Copilot CLI or OpenCode as agents. OpenCode can also use a model on your own computer. GitHub Copilot CLI only works by itself, not in a terminal.
- Agents run in a sandbox. They can't read your home folder, apart from folders you allow, and reach only their own AI service and the servers you allow. If they work by themselves, each issue has a limit for time, and one for cost or tokens.
- See with `:repos` what your repos lack before agents work in them.
- Let an AI write an issue, improve it, or check whether it is ready to start.
- Let an AI look at a pull request before you review it, suggest how to split it, prepare answers to comments, and suggest rules for a repo.
- Make a report of what was done on each day of a sprint, and slides for a demo.
- Use the keyboard, with the keys of Vim or the arrow keys, or the mouse. `Space` searches everything you can do, and you can choose your own keys.
- Get notifications when an agent or a colleague needs you, or when a pipeline fails.
- Connect Jira, GitHub, your repos and your agents with `cruisectl setup`. The tokens that you give cruisectl for Jira and GitHub are kept in the keyring of your system.
- Try it with made-up data and without a login: `cruisectl --demo`.
- Make a report about a problem with `cruisectl bug-report`. Nothing is sent by itself.
- Runs on Linux, on Windows with WSL 2, and on macOS, where [only Claude Code](docs/macos.md#agents) works as an agent.
- Install cruisectl with one command, without Rust, and update it with the same one. There are ready programs for Linux and for Macs with Apple silicon.
