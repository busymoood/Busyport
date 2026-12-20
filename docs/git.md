# Git identity and SSH signing

## Shared Git identity

Run on the host with Git installed, before creating your IDE or Rust container:

```sh
busygo git init
busygo git status
```

Press Enter to accept each default from your global Git settings, or type a
different name and email. Signing is optional. BusyGo stores the result in
`~/.config/busyport/gitconfig`. If the file exists, use `busygo git edit`.
The shared directory is mounted read-only. Keep private keys, tokens and
other secrets outside it. Notes keeps its own configuration.

Existing containers need an image with the shared Git bootstrap and the new
mount. Save work, update the image and run `busygo recreate` or
`busygo rust recreate` if needed.
[Dev Containers require an explicit mount](devcontainers.md#shared-git-identity).
Once mounted, host edits apply to the next Git command.

## Check or override your identity

Run `git config --show-origin --get user.email` inside your repository to
see which file supplies your email. Repository settings take priority over
the shared file, which overrides any identity saved in the profile's volume.
Use `git config user.email work@example.org` inside a repository for a
project-specific address.

## SSH signatures

Load a signing key into your [SSH agent](ssh.md) and enable forwarding.
Choose signing during setup or run `busygo git signing enable` on the host.
Select a key from `ssh-add -L`. BusyGo saves its public part as
`~/.config/busyport/signing_key.pub`. Git signs commits and tags automatically,
including commits from Lazygit. `busygo git status` checks the **host** agent;
check `ssh-add -l` inside the container too. If the key is unavailable, signing
fails. `busygo git signing disable` explicitly turns off automatic signing
and keeps the public key.

For GitHub, copy the output of `busygo git signing key` into **Settings →
SSH and GPG keys → New SSH key → Signing Key**, even if GitHub already
uses the key for authentication. Use an email verified on your account.
