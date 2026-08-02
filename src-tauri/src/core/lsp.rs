use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};

pub struct LspState {
    pub servers: Mutex<HashMap<String, Arc<Mutex<ChildStdin>>>>,
}

impl Default for LspState {
    fn default() -> Self {
        Self {
            servers: Mutex::new(HashMap::new()),
        }
    }
}

pub fn get_server_command(ext: &str) -> Option<(String, Vec<String>)> {
    match ext {
        "rs" => Some(("rust-analyzer".to_string(), vec![])),
        "ts" | "js" | "svelte" => Some((
            "typescript-language-server".to_string(),
            vec!["--stdio".to_string()],
        )),
        "py" => Some(("pylsp".to_string(), vec![])),
        "go" => Some(("gopls".to_string(), vec![])),
        _ => None,
    }
}

pub fn start_lsp(
    ext: &str,
    app_handle: AppHandle,
    state: tauri::State<'_, LspState>,
) -> Result<(), String> {
    let mut servers = state.servers.lock().unwrap();
    if servers.contains_key(ext) {
        return Ok(()); // Already running
    }

    let (cmd, args) = get_server_command(ext)
        .ok_or_else(|| format!("No language server configured for .{}", ext))?;

    let mut child = Command::new(&cmd)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Hide terminal window on Windows
        .spawn()
        .map_err(|e| format!("Failed to start {}: {}. Is it installed?", cmd, e))?;

    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();

    servers.insert(ext.to_string(), Arc::new(Mutex::new(stdin)));

    // Background thread to read stdout and emit to Tauri
    let ext_clone = ext.to_string();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            match read_lsp_message(&mut reader) {
                Ok(msg) => {
                    // Emit payload to Svelte frontend.
                    let event_name = format!("lsp_message_{}", ext_clone);
                    let _ = app_handle.emit(&event_name, msg);
                }
                Err(_) => break, // Process died or EOF
            }
        }
    });

    Ok(())
}

fn read_lsp_message<R: Read>(reader: &mut BufReader<R>) -> Result<String, String> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            return Err("EOF".into());
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some(rest) = line.strip_prefix("Content-Length: ") {
            length = rest.parse().unwrap_or(0);
        }
    }

    if length == 0 {
        return Err("Invalid Content-Length".into());
    }

    let mut buf = vec![0; length];
    reader.read_exact(&mut buf).map_err(|e| e.to_string())?;
    String::from_utf8(buf).map_err(|e| e.to_string())
}

pub fn send_lsp_message(
    ext: &str,
    message: &str,
    state: tauri::State<'_, LspState>,
) -> Result<(), String> {
    let servers = state.servers.lock().unwrap();
    if let Some(stdin_mutex) = servers.get(ext) {
        let mut stdin = stdin_mutex.lock().unwrap();

        // Wrap JSON-RPC message with LSP headers
        let payload = format!("Content-Length: {}\r\n\r\n{}", message.len(), message);

        stdin
            .write_all(payload.as_bytes())
            .map_err(|e| e.to_string())?;
        stdin.flush().map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err(format!("LSP for .{} is not running", ext))
    }
}
