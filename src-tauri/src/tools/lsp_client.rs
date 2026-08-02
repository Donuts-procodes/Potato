use tokio::process::Command;
use tokio::io::{AsyncReadExt, AsyncWriteExt, AsyncBufReadExt, BufReader};
use serde_json::{json, Value};
use std::process::Stdio;
use crossbeam_channel::Sender;
use crate::engine::state::LspEvent;
use tokio::sync::mpsc;

pub struct LspClient {
    tx: mpsc::UnboundedSender<Value>,
}

impl LspClient {
    pub fn start(cmd: &str, event_tx: Sender<LspEvent>) -> Option<Self> {
        let mut child = Command::new(cmd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .ok()?;

        let mut stdin = child.stdin.take()?;
        let stdout = child.stdout.take()?;

        let (tx, mut rx) = mpsc::unbounded_channel::<Value>();

        // Writer task
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let msg_str = msg.to_string();
                let payload = format!("Content-Length: {}\r\n\r\n{}", msg_str.len(), msg_str);
                if stdin.write_all(payload.as_bytes()).await.is_err() {
                    break;
                }
            }
        });

        // Reader task
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).await.unwrap_or(0) == 0 {
                    break;
                }
                if line.starts_with("Content-Length: ") {
                    let len_str = line.trim_start_matches("Content-Length: ").trim();
                    if let Ok(len) = len_str.parse::<usize>() {
                        // Skip the empty line \r\n
                        let mut empty_line = String::new();
                        let _ = reader.read_line(&mut empty_line).await;

                        let mut buf = vec![0; len];
                        if reader.read_exact(&mut buf).await.is_ok() {
                            if let Ok(value) = serde_json::from_slice::<Value>(&buf) {
                                // Handle diagnostics publish
                                if value["method"] == "textDocument/publishDiagnostics" {
                                    if let Some(uri) = value["params"]["uri"].as_str() {
                                        if let Some(diags) = value["params"]["diagnostics"].as_array() {
                                            let count = diags.len();
                                            let msg = format!("{} diagnostics in {}", count, uri);
                                            let _ = event_tx.send(LspEvent::Diagnostics(msg));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        Some(Self { tx })
    }

    pub fn send_initialize(&self, root_uri: &str) {
        let init_msg = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "processId": std::process::id(),
                "rootUri": root_uri,
                "capabilities": {
                    "textDocument": {
                        "hover": {
                            "dynamicRegistration": true,
                            "contentFormat": ["markdown", "plaintext"]
                        }
                    }
                }
            }
        });
        let _ = self.tx.send(init_msg);
        
        // Follow up with initialized notification
        let initialized_msg = json!({
            "jsonrpc": "2.0",
            "method": "initialized",
            "params": {}
        });
        let _ = self.tx.send(initialized_msg);
    }
    
    pub fn did_open(&self, uri: &str, text: &str) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "languageId": "rust",
                    "version": 1,
                    "text": text
                }
            }
        });
        let _ = self.tx.send(msg);
    }
    
    pub fn did_change(&self, uri: &str, text: &str, version: u32) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didChange",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "version": version
                },
                "contentChanges": [
                    {
                        "text": text
                    }
                ]
            }
        });
        let _ = self.tx.send(msg);
    }
}
