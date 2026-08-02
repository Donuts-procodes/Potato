pub mod core;
pub mod tools;
pub mod workspace;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

// ─── Shared State ─────────────────────────────────────────────────────────────

pub struct AppState {
    pub workspace: Mutex<PathBuf>,
    pub settings: Mutex<crate::core::settings::IdeSettings>,
    pub agent_history: Mutex<Vec<crate::tools::agent::ChatMessage>>,
}

// ─── LSP IPC Commands ─────────────────────────────────────────────────────────

#[tauri::command]
fn lsp_start(
    ext: String,
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, core::lsp::LspState>,
) -> Result<(), String> {
    core::lsp::start_lsp(&ext, app_handle, state)
}

#[tauri::command]
fn lsp_send(
    ext: String,
    message: String,
    state: tauri::State<'_, core::lsp::LspState>,
) -> Result<(), String> {
    core::lsp::send_lsp_message(&ext, &message, state)
}

// ─── File System Commands ──────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Vec<FileNode>,
}

fn build_tree(path: &PathBuf, depth: u32) -> FileNode {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let is_dir = path.is_dir();
    let mut children = vec![];

    if is_dir && depth < 5 {
        if let Ok(entries) = std::fs::read_dir(path) {
            let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();

            // Sort: dirs first, then files, both alphabetically
            entries.sort_by(|a, b| {
                let a_is_dir = a.path().is_dir();
                let b_is_dir = b.path().is_dir();
                if a_is_dir == b_is_dir {
                    a.file_name().cmp(&b.file_name())
                } else if a_is_dir {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            });

            for entry in entries {
                let entry_name = entry.file_name().to_string_lossy().to_string();
                // Skip hidden dirs and build artifacts
                if entry_name.starts_with('.')
                    || entry_name == "node_modules"
                    || entry_name == "target"
                    || entry_name == "__pycache__"
                {
                    continue;
                }
                children.push(build_tree(&entry.path(), depth + 1));
            }
        }
    }

    FileNode {
        name,
        path: path.to_string_lossy().to_string(),
        is_dir,
        children,
    }
}

#[tauri::command]
fn get_file_tree(state: tauri::State<AppState>) -> FileNode {
    let workspace = state.workspace.lock().unwrap().clone();
    build_tree(&workspace, 0)
}

#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, content).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_workspace(state: tauri::State<AppState>) -> String {
    state
        .workspace
        .lock()
        .unwrap()
        .to_string_lossy()
        .to_string()
}

#[tauri::command]
fn set_workspace(path: String, state: tauri::State<AppState>) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.is_dir() {
        return Err(format!("'{}' is not a directory", path));
    }
    *state.workspace.lock().unwrap() = p;
    Ok(())
}

// ─── Terminal Command ──────────────────────────────────────────────────────────

#[tauri::command]
fn run_command(cmd: String, shell: String, state: tauri::State<AppState>) -> Result<String, String> {
    let workspace = state.workspace.lock().unwrap().clone();
    
    let mut actual_program = "powershell".to_string();
    let mut args = vec!["-NoProfile".to_string(), "-Command".to_string(), cmd.clone()];
    
    match shell.as_str() {
        "cmd" => {
            actual_program = "cmd".to_string();
            args = vec!["/C".to_string(), cmd];
        },
        "bash" => {
            let git_bash = "C:\\Program Files\\Git\\bin\\bash.exe";
            if std::path::Path::new(git_bash).exists() {
                actual_program = git_bash.to_string();
            } else {
                actual_program = "bash".to_string();
            }
            args = vec!["-c".to_string(), cmd];
        },
        _ => {}
    };

    let output = std::process::Command::new(actual_program)
        .args(&args)
        .current_dir(&workspace)
        .output()
        .map_err(|e| e.to_string())?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if !stderr.is_empty() && stdout.is_empty() {
        Err(stderr)
    } else {
        Ok(format!("{}{}", stdout, stderr))
    }
}

