# AI Actions in Busyport

The devbox uses [AIChat](https://github.com/sigoden/aichat) with
[DeepSeek Flash](config.yaml) to draft commit messages and merge request
descriptions, rewrite changelog entries, and improve technical English. In Neovim, [gitcommitai.nvim](https://github.com/chmouel/gitcommitai.nvim)
uses the [`gitcommit` role](roles/gitcommit.md) to format commit messages.

## Choose a provider and model

The [bundled configuration](config.yaml) defaults to DeepSeek Flash and
also supports OpenAI, Claude and Gemini. Set the keys you need and one
`AICHAT_MODEL` in your [host `.ai.env` file](../../docs/ai.md#choose-an-aichat-provider)
and recreate the container to persist your choice.

With the corresponding keys loaded, you can switch models inside the container:

```sh
# Override the default for a single request.
aichat -m openai:gpt-6-luna "Explain git rebase"

# Override it for one Busyport action.
AICHAT_MODEL=gemini:gemini-3.8-flash busyport-ai run explain < snippet.txt
```

For a one-off session, run this in the devbox's zsh, then launch Git, Lazygit,
or Neovim from that same shell so they inherit the key:

```zsh
export AICHAT_MODEL=deepseek:deepseek-flash
read -rs 'DEEPSEEK_API_KEY?DeepSeek API key: ' && export DEEPSEEK_API_KEY
print
```

## Use AI Actions in Neovim

The Busyport image includes the action registry, prompts and Tree-sitter
parsers for C, C++ and Rust. Press `<leader>aa` in normal or visual mode to
open the contextual action picker, or use `:AIAction <id>` directly.

Results open in a temporary floating preview. Press `Enter` to **Keep**,
`q` to **Discard**, or `e` to **Edit**. After editing, press `Ctrl-S` to
keep your changes, or `Esc` to return to normal mode and use `Enter` or `q`.
Keeping or discarding closes the preview and removes its buffer.

The footer shows what **Keep** will do:

- **Replace selection** for `improve-english` and `custom`. If the source
  buffer changes after selection, rerun the action before replacing text.
  Blockwise selections use **Copy** instead.
- **Insert** for `doxygen` and `rustdoc`, above the original function.
- **Copy** for `explain`, `changelog`, `merge-request` and `commit`. Paste
  from the system clipboard or, without a clipboard provider, use `p` in
  Neovim. You can also save a preview with `:write path.md` before closing it.

Use `u` in the source buffer to undo a replacement or insertion.

| Action ID | How to use it |
| --- | --- |
| `doxygen` | Put the cursor in a C/C++ function to draft a Doxygen block. |
| `rustdoc` | Put the cursor in a Rust function or method to draft comments before its attributes. |
| `explain` | Select code in any language, or put the cursor in a C/C++/Rust function. An Ex range such as `:10,15AIAction explain` sends those full lines. |
| `changelog` | Confirm or edit the suggested `TAG..HEAD` range. With no reachable tag, enter the range yourself. |
| `merge-request` | Enter `TARGET..SOURCE`, for example `origin/main..HEAD`. To include notes, test results or an existing description, select that text before opening the picker, or use an Ex range such as `:1,20AIAction merge-request`. |
| `commit` | Stage changes, then open a draft based on the staged diff. |
| `improve-english` | Select a passage and choose **Improve Technical English**. An Ex range such as `:10,15AIAction improve-english` sends those full lines. |
| `custom` | Select text or code in any file, press `<leader>aa` and choose **Custom Prompt**, or run `:10,15AIAction custom` for whole lines. |

For **Custom Prompt**, enter a one-line instruction such as “Explain this
function in French” and press `Enter`. Press `Esc` or submit an empty prompt
to cancel without sending anything. AIChat receives your instruction and the
selection. Review the response before replacing the selection.

Use `improve-english` for drafts of READMEs, API docs, pull request descriptions,
issues, and code comments. It asks AIChat to improve clarity and grammar while
preserving the technical meaning and formatting.

The Doxygen and Rustdoc actions leave existing documentation alone. If the function changes
after the request starts, the comment cannot be applied to it. Review generated
documentation before applying, including any Rust `unsafe` contract.
Use `:AIActionCancel` to
cancel a running request for the current buffer. `:AIAction` also opens the
picker if an optional LazyVim plugin uses `<leader>aa`.

## Use AI Actions from the terminal

```sh
busyport-ai list
busyport-ai list --json
busyport-ai doctor
busyport-ai run doxygen < function.c
busyport-ai run rustdoc < function.rs
busyport-ai run explain < snippet.txt
busyport-ai run changelog --range v1.2.0..HEAD
busyport-ai run merge-request --range origin/main..HEAD
busyport-ai run merge-request --range origin/main..HEAD --diff --context-stdin < mr-notes.md
busyport-ai run commit
busyport-ai run improve-english < draft.md
busyport-ai run custom --prompt "Explain this code in French" < main.c
```

`--prompt` can appear in shell history and process listings. To keep it out
of command arguments, use `busyport-ai run custom --prompt-stdin < request.txt`
with the instruction on the first line and the selection on subsequent lines.
The input limit applies to the combined JSON request.

For code and writing actions, pass only the function or passage you want to
send. Git actions use the current directory or `--cwd DIR`. `changelog` defaults to the
nearest reachable tag, omits merge commits unless you pass `--include-merges`,
and accepts `--stat` to include file statistics. `commit` uses only the staged
diff. `run` prints the result on stdout and diagnostics on stderr. It does
not write source files or create commits. `doctor` checks the CLI
dependencies and roles without contacting the provider.

`merge-request` requires an explicit `TARGET..SOURCE` range and includes commit
titles and bodies, including merge commits. Use `--stat` for per-commit file
statistics, `--diff` for the committed patch from the merge base to the source,
and `--context-stdin` to supply additional context such as test results, issue
references or an existing description. The draft uses `[To confirm]` for
uncertainties and `[To complete]` for missing details.

Set `BUSYPORT_AI_DISABLED=1` in the devbox environment to disable AI Actions.
`BUSYPORT_AI_TIMEOUT_SECONDS` overrides the per-action default (90 seconds,
120 for changelog and merge requests), and `BUSYPORT_AI_MAX_INPUT_BYTES` overrides the 128 KiB
input limit. The terminal flags `--timeout` and `--max-input-bytes` take
precedence over the environment. These settings apply to `busyport-ai` and
its Neovim frontend.

## Configuration and privacy

AIChat still selects the provider and model, using its effective user
configuration, including `AICHAT_CONFIG_DIR` when set. Busyport's new actions
use their bundled `busyport-*` prompts; `commit` looks for your existing
`gitcommit` role and falls back to the bundled one. Busyport does not install
or overwrite roles in a custom AIChat directory.

Starting an action sends the indicated text, code or Git context to the configured
provider. Drafts, code, staged changes and commit messages may contain confidential
data: check the selection, index or range before launching. The new actions
turn off AIChat tool calls and local message persistence for their requests.
Provider-side retention depends on the configured service.

To add an action to the image, add an entry in
[`actions.json`](../actions/actions.json) and a `busyport-*.md` prompt in
[`roles/`](roles/). Use an existing context and output type, and rebuild
Busyport. The CLI and picker both read the same registry. AI Actions do not
load prompts or action definitions from the open project.

## Draft or reword a commit message

1. Open the commit message in Neovim:
   - **New commit:** Stage your changes, then run `git commit` or press `C` in
     Lazygit's **Files** panel.
   - **Existing commit:** In Lazygit's **Commits** panel, select the commit and
     press `R` (uppercase) to reword it in the editor.
2. Run `:Gitcommitai regenerate` to draft a message.
3. Review the draft, make any edits, then save and close with `:wq`.

## Rewrite changelog entries

1. In LazyVim, open `CHANGELOG.md` and use `V` to select the draft entries.
2. Press `<leader>cr`. AIChat sends the selection to your provider using the
   [`changelog` role](roles/changelog.md).
3. Review the diff, then press `Enter` to apply the rewrite or `q` to discard it.

From the terminal, you can print a suggested rewrite with:

```sh
aichat --role changelog --no-stream < draft-entries.md
```
