use ropey::Rope;
use std::path::PathBuf;
use crossbeam_channel::Receiver;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Clone, Debug, PartialEq)]
pub enum ActiveTab {
    Editor(PathBuf),
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cursor {
    // Implementing Ord allows us to sort cursors for reverse-mutation
    pub head: usize,
    pub anchor: usize,
}

impl Cursor {
    pub fn is_empty(&self) -> bool {
        self.head == self.anchor
    }
}

pub struct Document {
    pub path: Option<PathBuf>,
    pub buffer: Rope,
    pub cursors: Vec<Cursor>,
    pub syntax_tree: Option<tree_sitter::Tree>,
    pub is_dirty: bool,
}

impl Document {
    pub fn new(text: &str) -> Self {
        Self {
            path: None,
            buffer: Rope::from_str(text),
            cursors: vec![Cursor { head: 0, anchor: 0 }],
            syntax_tree: None,
            is_dirty: false,
        }
    }

    /// Applies edits in reverse order to prevent offset invalidation
    pub fn apply_multi_insert(&mut self, text: &str) {
        self.cursors.sort_by_key(|c| c.head);
        for cursor in self.cursors.iter_mut().rev() {
            if !cursor.is_empty() {
                let start = cursor.head.min(cursor.anchor);
                let end = cursor.head.max(cursor.anchor);
                self.buffer.remove(start..end);
                cursor.head = start;
                cursor.anchor = start;
            }
            self.buffer.insert(cursor.head, text);
            let char_len = text.chars().count();
            cursor.head += char_len;
            cursor.anchor = cursor.head;
        }
        self.is_dirty = true;
    }
}

pub enum LspRequest {
    Initialize,
    Hover(usize),
}

pub enum LspEvent {
    Diagnostics(String),
    HoverResult(String),
}

pub struct LspBridge {
    pub request_tx: UnboundedSender<LspRequest>,
    pub event_rx: Receiver<LspEvent>,
}

pub struct IdeEngine {
    pub lsp: Option<LspBridge>,
    pub settings: crate::settings::IdeSettings,
    
    // Core Components
    pub editor: crate::editor::EditorState,
    pub file_tree: crate::file_tree::FileNode,
    pub terminal: Option<crate::terminal::TerminalState>,
    pub theme: crate::theme::ThemeEngine,
    
    // UI State
    pub active_tab: ActiveTab,
    pub show_command_palette: bool,
    pub command_palette_query: String,

    // File tree operations UI state
    pub show_new_file_input: bool,
    pub new_file_name: String,
    pub show_new_folder_input: bool,
    pub new_folder_name: String,

    // Terminal visibility
    pub show_terminal: bool,

    // Sidebar visibility
    pub show_sidebar: bool,

    // Cached workspace files for command palette search
    pub workspace_files: Vec<std::path::PathBuf>,

    // Request focus on open
    pub command_palette_request_focus: bool,
}

impl IdeEngine {
    pub fn change_workspace(&mut self, path: std::path::PathBuf, ctx: &eframe::egui::Context) {
        self.file_tree = crate::file_tree::FileNode::new(path.clone());
        self.terminal = crate::terminal::TerminalState::new(ctx.clone(), path).ok();
        self.editor = crate::editor::EditorState::new();
        self.active_tab = ActiveTab::Editor(std::path::PathBuf::new());
        
        self.show_new_file_input = false;
        self.new_file_name.clear();
        self.show_new_folder_input = false;
        self.new_folder_name.clear();
        self.show_terminal = true;
        self.show_sidebar = true;
        self.workspace_files = Vec::new();
        self.command_palette_request_focus = false;
    }
}