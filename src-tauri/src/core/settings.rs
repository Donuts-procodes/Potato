use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct IdeSettings {
    pub font_size: f32,
    pub tab_spaces: usize,
    pub word_wrap: bool,
    pub line_height: f32,
    pub show_minimap: bool,
    pub auto_save: bool,
    #[serde(default = "default_auto_save_delay")]
    pub auto_save_delay: u64,
    pub show_whitespace: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_file_icon_theme")]
    pub file_icon_theme: String,
    #[serde(default = "default_product_icon_theme")]
    pub product_icon_theme: String,
    #[serde(default = "default_ai_provider")]
    pub ai_provider: String,
    #[serde(default = "default_ai_model")]
    pub ai_model: String,
    #[serde(default)]
    pub gemini_api_key: String,
    #[serde(default)]
    pub anthropic_api_key: String,
    pub openai_api_key: String,
    pub openai_base_url: String,
    pub custom_tools: Vec<CustomTool>,
    pub keybindings: std::collections::HashMap<String, String>,
}

fn default_auto_save_delay() -> u64 {
    1000
}

fn default_theme() -> String {
    "One Dark Pro".to_string()
}
fn default_file_icon_theme() -> String {
    "Material Icon Theme".to_string()
}
fn default_product_icon_theme() -> String {
    "Default (Codicon)".to_string()
}
fn default_ai_provider() -> String {
    "openai".to_string()
}
fn default_ai_model() -> String {
    "gpt-4o".to_string()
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
            auto_save_delay: 1000,
            show_whitespace: false,
            theme: "One Dark Pro".to_string(),
            file_icon_theme: "Material Icon Theme".to_string(),
            product_icon_theme: "Default (Codicon)".to_string(),
            ai_provider: "openai".to_string(),
            ai_model: "gpt-4o".to_string(),
            gemini_api_key: String::new(),
            anthropic_api_key: String::new(),
            openai_api_key: String::new(),
            openai_base_url: "https://api.openai.com/v1".to_string(),
            custom_tools: Vec::new(),
            keybindings: std::collections::HashMap::new(),
        }
    }
}
