# AI-assisted commit messages and changelog edits

The devbox uses [AIChat](https://github.com/sigoden/aichat) with
[DeepSeek Flash](config.yaml) to draft commit messages and rewrite
changelog entries. In Neovim, [gitcommitai.nvim](https://github.com/chmouel/gitcommitai.nvim)
uses the [`gitcommit` role](roles/gitcommit.md) to format commit messages.

## Set up your DeepSeek API key

For a key that survives container recreation, put `DEEPSEEK_API_KEY` in your
[host `.ai.env` file](../README.md#optional-ai-api-keys-with-aienv) and load it
when creating the container. AIChat, GitcommitAI, and changelog rewrites all
use this one variable. The bundled config uses DeepSeek; supplying only
`OPENAI_API_KEY` does not switch these tools to OpenAI.

For a one-off session, run this in the devbox's zsh, then launch Git, Lazygit,
or Neovim from that same shell so they inherit the key:

```zsh
read -rs 'DEEPSEEK_API_KEY?DeepSeek API key: ' && export DEEPSEEK_API_KEY
print
```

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
2. Press `<leader>cr`. AIChat sends the selected lines to DeepSeek using the
   [`changelog` role](roles/changelog.md).
3. Review the diff, then press `Enter` to apply the rewrite or `q` to discard it.

From the terminal, you can print a suggested rewrite with:

```sh
aichat --role changelog --no-stream < draft-entries.md
```
