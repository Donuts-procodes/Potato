mod engine;
mod editor;
mod file_tree;
mod fonts;
mod terminal;
mod theme;
mod settings;

use eframe::egui;
use engine::state::{ActiveTab, IdeEngine, LspBridge, LspEvent, LspRequest};
use tokio::runtime::Runtime;
use crossbeam_channel::unbounded;
use std::env;

impl eframe::App for IdeEngine {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_ui(ctx);
    }
}

impl IdeEngine {
    pub fn render_ui(&mut self, ctx: &egui::Context) {
        // Apply current theme
        self.theme.apply(ctx);

        // ── Drain background LSP events ───────────────────────────────────
        if let Some(lsp) = &self.lsp {
            while let Ok(event) = lsp.event_rx.try_recv() {
                match event {
                    LspEvent::Diagnostics(d) => println!("Diag: {}", d),
                    LspEvent::HoverResult(h) => println!("Hover: {}", h),
                }
            }
        }

        // ── Command palette — Ctrl+P ──────────────────────────────────────
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::P)) {
            self.show_command_palette = !self.show_command_palette;
            self.command_palette_query.clear();
            if self.show_command_palette {
                self.workspace_files = collect_workspace_files(&self.file_tree.path);
                self.command_palette_request_focus = true;
            }
        }
        if self.show_command_palette {
            let mut open = true;
            let window_response = egui::Window::new("Command Palette")
                .open(&mut open)
                .title_bar(false)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 60.0))
                .fixed_size(egui::vec2(500.0, 320.0))
                .show(ctx, |ui| {
                    let mut text_edit_response = None;
                    ui.horizontal(|ui| {
                        ui.label("🔍");
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.command_palette_query)
                                .desired_width(450.0)
                                .hint_text("Search files…")
                                .frame(false),
                        );
                        text_edit_response = Some(resp);
                    });
                    ui.separator();

                    if self.command_palette_request_focus {
                        if let Some(resp) = text_edit_response {
                            resp.request_focus();
                            self.command_palette_request_focus = false;
                        }
                    }

                    let q = self.command_palette_query.to_lowercase();
                    let mut open_path: Option<std::path::PathBuf> = None;
                    let mut matches = Vec::new();

                    for path in &self.workspace_files {
                        let relative_path = path.strip_prefix(&self.file_tree.path)
                            .unwrap_or(path)
                            .to_string_lossy()
                            .into_owned();
                        let filename = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                        if q.is_empty() || filename.to_lowercase().contains(&q) || relative_path.to_lowercase().contains(&q) {
                            matches.push((path.clone(), filename, relative_path));
                        }
                    }

                    // If enter is pressed, open first matched file
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !matches.is_empty() {
                        open_path = Some(matches[0].0.clone());
                        self.show_command_palette = false;
                    }

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (path, filename, rel_path) in matches {
                            let active = self.editor.active_file.as_ref() == Some(&path);
                            let emoji = get_file_emoji(&filename);
                            let label = format!("{} {}  —  {}", emoji, filename, rel_path);
                            if ui
                                .selectable_label(
                                    active,
                                    egui::RichText::new(label)
                                        .font(egui::FontId::monospace(13.0)),
                                )
                                .clicked()
                            {
                                open_path = Some(path);
                                self.show_command_palette = false;
                            }
                        }
                    });

                    if let Some(p) = open_path {
                        self.editor.open_file(p.clone(), ctx);
                        self.active_tab = ActiveTab::Editor(p);
                    }

                    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.show_command_palette = false;
                    }
                });

            // Close when clicking outside of the command palette window
            if let Some(resp) = window_response {
                if ctx.input(|i| i.pointer.any_click()) {
                    if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                        if !resp.response.rect.contains(pos) {
                            self.show_command_palette = false;
                        }
                    }
                }
            }

            if !open {
                self.show_command_palette = false;
            }
        }

        // ── Menu bar ─────────────────────────────────────────────────────
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New File").clicked() {
                        self.show_new_file_input = true;
                        self.show_new_folder_input = false;
                        ui.close_menu();
                    }
                    if ui.button("Open Folder…").clicked() {
                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            self.change_workspace(path, ctx);
                        }
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_sidebar, "📂 Show Sidebar");
                    ui.checkbox(&mut self.show_terminal, "💻 Show Terminal");
                    ui.separator();
                    ui.menu_button("Theme", |ui| {
                        ui.radio_value(&mut self.theme.mode, theme::ThemeMode::OneDarkPro, "One Dark Pro");
                        ui.radio_value(&mut self.theme.mode, theme::ThemeMode::SolarizedLight, "Solarized Light");
                        ui.radio_value(&mut self.theme.mode, theme::ThemeMode::Monokai, "Monokai");
                        ui.radio_value(&mut self.theme.mode, theme::ThemeMode::Dracula, "Dracula");
                        ui.radio_value(&mut self.theme.mode, theme::ThemeMode::Nord, "Nord");
                        ui.radio_value(&mut self.theme.mode, theme::ThemeMode::Gruvbox, "Gruvbox");
                    });
                    if ui.button("⌨  Command Palette  Ctrl+P").clicked() {
                        self.show_command_palette = true;
                        self.command_palette_query.clear();
                        self.workspace_files = collect_workspace_files(&self.file_tree.path);
                        ui.close_menu();
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let settings_active = self.active_tab == ActiveTab::Settings;
                    if ui
                        .selectable_label(settings_active, "⚙  Settings")
                        .clicked()
                    {
                        self.active_tab = if settings_active {
                            // go back to last editor tab
                            self.editor
                                .active_file
                                .clone()
                                .map(ActiveTab::Editor)
                                .unwrap_or(ActiveTab::Settings)
                        } else {
                            ActiveTab::Settings
                        };
                    }
                });
            });
        });

        // ── Breadcrumb bar ────────────────────────────────────────────────
        egui::TopBottomPanel::top("breadcrumb_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                let bc_color = egui::Color32::GRAY;
                let crumb = egui::RichText::new("🥔 Potato IDE").color(bc_color).size(12.0);
                ui.label(crumb);

                if let Some(path) = &self.editor.active_file {
                    ui.label(egui::RichText::new(" › ").color(bc_color).size(12.0));
                    // Parent folder
                    if let Some(parent) = path.parent() {
                        if let Some(folder) = parent.file_name() {
                            ui.label(
                                egui::RichText::new(folder.to_string_lossy().as_ref())
                                    .color(bc_color)
                                    .size(12.0),
                            );
                            ui.label(egui::RichText::new(" › ").color(bc_color).size(12.0));
                        }
                    }
                    // File name
                    let fname = path.file_name().unwrap_or_default().to_string_lossy();
                    ui.label(
                        egui::RichText::new(fname.as_ref())
                            .color(egui::Color32::WHITE)
                            .size(12.0),
                    );
                }
            });
        });

        // ── Status bar ────────────────────────────────────────────────────
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(6.0);

                // Language mode
                let lang = self
                    .editor
                    .active_file
                    .as_ref()
                    .and_then(|p| p.extension())
                    .map(|e| match e.to_string_lossy().as_ref() {
                        "rs" => "Rust",
                        "js" | "mjs" => "JavaScript",
                        "ts" => "TypeScript",
                        "toml" => "TOML",
                        "json" => "JSON",
                        "md" => "Markdown",
                        "html" => "HTML",
                        "css" => "CSS",
                        "py" => "Python",
                        _ => "Plain Text",
                    })
                    .unwrap_or("Plain Text");

                ui.label(
                    egui::RichText::new(format!("⬡ {}", lang))
                        .size(11.0)
                        .color(egui::Color32::LIGHT_BLUE),
                );

                ui.separator();

                // Dirty indicator
                let dirty = self
                    .editor
                    .active_file
                    .as_ref()
                    .and_then(|p| self.editor.files.get(p))
                    .map(|f| f.is_dirty)
                    .unwrap_or(false);
                if dirty {
                    ui.label(
                        egui::RichText::new("● Unsaved")
                            .size(11.0)
                            .color(egui::Color32::YELLOW),
                    );
                    ui.separator();
                }

                // Theme name
                let theme_name = format!("{:?}", self.theme.mode);
                ui.label(egui::RichText::new(format!("🎨 {}", theme_name)).size(11.0).color(egui::Color32::GRAY));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(6.0);
                    // Ctrl+P hint
                    ui.label(egui::RichText::new("Ctrl+P: File Palette").size(10.0).color(egui::Color32::DARK_GRAY));
                    ui.separator();
                    // Line:Col
                    let cursor_idx = self.editor.cursor_char_idx;
                    if let Some(path) = &self.editor.active_file {
                        if let Some(fs) = self.editor.files.get(path) {
                            let before = &fs.text_content[..cursor_idx.min(fs.text_content.len())];
                            let line = before.chars().filter(|&c| c == '\n').count() + 1;
                            let col = before
                                .rfind('\n')
                                .map(|i| before.len() - i - 1)
                                .unwrap_or(before.len())
                                + 1;
                            ui.label(
                                egui::RichText::new(format!("Ln {}, Col {}", line, col))
                                    .size(11.0)
                                    .color(egui::Color32::GRAY),
                            );
                            ui.separator();
                        }
                    }
                });
            });
        });

        // ── Activity Bar (VSCode style, far left vertical strip) ──────────
        egui::SidePanel::left("activity_bar")
            .resizable(false)
            .default_width(48.0)
            .show(ctx, |ui| {
                ui.style_mut().spacing.item_spacing = egui::vec2(0.0, 10.0);
                
                // Vertical top down layout
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    
                    // Explorer Toggle Button
                    let explorer_active = self.show_sidebar;
                    let resp = ui.add(
                        egui::Button::new(
                            egui::RichText::new("📂")
                                .size(18.0)
                                .color(if explorer_active { egui::Color32::WHITE } else { egui::Color32::GRAY })
                        )
                        .frame(false)
                    );
                    if resp.on_hover_text("Explorer").clicked() {
                        self.show_sidebar = !self.show_sidebar;
                    }
                    
                    // Separator
                    ui.separator();
                    
                    // Space pushing items to bottom
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                        ui.add_space(8.0);
                        
                        // Settings Button
                        let settings_active = self.active_tab == ActiveTab::Settings;
                        let resp = ui.add(
                            egui::Button::new(
                                egui::RichText::new("⚙")
                                    .size(18.0)
                                    .color(if settings_active { egui::Color32::WHITE } else { egui::Color32::GRAY })
                            )
                            .frame(false)
                        );
                        if resp.on_hover_text("Settings").clicked() {
                            if settings_active {
                                self.active_tab = self.editor.active_file.clone()
                                    .map(ActiveTab::Editor)
                                    .unwrap_or(ActiveTab::Editor(std::path::PathBuf::new()));
                            } else {
                                self.active_tab = ActiveTab::Settings;
                            }
                        }
                    });
                });
            });

        // ── Explorer side panel ────────────────────────────────────────────
        if self.show_sidebar {
            egui::SidePanel::left("explorer_panel")
                .resizable(true)
                .min_width(180.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    
                    // Explorer heading with inline action buttons
                    ui.horizontal(|ui| {
                        ui.heading("Explorer");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Refresh
                            if ui.button("🔄").on_hover_text("Refresh Explorer").clicked() {
                                self.file_tree.refresh();
                            }
                            // New Folder
                            if ui.button("📁+").on_hover_text("New Folder").clicked() {
                                self.show_new_folder_input = !self.show_new_folder_input;
                                self.show_new_file_input = false;
                            }
                            // New File
                            if ui.button("📄+").on_hover_text("New File").clicked() {
                                self.show_new_file_input = !self.show_new_file_input;
                                self.show_new_folder_input = false;
                            }
                        });
                    });
                    ui.separator();
    
                    // ── Inline New File Input UI ──────────────────────────────────
                    if self.show_new_file_input {
                        ui.horizontal(|ui| {
                            ui.label("📄");
                            let input = ui.add(
                                egui::TextEdit::singleline(&mut self.new_file_name)
                                    .hint_text("filename.rs")
                                    .desired_width(100.0),
                            );
                            let enter_pressed = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            
                            if ui.button("✔").clicked() || enter_pressed {
                                if !self.new_file_name.trim().is_empty() {
                                    let new_path = self.file_tree.path.join(self.new_file_name.trim());
                                    if std::fs::File::create(&new_path).is_ok() {
                                        self.file_tree.refresh();
                                        self.editor.open_file(new_path.clone(), ctx);
                                        self.active_tab = ActiveTab::Editor(new_path);
                                    }
                                }
                                self.show_new_file_input = false;
                                self.new_file_name.clear();
                            }
                        });
                        ui.add_space(4.0);
                    }
    
                    // ── Inline New Folder Input UI ────────────────────────────────
                    if self.show_new_folder_input {
                        ui.horizontal(|ui| {
                            ui.label("📁");
                            let input = ui.add(
                                egui::TextEdit::singleline(&mut self.new_folder_name)
                                    .hint_text("folder_name")
                                    .desired_width(100.0),
                            );
                            let enter_pressed = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            
                            if ui.button("✔").clicked() || enter_pressed {
                                if !self.new_folder_name.trim().is_empty() {
                                    let new_dir = self.file_tree.path.join(self.new_folder_name.trim());
                                    if std::fs::create_dir_all(&new_dir).is_ok() {
                                        self.file_tree.refresh();
                                    }
                                }
                                self.show_new_folder_input = false;
                                self.new_folder_name.clear();
                            }
                        });
                        ui.add_space(4.0);
                    }
    
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if let Some(path) = self.file_tree.render(ui) {
                            self.editor.open_file(path.clone(), ctx);
                            self.active_tab = ActiveTab::Editor(path);
                        }
                    });
                });
        }

        // ── Terminal panel ────────────────────────────────────────────────
        if self.show_terminal {
            egui::TopBottomPanel::bottom("terminal_panel")
                .resizable(true)
                .min_height(100.0)
                .default_height(200.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Terminal");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Close/Hide button
                            if ui.button("✕").on_hover_text("Hide Terminal").clicked() {
                                self.show_terminal = false;
                            }
                            // Kill session button
                            if ui.button("🗑").on_hover_text("Kill Terminal Session").clicked() {
                                self.terminal = None;
                            }
                            // Plus button to recreate if terminated
                            if self.terminal.is_none() {
                                if ui.button("➕").on_hover_text("New Terminal").clicked() {
                                    self.terminal = crate::terminal::TerminalState::new(
                                        ctx.clone(),
                                        self.file_tree.path.clone(),
                                    ).ok();
                                }
                            }
                            ui.separator();
                            if ui.button("🐛 Debug").clicked() {
                                if let Some(term) = &mut self.terminal {
                                    let cmd = if let Some(path) = &self.editor.active_file {
                                        get_debug_command(path)
                                    } else {
                                        "cargo build\r\n".to_string()
                                    };
                                    term.inject_command(&cmd);
                                }
                            }
                            if ui.button("▶ Run").clicked() {
                                if let Some(term) = &mut self.terminal {
                                    let cmd = if let Some(path) = &self.editor.active_file {
                                        get_run_command(path)
                                    } else {
                                        "cargo run\r\n".to_string()
                                    };
                                    term.inject_command(&cmd);
                                }
                            }
                        });
                    });
                    ui.separator();
                    if let Some(term) = &mut self.terminal {
                        term.render(ui, &self.settings);
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.label("Terminal session has been terminated. Click ➕ to spawn a new one.");
                        });
                    }
                });
        }


        // ── Central panel — Editor or Settings tab ────────────────────────
        egui::CentralPanel::default().show(ctx, |ui| {
            match &self.active_tab.clone() {
                ActiveTab::Settings => {
                    settings::render_settings_tab(ui, &mut self.settings, &mut self.theme);
                }
                ActiveTab::Editor(_) => {
                    self.editor.render(ui, &self.theme, &self.settings);
                }
            }
        });
    }
}

