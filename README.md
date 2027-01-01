<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-on-dark.svg">
    <img src="assets/logo-on-light.svg" alt="cruisectl" width="400">
  </picture>
</h1>

cruisectl is a terminal UI for issues, pull requests and coding agents.

![A look around the demo: what needs you, the board, the work of an agent, its changes, the pipelines and the agents](assets/demo.gif)

The recording and the pictures show the demo, which has made-up data.

cruisectl is in early development, so expect errors and changes.

## Features

### Issues

Move, rank and plan issues on a board and in a backlog. Write and edit them, comment, log time, and start and complete sprints. Every action works with the keyboard and with the mouse. You move around with the keys of Vim or with the arrow keys.

### Pull requests

Read the changes, write notes on lines, answer comments, and approve or merge. For each pull request, you see whose turn it is and what is still missing.

![The changes of a pull request, with resolved comments below the lines](assets/changes.png)

### Pipelines

Follow the runs of GitHub Actions, see why a job failed, start it again, and approve deployments.

![Runs of pipelines, with the reason why a job failed](assets/pipelines.png)

### Terminals

Run shells and coding agents side by side. They keep running in the background when you close cruisectl.

## Agent harness

You choose issues from your backlog, and agents work on them by themselves. The result is a pull request that was checked before your team sees it.

1. cruisectl checks whether an issue is clear enough, and asks you if something is missing.
2. An agent plans the change, writes the code and tests it. Several agents can work at once, each on its own branch and in its own folder.
3. cruisectl runs your test command itself and opens a draft pull request.
4. The pipelines run, and a second agent that didn't write the code reviews it. The first agent fixes what they find. After a few rounds, cruisectl asks you.
5. You check the result and decide whether it goes to your team. Agents never merge.

![The steps of an agent on an issue of the demo, with their time and cost](assets/agent.png)

Agents run in a sandbox. They can't read your SSH keys. They don't see your home folder either, apart from their work folder, their own login and the folders you allow. They reach only their own AI service and the servers you allow. Every issue has a limit for time, and one for cost, or for tokens if the agent doesn't tell its price. You can pause an agent, or take over its work by hand.

You can also [work with an agent in a terminal](docs/agent-in-a-terminal.md). Then you check, push and open the pull request yourself.

## Supported

- **Issues:** Jira Cloud, and [GitHub Issues in part](docs/github-issues.md), without agents
- **Pull requests and pipelines:** GitHub
- **Coding agents:** Antigravity CLI, Claude Code, Codex, GitHub Copilot CLI, OpenCode, and local models through OpenCode
- **Systems:** Linux, [Windows with WSL 2](docs/windows.md), and [macOS](docs/macos.md) with [some of the agents](docs/macos.md#agents)

What the first release needs is in the milestone [First release](https://github.com/cruisectl/cruisectl/milestone/1).

## Install

You need Linux, macOS or [Windows with WSL 2](docs/windows.md), Rust 1.89 or newer and a C compiler. On Linux and WSL 2, agents need the package `bubblewrap` in version 0.8 or newer. On macOS, [some of what agents do](docs/macos.md#agents) is missing.

```
cargo install --locked --git https://github.com/cruisectl/cruisectl
```

To try it with made-up data, without a login, run:

```
cruisectl --demo
```

With [Nix](https://nixos.org) on Linux, you can try it without installing it:

```
nix run github:cruisectl/cruisectl -- --demo
```

## Docs

- [Setup](docs/setup.md): connect Jira and GitHub
- [First steps](docs/first-steps.md): the demo, and how to find your way
- [Keys and commands](docs/keys.md)
- [Agents that work by themselves](docs/agents.md)
- [Data and access](docs/data-and-access.md): what is stored, what agents can reach and what is sent
- [All pages](docs/README.md)

## Contributing

See the [contributing guide](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). Report security problems [in private](SECURITY.md).

## License

[Apache 2.0](LICENSE)

cruisectl is an independent project. It is not affiliated with or endorsed by the makers of the services and agents named here. Their names are trademarks of their owners.
