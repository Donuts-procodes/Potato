# 🥔 Potato IDE

Potato IDE is a lightweight, high-performance developer editor built entirely in Rust using the `egui`/`eframe` GUI toolkit. It features a custom tabbed editor interface with syntax highlighting, an embedded terminal emulator, fuzzy search file navigation, and secure, cross-platform, multi-language code execution.

![Potato IDE Icon](assets/potato_icon.png)

## Key Features

- **🎯 Full-height Editor Click Target:** Improved hitbox logic extends the text editor panel to take up all available screen space. Clicking anywhere in the editor focuses the cursor immediately.
- **⚡ Intuitive Autocomplete:** In-editor autocomplete list intercepts navigation and selection keys (`Tab`, `Enter`, `ArrowDown`, `ArrowUp`, `Escape`) to prevent keyboard events from leaking into the text buffer.
- **💻 Integrated Terminal Emulator:** Fully-featured shell integration powered by `egui_term`. Focus management logic avoids "focus fights" by tracking panel focus cleanly.
- **🛡️ Secure Multi-Language Execution:** Dynamic compilation and execution command builder that automatically maps files to their respective runners (Rust, Python, Go, Node.js, C, C++) based on file type.
- **🔒 Command Injection Protection:** Built-in shell escaping rules protect against malicious or accidental command injection via paths containing spaces or quotes:
  - **PowerShell (Windows):** Wraps paths in single quotes and doubles internal single quotes (`'C:\dir''s space\file'`).
  - **POSIX Shell (Unix/Linux):** POSIX compliant single-quote escaping (`'/usr/bin/my'\''path'`).

## Supported Languages (Run & Compile)

- **🦀 Rust (`.rs`):** Executes via `cargo run` if a Cargo project workspace is detected; compiles single files using `rustc`.
- **🐍 Python (`.py`):** Runs via `python <file>`.
- **🟨 JavaScript (`.js`):** Runs via `node <file>`.
- **🔷 TypeScript (`.ts`):** Runs via `ts-node <file>`.
- **🐹 Go (`.go`):** Runs via `go run <file>`.
- **🟦 C/C++ (`.c`, `.cpp`, `.cc`, `.cxx`):** Compiles using `gcc`/`g++` and runs the resulting binary.
- **💲 Shell & Scripts (`.sh`, `.bat`, `.cmd`, `.ps1`):** Runs the script natively in the terminal shell.

## Getting Started

### Prerequisites

- [Rust Toolchain](https://rustup.rs/) (edition 2024 or later)
- C Compiler (`gcc`/`g++`) if compiling C/C++ files
- Corresponding interpreters (`python`, `node`, `go`, etc.) installed on your path for the languages you want to run.

### Running in Development

To start the IDE in debug mode:

```bash
cargo run
```

### Running Tests

To run the unit tests (including focus, autocomplete, and secure escaping tests):

```bash
cargo test
```

### Building the Production Release

To compile the optimized, production-ready binary:

```bash
cargo build --release
```

The compiled executable will be located at `target/release/potato_ide.exe` (on Windows) or `target/release/potato_ide` (on macOS/Linux).
