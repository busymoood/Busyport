# Git identity and AI keys

Run `busygo config` to find `DEVBOX_ENV_FILE`. For new installations the
default is `~/.config/devbox/.ai.env`. Add only the values you need:

```dotenv
# Optional Git identity for the IDE and Rust profiles.
GIT_USER_NAME=Your Name
GIT_USER_EMAIL=you@example.com

# Keep only the keys for the providers you use.
DEEPSEEK_API_KEY=replace-me
OPENAI_API_KEY=replace-me
# Anthropic (Claude)
CLAUDE_API_KEY=replace-me
# Google Gemini
GEMINI_API_KEY=replace-me

# Select one default model for AIChat.
AICHAT_MODEL=openai:gpt-6-luna
```

Keep the file outside Git with permissions `600`. Docker users with inspection
privileges can see container environment values. Save work and run `busygo recreate`
or `busygo rust recreate` after editing it. The saved Git identity persists
in the profile's volume even if you remove those lines. Repository settings
take precedence. Notes ignores the file; configure Git inside that container.

## Choose an AIChat provider

The IDE and Rust profiles use **DeepSeek Flash** when `AICHAT_MODEL` is
unset. To keep this default, set only `DEEPSEEK_API_KEY`. To use another
provider, set its key and choose one `AICHAT_MODEL` in `.ai.env`.

| Provider | API key variable | Example `AICHAT_MODEL` |
| --- | --- | --- |
| DeepSeek | `DEEPSEEK_API_KEY` | `deepseek:deepseek-flash` |
| [OpenAI](https://developers.openai.com/api/docs/models) | `OPENAI_API_KEY` | `openai:gpt-6-luna` |
| [Anthropic (Claude)](https://platform.claude.com/docs/en/about-claude/models/overview) | `CLAUDE_API_KEY` | `claude:claude-sonnet-5-5` |
| [Google Gemini](https://ai.google.dev/gemini-api/docs/models) | `GEMINI_API_KEY` | `gemini:gemini-3.8-flash` |

You can keep several keys in the file. The selected provider receives the
input for [AIChat, GitcommitAI and editor actions](../ai/aichat/README.md).
Adding a key alone does not switch models. Inside the container, run
`aichat --info` to check the default and `aichat --list-models` to see the
bundled model IDs. Newer models may be missing from that list. You can
enter their IDs directly as `provider:model` in `AICHAT_MODEL`. Check the
provider links above for current IDs and confirm access with your account.

## OpenCode

For OpenCode V2, run `opencode --standalone` to use the container environment
or see the [provider documentation](https://opencode.ai/docs/cli/providers#environment).
