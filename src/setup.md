# Setting Up

About ten minutes, once. You will install Rust with `rustup`, set up an editor,
download the course files, and run Lesson 1 from your terminal. Unlike C, Rust
works natively on Linux, macOS, and Windows — no WSL required.

## What You Need

- **Rust (`rustup`, `rustc`, and `cargo`)** — `rustup` installs and manages the
  Rust compiler (`rustc`) and build tool (`cargo`).
- **A C compiler and linker** — Rust uses your operating system's native linker
  for every program, and Part 7's C interop lessons (Lessons 55 and 56) also
  invoke your native C compiler directly: Apple `clang` via Xcode Command Line
  Tools on macOS, `gcc` (or `clang`) via `build-essential`/`gcc`/`base-devel`
  on Linux, and MSVC `cl.exe` via Microsoft C++ Build Tools on Windows. The
  platform steps below make sure you have them.
- **A terminal** — Terminal on macOS, your Linux terminal emulator, or Windows
  Terminal / PowerShell on Windows.
- **A text editor with `rust-analyzer`** — VS Code with the `rust-analyzer`
  extension is a great free default; Zed, Helix, Neovim, and RustRover also
  work well.

## macOS

1. Open **Terminal** (Applications -> Utilities -> Terminal) and install Apple's
   Command Line Tools, which provide the linker and `git`:

   ```sh
   xcode-select --install
   ```

2. Install Rust using `rustup`:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   Press Enter to accept the default installation. When it finishes, open a new
   terminal window (or run `source "$HOME/.cargo/env"`).

3. Verify the installation:

   ```sh
   rustc --version
   cargo --version
   ```

## Linux

1. Install `curl`, `git`, and a C compiler/linker with your package manager.

   Debian, Ubuntu, and Linux Mint:

   ```sh
   sudo apt update
   sudo apt install build-essential curl git
   ```

   Fedora:

   ```sh
   sudo dnf install gcc curl git
   ```

   Arch Linux:

   ```sh
   sudo pacman -S base-devel curl git
   ```

2. Install Rust using `rustup`:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   Accept the default installation, then open a new terminal (or run
   `source "$HOME/.cargo/env"`).

3. Verify the installation:

   ```sh
   rustc --version
   cargo --version
   ```

## Windows

Rust runs natively on Windows without WSL.

1. Download and run the official installer `rustup-init.exe` from
   <https://rustup.rs>.
2. If you do not already have the Microsoft C++ Build Tools installed, the
   installer will guide you through installing them (choose the **Desktop
   development with C++** workload, which provides `link.exe`).
3. Install [Git for Windows](https://git-scm.com/downloads/win) if you do not
   have `git` yet.
4. Open a fresh **PowerShell** or **Windows Terminal** window and verify:

   ```sh
   rustc --version
   cargo --version
   ```

## Setting Up Your Editor

Install [Visual Studio Code](https://code.visualstudio.com/) (or your preferred
editor) and add the official **rust-analyzer** extension. `rust-analyzer` gives
you inline compiler errors, type hints, and documentation on hover as you type.

## Get the Course Repository

Clone the repository and enter its folder:

```sh
git clone https://github.com/dunamismax/rustfromthegroundup.git
cd rustfromthegroundup
```

The repository includes a `rust-toolchain.toml` file that pins the exact Rust
version this course was verified against (`1.99.1`, along with `rustfmt` and
`clippy`). The first time you run a `cargo` command inside this folder,
`rustup` downloads that pinned version automatically.

## Run Lesson 1

From the root of the repository, run:

```sh
cargo run -p l01-hello-world
```

You should see:

```text
Hello, World!
Welcome to Rust From The Ground Up!
Let's write some Rust.
```

You can also run Lesson 1's built-in tests:

```sh
cargo test -p l01-hello-world
```

And check your exercises from the `exercises/` folder:

```sh
cd exercises
cargo test -p x01-1-custom-greeting
```

Now head to [Lesson 1: Hello, World!](chapters/01-hello-world.md) to read how
every line works.

## Troubleshooting

- **`cargo: command not found` (macOS/Linux) or `'cargo' is not recognized`
  (Windows):** Close and reopen your terminal so the updated `PATH` takes
  effect. On macOS/Linux, check that `$HOME/.cargo/bin` is in your `PATH`.
- **`error: linker 'cc' not found` (Linux/macOS) or `link.exe not found`
  (Windows):** Install the platform C build tools listed in the OS section
  above, then reopen your terminal.
- **`package ID specification 'l01-hello-world' did not match any packages`:**
  Make sure your terminal is in the root `rustfromthegroundup/` directory
  (`pwd` on Linux/macOS, `Get-Location` in PowerShell). For exercises (`x01-*`),
  change into `exercises/` first (`cd exercises`).
- **Keeping Rust up to date outside this repository:** Run `rustup update` at
  any time to update your default stable Rust toolchain.
