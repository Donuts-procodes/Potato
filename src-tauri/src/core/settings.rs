use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct IdeSettings {
    pub font_size: f32,
    pub tab_spaces: usize,
    pub word_wrap: bool,
    pub line_height: f32,
    pub show_minimap: bool,
    pub auto_save: bool,
    pub show_whitespace: bool,
    pub openai_api_key: String,
    pub openai_base_url: String,
    pub custom_tools: Vec<CustomTool>,
    pub keybindings: std::collections::HashMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomTool {
    pub name: String,
    pub description: String,
    pub command: String,
}

impl Default for IdeSettings {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            tab_spaces: 4,
            word_wrap: false,
            line_height: 18.0,
            show_minimap: true,
            auto_save: false,
            show_whitespace: false,
            openai_api_key: String::new(),
            openai_base_url: "https://api.openai.com/v1".to_string(),
            custom_tools: Vec::new(),
            keybindings: std::collections::HashMap::new(),
        }
    }
}
