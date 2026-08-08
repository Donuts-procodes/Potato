use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub description: String,
    pub icon: String,
    pub category: String,
    pub is_installed: bool,
    pub is_enabled: bool,
    pub theme_colors: Option<std::collections::HashMap<String, String>>,
}

fn get_extensions_dir() -> PathBuf {
    let mut dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    dir.push(".potato");
    dir.push("extensions");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn get_extensions_file() -> PathBuf {
    let mut dir = get_extensions_dir();
    dir.push("installed_extensions.json");
    dir
}

fn default_marketplace_extensions() -> Vec<Extension> {
    vec![
        Extension {
            id: "zhuangtongfa.Material-theme".to_string(),
            name: "One Dark Pro".to_string(),
            publisher: "binaryify".to_string(),
            version: "3.17.1".to_string(),
            description: "Atom's iconic One Dark theme for VS Code with rich color syntax.".to_string(),
            icon: "🎨".to_string(),
            category: "Themes".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: Some(std::collections::HashMap::from([
                ("--bg-base".to_string(), "#282c34".to_string()),
                ("--bg-panel".to_string(), "#21252b".to_string()),
                ("--fg-base".to_string(), "#abb2bf".to_string()),
                ("--accent".to_string(), "#61afef".to_string()),
                ("--border-color".to_string(), "#181a1f".to_string()),
            ])),
        },
        Extension {
            id: "dracula-theme.theme-dracula".to_string(),
            name: "Dracula Official".to_string(),
            publisher: "Dracula Theme".to_string(),
            version: "2.25.0".to_string(),
            description: "Official dark theme for VS Code featuring dark purple palette.".to_string(),
            icon: "🧛".to_string(),
            category: "Themes".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: Some(std::collections::HashMap::from([
                ("--bg-base".to_string(), "#282a36".to_string()),
                ("--bg-panel".to_string(), "#1e1f29".to_string()),
                ("--fg-base".to_string(), "#f8f8f2".to_string()),
                ("--accent".to_string(), "#bd93f9".to_string()),
                ("--border-color".to_string(), "#44475a".to_string()),
            ])),
        },
        Extension {
            id: "PKief.material-icon-theme".to_string(),
            name: "Material Icon Theme".to_string(),
            publisher: "PKief".to_string(),
            version: "5.1.0".to_string(),
            description: "Material Design Icons for VS Code files and folders.".to_string(),
            icon: "📁".to_string(),
            category: "Icon Themes".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: None,
        },
        Extension {
            id: "rust-lang.rust-analyzer".to_string(),
            name: "rust-analyzer".to_string(),
            publisher: "rust-lang".to_string(),
            version: "0.4.2000".to_string(),
            description: "Rust language support with fast code completion and diagnostic checks.".to_string(),
            icon: "🦀".to_string(),
            category: "Programming Languages".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: None,
        },
        Extension {
            id: "ms-python.python".to_string(),
            name: "Python".to_string(),
            publisher: "Microsoft".to_string(),
            version: "2024.2.0".to_string(),
            description: "Python language support with Pylance, debugging, and linting.".to_string(),
            icon: "🐍".to_string(),
            category: "Programming Languages".to_string(),
            is_installed: false,
            is_enabled: false,
            theme_colors: None,
        },
        Extension {
            id: "esbenp.prettier-vscode".to_string(),
            name: "Prettier - Code formatter".to_string(),
            publisher: "Prettier".to_string(),
            version: "10.4.0".to_string(),
            description: "Code formatter using Prettier for JS, TS, HTML, CSS, JSON, Markdown.".to_string(),
            icon: "✨".to_string(),
            category: "Formatters".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: None,
        },
        Extension {
            id: "potato.thunder-client".to_string(),
            name: "Thunder Potato: REST & API Client".to_string(),
            publisher: "Potato IDE".to_string(),
            version: "1.2.0".to_string(),
            description: "Lightweight in-IDE REST API Client with HTTP request builder, headers, JSON payloads, and response benchmarks.".to_string(),
            icon: "⚡".to_string(),
            category: "Network & APIs".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: None,
        },
        Extension {
            id: "potato.sqlite-viewer".to_string(),
            name: "Potato SQLite: Database & Table GUI Explorer".to_string(),
            publisher: "Potato IDE".to_string(),
            version: "1.1.0".to_string(),
            description: "Interactive SQLite & Data Table Explorer with visual grid editing, SQL query executor, and schema browser.".to_string(),
            icon: "🗄️".to_string(),
            category: "Database Tools".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: None,
        },
        Extension {
            id: "bradlc.vscode-tailwindcss".to_string(),
            name: "Tailwind CSS IntelliSense".to_string(),
            publisher: "Tailwind Labs".to_string(),
            version: "0.10.5".to_string(),
            description: "IntelliSense for Tailwind CSS class completion and syntax highlighting.".to_string(),
            icon: "🌊".to_string(),
            category: "Linters".to_string(),
            is_installed: false,
            is_enabled: false,
            theme_colors: None,
        },
        Extension {
            id: "eamodio.gitlens".to_string(),
            name: "GitLens — Git supercharged".to_string(),
            publisher: "GitKraken".to_string(),
            version: "15.0.0".to_string(),
            description: "Supercharge Git within Potato IDE with commit graphs and blame annotations.".to_string(),
            icon: "⎇".to_string(),
            category: "SCM Providers".to_string(),
            is_installed: true,
            is_enabled: true,
            theme_colors: None,
        },
    ]
}

pub fn load_extensions() -> Vec<Extension> {
    let file = get_extensions_file();
    if file.exists() {
        if let Ok(content) = fs::read_to_string(&file) {
            if let Ok(exts) = serde_json::from_str::<Vec<Extension>>(&content) {
                return exts;
            }
        }
    }
    let defaults = default_marketplace_extensions();
    let _ = save_extensions(&defaults);
    defaults
}

pub fn save_extensions(extensions: &[Extension]) -> Result<(), String> {
    let file = get_extensions_file();
    let json = serde_json::to_string_pretty(extensions).map_err(|e| e.to_string())?;
    fs::write(file, json).map_err(|e| e.to_string())
}
