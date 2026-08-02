use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub enum GitStatus {
    Modified,
    Added,
    Deleted,
    Untracked,
}

#[derive(Clone, Debug)]
pub struct GitFile {
    pub path: PathBuf,
    pub status: GitStatus,
    pub staged: bool,
}

pub fn get_status(workspace: &Path) -> Vec<GitFile> {
    let mut files = Vec::new();

    if let Ok(output) = Command::new("git")
        .args(&["status", "--porcelain"])
        .current_dir(workspace)
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.len() > 3 {
                let status_chars = &line[0..2];
                let file_path = &line[3..];

                let staged = status_chars.chars().next().unwrap() != ' '
                    && status_chars.chars().next().unwrap() != '?';

                let status = if status_chars.contains('M') {
                    GitStatus::Modified
                } else if status_chars.contains('A') {
                    GitStatus::Added
                } else if status_chars.contains('D') {
                    GitStatus::Deleted
                } else {
                    GitStatus::Untracked
                };

                files.push(GitFile {
                    path: PathBuf::from(file_path),
                    status,
                    staged,
                });
            }
        }
    }

    files
}

pub fn stage_file(workspace: &Path, file: &Path) -> Result<(), String> {
    let status = Command::new("git")
        .args(&["add", file.to_string_lossy().as_ref()])
        .current_dir(workspace)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err("Failed to stage file".into())
    }
}

pub fn unstage_file(workspace: &Path, file: &Path) -> Result<(), String> {
    let status = Command::new("git")
        .args(&["reset", "HEAD", file.to_string_lossy().as_ref()])
        .current_dir(workspace)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err("Failed to unstage file".into())
    }
}

pub fn commit(workspace: &Path, message: &str) -> Result<(), String> {
    let status = Command::new("git")
        .args(&["commit", "-m", message])
        .current_dir(workspace)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err("Failed to commit".into())
    }
}
