# Debugging in Neovim

The IDE and Rust images include LLVM's `lldb-dap-18`. LazyVim installs
`nvim-dap`, its UI and inline variable display on first startup. Allow the
plugins to finish installing before starting a session. No VS Code, CodeLLDB
or project configuration file is required.

## C and C++ (IDE and Rust)

1. Build inside the container with debug symbols. For example, run
   `cc -g -O0 main.c -o demo` or `c++ -g -O0 main.cpp -o demo`.
2. Open the source in Neovim and press `Space d b` on an executable line.
3. Press `Space d c`, choose **Launch executable** and enter the path to
   `demo`. Use `Space d a` instead to supply command-line arguments.
4. At the breakpoint, inspect local variables and the call stack in the
   debugger panels. Press `Space d c` again to continue.

**Attach to process** lists processes visible in the container. Linux
`ptrace` restrictions can prevent attaching to a running process, even
under the same user. Launch the executable from Neovim in that case.
Busyport keeps Docker's default permissions and leaves ASLR enabled.

## Cargo binaries and tests (Rust)

Open a Rust source file in your project and wait for rust-analyzer to finish
loading. Set a breakpoint, then press `Space d r` (`:RustLsp debuggables`).
Select the binary or test for the package you want to debug. In a workspace,
choose a single target so Cargo produces one executable. rustaceanvim builds
the target and loads the active toolchain's LLDB type formatters when available.

## Controls

Press `Space` followed by the keys below in normal mode. The panels open
when a session starts and close when it ends.

| Keys | Action |
| --- | --- |
| `d b` / `d B` | Toggle a breakpoint / set a condition |
| `d c` / `d a` | Start or continue / launch with arguments |
| `d r` | Select a Cargo target in a Rust buffer |
| `d i` / `d O` / `d o` | Step into / over / out |
| `d C` | Run to cursor |
| `d u` / `d R` | Toggle debugger panels / debugger console |
| `d e` | Evaluate the expression under the cursor or the visual selection |
| `d l` / `d t` | Repeat the last launch / terminate |

If a session fails, check `:DapShowLog` and run `:echo exepath('lldb-dap-18')`.
An empty path means the adapter is missing. Check that you are using an
[updated image](installation.md#image-updates).