fn load_window_icon() -> Option<egui::IconData> {
    let icon_bytes = include_bytes!("../assets/potato_icon.png");
    let image = image::load_from_memory(icon_bytes).ok()?;
    let image = image.to_rgba8();
    let (width, height) = image.dimensions();
    Some(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

fn main() -> Result<(), eframe::Error> {
    let rt = Runtime::new().expect("Failed to build Tokio runtime");

    let (ui_tx, async_rx) = tokio::sync::mpsc::unbounded_channel::<LspRequest>();
    let (async_tx, ui_rx) = unbounded::<LspEvent>();

    rt.spawn(async move {
        let mut receiver = async_rx;
        while let Some(request) = receiver.recv().await {
            match request {
                LspRequest::Initialize => {
                    let _ = async_tx.send(LspEvent::Diagnostics("LSP Started".to_string()));
                }
                _ => {}
            }
        }
    });

    let bridge = LspBridge {
        request_tx: ui_tx,
        event_rx: ui_rx,
    };

    let mut options = eframe::NativeOptions::default();
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }
    options.viewport = viewport;

    eframe::run_native(
        "Potato IDE",
        options,
        Box::new(|cc| {
            // ── Load JetBrains Mono + emoji fonts ──────────────────────────
            fonts::setup_fonts(&cc.egui_ctx);

            let current_dir = env::current_dir().unwrap_or_default();
            let terminal =
                terminal::TerminalState::new(cc.egui_ctx.clone(), current_dir.clone()).ok();

            Ok(Box::new(IdeEngine {
                lsp: Some(bridge),
                settings: settings::IdeSettings::default(),
                editor: editor::EditorState::new(),
                file_tree: file_tree::FileNode::new(current_dir),
                terminal,
                theme: theme::ThemeEngine::new(),
                active_tab: ActiveTab::Editor(std::path::PathBuf::new()), // start on editor view
                show_command_palette: false,
                command_palette_query: String::new(),
                show_new_file_input: false,
                new_file_name: String::new(),
                show_new_folder_input: false,
                new_folder_name: String::new(),
                show_terminal: true,
                show_sidebar: true,
                workspace_files: Vec::new(),
                command_palette_request_focus: false,
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::state::ActiveTab;

    #[test]
    fn test_settings_visibility_logic() {
        let mut engine = IdeEngine {
            lsp: None,
            settings: settings::IdeSettings::default(),
            editor: editor::EditorState::new(),
            file_tree: file_tree::FileNode::new(std::path::PathBuf::from(".")),
            terminal: None,
            theme: theme::ThemeEngine::new(),
            active_tab: ActiveTab::Settings,
            show_command_palette: false,
            command_palette_query: String::new(),
            show_new_file_input: false,
            new_file_name: String::new(),
            show_new_folder_input: false,
            new_folder_name: String::new(),
            show_terminal: true,
            show_sidebar: true,
            workspace_files: Vec::new(),
            command_palette_request_focus: false,
        };

        let ctx = egui::Context::default();

        // Render UI with settings tab active
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            engine.render_ui(ctx);
        });
        assert_eq!(engine.active_tab, ActiveTab::Settings, "Settings tab should be active");

        // Switch to editor tab
        engine.active_tab = ActiveTab::Editor(std::path::PathBuf::from("test.rs"));
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            engine.render_ui(ctx);
        });
        assert_ne!(engine.active_tab, ActiveTab::Settings, "Editor tab should now be active");
    }

    #[test]
    fn test_autocomplete_key_interception() {
        let mut engine = IdeEngine {
            lsp: None,
            settings: settings::IdeSettings::default(),
            editor: editor::EditorState::new(),
            file_tree: file_tree::FileNode::new(std::path::PathBuf::from(".")),
            terminal: None,
            theme: theme::ThemeEngine::new(),
            active_tab: ActiveTab::Editor(std::path::PathBuf::from("test.rs")),
            show_command_palette: false,
            command_palette_query: String::new(),
            show_new_file_input: false,
            new_file_name: String::new(),
            show_new_folder_input: false,
            new_folder_name: String::new(),
            show_terminal: false,
            show_sidebar: false,
            workspace_files: Vec::new(),
            command_palette_request_focus: false,
        };

        let path = std::path::PathBuf::from("test.rs");
        engine.editor.open_files.push(path.clone());
        engine.editor.active_file = Some(path.clone());
        engine.editor.files.insert(path.clone(), editor::FileState {
            text_content: "pub fn".to_string(),
            original_content: "pub fn".to_string(),
            is_dirty: false,
            is_loading: false,
            error_msg: None,
        });
        engine.editor.cursor_char_idx = 6;

        // Set autocomplete to active with one candidate
        engine.editor.autocomplete.active = true;
        engine.editor.autocomplete.prefix = "fn".to_string();
        engine.editor.autocomplete.candidates = vec![
            editor::CompletionItem {
                label: "fn_test".to_string(),
                kind: editor::CompletionKind::Function,
            }
        ];
        engine.editor.autocomplete.selected = 0;

        let ctx = egui::Context::default();

        // Simulate pressing Tab key
        let mut raw_input = egui::RawInput::default();
        raw_input.events.push(egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        });

        // Run UI update. The Tab key should be intercepted and consumed,
        // and autocomplete should insert the suffix "_test" to the buffer.
        let _ = ctx.run(raw_input, |ctx| {
            engine.render_ui(ctx);
        });

        let file_state = engine.editor.files.get(&path).unwrap();
        assert_eq!(file_state.text_content, "pub fn_test");
        assert_eq!(engine.editor.autocomplete.active, false);
    }

    #[test]
    fn test_terminal_focus_behavior() {
        let ctx = egui::Context::default();
        let current_dir = std::env::current_dir().unwrap_or_default();
        let mut term = crate::terminal::TerminalState::new(ctx.clone(), current_dir).unwrap();

        // Terminal should initialize with is_focused: false
        assert_eq!(term.is_focused, false);

        // Render terminal inside a UI context
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let settings = settings::IdeSettings::default();
                term.render(ui, &settings);
            });
        });

        // Still not focused because no click or interaction occurred
        assert_eq!(term.is_focused, false);
    }

    #[test]
    fn test_escape_path_impl() {
        // Windows/PowerShell escaping: double single quotes, wrap in single quotes
        assert_eq!(
            escape_path_impl("C:\\My Path\\With'Quote.py", true),
            "'C:\\My Path\\With''Quote.py'"
        );
        // Unix escaping: wrap in single quotes, replace ' with '\''
        assert_eq!(
            escape_path_impl("/usr/bin/my path/with'quote.py", false),
            "'/usr/bin/my path/with'\\''quote.py'"
        );
    }

    #[test]
    fn test_get_run_command_impl() {
        // Python run command on Windows
        let py_win = std::path::PathBuf::from("C:\\my dir\\script.py");
        assert_eq!(
            get_run_command_impl(&py_win, true),
            "python 'C:\\my dir\\script.py'\r\n"
        );

        // Go run command on Unix
        let go_unix = std::path::PathBuf::from("/usr/src/main.go");
        assert_eq!(
            get_run_command_impl(&go_unix, false),
            "go run '/usr/src/main.go'\r\n"
        );

        // JS run command with spaces and quotes in path on Windows
        let js_win = std::path::PathBuf::from("C:\\dir's space\\app.js");
        assert_eq!(
            get_run_command_impl(&js_win, true),
            "node 'C:\\dir''s space\\app.js'\r\n"
        );
    }
}

