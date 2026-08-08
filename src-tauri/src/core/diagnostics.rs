use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;
use tauri::Emitter;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompilerDiagnostic {
    pub path: String,
    #[serde(rename = "startLine")]
    pub start_line: u32,
    #[serde(rename = "endLine")]
    pub end_line: u32,
    pub message: String,
    pub severity: String, // "error" | "warning" | "info"
    pub source: String,
}

pub fn run_workspace_diagnostics(workspace_path: PathBuf, app_handle: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut diagnostics = vec![];

        // 1. Rust Cargo Check
        if workspace_path.join("Cargo.toml").exists() {
            if let Ok(output) = Command::new("cargo")
                .args(["check", "--message-format=json"])
                .current_dir(&workspace_path)
                .output()
            {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
                        if value["reason"] == "compiler-message" {
                            let msg = &value["message"];
                            let message_text = msg["message"].as_str().unwrap_or_default().to_string();
                            let level = msg["level"].as_str().unwrap_or("error");

                            let severity = match level {
                                "error" => "error",
                                "warning" => "warning",
                                _ => "info",
                            };

                            if let Some(spans) = msg["spans"].as_array() {
                                for span in spans {
                                    if span["is_primary"].as_bool().unwrap_or(false) {
                                        let rel_file = span["file_name"].as_str().unwrap_or_default();
                                        let abs_path = workspace_path.join(rel_file).to_string_lossy().to_string();
                                        let line_start = span["line_start"].as_u64().unwrap_or(1) as u32;
                                        let line_end = span["line_end"].as_u64().unwrap_or(line_start as u64) as u32;

                                        diagnostics.push(CompilerDiagnostic {
                                            path: abs_path,
                                            start_line: line_start,
                                            end_line: line_end,
                                            message: message_text.clone(),
                                            severity: severity.to_string(),
                                            source: "cargo check".to_string(),
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Emit background diagnostics event to frontend
        let _ = app_handle.emit("diagnostics-update", diagnostics);
    });
}
