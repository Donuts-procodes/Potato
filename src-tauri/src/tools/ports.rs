use serde::Serialize;
use std::process::Command;

#[derive(Serialize, Clone, Debug)]
pub struct PortEntry {
    pub port: u16,
    pub process_name: String,
    pub pid: u32,
    pub address: String,
}

#[tauri::command]
pub fn get_active_ports() -> Result<Vec<PortEntry>, String> {
    let mut ports = Vec::new();

    // Run netstat to get active TCP listening ports on Windows
    let output = Command::new("netstat")
        .args(&["-ano", "-p", "tcp"])
        .output()
        .map_err(|e| e.to_string())?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("TCP") && trimmed.contains("LISTENING") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 5 {
                let local_addr = parts[1];
                let pid_str = parts[4];

                if let Ok(pid) = pid_str.parse::<u32>() {
                    if let Some(port_idx) = local_addr.rfind(':') {
                        if let Ok(port) = local_addr[port_idx + 1..].parse::<u16>() {
                            let process_name = get_process_name(pid);
                            ports.push(PortEntry {
                                port,
                                process_name,
                                pid,
                                address: local_addr[..port_idx].to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // Sort by port number ascending
    ports.sort_by_key(|p| p.port);
    // Deduplicate by port
    ports.dedup_by_key(|p| p.port);

    Ok(ports)
}

#[tauri::command]
pub fn kill_port_process(pid: u32) -> Result<(), String> {
    if pid == 0 {
        return Err("Cannot kill system process (PID 0)".to_string());
    }

    let status = Command::new("taskkill")
        .args(&["/F", "/PID", &pid.to_string()])
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("Failed to kill process with PID {}", pid))
    }
}

fn get_process_name(pid: u32) -> String {
    if pid == 0 {
        return "System Idle".to_string();
    }
    if pid == 4 {
        return "System".to_string();
    }

    let output = Command::new("tasklist")
        .args(&["/FI", &format!("PID eq {}", pid), "/FO", "CSV", "/NH"])
        .output();

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        if let Some(first_line) = stdout.lines().next() {
            let parts: Vec<&str> = first_line.split(',').collect();
            if !parts.is_empty() {
                return parts[0].trim_matches('"').to_string();
            }
        }
    }

    format!("PID {}", pid)
}