fn collect_workspace_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                // Skip common huge hidden or build directories
                if name.starts_with('.') || name == "target" || name == "node_modules" {
                    continue;
                }
                files.extend(collect_workspace_files(&path));
            } else {
                files.push(path);
            }
        }
    }
    // Sort paths alphabetically
    files.sort();
    files
}

fn get_file_emoji(filename: &str) -> &'static str {
    let ext = std::path::Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "rs"                  => "🦀",
        "js" | "mjs" | "cjs" => "🟨",
        "ts" | "tsx"          => "🔷",
        "html" | "htm"        => "🌐",
        "css" | "scss"        => "🎨",
        "json"                => "📋",
        "toml"                => "⚙️",
        "md"                  => "📝",
        "py"                  => "🐍",
        _                     => "📄",
    }
}

fn escape_path_impl(path_str: &str, is_windows: bool) -> String {
    if is_windows {
        // PowerShell escaping: wrap in single quotes, double any internal single quotes
        let escaped = path_str.replace('\'', "''");
        format!("'{}'", escaped)
    } else {
        // Unix single-quote escaping: wrap in single quotes, escape internal single quotes via '\''
        let escaped = path_str.replace('\'', "'\\''");
        format!("'{}'", escaped)
    }
}

#[allow(dead_code)]
fn escape_path(path: &std::path::Path) -> String {
    escape_path_impl(&path.to_string_lossy(), cfg!(target_os = "windows"))
}

