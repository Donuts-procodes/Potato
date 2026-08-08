use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use reqwest_eventsource::{Event, RequestBuilderExt};
use futures_util::StreamExt;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChatMessage {
    pub role: String,
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ToolCall {
    pub id: String,
    pub r#type: String, // usually "function"
    pub function: FunctionCall,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ChatCompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub tools: Option<Vec<Value>>,
    pub tool_choice: Option<String>,
    pub stream: bool,
}

#[derive(Deserialize, Debug)]
pub struct StreamChunk {
    pub choices: Vec<StreamChoice>,
}
#[derive(Deserialize, Debug)]
pub struct StreamChoice {
    pub delta: StreamDelta,
}
#[derive(Deserialize, Debug)]
pub struct StreamDelta {
    pub content: Option<String>,
    pub tool_calls: Option<Vec<StreamToolCall>>,
}
#[derive(Deserialize, Debug)]
pub struct StreamToolCall {
    pub index: usize,
    pub id: Option<String>,
    pub function: Option<StreamFunction>,
}
#[derive(Deserialize, Debug)]
pub struct StreamFunction {
    pub name: Option<String>,
    pub arguments: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct ChatCompletionResponse {
    pub choices: Vec<Choice>,
}

#[derive(Deserialize, Debug)]
pub struct Choice {
    pub message: ChatMessage,
}

pub struct AgentClient {
    pub base_url: String,
    pub api_key: String,
    pub client: Client,
    pub model: String,
    pub custom_tools: Vec<crate::core::settings::CustomTool>,
}

impl AgentClient {
    pub fn new(
        base_url: String,
        api_key: String,
        custom_tools: Vec<crate::core::settings::CustomTool>,
    ) -> Self {
        Self {
            base_url,
            api_key,
            client: Client::new(),
            model: "gpt-4o-mini".to_string(), // Default, can be configurable
            custom_tools,
        }
    }

    pub fn get_tools(&self) -> Vec<Value> {
        let mut tools = vec![
            json!({
                "type": "function",
                "function": {
                    "name": "list_dir",
                    "description": "Lists the files and subdirectories inside a directory in the workspace.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "The relative directory path (defaults to '.' for root)"
                            }
                        }
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "read_file",
                    "description": "Reads the contents of a file in the workspace.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "The relative path to the file"
                            }
                        },
                        "required": ["path"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "search_code",
                    "description": "Searches the codebase for a text pattern using Ripgrep.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "query": {
                                "type": "string",
                                "description": "The search query (regex allowed)"
                            }
                        },
                        "required": ["query"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "rag_semantic_search",
                    "description": "Performs RAG semantic vector search across the indexed codebase chunks.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "query": {
                                "type": "string",
                                "description": "Semantic query describing concepts, functions, or features to find"
                            }
                        },
                        "required": ["query"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "write_file",
                    "description": "Creates or completely overwrites a file in the workspace.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "The relative path to the file"
                            },
                            "content": {
                                "type": "string",
                                "description": "The complete content to write"
                            }
                        },
                        "required": ["path", "content"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "edit_file",
                    "description": "Replaces a specific snippet of text in a file with new content.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "The relative path to the file"
                            },
                            "target_content": {
                                "type": "string",
                                "description": "The exact string in the file to replace"
                            },
                            "replacement_content": {
                                "type": "string",
                                "description": "The new replacement string"
                            }
                        },
                        "required": ["path", "target_content", "replacement_content"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "create_directory",
                    "description": "Creates a directory folder structure in the workspace.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "The relative path of the directory to create"
                            }
                        },
                        "required": ["path"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "delete_path",
                    "description": "Deletes a file or directory folder from the workspace.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "The relative path of the file or folder to delete"
                            }
                        },
                        "required": ["path"]
                    }
                }
            }),
            json!({
                "type": "function",
                "function": {
                    "name": "run_terminal_command",
                    "description": "Runs a terminal command (PowerShell / shell) in the workspace directory.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "command": {
                                "type": "string",
                                "description": "The shell command string to execute"
                            }
                        },
                        "required": ["command"]
                    }
                }
            }),
        ];

        // Add custom bash tools
        for t in &self.custom_tools {
            let safe_name = t.name.replace(" ", "_").replace("-", "_").to_lowercase();
            if !safe_name.is_empty() {
                tools.push(json!({
                    "type": "function",
                    "function": {
                        "name": safe_name,
                        "description": t.description,
                        "parameters": {
                            "type": "object",
                            "properties": {}
                        }
                    }
                }));
            }
        }

        tools
    }

    pub async fn chat_completion(&self, messages: &[ChatMessage], on_event: &tauri::ipc::Channel<crate::AgentEvent>) -> Result<ChatMessage, String> {
        let req = ChatCompletionRequest {
            model: self.model.clone(),
            messages: messages.to_vec(),
            tools: Some(self.get_tools()),
            tool_choice: Some("auto".to_string()),
            stream: true,
        };

        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let req_builder = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&req);

        let mut es = req_builder.eventsource().map_err(|e| e.to_string())?;

        let mut final_content = String::new();
        let mut tool_calls: std::collections::HashMap<usize, ToolCall> = std::collections::HashMap::new();

        while let Some(event_res) = es.next().await {
            match event_res {
                Ok(Event::Message(msg)) => {
                    if msg.data == "[DONE]" {
                        break;
                    }
                    if let Ok(chunk) = serde_json::from_str::<StreamChunk>(&msg.data) {
                        if let Some(choice) = chunk.choices.first() {
                            if let Some(ref text) = choice.delta.content {
                                final_content.push_str(text);
                                let _ = on_event.send(crate::AgentEvent::Token(text.clone()));
                            }
                            if let Some(ref tcs) = choice.delta.tool_calls {
                                for tc in tcs {
                                    let entry = tool_calls.entry(tc.index).or_insert_with(|| ToolCall {
                                        id: tc.id.clone().unwrap_or_default(),
                                        r#type: "function".to_string(),
                                        function: FunctionCall {
                                            name: String::new(),
                                            arguments: String::new(),
                                        }
                                    });
                                    if let Some(ref func) = tc.function {
                                        if let Some(name) = &func.name {
                                            entry.function.name.push_str(name);
                                        }
                                        if let Some(args) = &func.arguments {
                                            entry.function.arguments.push_str(args);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(Event::Open) => {}
                Err(e) => return Err(format!("Stream error: {}", e)),
            }
        }
        
        let mut sorted_tools: Vec<(usize, ToolCall)> = tool_calls.into_iter().collect();
        sorted_tools.sort_by_key(|k| k.0);
        let final_tools: Vec<ToolCall> = sorted_tools.into_iter().map(|(_, v)| v).collect();
        
        let tool_calls_opt = if final_tools.is_empty() { None } else { Some(final_tools) };
        let content_opt = if final_content.is_empty() && tool_calls_opt.is_some() { None } else { Some(final_content) };
        
        Ok(ChatMessage {
            role: "assistant".to_string(),
            content: content_opt,
            tool_calls: tool_calls_opt,
            tool_call_id: None,
        })
    }

    pub async fn execute_tool(
        &self,
        name: &str,
        arguments: &str,
        workspace_path: &PathBuf,
        state: &crate::AppState,
        on_event: &tauri::ipc::Channel<crate::AgentEvent>,
    ) -> String {
        match name {
            "list_dir" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                let rel_path = match args {
                    Ok(ref val) => val.get("path").and_then(|v| v.as_str()).unwrap_or("."),
                    Err(_) => ".",
                };
                let target_dir = workspace_path.join(rel_path);
                match std::fs::read_dir(&target_dir) {
                    Ok(entries) => {
                        let mut items = vec![];
                        for entry in entries.filter_map(|e| e.ok()) {
                            let ft = entry.file_type();
                            let name = entry.file_name().to_string_lossy().to_string();
                            let meta = entry.metadata();
                            if let Ok(type_info) = ft {
                                if type_info.is_dir() {
                                    items.push(format!("[DIR]  {}", name));
                                } else {
                                    let size = meta.map(|m| m.len()).unwrap_or(0);
                                    items.push(format!("[FILE] {} ({} bytes)", name, size));
                                }
                            }
                        }
                        items.sort();
                        if items.is_empty() {
                            format!("Directory '{}' is empty.", rel_path)
                        } else {
                            format!("Contents of '{}':\n{}", rel_path, items.join("\n"))
                        }
                    }
                    Err(e) => format!("Error reading directory '{}': {}", rel_path, e),
                }
            }
            "read_file" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let Some(path_str) = val.get("path").and_then(|v| v.as_str()) {
                        let full_path = workspace_path.join(path_str);
                        return match std::fs::read_to_string(&full_path) {
                            Ok(content) => content,
                            Err(e) => format!("Error reading file: {}", e),
                        };
                    }
                }
                "Invalid arguments for read_file".to_string()
            }
            "search_code" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let Some(query) = val.get("query").and_then(|v| v.as_str()) {
                        let output = std::process::Command::new("rg")
                            .arg("--line-number")
                            .arg("--no-heading")
                            .arg(query)
                            .current_dir(workspace_path)
                            .output();

                        return match output {
                            Ok(out) => String::from_utf8_lossy(&out.stdout).into_owned(),
                            Err(e) => format!("Ripgrep error: {}", e),
                        };
                    }
                }
                "Invalid arguments for search_code".to_string()
            }
            "rag_semantic_search" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let Some(query) = val.get("query").and_then(|v| v.as_str()) {
                        let results = crate::core::rag_indexer::search_semantic_chunks(workspace_path, query);
                        if results.is_empty() {
                            return "No relevant codebase chunks found for query in RAG index.".to_string();
                        }
                        return results;
                    }
                }
                "Invalid arguments for rag_semantic_search".to_string()
            }
            "write_file" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let (Some(path_str), Some(content_str)) = (
                        val.get("path").and_then(|v| v.as_str()),
                        val.get("content").and_then(|v| v.as_str()),
                    ) {
                        let full_path = workspace_path.join(path_str);
                        let original = std::fs::read_to_string(&full_path).unwrap_or_default();
                        
                        let (tx, rx) = tokio::sync::oneshot::channel();
                        *state.diff_tx.lock().unwrap() = Some(tx);
                        
                        let _ = on_event.send(crate::AgentEvent::DiffProposal {
                            path: path_str.to_string(),
                            original,
                            new: content_str.to_string(),
                        });

                        match rx.await {
                            Ok(true) => {
                                return match std::fs::write(&full_path, content_str) {
                                    Ok(_) => "User Accepted. Successfully wrote file.".to_string(),
                                    Err(e) => format!("Error writing file: {}", e),
                                }
                            }
                            Ok(false) => {
                                return "User Rejected the edit. Propose a different change or ask for clarification.".to_string();
                            }
                            Err(_) => {
                                return "Internal error: Diff resolution channel closed.".to_string();
                            }
                        }
                    }
                }
                "Invalid arguments for write_file".to_string()
            }
            "edit_file" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let (Some(path_str), Some(target), Some(replacement)) = (
                        val.get("path").and_then(|v| v.as_str()),
                        val.get("target_content").and_then(|v| v.as_str()),
                        val.get("replacement_content").and_then(|v| v.as_str()),
                    ) {
                        let full_path = workspace_path.join(path_str);
                        let original = match std::fs::read_to_string(&full_path) {
                            Ok(c) => c,
                            Err(e) => return format!("Error reading target file: {}", e),
                        };

                        if !original.contains(target) {
                            return format!("Target content snippet not found in file '{}'. Ensure exact character match.", path_str);
                        }

                        let modified = original.replace(target, replacement);

                        let (tx, rx) = tokio::sync::oneshot::channel();
                        *state.diff_tx.lock().unwrap() = Some(tx);
                        
                        let _ = on_event.send(crate::AgentEvent::DiffProposal {
                            path: path_str.to_string(),
                            original,
                            new: modified.clone(),
                        });

                        match rx.await {
                            Ok(true) => {
                                return match std::fs::write(&full_path, modified) {
                                    Ok(_) => "User Accepted. Successfully applied file edit.".to_string(),
                                    Err(e) => format!("Error saving edit to file: {}", e),
                                }
                            }
                            Ok(false) => {
                                return "User Rejected the edit. Propose a different change or ask for clarification.".to_string();
                            }
                            Err(_) => {
                                return "Internal error: Diff channel closed.".to_string();
                            }
                        }
                    }
                }
                "Invalid arguments for edit_file".to_string()
            }
            "create_directory" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let Some(path_str) = val.get("path").and_then(|v| v.as_str()) {
                        let full_path = workspace_path.join(path_str);
                        return match std::fs::create_dir_all(&full_path) {
                            Ok(_) => format!("Successfully created directory '{}'", path_str),
                            Err(e) => format!("Error creating directory: {}", e),
                        };
                    }
                }
                "Invalid arguments for create_directory".to_string()
            }
            "delete_path" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let Some(path_str) = val.get("path").and_then(|v| v.as_str()) {
                        let full_path = workspace_path.join(path_str);
                        if full_path.is_dir() {
                            return match std::fs::remove_dir_all(&full_path) {
                                Ok(_) => format!("Successfully deleted directory '{}'", path_str),
                                Err(e) => format!("Error deleting directory: {}", e),
                            };
                        } else {
                            return match std::fs::remove_file(&full_path) {
                                Ok(_) => format!("Successfully deleted file '{}'", path_str),
                                Err(e) => format!("Error deleting file: {}", e),
                            };
                        }
                    }
                }
                "Invalid arguments for delete_path".to_string()
            }
            "run_terminal_command" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let Some(cmd_str) = val.get("command").and_then(|v| v.as_str()) {
                        #[cfg(target_os = "windows")]
                        let output = std::process::Command::new("powershell")
                            .arg("-Command")
                            .arg(cmd_str)
                            .current_dir(workspace_path)
                            .output();

                        #[cfg(not(target_os = "windows"))]
                        let output = std::process::Command::new("sh")
                            .arg("-c")
                            .arg(cmd_str)
                            .current_dir(workspace_path)
                            .output();

                        return match output {
                            Ok(out) => {
                                let stdout = String::from_utf8_lossy(&out.stdout);
                                let stderr = String::from_utf8_lossy(&out.stderr);
                                format!("STDOUT:\n{}\nSTDERR:\n{}", stdout, stderr)
                            }
                            Err(e) => format!("Terminal command execution error: {}", e),
                        };
                    }
                }
                "Invalid arguments for run_terminal_command".to_string()
            }
            _ => {
                // Check if it matches a custom tool
                for t in &self.custom_tools {
                    let safe_name = t.name.replace(" ", "_").replace("-", "_").to_lowercase();
                    if safe_name == name {
                        #[cfg(target_os = "windows")]
                        let output = std::process::Command::new("powershell")
                            .arg("-Command")
                            .arg(&t.command)
                            .current_dir(workspace_path)
                            .output();

                        #[cfg(not(target_os = "windows"))]
                        let output = std::process::Command::new("sh")
                            .arg("-c")
                            .arg(&t.command)
                            .current_dir(workspace_path)
                            .output();

                        return match output {
                            Ok(out) => {
                                let stdout = String::from_utf8_lossy(&out.stdout);
                                let stderr = String::from_utf8_lossy(&out.stderr);
                                format!("STDOUT:\n{}\nSTDERR:\n{}", stdout, stderr)
                            }
                            Err(e) => format!("Failed to execute custom tool '{}': {}", name, e),
                        };
                    }
                }
                format!("Unknown tool: {}", name)
            }
        }
    }
}
