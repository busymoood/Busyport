# BusyGo contract tests

Run from the repository root with Python 3, Bash and `flock` installed:

```sh
python3 -B tests/busygo/test_contract.py -v
bash script/test-busygo-uninstall.sh
```

Both suites simulate Docker. The Python suite creates a temporary home for
each case, restricts `PATH` to test tools and checks the ordered argument
lists, exit status, stdout and stderr. It uses a pseudo-terminal for shell
allocation and the first Notes prompt. Run on both Linux and macOS to cover
the platform-specific SSH cases.

The default subject is `script/busygo.sh`. To run the same checks against a
candidate executable, export `BUSYGO_BIN` with its absolute path before running
the commands above. Paths with spaces are supported. Unset it to restore Bash.

`script/test-busygo-note.sh` and `script/test-busygo-rust.sh` also respect
`BUSYGO_BIN`. **Only run these on an isolated Linux Docker runner** with the
corresponding local image. They create and delete real containers and volumes
using the standard profile names. A temporary `HOME` alone cannot isolate them.