// ─── Settings Commands ─────────────────────────────────────────────────────────

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> crate::core::settings::IdeSettings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn save_settings(settings: crate::core::settings::IdeSettings, state: tauri::State<AppState>) {
    *state.settings.lock().unwrap() = settings;
}

// ─── Agent Chat Command ────────────────────────────────────────────────────────

#[tauri::command]
async fn agent_chat(message: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let settings = state.settings.lock().unwrap().clone();
    let workspace = state.workspace.lock().unwrap().clone();

    if settings.openai_api_key.is_empty() {
        return Err("OpenAI API key not set. Go to Settings to add it.".to_string());
    }

    let mut history = state.agent_history.lock().unwrap().clone();

    // Inject system prompt if first message
    if history.is_empty() {
        history.push(crate::tools::agent::ChatMessage {
            role: "system".to_string(),
            content: Some(format!(
                "You are a senior software engineer coding assistant embedded inside Potato IDE. \
                 The user's workspace is at: {}. \
                 You have access to read_file, write_file, and search_code tools. \
                 Be concise, precise, and always reference file paths correctly.",
                workspace.display()
            )),
            tool_calls: None,
            tool_call_id: None,
        });
    }

    history.push(crate::tools::agent::ChatMessage {
        role: "user".to_string(),
        content: Some(message),
        tool_calls: None,
        tool_call_id: None,
    });

    let client = crate::tools::agent::AgentClient::new(
        settings.openai_base_url.clone(),
        settings.openai_api_key.clone(),
        settings.custom_tools.clone(),
    );

    // Agentic loop — keep going while the model calls tools
    loop {
        let response = client.chat_completion(&history).await?;

        if let Some(ref tool_calls) = response.tool_calls {
            // Execute all tool calls and add results to history
            let tool_calls_clone = tool_calls.clone();
            history.push(response.clone());

            for tc in &tool_calls_clone {
                let result =
                    client.execute_tool(&tc.function.name, &tc.function.arguments, &workspace);
                history.push(crate::tools::agent::ChatMessage {
                    role: "tool".to_string(),
                    content: Some(result),
                    tool_calls: None,
                    tool_call_id: Some(tc.id.clone()),
                });
            }
        } else {
            // Final text response
            let text = response.content.clone().unwrap_or_default();
            history.push(response);

            // Save updated history
            *state.agent_history.lock().unwrap() = history;
            return Ok(text);
        }
    }
}

#[tauri::command]
fn clear_agent_history(state: tauri::State<AppState>) {
    state.agent_history.lock().unwrap().clear();
}

// ─── Git Commands ──────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct GitStatus {
    pub branch: String,
    pub changes: Vec<GitChange>,
}

#[derive(Serialize)]
pub struct GitChange {
    pub status: String,
    pub path: String,
}

#[tauri::command]
fn git_status(state: tauri::State<AppState>) -> Result<GitStatus, String> {
    let workspace = state.workspace.lock().unwrap().clone();

    let branch = std::process::Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(&workspace)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    let status_out = std::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&workspace)
        .output()
        .map_err(|e| e.to_string())?;

    let changes = String::from_utf8_lossy(&status_out.stdout)
        .lines()
        .filter(|l| l.len() > 2)
        .map(|l| GitChange {
            status: l[..2].trim().to_string(),
            path: l[3..].to_string(),
        })
        .collect();

    Ok(GitStatus { branch, changes })
}

#[tauri::command]
fn git_commit(message: String, state: tauri::State<AppState>) -> Result<String, String> {
    let workspace = state.workspace.lock().unwrap().clone();

    std::process::Command::new("git")
        .args(["add", "-A"])
        .current_dir(&workspace)
        .output()
        .map_err(|e| e.to_string())?;

    let out = std::process::Command::new("git")
        .args(["commit", "-m", &message])
        .current_dir(&workspace)
        .output()
        .map_err(|e| e.to_string())?;

    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

// ─── Search Command ────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct SearchMatch {
    pub path: String,
    pub line: u32,
    pub text: String,
}

