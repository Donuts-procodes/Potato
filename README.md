# 🥔 Potato IDE

<div align="center">
  <img src="static/logo.png" width="128" height="128" alt="Potato IDE Logo" />
  <h3>The Ultra-Lightweight, AI-Native, Modal Code Editor</h3>
  <p>Built with <strong>Tauri v2</strong>, <strong>Rust</strong>, and <strong>Svelte 5</strong></p>

  [![Tauri](https://img.shields.io/badge/Tauri-v2.0-24C8D8?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app/)
  [![Rust](https://img.shields.io/badge/Rust-2024_Edition-DEA584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
  [![Svelte](https://img.shields.io/badge/Svelte-5_(Runes)-FF3E00?style=flat-square&logo=svelte&logoColor=white)](https://svelte.dev/)
  [![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)
  [![Cross-Platform](https://img.shields.io/badge/Platform-Windows_|_macOS_|_Linux-lightgrey?style=flat-square)](https://github.com/)
</div>

---

## ⚡ Overview

**Potato IDE** is a high-performance desktop workstation designed to eliminate the heavy RAM consumption and sluggish latency of Electron-based editors. Combining the speed of **Rust** with the modern reactivity of **Svelte 5 Runes**, Potato IDE boots in **< 400ms**, idles at **~45MB RAM**, and ships with autonomous AI agent tooling, universal modal editing, and first-party developer extensions out of the box.

---

## ✨ Key Capabilities & Feature Suite

### 1. 🤖 Autonomous Potato Agent & Local RAG

* **9 Native System Tools**: `list_dir`, `read_file`, `write_file`, `edit_file`, `create_directory`, `delete_path`, `search_code`, `rag_semantic_search`, and `run_terminal_command`.
* **Safe Diff Proposal Channel**: AI proposed changes never silently overwrite disk files—they emit interactive diff proposals requiring explicit user approval (`Accept / Reject`).
* **Local Semantic Code Indexer**: Chunks workspace files into semantic blocks and persists index vectors to `.potato/rag_index.json` for contextual Q&A.
* **Cursor-Style Inline `Ctrl+K` Copilot**: Highlight any code snippet and press `Ctrl+K` to generate inline diffs with `Ctrl+Enter` acceptance.

### 2. 🟢 Universal Modal Keymap Engine (Vim / Neovim + VS Code)

* **Full Vim State Machine**:
  * `-- NORMAL --`: `h`, `j`, `k`, `l`, `w`, `b`, `0`, `$`, `gg`, `G`
  * `-- INSERT --`: `i`, `a`, `o`, `O`
  * `-- VISUAL --`: `v`
  * **Yank & Edit**: `yy`, `dd`, `p`, `u`, `x`, `ciw`
* **Ex Command-Line (`:`)**: Press `:` in Normal mode for interactive Ex commands: `:w` (save), `:q` (quit), `:wq` (save & quit), `:wqa`, and `:%s/find/replace/g`.
* **Multi-IDE Keymap Profiles**: Switch seamlessly between **Vim/Neovim**, **VS Code**, **Emacs**, and **Sublime Text**.

### 3. 🧩 Built-in First-Party Extensions

* **⚡ Thunder Potato (REST API Client)**: Test `GET`, `POST`, `PUT`, `DELETE` endpoints with custom headers, query params, JSON body payloads, and live response benchmarks (`ms` / `KB`).
* **🗄️ Potato SQLite (Table GUI Explorer)**: Browse database schemas, execute custom SQL queries (`SELECT * FROM ...`), and edit cells inline with CSV export.
* **🌐 Live Web Browser Preview**: Full-tab in-IDE browser with responsive viewport switchers (**Desktop 100%**, **Tablet 768px**, **Mobile 375px**) and embedded DevTools console.
* **🔀 Git 3-Way Merge Conflict Resolver**: 1-click `Accept Current Change`, `Accept Incoming Change`, or `Accept Both Changes` directly inside conflicting files.
* **🐛 Visual Breakpoint Debugger**: Floating DAP toolbar with `Continue (F5)`, `Step Over (F10)`, `Step Into (F11)`, `Step Out`, and `Stop`.

### 4. 🎨 VS Code & Open VSX Marketplace Integration

* **Extension Detail Tabs**: Live documentation, contributor lists, and README markdown parsed directly from Open VSX APIs.
* **Themes & Syntax**: One Dark Pro, Dracula Official, Material Icon Theme, Tokyo Night, Monokai, Cyberpunk 2077, SynthWave '84, Gruvbox, and more.

---

## 📊 Benchmark & Comparison

| Metric / Feature | **Potato IDE** 🥔 | **VS Code** 🟦 | **Cursor** 🟣 | **Zed** ⚡ |
| :--- | :--- | :--- | :--- | :--- |
| **Engine Core** | **Rust + Tauri 2 + Svelte 5** | Electron + Node.js | Electron + Chromium | Rust (GPUI) |
| **Idle Memory** | **~45 MB – 80 MB** | ~650 MB – 1.2 GB | ~850 MB – 1.5 GB | ~120 MB |
| **Cold Start** | **< 400 ms** | 1.8s – 3.5s | 2.5s – 4.5s | < 300 ms |
| **Agent Tool Suite** | **9 Native Tools** | Via Plugins | Integrated Agent | Limited |
| **Local RAG Search** | **Built-in (.potato)** | None | Cloud Vector Index | Cloud Index |
| **Modal Editing** | **Universal Vim / Neovim** | Via Extension | Via Extension | Built-in |
| **Built-in Tools** | **REST + SQLite + Web Preview** | Needs 3+ Extensions | Needs Extensions | Minimal |

---

## ⌨️ Essential Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| **`Ctrl + P`** | Quick File Open / Fuzzy Command Palette |
| **`Ctrl + K`** | Inline AI Copilot & Diff Prompt |
| **`Ctrl + ~`** / **`Ctrl + \``** | Toggle Integrated Terminal Panel |
| **`F5`** | Run Active File / Start Debugging |
| **`Ctrl + \`** | Split Editor Right |
| **`Ctrl + S`** | Save Active File |
| **`Ctrl + Shift + F`** / **`Ctrl + F`** | Workspace Search & Replace |
| **`Ctrl + ,`** | Open Preferences & Settings |
| **`:` (in Vim Normal)** | Open Ex Command Prompt (`:w`, `:q`, `:wq`) |

---

## 🏗️ Architecture & Project Structure

```
potato/
├── src-tauri/                 # High-Performance Rust Backend
│   ├── src/
│   │   ├── core/              # Core Subsystems
│   │   │   ├── diagnostics.rs # Async Cargo & LSP Diagnostics
│   │   │   ├── extensions.rs  # Open VSX / VSIX Extension Engine
│   │   │   ├── lsp.rs         # Language Server Protocol JSON-RPC Bridge
│   │   │   ├── pty.rs         # Cross-Platform PTY Terminal System
│   │   │   ├── rag_indexer.rs # Semantic Chunk & Vector Search Engine
│   │   │   ├── settings.rs    # Configuration & Keymap State
│   │   │   └── watcher.rs     # Non-blocking FS Notify Watcher
│   │   ├── tools/             # Agentic AI Tool Implementations
│   │   │   └── agent.rs       # 9-Tool Autonomous Execution Handler
│   │   └── lib.rs             # Tauri Command Registry & IPC State
│   └── tauri.conf.json        # Tauri 2 Desktop Config & Bundle Metadata
│
├── src/                       # Svelte 5 (Runes) Reactive Frontend
│   ├── lib/
│   │   ├── components/        # UI Component Suite
│   │   │   ├── Editor.svelte          # CodeMirror 6 Editor & Gutters
│   │   │   ├── Terminal.svelte        # Multi-tab xterm.js Terminal
│   │   │   ├── RestClientTab.svelte   # Thunder Client / REST Tester
│   │   │   ├── DatabaseViewerTab.svelte # SQLite Table Grid Explorer
│   │   │   ├── BrowserPreviewTab.svelte # Live Web Browser Preview
│   │   │   ├── InlinePromptModal.svelte # Ctrl+K Copilot Diff Overlay
│   │   │   ├── DebugControlBar.svelte # DAP Debugger Execution Bar
│   │   │   ├── MergeConflictResolver.svelte # Git 3-Way Conflict Resolver
│   │   │   ├── ExtensionDetailView.svelte # Marketplace Extension Tab
│   │   │   └── VimStatusBar.svelte    # Neovim Modal Status & Ex Prompt
│   │   ├── vimEngine.ts       # Vim / Neovim State Machine & Commands
│   │   └── store.ts           # Global Reactive Stores & Action Handlers
│   └── routes/+page.svelte    # IDE Main Window & Layout Multiplexer
```

---

## 📥 Download & Installation

You can download pre-compiled releases directly from the **[GitHub Releases](https://github.com/Donuts-procodes/Potato/releases)** page:

### 🪟 Windows Installation
1. Download **`Potato IDE_0.1.0_x64_en-US.msi`** or the standalone **`Potato IDE.exe`**.
2. Run the installer and follow the setup wizard.
3. Launch **Potato IDE** from your Start Menu or Desktop.

### 🍎 macOS Installation
1. Download **`Potato IDE.dmg`** (Supports both Apple Silicon M1/M2/M3/M4 & Intel Macs).
2. Open the `.dmg` file and drag **Potato IDE** to your `/Applications` folder.
3. *(If macOS shows an unsigned developer alert)*, run this command once in Terminal:
   ```bash
   xattr -cr "/Applications/Potato IDE.app"
   ```

### 🐧 Linux Installation (Ubuntu, Debian, Fedora, Arch)
* **Debian / Ubuntu (`.deb`)**:
  ```bash
  sudo dpkg -i potato-ide_0.1.0_amd64.deb
  sudo apt-get install -f
  ```
* **Universal AppImage (`.AppImage`)**:
  ```bash
  chmod +x "Potato IDE.AppImage"
  ./"Potato IDE.AppImage"
  ```

---

## 🌐 How to Upload & Release Binaries on GitHub

### Method A: Automated GitHub Actions Release (Recommended)
This repository includes a pre-configured CI/CD workflow (`.github/workflows/release.yml`). Whenever you create and push a git version tag, GitHub Actions will automatically compile binaries on Windows, macOS, and Linux runners and attach the `.exe`, `.msi`, `.dmg`, and `.AppImage` directly to your GitHub Releases:

```bash
# 1. Create a version tag
git tag v0.1.0

# 2. Push the tag to GitHub
git push origin v0.1.0
```
*GitHub will build and publish the release in ~3 minutes under `https://github.com/Donuts-procodes/Potato/releases`.*

### Method B: Manual Build & Upload
1. Build the release binaries locally on your machine:
   ```powershell
   npm run tauri build
   ```
2. Navigate to your GitHub repository in your browser:
   * Go to **Releases** ➔ **Draft a new release**.
   * Enter tag: `v0.1.0` and title: `Potato IDE v0.1.0`.
3. Drag & drop the built files from your local directories:
   * **Windows Installer**: `src-tauri/target/release/bundle/msi/Potato IDE_0.1.0_x64_en-US.msi`
   * **Windows Standalone**: `src-tauri/target/release/Potato IDE.exe`
4. Click **Publish Release**!

---

## 🚀 Building From Source

### Prerequisites
* [Node.js](https://nodejs.org/) (v18+)
* [Rust](https://www.rust-lang.org/tools/install) (2024 Edition)

```powershell
# 1. Clone the repository
git clone https://github.com/Donuts-procodes/Potato.git
cd Potato

# 2. Install frontend dependencies
npm install

# 3. Launch live hot-reload development mode
npm run tauri dev

# 4. Compile optimized release bundle
npm run tauri build
```

---

## 📄 License

Distributed under the **MIT License**. See `LICENSE` for more information.
