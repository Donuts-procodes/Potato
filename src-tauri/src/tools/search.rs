use crossbeam_channel::Sender;
use std::path::PathBuf;
use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub struct SearchResult {
    pub file_path: PathBuf,
    pub line_number: usize,
    pub content: String,
}

pub fn search_project_async(workspace: PathBuf, query: String, tx: Sender<Vec<SearchResult>>) {
    if query.trim().is_empty() {
        let _ = tx.send(Vec::new());
        return;
    }

    std::thread::spawn(move || {
        let output = Command::new("rg")
            .arg("-n")
            .arg("--no-heading")
            .arg("--color=never")
            .arg(&query)
            .current_dir(&workspace)
            .output();

        let mut results = Vec::new();

        if let Ok(output) = output {
            if let Ok(text) = String::from_utf8(output.stdout) {
                for line in text.lines().take(200) {
                    // Limit results
                    // Format: filepath:linenumber:content
                    let parts: Vec<&str> = line.splitn(3, ':').collect();
                    if parts.len() == 3 {
                        if let Ok(line_num) = parts[1].parse::<usize>() {
                            results.push(SearchResult {
                                file_path: workspace.join(parts[0]),
                                line_number: line_num,
                                content: parts[2].trim().to_string(),
                            });
                        }
                    }
                }
            }
        }

        // Even if rg fails (e.g. not found), we just return empty results for now
        let _ = tx.send(results);
    });
}
