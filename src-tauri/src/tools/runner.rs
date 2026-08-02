use crate::core::config::ProjectConfig;
use std::path::Path;

pub fn get_file_emoji<'a>(filename: &str, config: &'a ProjectConfig) -> &'a str {
    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    if let Some(emoji) = config.emojis.get(ext) {
        return emoji;
    }

    match ext {
        "rs" => "🦀",
        "js" | "mjs" | "cjs" => "🟨",
        "ts" | "tsx" => "🔷",
        "html" | "htm" => "🌐",
        "css" | "scss" => "🎨",
        "json" => "📋",
        "toml" => "⚙️",
        "md" => "📝",
        "py" => "🐍",
        _ => "📄",
    }
}

pub fn escape_path_impl(path_str: &str, is_windows: bool) -> String {
    if is_windows {
        // PowerShell escaping: wrap in single quotes, double any internal single quotes
        let escaped = path_str.replace('\'', "''");
        format!("'{}'", escaped)
    } else {
        // Unix single-quote escaping: wrap in single quotes, escape internal single quotes via '\''
        let escaped = path_str.replace('\'', "'\\''");
        format!("'{}'", escaped)
    }
}

#[allow(dead_code)]
pub fn escape_path(path: &Path) -> String {
    escape_path_impl(&path.to_string_lossy(), cfg!(target_os = "windows"))
}

pub fn has_cargo_toml(path: &Path) -> bool {
    let mut current = path.parent();
    while let Some(dir) = current {
        if dir.join("Cargo.toml").exists() {
            return true;
        }
        current = dir.parent();
    }
    false
}

pub fn get_run_command_impl(path: &Path, is_windows: bool, config: &ProjectConfig) -> String {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let escaped = escape_path_impl(&path.to_string_lossy(), is_windows);

    if let Some(runner_cmd) = config.runners.get(ext) {
        let run_cmd = runner_cmd.replace("{}", &escaped);
        return format!("{}\r\n", run_cmd);
    }

    match ext {
        "py" => format!("python {}\r\n", escaped),
        "js" => format!("node {}\r\n", escaped),
        "ts" => format!("ts-node {}\r\n", escaped),
        "go" => format!("go run {}\r\n", escaped),
        "rs" => {
            if has_cargo_toml(path) {
                "cargo run\r\n".to_string()
            } else {
                let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
                if is_windows {
                    let out_exe = format!("{}.exe", out_name);
                    let escaped_out_exe = escape_path_impl(&out_exe, true);
                    let run_cmd = escape_path_impl(&format!(".\\{}", out_exe), true);
                    format!(
                        "rustc {} -o {} ; if ($?) {{ & {} }}\r\n",
                        escaped, escaped_out_exe, run_cmd
                    )
                } else {
                    let escaped_out = escape_path_impl(&out_name, false);
                    let run_cmd = escape_path_impl(&format!("./{}", out_name), false);
                    format!("rustc {} -o {} && {}\r\n", escaped, escaped_out, run_cmd)
                }
            }
        }
        "c" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                let out_exe = format!("{}.exe", out_name);
                let escaped_out_exe = escape_path_impl(&out_exe, true);
                let run_cmd = escape_path_impl(&format!(".\\{}", out_exe), true);
                format!(
                    "gcc {} -o {} ; if ($?) {{ & {} }}\r\n",
                    escaped, escaped_out_exe, run_cmd
                )
            } else {
                let escaped_out = escape_path_impl(&out_name, false);
                let run_cmd = escape_path_impl(&format!("./{}", out_name), false);
                format!("gcc {} -o {} && {}\r\n", escaped, escaped_out, run_cmd)
            }
        }
        "cpp" | "cc" | "cxx" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                let out_exe = format!("{}.exe", out_name);
                let escaped_out_exe = escape_path_impl(&out_exe, true);
                let run_cmd = escape_path_impl(&format!(".\\{}", out_exe), true);
                format!(
                    "g++ {} -o {} ; if ($?) {{ & {} }}\r\n",
                    escaped, escaped_out_exe, run_cmd
                )
            } else {
                let escaped_out = escape_path_impl(&out_name, false);
                let run_cmd = escape_path_impl(&format!("./{}", out_name), false);
                format!("g++ {} -o {} && {}\r\n", escaped, escaped_out, run_cmd)
            }
        }
        "bat" | "cmd" => {
            if is_windows {
                format!("& {}\r\n", escaped)
            } else {
                format!("sh {}\r\n", escaped)
            }
        }
        "ps1" => {
            if is_windows {
                format!("& {}\r\n", escaped)
            } else {
                format!("powershell {}\r\n", escaped)
            }
        }
        "sh" => {
            format!("sh {}\r\n", escaped)
        }
        _ => {
            if is_windows {
                format!("Write-Host 'No runner configured for .{} files.'\r\n", ext)
            } else {
                format!("echo 'No runner configured for .{} files.'\r\n", ext)
            }
        }
    }
}

