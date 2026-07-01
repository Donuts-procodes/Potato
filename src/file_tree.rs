use eframe::egui;
use std::fs;
use std::path::PathBuf;

pub struct FileNode {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub children: Option<Vec<FileNode>>, 
}

impl FileNode {
    pub fn new(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let is_dir = path.is_dir();

        Self {
            path,
            name,
            is_dir,
            children: None,
        }
    }

    fn populate_children(&mut self) {
        if !self.is_dir || self.children.is_some() {
            return;
        }

        let mut dirs = Vec::new();
        let mut files = Vec::new();

        if let Ok(entries) = fs::read_dir(&self.path) {
            for entry in entries.flatten() {
                let child_path = entry.path();
                let child_node = FileNode::new(child_path.clone());
                
                if child_node.is_dir {
                    dirs.push(child_node);
                } else {
                    files.push(child_node);
                }
            }
        }

        dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        dirs.append(&mut files);
        self.children = Some(dirs);
    }

    pub fn refresh(&mut self) {
        self.children = None;
    }


    pub fn render(&mut self, ui: &mut egui::Ui) -> Option<PathBuf> {
        let mut clicked_file = None;

        if self.is_dir {
            let id = ui.make_persistent_id(&self.path);
            
            let state = egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                false,
            );

            if state.is_open() && self.children.is_none() {
                self.populate_children();
            }

            let header_icon = if state.is_open() { "📂" } else { "📁" };
            state.show_header(ui, |ui| {
                ui.label(format!("{} {}", header_icon, self.name));
            })
            .body(|ui| {
                if let Some(children) = &mut self.children {
                    for child in children {
                        if let Some(path) = child.render(ui) {
                            clicked_file = Some(path);
                        }
                    }
                }
            });
        } else {
            let ext = self.path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let file_emoji = match ext {
                "rs"                   => "🦀",
                "js" | "mjs" | "cjs"  => "🟨",
                "ts" | "tsx"           => "🔷",
                "html" | "htm"         => "🌐",
                "css" | "scss"         => "🎨",
                "json"                 => "📋",
                "toml"                 => "⚙️",
                "md"                   => "📝",
                "py"                   => "🐍",
                _                      => "📄",
            };
            let response = ui.selectable_label(false, format!("{} {}", file_emoji, self.name));
            if response.clicked() {
                clicked_file = Some(self.path.clone());
            }
            
            response.on_hover_text(self.path.to_string_lossy());
        }

        clicked_file
    }
}