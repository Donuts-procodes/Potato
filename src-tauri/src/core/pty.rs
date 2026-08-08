use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

pub struct PtyInstance {
    master: Box<dyn portable_pty::MasterPty + Send>,
    writer: Box<dyn std::io::Write + Send>,
}

pub struct PtyState {
    pub ptys: Arc<Mutex<HashMap<u32, PtyInstance>>>,
}

impl PtyState {
    pub fn new() -> Self {
        Self {
            ptys: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

#[tauri::command]
pub fn spawn_pty(
    id: u32,
    shell: String,
    cols: u16,
    rows: u16,
    cwd: String,
    state: State<'_, PtyState>,
    app_handle: AppHandle,
) -> Result<(), String> {
    let pty_system = NativePtySystem::default();

    let pair = pty_system
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| e.to_string())?;

    let mut actual_shell = shell.clone();
    if shell == "bash" || shell == "default" || shell.is_empty() {
        #[cfg(target_os = "windows")]
        {
            let git_bash = "C:\\Program Files\\Git\\bin\\bash.exe";
            if std::path::Path::new(git_bash).exists() {
                actual_shell = git_bash.to_string();
            } else {
                actual_shell = "powershell.exe".to_string();
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            if let Ok(sh) = std::env::var("SHELL") {
                actual_shell = sh;
            } else if std::path::Path::new("/bin/zsh").exists() {
                actual_shell = "/bin/zsh".to_string();
            } else {
                actual_shell = "/bin/bash".to_string();
            }
        }
    }

    let mut cmd = CommandBuilder::new(actual_shell);
    cmd.cwd(cwd);

    let _child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
    drop(pair.slave); // Important: drop slave so reader gets EOF when child exits

    let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
    // using take_writer instead of try_clone_writer as MasterPty doesn't implement try_clone_writer
    let writer = pair.master.take_writer().map_err(|e| e.to_string())?;

    state.ptys.lock().unwrap().insert(
        id,
        PtyInstance {
            master: pair.master,
            writer,
        },
    );

    // Read thread
    std::thread::spawn(move || {
        let mut buf = [0u8; 1024];
        loop {
            match reader.read(&mut buf) {
                Ok(n) if n > 0 => {
                    let data = buf[..n].to_vec();
                    let _ = app_handle.emit(&format!("pty-data-{}", id), data);
                }
                Ok(_) | Err(_) => {
                    let _ = app_handle.emit(&format!("pty-exit-{}", id), ());
                    break;
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub fn write_pty(id: u32, data: String, state: State<'_, PtyState>) -> Result<(), String> {
    let mut ptys = state.ptys.lock().unwrap();
    if let Some(instance) = ptys.get_mut(&id) {
        instance.writer.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
        instance.writer.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn resize_pty(id: u32, cols: u16, rows: u16, state: State<'_, PtyState>) -> Result<(), String> {
    let mut ptys = state.ptys.lock().unwrap();
    if let Some(instance) = ptys.get_mut(&id) {
        let _ = instance
            .master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
    }
    Ok(())
}
