use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;
use tauri::Emitter;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaskNotificationPayload {
    pub task_id: String,
    pub name: String,
    pub status: String, // "running" | "success" | "failed"
    pub message: String,
}

pub fn run_background_task(
    task_id: String,
    name: String,
    command_line: String,
    workspace_path: PathBuf,
    app_handle: tauri::AppHandle,
) {
    std::thread::spawn(move || {
        let _ = app_handle.emit(
            "task-status",
            TaskNotificationPayload {
                task_id: task_id.clone(),
                name: name.clone(),
                status: "running".to_string(),
                message: format!("Started background task: {}", name),
            },
        );

        let output = if cfg!(target_os = "windows") {
            Command::new("powershell")
                .args(["-NoProfile", "-Command", &command_line])
                .current_dir(&workspace_path)
                .output()
        } else {
            Command::new("sh")
                .args(["-c", &command_line])
                .current_dir(&workspace_path)
                .output()
        };

        match output {
            Ok(out) => {
                let code = out.status.code().unwrap_or(-1);
                let is_success = out.status.success();

                let status_str = if is_success { "success" } else { "failed" };
                let msg = if is_success {
                    format!("Task '{}' completed successfully (exit code 0).", name)
                } else {
                    format!("Task '{}' failed with exit code {}.", name, code)
                };

                let _ = app_handle.emit(
                    "task-status",
                    TaskNotificationPayload {
                        task_id,
                        name,
                        status: status_str.to_string(),
                        message: msg,
                    },
                );
            }
            Err(e) => {
                let _ = app_handle.emit(
                    "task-status",
                    TaskNotificationPayload {
                        task_id,
                        name: name.clone(),
                        status: "failed".to_string(),
                        message: format!("Failed to launch task '{}': {}", name, e),
                    },
                );
            }
        }
    });
}
