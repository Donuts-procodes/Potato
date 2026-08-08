use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::Duration;
use tauri::Emitter;

#[derive(serde::Serialize, Clone, Debug)]
pub struct FsChangeEvent {
    pub path: String,
    pub kind: String,
}

#[allow(dead_code)]
pub struct WatcherState {
    pub watcher: Mutex<Option<RecommendedWatcher>>,
}

impl WatcherState {
    pub fn new() -> Self {
        Self {
            watcher: Mutex::new(None),
        }
    }
}

pub fn start_workspace_watcher(workspace_path: PathBuf, app_handle: tauri::AppHandle) {
    std::thread::spawn(move || {
        let (tx, rx) = channel();

        let config = Config::default().with_poll_interval(Duration::from_millis(500));
        let mut watcher = match RecommendedWatcher::new(tx, config) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("[FS Watcher] Failed to create watcher: {}", e);
                return;
            }
        };

        if let Err(e) = watcher.watch(&workspace_path, RecursiveMode::Recursive) {
            eprintln!("[FS Watcher] Failed to watch path {:?}: {}", workspace_path, e);
            return;
        }

        println!("[FS Watcher] Active and watching {:?}", workspace_path);

        let mut last_event_time = std::time::Instant::now();

        while let Ok(res) = rx.recv() {
            match res {
                Ok(event) => {
                    // Debounce rapid events (150ms window)
                    if last_event_time.elapsed() < Duration::from_millis(150) {
                        continue;
                    }
                    last_event_time = std::time::Instant::now();

                    for path in event.paths {
                        let path_str = path.to_string_lossy().to_string();

                        // Skip build artifacts and noise
                        if path_str.contains(".git")
                            || path_str.contains("node_modules")
                            || path_str.contains("\\target\\")
                            || path_str.contains("/target/")
                            || path_str.contains("__pycache__")
                            || path_str.contains(".potato")
                        {
                            continue;
                        }

                        let kind_str = match event.kind {
                            EventKind::Create(_) => "create",
                            EventKind::Modify(_) => "modify",
                            EventKind::Remove(_) => "remove",
                            _ => "any",
                        };

                        let payload = FsChangeEvent {
                            path: path_str,
                            kind: kind_str.to_string(),
                        };

                        let _ = app_handle.emit("fs-change", payload);
                    }
                }
                Err(e) => eprintln!("[FS Watcher] Error: {:?}", e),
            }
        }
    });
}