pub fn get_run_command(path: &Path, config: &ProjectConfig) -> String {
    get_run_command_impl(path, cfg!(target_os = "windows"), config)
}

pub fn get_debug_command_impl(path: &Path, is_windows: bool, config: &ProjectConfig) -> String {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let escaped = escape_path_impl(&path.to_string_lossy(), is_windows);

    if let Some(debug_cmd) = config.debuggers.get(ext) {
        let cmd = debug_cmd.replace("{}", &escaped);
        return format!("{}\r\n", cmd);
    }

    match ext {
        "rs" => {
            if has_cargo_toml(path) {
                "cargo build\r\n".to_string()
            } else {
                format!("rustc {}\r\n", escaped)
            }
        }
        "c" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                let escaped_out_exe = escape_path_impl(&format!("{}.exe", out_name), true);
                format!("gcc {} -o {}\r\n", escaped, escaped_out_exe)
            } else {
                let escaped_out = escape_path_impl(&out_name, false);
                format!("gcc {} -o {}\r\n", escaped, escaped_out)
            }
        }
        "cpp" | "cc" | "cxx" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                let escaped_out_exe = escape_path_impl(&format!("{}.exe", out_name), true);
                format!("g++ {} -o {}\r\n", escaped, escaped_out_exe)
            } else {
                let escaped_out = escape_path_impl(&out_name, false);
                format!("g++ {} -o {}\r\n", escaped, escaped_out)
            }
        }
        _ => {
            if has_cargo_toml(path) {
                "cargo build\r\n".to_string()
            } else {
                if is_windows {
                    format!(
                        "Write-Host 'No build runner configured for .{} files.'\r\n",
                        ext
                    )
                } else {
                    format!("echo 'No build runner configured for .{} files.'\r\n", ext)
                }
            }
        }
    }
}

pub fn get_debug_command(path: &Path, config: &ProjectConfig) -> String {
    get_debug_command_impl(path, cfg!(target_os = "windows"), config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_path_impl() {
        // Windows/PowerShell escaping: double single quotes, wrap in single quotes
        assert_eq!(
            escape_path_impl("C:\\My Path\\With'Quote.py", true),
            "'C:\\My Path\\With''Quote.py'"
        );
        // Unix escaping: wrap in single quotes, replace ' with '\''
        assert_eq!(
            escape_path_impl("/usr/bin/my path/with'quote.py", false),
            "'/usr/bin/my path/with'\\''quote.py'"
        );
    }

    #[test]
    fn test_get_run_command_impl() {
        let config = ProjectConfig::default();
        // Python run command on Windows
        let py_win = std::path::PathBuf::from("C:\\my dir\\script.py");
        assert_eq!(
            get_run_command_impl(&py_win, true, &config),
            "python 'C:\\my dir\\script.py'\r\n"
        );

        // Go run command on Unix
        let go_unix = std::path::PathBuf::from("/usr/src/main.go");
        assert_eq!(
            get_run_command_impl(&go_unix, false, &config),
            "go run '/usr/src/main.go'\r\n"
        );

        // JS run command with spaces and quotes in path on Windows
        let js_win = std::path::PathBuf::from("C:\\dir's space\\app.js");
        assert_eq!(
            get_run_command_impl(&js_win, true, &config),
            "node 'C:\\dir''s space\\app.js'\r\n"
        );

        // C run command with spaces (Security Fix)
        let c_win = std::path::PathBuf::from("C:\\dir\\my app.c");
        assert_eq!(
            get_run_command_impl(&c_win, true, &config),
            "gcc 'C:\\dir\\my app.c' -o 'my app.exe' ; if ($?) { & '.\\my app.exe' }\r\n"
        );
    }
}