fn has_cargo_toml(path: &std::path::Path) -> bool {
    let mut current = path.parent();
    while let Some(dir) = current {
        if dir.join("Cargo.toml").exists() {
            return true;
        }
        current = dir.parent();
    }
    false
}

fn get_run_command_impl(path: &std::path::Path, is_windows: bool) -> String {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let escaped = escape_path_impl(&path.to_string_lossy(), is_windows);
    
    match ext {
        "py" => format!("python {}\r\n", escaped),
        "js" => format!("node {}\r\n", escaped),
        "ts" => format!("ts-node {}\r\n", escaped),
        "go" => format!("go run {}\r\n", escaped),
        "rs" => {
            if has_cargo_toml(path) {
                "cargo run\r\n".to_string()
            } else {
                let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
                if is_windows {
                    format!("rustc {} ; if ($?) {{ & .\\{}.exe }}\r\n", escaped, out_name)
                } else {
                    format!("rustc {} && ./{}\r\n", escaped, out_name)
                }
            }
        }
        "c" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                format!("gcc {} -o {}.exe ; if ($?) {{ & .\\{}.exe }}\r\n", escaped, out_name, out_name)
            } else {
                format!("gcc {} -o {} && ./{}\r\n", escaped, out_name, out_name)
            }
        }
        "cpp" | "cc" | "cxx" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                format!("g++ {} -o {}.exe ; if ($?) {{ & .\\{}.exe }}\r\n", escaped, out_name, out_name)
            } else {
                format!("g++ {} -o {} && ./{}\r\n", escaped, out_name, out_name)
            }
        }
        "bat" | "cmd" => {
            if is_windows {
                format!("& {}\r\n", escaped)
            } else {
                format!("sh {}\r\n", escaped)
            }
        }
        "ps1" => {
            if is_windows {
                format!("& {}\r\n", escaped)
            } else {
                format!("powershell {}\r\n", escaped)
            }
        }
        "sh" => {
            format!("sh {}\r\n", escaped)
        }
        _ => {
            if is_windows {
                format!("Write-Host 'No runner configured for .{} files.'\r\n", ext)
            } else {
                format!("echo 'No runner configured for .{} files.'\r\n", ext)
            }
        }
    }
}

