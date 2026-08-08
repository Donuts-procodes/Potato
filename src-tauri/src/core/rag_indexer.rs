use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::Emitter;
use walkdir::WalkDir;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CodeChunk {
    pub file_path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub content: String,
    pub keywords: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CodebaseIndex {
    pub total_chunks: usize,
    pub chunks: Vec<CodeChunk>,
}

fn extract_keywords(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| w.len() > 2)
        .map(|w| w.to_lowercase())
        .collect();
    words.sort();
    words.dedup();
    words
}

pub fn index_workspace_codebase(workspace_path: PathBuf, app_handle: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut chunks = vec![];

        for entry in WalkDir::new(&workspace_path)
            .max_depth(8)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let path_str = path.to_string_lossy().to_string();

            // Skip build noise
            if path_str.contains(".git")
                || path_str.contains("node_modules")
                || path_str.contains("\\target\\")
                || path_str.contains("/target/")
                || path_str.contains("__pycache__")
                || path_str.contains(".potato")
            {
                continue;
            }

            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !["rs", "ts", "tsx", "js", "jsx", "py", "svelte", "json", "toml", "md", "css", "html"].contains(&ext) {
                continue;
            }

            if let Ok(content) = fs::read_to_string(path) {
                let lines: Vec<&str> = content.lines().collect();
                let chunk_size = 20;

                for (i, chunk_lines) in lines.chunks(chunk_size).enumerate() {
                    let start_line = i * chunk_size + 1;
                    let end_line = start_line + chunk_lines.len() - 1;
                    let chunk_text = chunk_lines.join("\n");
                    let keywords = extract_keywords(&chunk_text);

                    let rel_path = path
                        .strip_prefix(&workspace_path)
                        .unwrap_or(path)
                        .to_string_lossy()
                        .replace('\\', "/");

                    chunks.push(CodeChunk {
                        file_path: rel_path,
                        start_line,
                        end_line,
                        content: chunk_text,
                        keywords,
                    });
                }
            }
        }

        let index = CodebaseIndex {
            total_chunks: chunks.len(),
            chunks,
        };

        // Cache to workspace .potato directory
        let potato_dir = workspace_path.join(".potato");
        let _ = fs::create_dir_all(&potato_dir);
        let index_file = potato_dir.join("rag_index.json");
        if let Ok(json) = serde_json::to_string_pretty(&index) {
            let _ = fs::write(index_file, json);
        }

        // Emit status update to UI
        let _ = app_handle.emit("rag-index-status", index.total_chunks);
    });
}

pub fn search_semantic_chunks(workspace_path: &PathBuf, query: &str) -> String {
    let index_file = workspace_path.join(".potato").join("rag_index.json");
    if !index_file.exists() {
        return String::new();
    }

    let Ok(content) = fs::read_to_string(index_file) else {
        return String::new();
    };

    let Ok(index) = serde_json::from_str::<CodebaseIndex>(&content) else {
        return String::new();
    };

    let query_words = extract_keywords(query);
    let mut scored_chunks: Vec<(usize, &CodeChunk)> = index
        .chunks
        .iter()
        .map(|chunk| {
            let mut score = 0;
            for qw in &query_words {
                if chunk.keywords.contains(qw) {
                    score += 5;
                }
                if chunk.file_path.to_lowercase().contains(qw) {
                    score += 10;
                }
            }
            (score, chunk)
        })
        .filter(|(score, _)| *score > 0)
        .collect();

    scored_chunks.sort_by(|a, b| b.0.cmp(&a.0));

    let top_snippets: Vec<String> = scored_chunks
        .into_iter()
        .take(5)
        .map(|(_, chunk)| {
            format!(
                "--- File: {} (Lines {}-{}) ---\n{}",
                chunk.file_path, chunk.start_line, chunk.end_line, chunk.content
            )
        })
        .collect();

    top_snippets.join("\n\n")
}
