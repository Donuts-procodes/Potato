use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;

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
                    "name": "write_file",
                    "description": "Writes content to a file in the workspace.",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "The relative path to the file"
                            },
                            "content": {
                                "type": "string",
                                "description": "The content to write"
                            }
                        },
                        "required": ["path", "content"]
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

    pub async fn chat_completion(&self, messages: &[ChatMessage]) -> Result<ChatMessage, String> {
        let req = ChatCompletionRequest {
            model: self.model.clone(),
            messages: messages.to_vec(),
            tools: Some(self.get_tools()),
            tool_choice: Some("auto".to_string()),
        };

        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let res = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&req)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !res.status().is_success() {
            let error_text = res.text().await.unwrap_or_default();
            return Err(format!("API Error: {}", error_text));
        }

        let parsed: ChatCompletionResponse = res.json().await.map_err(|e| e.to_string())?;
        if let Some(choice) = parsed.choices.into_iter().next() {
            Ok(choice.message)
        } else {
            Err("No choices returned by API".to_string())
        }
    }

    pub fn execute_tool(&self, name: &str, arguments: &str, workspace_path: &PathBuf) -> String {
        match name {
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
            "write_file" => {
                let args: Result<Value, _> = serde_json::from_str(arguments);
                if let Ok(val) = args {
                    if let (Some(path_str), Some(content_str)) = (
                        val.get("path").and_then(|v| v.as_str()),
                        val.get("content").and_then(|v| v.as_str()),
                    ) {
                        let full_path = workspace_path.join(path_str);
                        return match std::fs::write(&full_path, content_str) {
                            Ok(_) => "Successfully wrote file.".to_string(),
                            Err(e) => format!("Error writing file: {}", e),
                        };
                    }
                }
                "Invalid arguments for write_file".to_string()
            }
            _ => {
                // Check if it matches a custom tool
                for t in &self.custom_tools {
                    let safe_name = t.name.replace(" ", "_").replace("-", "_").to_lowercase();
                    if safe_name == name {
                        let output = std::process::Command::new("powershell")
                            .arg("-Command")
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
