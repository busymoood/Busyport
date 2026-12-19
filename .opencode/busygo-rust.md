# BusyGo Rust migration handoff

This handoff is complete. BusyGo v2 is the Rust CLI in `cli/`; the v1 Bash
launcher and installer were retired on `feat/busygo-rust` as planned.

- See [`docs/migration.md`](../docs/migration.md) for the v1 → v2 user and
  repository mapping, compatibility notes and validation status.
- See [`CONTRIBUTING.md`](../CONTRIBUTING.md) for build, test and release
  procedures.
- The current plan and release gates are documented there; do not create tags,
  merge to `main`, deploy the site or publish a release without approval.