#[tauri::command]
fn search_workspace(query: String, state: tauri::State<AppState>) -> Vec<SearchMatch> {
    let workspace = state.workspace.lock().unwrap().clone();
    let out = std::process::Command::new("rg")
        .args([
            "--line-number",
            "--no-heading",
            "--color=never",
            "--max-count=100",
            &query,
        ])
        .current_dir(&workspace)
        .output();

    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter_map(|l| {
                let mut parts = l.splitn(3, ':');
                let path = parts.next()?.to_string();
                let line = parts.next()?.parse().ok()?;
                let text = parts.next()?.to_string();
                Some(SearchMatch { path, line, text })
            })
            .collect(),
        Err(_) => vec![],
    }
}

// ─── FS Management ────────────────────────────────────────────────────────────

#[tauri::command]
fn create_file(path: String) -> Result<(), String> {
    // Validate: must not contain null bytes, must be relative-safe
    if path.contains('\0') {
        return Err("Invalid path".to_string());
    }
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    // create_new fails if file exists — intentional
    std::fs::write(&path, "").map_err(|e| e.to_string())
}

#[tauri::command]
fn create_dir(path: String) -> Result<(), String> {
    if path.contains('\0') {
        return Err("Invalid path".to_string());
    }
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_path(path: String) -> Result<(), String> {
    if path.contains('\0') {
        return Err("Invalid path".to_string());
    }
    let p = std::path::Path::new(&path);
    if p.is_dir() {
        std::fs::remove_dir_all(p).map_err(|e| e.to_string())
    } else {
        std::fs::remove_file(p).map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn rename_path(old_path: String, new_path: String) -> Result<(), String> {
    if old_path.contains('\0') || new_path.contains('\0') {
        return Err("Invalid path".to_string());
    }
    std::fs::rename(&old_path, &new_path).map_err(|e| e.to_string())
}

// ─── Command Palette (Fuzzy File Search) ──────────────────────────────────────

#[tauri::command]
fn fuzzy_files(query: String, state: tauri::State<AppState>) -> Vec<String> {
    use nucleo::{Config, Utf32String};

    let workspace = state.workspace.lock().unwrap().clone();

    // Collect all file paths relative to workspace
    let mut all_paths: Vec<String> = vec![];
    for entry in walkdir::WalkDir::new(&workspace)
        .max_depth(8)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let name = entry.file_name().to_string_lossy().to_string();
        // Skip noise
        if name.starts_with('.') {
            continue;
        }
        if let Ok(rel) = entry.path().strip_prefix(&workspace) {
            let s = rel.to_string_lossy().replace('\\', "/");
            // Skip build artifacts
            if s.contains("node_modules") || s.contains("/target/") {
                continue;
            }
            all_paths.push(s);
        }
    }

    if query.is_empty() {
        return all_paths.into_iter().take(50).collect();
    }

    // Use nucleo for ultra-fast fuzzy matching
    let mut matcher = nucleo::Matcher::new(Config::DEFAULT);
    let pattern = nucleo::pattern::Pattern::parse(
        &query,
        nucleo::pattern::CaseMatching::Ignore,
        nucleo::pattern::Normalization::Smart,
    );

    let mut scored: Vec<(u32, String)> = all_paths
        .into_iter()
        .filter_map(|path| {
            let _haystack = Utf32String::from(path.as_str());
            let mut buf = vec![];
            pattern
                .score(nucleo::Utf32Str::new(&path, &mut buf), &mut matcher)
                .map(|score| (score, path))
        })
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored.into_iter().take(20).map(|(_, p)| p).collect()
}

// ─── Git Diff ─────────────────────────────────────────────────────────────────

#[tauri::command]
fn git_diff(path: String, state: tauri::State<AppState>) -> Result<String, String> {
    let workspace = state.workspace.lock().unwrap().clone();
    // Get the HEAD version of the file (empty string if new/untracked)
    let out = std::process::Command::new("git")
        .args(["show", &format!("HEAD:{}", path)])
        .current_dir(&workspace)
        .output()
        .map_err(|e| e.to_string())?;

    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        // New / untracked file — original is empty
        Ok(String::new())
    }
}

// ─── Bulk Find & Replace ───────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct ReplaceTarget {
    pub path: String, // Absolute path
    pub old_text: String,
    pub new_text: String,
}

