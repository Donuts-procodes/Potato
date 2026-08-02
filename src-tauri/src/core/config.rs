use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
pub struct ProjectConfig {
    #[serde(default)]
    pub runners: HashMap<String, String>,
    #[serde(default)]
    pub debuggers: HashMap<String, String>,
    #[serde(default)]
    pub emojis: HashMap<String, String>,
    #[serde(default)]
    pub keybindings: Keybindings,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Keybindings {
    pub fuzzy_file_finder: String,
    pub command_palette: String,
    pub toggle_terminal: String,
    pub split_editor: String,
}

impl Default for Keybindings {
    fn default() -> Self {
        Self {
            fuzzy_file_finder: "Ctrl+P".to_string(),
            command_palette: "Ctrl+Shift+P".to_string(),
            toggle_terminal: "Ctrl+T".to_string(), // T for terminal
            split_editor: "Ctrl+\\".to_string(),   // Backslash
        }
    }
}

impl ProjectConfig {
    pub fn load(workspace_root: &Path) -> Self {
        let config_path = workspace_root.join(".potato.json");
        if let Ok(content) = std::fs::read_to_string(&config_path) {
            if let Ok(config) = serde_json::from_str(&content) {
                return config;
            }
        }
        Self::default()
    }

    pub fn save(&self, workspace_root: &Path) {
        let config_path = workspace_root.join(".potato.json");
        if let Ok(content) = serde_json::to_string_pretty(self) {
            std::fs::write(&config_path, content).ok();
        }
    }
}