fn get_run_command(path: &std::path::Path) -> String {
    get_run_command_impl(path, cfg!(target_os = "windows"))
}

fn get_debug_command_impl(path: &std::path::Path, is_windows: bool) -> String {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let escaped = escape_path_impl(&path.to_string_lossy(), is_windows);
    
    match ext {
        "rs" => {
            if has_cargo_toml(path) {
                "cargo build\r\n".to_string()
            } else {
                format!("rustc {}\r\n", escaped)
            }
        }
        "c" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                format!("gcc {} -o {}.exe\r\n", escaped, out_name)
            } else {
                format!("gcc {} -o {}\r\n", escaped, out_name)
            }
        }
        "cpp" | "cc" | "cxx" => {
            let out_name = path.file_stem().unwrap_or_default().to_string_lossy();
            if is_windows {
                format!("g++ {} -o {}.exe\r\n", escaped, out_name)
            } else {
                format!("g++ {} -o {}\r\n", escaped, out_name)
            }
        }
        _ => {
            if has_cargo_toml(path) {
                "cargo build\r\n".to_string()
            } else {
                if is_windows {
                    format!("Write-Host 'No build runner configured for .{} files.'\r\n", ext)
                } else {
                    format!("echo 'No build runner configured for .{} files.'\r\n", ext)
                }
            }
        }
    }
}

fn get_debug_command(path: &std::path::Path) -> String {
    get_debug_command_impl(path, cfg!(target_os = "windows"))
}