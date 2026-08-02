# 🥔 Potato IDE

A blazing fast, minimalist desktop code editor built with **Tauri v2**, **Rust**, and **Svelte 5**. 
Potato IDE is designed to be lightweight like a terminal editor, but feature-rich like a modern IDE, complete with native Language Server Protocol (LSP) support, a built-in terminal, and an AI Agent integration.

---

## ✨ Features

- **Universal LSP IntelliSense**: Native `CodeMirror 6` integration mapped directly to background language servers (`rust-analyzer`, `tsserver`, `pylsp`, etc.) via a custom Rust JSON-RPC bridge over Tauri IPC. 
- **Fuzzy Command Palette (`Ctrl+P`)**: Navigate your entire workspace in milliseconds, powered natively by the blazing-fast `nucleo` Rust crate.
- **Git Integration**: View side-by-side diffs instantly against HEAD using `@codemirror/merge`.
- **Global Find & Replace (`Ctrl+Shift+H`)**: Bulk refactor your codebase seamlessly, backed natively by Ripgrep (`rg`).
- **File Explorer**: Right-click to create, delete, and rename files natively.
- **Built-in Terminal (`Ctrl+~`)**: Full xterm.js integration embedded right into the bottom panel.
- **AI Agent Chat (`Ctrl+Shift+A`)**: Built-in AI assistant that automatically injects relevant codebase context into your prompts using a Ripgrep-powered "RAG-lite" pipeline.

---

## 🛠️ Architecture

- **Frontend**: SvelteKit (SPA mode), Svelte 5 (Runes), CodeMirror 6.
- **Backend**: Rust, Tauri v2.
- **Communication**: Tauri IPC commands (No heavy WebSockets or local web servers needed).
- **Styling**: Vanilla CSS with a clean, high-contrast OneDarkPro aesthetic.

---

## 🚀 Getting Started

### Prerequisites

To run this IDE locally, you will need the standard Tauri prerequisites:
- [Node.js](https://nodejs.org/en/) (v18+)
- [Rust](https://www.rust-lang.org/tools/install)
- [Ripgrep](https://github.com/BurntSushi/ripgrep) (Must be installed on your system PATH for global search and RAG features to work).
- **Language Servers**: To get IntelliSense, you must install the respective language server binaries globally (e.g., `rust-analyzer` for Rust, `typescript-language-server` for JS/TS).

### Installation

1. Clone the repository and navigate into the folder:
   ```bash
   git clone <your-repo-url>
   cd potato
   ```

2. Install the frontend dependencies:
   ```bash
   npm install
   ```

3. Start the IDE in development mode:
   ```bash
   npm run tauri dev
   ```

### Building for Production

To compile a native `.exe`, `.app`, or `.AppImage` executable for your OS:
```bash
npm run tauri build
```

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl + P` | Open Fuzzy File Finder (Command Palette) |
| `Ctrl + Shift + H` | Open Global Find & Replace |
| `Ctrl + \`` | Toggle Terminal |
| `Ctrl + Shift + A` | Toggle Agent Chat Panel |
| `Ctrl + S` | Save Active File |

---

## 🤝 Contributing

This project is in active development! If you want to add support for a new language server, just open `src-tauri/src/core/lsp.rs` and add the binary map to the `get_server_command` function.

**Enjoy your Potato! 🥔**
