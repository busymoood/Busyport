# Git identity and AI keys

Run `busygo config` to find `DEVBOX_ENV_FILE`. For new installations the
default is `~/.config/devbox/.ai.env`. Add only the values you need:

```dotenv
GIT_USER_NAME=Your Name
GIT_USER_EMAIL=you@example.com
DEEPSEEK_API_KEY=replace-me
```

Keep the file private and outside Git. Save work and run `busygo recreate`
or `busygo rust recreate` after editing it. The saved Git identity persists
in the profile's volume even if you remove those lines. Repository settings
take precedence. Notes ignores the file; configure Git inside that container.

[AIChat, GitcommitAI and editor actions](../ai/aichat/README.md) use DeepSeek.
For OpenCode V2, run `opencode --standalone` to use the container environment
or see the [provider documentation](https://opencode.ai/docs/cli/providers#environment).
Docker users with inspection privileges can see container environment values.