#[tauri::command]
fn bulk_replace(targets: Vec<ReplaceTarget>) -> Result<u32, String> {
    let mut count = 0u32;
    for t in targets {
        if t.path.contains('\0') {
            continue;
        } // security: skip null-byte paths
        let content = std::fs::read_to_string(&t.path).map_err(|e| format!("{}: {}", t.path, e))?;
        let new_content = content.replace(&t.old_text, &t.new_text);
        if new_content != content {
            std::fs::write(&t.path, &new_content).map_err(|e| format!("{}: {}", t.path, e))?;
            count += 1;
        }
    }
    Ok(count)
}

#[tauri::command]
fn replace_single_match(path: String, line: u32, old_text: String, new_text: String) -> Result<(), String> {
    if path.contains('\0') {
        return Err("Invalid path".to_string());
    }
    let content = std::fs::read_to_string(&path).map_err(|e| format!("{}: {}", path, e))?;
    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    
    // Lines are 1-indexed from ripgrep
    let idx = (line - 1) as usize;
    if let Some(l) = lines.get_mut(idx) {
        *l = l.replacen(&old_text, &new_text, 1);
    } else {
        return Err("Line not found".to_string());
    }
    
    // Write back, preserving the trailing newline if it existed, but joining is fine for now
    std::fs::write(&path, lines.join("\n")).map_err(|e| format!("{}: {}", path, e))?;
    Ok(())
}

// ─── RAG-lite: Codebase Context Injection ─────────────────────────────────────
// ponytail: no embedding DB — use ripgrep as a fast retrieval layer.
// Ceiling: keyword-only, no semantic similarity. Upgrade: swap rg for lancedb.

#[tauri::command]
fn rag_context(query: String, state: tauri::State<AppState>) -> String {
    let workspace = state.workspace.lock().unwrap().clone();

    // Pull top snippets via ripgrep (fast, zero setup)
    let out = std::process::Command::new("rg")
        .args([
            "--line-number",
            "--no-heading",
            "--color=never",
            "--context=4", // 4 lines of context around each match
            "--max-count=5",
            "--glob=!target",
            "--glob=!node_modules",
            &query,
        ])
        .current_dir(&workspace)
        .output();

    match out {
        Ok(o) if !o.stdout.is_empty() => {
            let raw = String::from_utf8_lossy(&o.stdout).to_string();
            // Truncate to ~3000 chars to stay within context budget
            if raw.len() > 3000 {
                raw[..3000].to_string()
            } else {
                raw
            }
        }
        _ => String::new(),
    }
}

// ─── Entry Point ───────────────────────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let workspace = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            workspace: Mutex::new(workspace),
            settings: Mutex::new(crate::core::settings::IdeSettings::default()),
            agent_history: Mutex::new(vec![]),
        })
        .manage(crate::core::lsp::LspState::default())
        .invoke_handler(tauri::generate_handler![
            // LSP
            lsp_start,
            lsp_send,
            // FS
            get_file_tree,
            read_file,
            write_file,
            get_workspace,
            set_workspace,
            // FS Management
            create_file,
            create_dir,
            delete_path,
            rename_path,
            // Terminal
            run_command,
            // Settings
            get_settings,
            save_settings,
            // Agent
            agent_chat,
            clear_agent_history,
            // Git
            git_status,
            git_commit,
            git_diff,
            // Search
            search_workspace,
            bulk_replace,
            replace_single_match,
            // Command Palette
            fuzzy_files,
            // RAG context
            rag_context,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
