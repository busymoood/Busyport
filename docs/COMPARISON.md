# Busyport and other Docker-based Neovim IDEs

**Scope:** Busyport [v2.0.0](https://github.com/busymoood/Busyport/releases/tag/v2.0.0) and 20 alternatives, reviewed on 19 December 2026.

Busyport is a good fit for developers who want a consistent terminal workspace
for coding, Git, AI-assisted tasks and Markdown notes. **Squarebox is its closest
general-purpose peer.** Squarebox makes it easy to select several SDKs and tools.
Busyport gives Neovim a central role and offers dedicated workflows through one
host command, `busygo`.

The clearest opportunity for Busyport is to make switching languages as reliable
as switching workspaces. A developer should be able to open a Python API and a
TypeScript frontend side by side, use the right tools in each, and keep the same
shortcuts, Git workflow and terminal layout.

## Choose by workflow

| If your priority is… | Start with | Why |
| --- | --- | --- |
| A consistent terminal IDE for code, Git, AI and notes | [Busyport](https://github.com/busymoood/Busyport/tree/v2.0.0) | Standard, Rust and Notes workflows behind one CLI. |
| Several selectable SDKs and AI assistants | [Squarebox](https://github.com/SquareWaveSystems/squarebox) | Pick SDKs, editors, terminal tools and assistants during setup. |
| Comparing Neovim distributions or accessing Neovim in a browser | [Lanjelin/nvim-docker](https://github.com/Lanjelin/nvim-docker) | Multiple editor distributions and terminal or browser access. |
| A ready-made Go development and debugging workflow | [dev2choiz/nvim-in-docker](https://hub.docker.com/r/dev2choiz/nvim-in-docker) | Documents Go tooling, LSP, DAP and a substantial terminal toolkit. |
| Bringing an established Neovim configuration to another container | [remote-nvim.nvim](https://github.com/amitds1997/remote-nvim.nvim) | Can attach to a running Docker container and sync a local configuration. |

## The closest alternatives

Each column describes the documented workflow. A selectable tool may require
an extra installation step. An SDK alone does not establish that completion,
formatting, tests or debugging work out of the box.

| Capability | Busyport v2.0.0 | Squarebox | dev2choiz/nvim-in-docker | Lanjelin/nvim-docker |
| --- | --- | --- | --- | --- |
| First session | Install BusyGo, choose a workspace, start and open a shell | Install the box and select tools at first login | Run the preconfigured image with the project mounted | Run the image and choose an editor setup |
| Neovim | Curated LazyVim setup | Optional Neovim with optional LazyVim starter | Configured Neovim with LSP, DAP and Treesitter | Choice including LazyVim, AstroNvim and NvChad |
| Language coverage | General IDE plus dedicated Rust image with rust-analyzer, Clippy and rustfmt | Selectable Node.js, Python, Go, .NET and Rust SDKs | Go workflow and Node.js included | Depends on editor setup and installed tools |
| Terminal and Git | Zsh, tmux, Lazygit | Selectable multiplexers and Git tools including tmux and Lazygit | Zsh, tmux, Lazygit, Yazi, LazyDocker and LazySQL | Editor access is the main documented workflow |
| AI | OpenCode, Codex CLI and reusable AI actions | Multiple assistants including Claude Code, Codex and OpenCode | No comparable bundle identified in the image description | Depends on the chosen configuration |
| Notes | Dedicated Markdown and Obsidian-oriented profile | Editor-dependent | Editor-dependent | Editor-dependent |
| Persistence | Profile-specific Docker volumes and host workspace | Named home volume and host workspace | Check mounts before replacing the container | Mount the configuration directory for persistence |
| Lifecycle | BusyGo manages start, stop, update, switch, recreate and uninstall | Helper commands, persistent home and package reconciliation | Docker image workflow | Docker image workflow |

Sources: [Busyport release notes](https://github.com/busymoood/Busyport/blob/v2.0.0/CHANGELOG.md),
[CLI help](https://github.com/busymoood/Busyport/blob/v2.0.0/cli/src/help.txt),
[profiles](https://github.com/busymoood/Busyport/blob/v2.0.0/cli/src/profile.rs),
[replacement logic](https://github.com/busymoood/Busyport/blob/v2.0.0/cli/src/replace.rs),
[Squarebox setup](https://github.com/SquareWaveSystems/squarebox#readme),
[dev2choiz image](https://hub.docker.com/r/dev2choiz/nvim-in-docker) and
[Lanjelin setup](https://github.com/Lanjelin/nvim-docker#readme).

## Landscape: 20 alternatives

### 12 Docker images and terminal environments

The first four are the most useful references for product design. The remaining
images illustrate narrower choices such as preloading plugins, managing file
ownership or specializing in a language. Inclusion is not a maintenance endorsement.

| Project | Documented focus | What Busyport can learn |
| --- | --- | --- |
| [Squarebox](https://github.com/SquareWaveSystems/squarebox) | Configurable terminal environment, SDKs, AI tools and persistent state | Let users choose capabilities at first launch and restore them after an update. |
| [dev2choiz/nvim-in-docker](https://hub.docker.com/r/dev2choiz/nvim-in-docker) | Go, Neovim debugging and terminal tools | Demonstrate a complete edit, test and debug cycle. |
| [Lanjelin/nvim-docker](https://github.com/Lanjelin/nvim-docker) | Multiple Neovim distributions and browser access via ttyd | Separate editor choice from the container lifecycle if users request it. |
| [thomazmoura/dev-environment](https://github.com/thomazmoura/dev-environment) | Personal Neovim environment, tmux project switching and derived development images | Make project switching fast while keeping heavier dependencies optional. |
| [okovalov/my-neovim](https://hub.docker.com/r/okovalov/my-neovim) | LazyVim with custom keymaps and plugins | Publish the differences from upstream LazyVim. |
| [serh/nvim](https://hub.docker.com/r/serh/nvim) | Alpine, LazyVim and host file permissions | Test file ownership on Linux bind mounts. |
| [lenoxo/nvimdocker](https://hub.docker.com/r/lenoxo/nvimdocker) | Alpine with plugins and cache included | Measure the first-launch benefit of preloading plugins. |
| [AnatoleLucet/docker-neovim](https://github.com/AnatoleLucet/docker-neovim) | Neovim image with a nightly option | Keep preview builds distinct from stable releases. |
| [beezu/neovim](https://hub.docker.com/r/beezu/neovim) | Opens a mounted project in a file explorer | Offer a direct path from the current directory to the editor. |
| [vagmi/nvim-base](https://hub.docker.com/r/vagmi/nvim-base) | Base configuration with Treesitter and LSP | Define the minimum editor features shared by every coding profile. |
| [travisdart/nvchad-neovim](https://hub.docker.com/r/travisdart/nvchad-neovim) | Python IDE based on NvChad | Provide a working sample project per supported language. |
| [0x07cb/neovim-ide](https://hub.docker.com/r/0x07cb/neovim-ide) | Customizable LazyVim image | Document a supported user override directory. |

### 4 ways to build the editor

These projects can run inside a Docker image. They address editor configuration,
while image updates, volumes and host integration remain separate decisions.

| Project | Main reason to choose it | Relevance to Busyport |
| --- | --- | --- |
| [LazyVim](https://www.lazyvim.org/extras/lang/python) | Integrated editor with optional language extras | Reuse upstream extras and document which ones Busyport activates. |
| [AstroNvim](https://docs.astronvim.com/astrocommunity/) | Community language packs and plugin configurations | Group related integrations into discoverable packs. |
| [NvChad](https://nvchad.com/docs/features/) | Customizable interface, completion and LSP configuration | Let users customize the look without forking the image. |
| [kickstart.nvim](https://github.com/nvim-lua/kickstart.nvim) | A readable starting point for maintaining a personal configuration | Keep configuration changes understandable and easy to inspect. |

### 4 ways to integrate with existing projects

| Project | Where the work happens | Best fit |
| --- | --- | --- |
| [remote-nvim.nvim](https://github.com/amitds1997/remote-nvim.nvim) | A remote Neovim server runs in the target environment | Reuse a personal editor setup across containers or SSH hosts. |
| [devcontainers.nvim](https://github.com/jedrzejboczar/devcontainers.nvim) | Neovim runs on the host and language servers run inside the project container | Keep local editor state and use container-specific language servers. |
| [devcontainer-cli.nvim](https://github.com/erichlf/devcontainer-cli.nvim) | Neovim drives the Dev Container CLI and opens terminals or executes commands | Manage the project's container from an existing editor. |
| [DevPod](https://devpod.sh/docs/developing-in-workspaces/dotfiles-in-a-workspace) | A managed workspace can run a personal dotfiles installer | Reproduce custom settings across project workspaces. |

## Where Busyport can improve

### 1. Make the current directory the entry point

A first-time user should be able to open the current repository without
learning container names or moving it under a particular parent directory.
A proposed command such as `busygo open .` could show the selected path,
profile and permissions before the first launch. Reopening the same project
should restore its session and keep other projects separate.

### 2. Support multiple languages in one project

Keep a common editor and let a project combine language packs. Start by
documenting Rust as the reference workflow. Add Python and TypeScript together
to cover a common backend and frontend pairing. Consider Go next.

| Proposed pack | Workflow to verify before advertising support |
| --- | --- |
| Rust | Jump to a definition across crates, format, run Clippy and execute a test. |
| Python | Select the project virtual environment, resolve an import, format and run pytest. |
| TypeScript | Respect the package lockfile, resolve workspace imports, format and run the project's test command. |
| Go | Resolve a module with gopls, format it, run a test and stop at a breakpoint with Delve. |

Publish separate status columns for runtime, LSP, formatting, linting, tests
and debugger support. Show whether each tool is bundled, downloaded on demand
or supplied by the project. Test the combination of two packs in one repository.

### 3. Preserve personal changes across upgrades

Provide an override directory for keymaps, themes, plugins, shell aliases and
AI actions. Document precedence and offer a way to launch with clean defaults.
Verify that an image update preserves user files and that a failed update
leaves the previous workspace usable. Container rollback cannot restore
arbitrary writes to shared volumes.

### 4. Make optional access visible

The v2 IDE and Rust profiles mount the Docker socket. Give users a clear way
to open an unfamiliar repository without Docker access, forwarded SSH agents
or AI credentials. Keep editing, Git status and local tests usable in that mode.
Explain which commands require additional permissions.

### 5. Bring the same IDE to existing containers

Reuse the same editor configuration, packs and session launcher for standalone
images and existing containers. The useful distinction from an editor-only
attachment is the full terminal session, including tmux, Git tools and optional
AI actions. See the [roadmap](ROADMAP.md) for the proposed integration work.
The commands `busygo attach`, `busygo env` and `busygo dev` are proposals
outside the v2.0.0 baseline.

## How to verify the comparison

This is a documentation review of selected public projects. It does not measure
performance, verify every image build or establish market share. Descriptions
of alternative projects reflect the linked documentation, which can change.
An undocumented capability is unknown. The ordering reflects relevance to a
general-purpose Docker Neovim IDE.

For a reproducible follow-up, pin image digests, record the host architecture
and Docker version, and run each candidate against the same sample repository.

| Test | Record |
| --- | --- |
| First launch | Download size, time until a symbol resolves, prompts and manual steps. |
| Warm launch | Median of five launches with caches retained, measured to the same event. |
| Mixed-language workspace | Definition lookup, formatting and one passing test in each language. |
| Daily work | Project switching, Git staging, terminal sessions and clipboard behavior. |
| Upgrade and recovery | Which settings, plugins, credentials and project files survive replacement. |
| Portability | Repeat on Linux AMD64 and ARM64. Record host file ownership and offline behavior. |

Publish the raw results alongside any future ranking. A missing test should
remain unmeasured rather than count as a failure.
