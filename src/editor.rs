use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;

use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

use crate::settings::IdeSettings;
use crate::theme::ThemeEngine;

// ── Syntect global state (loaded once, shared read-only) ─────────────────────

struct SyntectState {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
}

lazy_static::lazy_static! {
    static ref SYNTECT: SyntectState = SyntectState {
        syntax_set: SyntaxSet::load_defaults_newlines(),
        theme_set: ThemeSet::load_defaults(),
    };
}

// ── Editor types ──────────────────────────────────────────────────────────────

pub enum EditorEvent {
    FileLoaded {
        path: PathBuf,
        content: Result<String, String>,
    },
}

pub struct FileState {
    pub text_content: String,
    pub original_content: String,
    pub is_dirty: bool,
    pub is_loading: bool,
    pub error_msg: Option<String>,
}

#[derive(Clone)]
pub enum CompletionKind {
    Function,
    Type,
    Variable,
}

#[derive(Clone)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionKind,
}

impl CompletionItem {
    pub fn icon(&self) -> &'static str {
        match self.kind {
            CompletionKind::Function => "🔧",
            CompletionKind::Type     => "🟦",
            CompletionKind::Variable => "📦",
        }
    }
}

pub struct AutocompleteState {
    pub active:     bool,
    pub candidates: Vec<CompletionItem>,
    pub selected:   usize,
    pub prefix:     String,
}

impl Default for AutocompleteState {
    fn default() -> Self {
        Self { active: false, candidates: Vec::new(), selected: 0, prefix: String::new() }
    }
}

pub struct EditorState {
    pub open_files:  Vec<PathBuf>,
    pub active_file: Option<PathBuf>,
    pub files:       std::collections::HashMap<PathBuf, FileState>,

    io_tx: Sender<EditorEvent>,
    io_rx: Receiver<EditorEvent>,

    pub tokens:    HashSet<String>,
    pub fn_names:  HashSet<String>,
    last_edit:     Instant,
    lexer_tx:      Sender<String>,
    token_rx:      Receiver<(HashSet<String>, HashSet<String>)>,

    pub autocomplete:    AutocompleteState,
    pub cursor_char_idx: usize,

    last_autocomplete_text: String,
    last_autocomplete_cursor: usize,
}

impl EditorState {
    pub fn new() -> Self {
        let (io_tx, io_rx) = unbounded();
        let (lexer_tx, lexer_rx) = unbounded::<String>();
        let (token_tx, token_rx) = unbounded::<(HashSet<String>, HashSet<String>)>();

        thread::spawn(move || {
            let mut current_text = String::new();
            loop {
                while let Ok(text) = lexer_rx.try_recv() { current_text = text; }
                if !current_text.is_empty() {
                    let mut tokens: HashSet<String>  = HashSet::new();
                    let mut fn_names: HashSet<String> = HashSet::new();
                    let words: Vec<&str> = current_text
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .collect();
                    for i in 0..words.len() {
                        let w = words[i];
                        if w.len() > 1 { tokens.insert(w.to_string()); }
                        if w == "fn" {
                            if let Some(next) = words.get(i + 1) {
                                if !next.is_empty() { fn_names.insert(next.to_string()); }
                            }
                        }
                    }
                    let _ = token_tx.send((tokens, fn_names));
                    current_text.clear();
                }
                thread::sleep(Duration::from_millis(250));
            }
        });

        Self {
            open_files: Vec::new(), active_file: None,
            files: std::collections::HashMap::new(),
            io_tx, io_rx,
            tokens: HashSet::new(), fn_names: HashSet::new(),
            last_edit: Instant::now(),
            lexer_tx, token_rx,
            autocomplete: AutocompleteState::default(),
            cursor_char_idx: 0,
            last_autocomplete_text: String::new(),
            last_autocomplete_cursor: 0,
        }
    }

    pub fn open_file(&mut self, path: PathBuf, ctx: &egui::Context) {
        if !self.open_files.contains(&path) {
            self.open_files.push(path.clone());
            self.files.insert(path.clone(), FileState {
                text_content: String::new(), original_content: String::new(),
                is_dirty: false, is_loading: true, error_msg: None,
            });
            let tx = self.io_tx.clone();
            let ctx = ctx.clone();
            let p = path.clone();
            thread::spawn(move || {
                let result = match fs::metadata(&p) {
                    Ok(meta) if meta.len() > 10_000_000 => Err("File too large (>10MB).".to_string()),
                    Ok(_)  => fs::read_to_string(&p).map_err(|e| e.to_string()),
                    Err(e) => Err(e.to_string()),
                };
                let _ = tx.send(EditorEvent::FileLoaded { path: p, content: result });
                ctx.request_repaint();
            });
        }
        self.active_file = Some(path);
    }

    fn update_autocomplete(&mut self, text: &str, cursor_idx: usize) {
        let byte_idx = char_idx_to_byte_idx(text, cursor_idx);
        let prefix_start = text[..byte_idx]
            .char_indices()
            .rev()
            .find(|(_, c)| !c.is_alphanumeric() && *c != '_')
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(0);
        let prefix = &text[prefix_start..byte_idx];
        if prefix.len() < 2 {
            self.autocomplete.active = false;
            self.autocomplete.candidates.clear();
            return;
        }
        let pl = prefix.to_lowercase();
        let mut candidates: Vec<CompletionItem> = self.tokens.iter()
            .filter(|t| t.to_lowercase().starts_with(&pl) && t.as_str() != prefix && t.len() > prefix.len())
            .map(|t| {
                let kind = if self.fn_names.contains(t) {
                    CompletionKind::Function
                } else if t.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
                    CompletionKind::Type
                } else {
                    CompletionKind::Variable
                };
                CompletionItem { label: t.clone(), kind }
            })
            .collect();

        candidates.sort_by(|a, b| {
            let rank = |k: &CompletionKind| match k {
                CompletionKind::Function => 0,
                CompletionKind::Type     => 1,
                CompletionKind::Variable => 2,
            };
            rank(&a.kind).cmp(&rank(&b.kind)).then(a.label.cmp(&b.label))
        });
        candidates.truncate(8);

        if candidates.is_empty() {
            self.autocomplete.active = false;
            self.autocomplete.candidates.clear();
        } else {
            self.autocomplete.active = true;
            self.autocomplete.prefix = prefix.to_string();
            if self.autocomplete.selected >= candidates.len() { self.autocomplete.selected = 0; }
            self.autocomplete.candidates = candidates;
        }
    }

    pub fn render(&mut self, ui: &mut egui::Ui, theme: &ThemeEngine, settings: &IdeSettings) {
        // Drain token updates
        while let Ok((tokens, fn_names)) = self.token_rx.try_recv() {
            self.tokens = tokens;
            self.fn_names = fn_names;
        }

        // Drain I/O events
        while let Ok(EditorEvent::FileLoaded { path, content }) = self.io_rx.try_recv() {
            if let Some(fs) = self.files.get_mut(&path) {
                fs.is_loading = false;
                match content {
                    Ok(text) => {
                        fs.text_content = text.clone();
                        fs.original_content = text.clone();
                        fs.is_dirty = false;
                        if Some(path.clone()) == self.active_file {
                            let _ = self.lexer_tx.send(text);
                        }
                    }
                    Err(e) => fs.error_msg = Some(e),
                }
            }
        }

        // Ctrl+S save
        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            if let Some(path) = &self.active_file {
                if let Some(fs) = self.files.get_mut(path) {
                    if fs.is_dirty {
                        if std::fs::write(path, &fs.text_content).is_ok() {
                            fs.original_content = fs.text_content.clone();
                            fs.is_dirty = false;
                        }
                    }
                }
            }
        }

        // ── Tab bar ───────────────────────────────────────────────────────────
        if !self.open_files.is_empty() {
            ui.horizontal(|ui| {
                let mut close_file: Option<PathBuf> = None;
                let files = self.open_files.clone();
                for path in &files {
                    let fs = self.files.get(path).unwrap();
                    let dirty_marker = if fs.is_dirty { " ●" } else { "" };
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    let lang_icon = lang_icon(ext);
                    let title = format!("{} {}{}", lang_icon, name, dirty_marker);
                    let is_active = self.active_file.as_ref() == Some(path);
                    let color = if is_active {
                        theme.syntax_colors().keyword
                    } else {
                        theme.syntax_colors().text
                    };
                    let lbl = ui.selectable_label(
                        is_active,
                        egui::RichText::new(&title).color(color).size(13.0),
                    );
                    if lbl.clicked() {
                        self.active_file = Some(path.clone());
                        self.autocomplete.active = false;
                    }
                    lbl.on_hover_text(path.display().to_string());
                    let close = ui.add(
                        egui::Button::new(egui::RichText::new("✕").size(12.0))
                            .frame(false)
                            .min_size(egui::vec2(16.0, 16.0)),
                    );
                    if close.clicked() { close_file = Some(path.clone()); }
                    ui.separator();
                }
                if let Some(p) = close_file {
                    self.open_files.retain(|f| f != &p);
                    self.files.remove(&p);
                    if self.active_file == Some(p) {
                        self.active_file = self.open_files.last().cloned();
                    }
                    self.autocomplete.active = false;
                }
            });
            ui.separator();
        } else {
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new("🥔  Potato IDE  —  Open a file from the explorer")
                        .size(18.0)
                        .color(egui::Color32::GRAY),
                );
            });
            return;
        }

        // ── Active file ───────────────────────────────────────────────────────
        if let Some(path) = &self.active_file.clone() {
            if let Some(file_state) = self.files.get_mut(path) {
                if file_state.is_loading {
                    ui.centered_and_justified(|ui| { ui.spinner(); });
                    return;
                }
                if let Some(err) = &file_state.error_msg {
                    ui.centered_and_justified(|ui| {
                        ui.label(egui::RichText::new(err).color(egui::Color32::RED));
                    });
                    return;
                }

                let ext = path.extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_string();
                let font_size = settings.font_size;
                let word_wrap = settings.word_wrap;

                egui::ScrollArea::both().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        // ── Gutter: line numbers ──────────────────────────────
                        let line_count = file_state.text_content.split('\n').count().max(1);
                        let gutter: String = (1..=line_count)
                            .map(|i| format!("{:>4}", i))
                            .collect::<Vec<_>>()
                            .join("\n");
                        ui.add(egui::Label::new(
                            egui::RichText::new(gutter)
                                .font(egui::FontId::monospace(font_size))
                                .color(egui::Color32::from_gray(90)),
                        ));

                        // Thin separator
                        ui.add(egui::Separator::default().vertical());

                        // ── Code editor ───────────────────────────────────────
                        let ext_clone = ext.clone();
                        let edit_width = ui.available_width();
                        let edit_height = ui.available_height().max(300.0);

                        let mut autocomplete_accept = false;
                        let mut autocomplete_dismiss = false;
                        if self.autocomplete.active {
                            ui.input_mut(|i| {
                                let mut retain = Vec::new();
                                for evt in &i.events {
                                    let mut consume = false;
                                    if let egui::Event::Key { key, pressed: true, .. } = evt {
                                        match key {
                                            egui::Key::ArrowDown => {
                                                let n = self.autocomplete.candidates.len();
                                                if n > 0 {
                                                    self.autocomplete.selected = (self.autocomplete.selected + 1) % n;
                                                }
                                                consume = true;
                                            }
                                            egui::Key::ArrowUp => {
                                                let n = self.autocomplete.candidates.len();
                                                if n > 0 {
                                                    self.autocomplete.selected = (self.autocomplete.selected + n - 1) % n;
                                                }
                                                consume = true;
                                            }
                                            egui::Key::Tab | egui::Key::Enter => {
                                                autocomplete_accept = true;
                                                consume = true;
                                            }
                                            egui::Key::Escape => {
                                                autocomplete_dismiss = true;
                                                consume = true;
                                            }
                                            _ => {}
                                        }
                                    }
                                    if !consume {
                                        retain.push(evt.clone());
                                    }
                                }
                                i.events = retain;
                            });
                        }

                        let output = egui::TextEdit::multiline(&mut file_state.text_content)
                            .frame(false)
                            .font(egui::FontId::monospace(font_size))
                            .lock_focus(true)
                            .layouter(&mut |ui: &egui::Ui, text: &str, wrap_width: f32| {
                                let is_light = theme.mode == crate::theme::ThemeMode::SolarizedLight;
                                let mut job = syntect_highlight(text, &ext_clone, font_size, is_light);
                                job.wrap.max_width = if word_wrap { wrap_width } else { f32::INFINITY };
                                ui.ctx().fonts(|f| f.layout_job(job))
                            })
                            .desired_width(edit_width)
                            .min_size(egui::vec2(edit_width, edit_height))
                            .show(ui);

                        // Capture cursor
                        if let Some(state) =
                            egui::TextEdit::load_state(ui.ctx(), output.response.id)
                        {
                            if let Some(ccur) = state.cursor.char_range() {
                                self.cursor_char_idx = ccur.primary.index;
                            }
                        }

                        // Handle autocomplete selection / dismiss
                        if autocomplete_accept && self.autocomplete.active && !self.autocomplete.candidates.is_empty() {
                            let chosen = self.autocomplete.candidates[self.autocomplete.selected].label.clone();
                            let prefix_len = self.autocomplete.prefix.len();
                            let suffix = &chosen[prefix_len..];
                            let byte_idx = char_idx_to_byte_idx(&file_state.text_content, self.cursor_char_idx);
                            file_state.text_content.insert_str(byte_idx, suffix);
                            file_state.is_dirty = true;
                            let _ = self.lexer_tx.send(file_state.text_content.clone());

                            let char_count = suffix.chars().count();
                            let new_cursor_idx = self.cursor_char_idx + char_count;
                            if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), output.response.id) {
                                let ccursor = egui::text::CCursor::new(new_cursor_idx);
                                let range = egui::text::CCursorRange {
                                    primary: ccursor,
                                    secondary: ccursor,
                                };
                                state.cursor.set_char_range(Some(range));
                                state.store(ui.ctx(), output.response.id);
                                self.cursor_char_idx = new_cursor_idx;
                            }

                            self.autocomplete.active = false;
                            self.autocomplete.candidates.clear();
                        }

                        if autocomplete_dismiss {
                            self.autocomplete.active = false;
                            self.autocomplete.candidates.clear();
                        }

                        // ── Auto-closing brackets ─────────────────────────────
                        let mut inject_pair: Option<String> = None;
                        if output.response.has_focus() {
                            ui.input(|i| {
                                for event in &i.events {
                                    if let egui::Event::Text(t) = event {
                                        match t.as_str() {
                                            "{"  => inject_pair = Some("}".to_string()),
                                            "["  => inject_pair = Some("]".to_string()),
                                            "("  => inject_pair = Some(")".to_string()),
                                            "\"" => inject_pair = Some("\"".to_string()),
                                            "'"  => inject_pair = Some("'".to_string()),
                                            _    => {}
                                        }
                                    }
                                }
                            });
                        }

                        // ── Dirty & token refresh ─────────────────────────────
                        if output.response.changed() {
                            file_state.is_dirty =
                                file_state.text_content != file_state.original_content;
                            let _ = self.lexer_tx.send(file_state.text_content.clone());
                        }

                        // ── Bracket injection ─────────────────────────────────
                        if let Some(pair) = inject_pair {
                            if output.response.changed() {
                                if let Some(state) =
                                    egui::TextEdit::load_state(ui.ctx(), output.response.id)
                                {
                                    if let Some(ccur) = state.cursor.char_range() {
                                        let byte_idx = char_idx_to_byte_idx(&file_state.text_content, ccur.primary.index);
                                        file_state.text_content
                                            .insert_str(byte_idx, &pair);
                                        state.store(ui.ctx(), output.response.id);
                                    }
                                }
                            }
                        }
                    });
                });

                // ── Autocomplete popup (outside borrow scope) ─────────────────
                if self.autocomplete.active && !self.autocomplete.candidates.is_empty() {
                    let popup_id = ui.make_persistent_id("autocomplete_popup");
                    egui::Area::new(popup_id)
                        .fixed_pos(ui.cursor().min + egui::vec2(60.0, 0.0))
                        .order(egui::Order::Foreground)
                        .show(ui.ctx(), |ui| {
                            egui::Frame::popup(ui.style()).show(ui, |ui| {
                                ui.set_max_width(300.0);
                                for (i, item) in self.autocomplete.candidates.iter().enumerate() {
                                    let selected = i == self.autocomplete.selected;
                                    let label = format!("{}  {}", item.icon(), item.label);
                                    let resp = ui.selectable_label(
                                        selected,
                                        egui::RichText::new(&label)
                                            .font(egui::FontId::monospace(settings.font_size - 1.0)),
                                    );
                                    if resp.clicked() {
                                        self.autocomplete.selected = i;
                                        let chosen = item.label.clone();
                                        let prefix_len = self.autocomplete.prefix.len();
                                        let suffix = chosen[prefix_len..].to_string();
                                        if let Some(fs2) = self.files.get_mut(path) {
                                            let byte_idx = char_idx_to_byte_idx(&fs2.text_content, self.cursor_char_idx);
                                            fs2.text_content.insert_str(byte_idx, &suffix);
                                            fs2.is_dirty = true;
                                        }
                                        self.autocomplete.active = false;
                                    }
                                }
                            });
                        });
                }
            }

            // Update autocomplete (outside file_state borrow)
            let mut should_update = false;
            let mut text = String::new();
            if let Some(path) = &self.active_file.clone() {
                if let Some(fs) = self.files.get(path) {
                    let idx = self.cursor_char_idx;
                    if self.last_autocomplete_text != fs.text_content || self.last_autocomplete_cursor != idx {
                        should_update = true;
                        text = fs.text_content.clone();
                    }
                }
            }

            if should_update {
                self.last_autocomplete_text = text.clone();
                self.last_autocomplete_cursor = self.cursor_char_idx;
                self.update_autocomplete(&text, self.cursor_char_idx);
            }
        }
    }
}

// ── Language icon ────────────────────────────────────────────────────────────

fn lang_icon(ext: &str) -> &'static str {
    match ext {
        "rs"                   => "🦀",
        "js" | "mjs" | "cjs"  => "🟨",
        "ts" | "tsx"           => "🔷",
        "html" | "htm"         => "🌐",
        "css" | "scss"         => "🎨",
        "json"                 => "📋",
        "toml"                 => "⚙️",
        "md"                   => "📝",
        "py"                   => "🐍",
        "sh" | "bash" | "zsh"  => "💲",
        "yaml" | "yml"         => "📄",
        "xml"                  => "📰",
        _                      => "📄",
    }
}

// ── Syntect-powered syntax highlighter ───────────────────────────────────────

struct HighlightCache {
    text: String,
    extension: String,
    font_size: f32,
    is_light: bool,
    job: egui::text::LayoutJob,
}

thread_local! {
    static HL_CACHE: std::cell::RefCell<Option<HighlightCache>> = std::cell::RefCell::new(None);
}

/// Maps a syntect `Style` color to egui `Color32`.
fn syntect_to_egui(c: syntect::highlighting::Color) -> egui::Color32 {
    egui::Color32::from_rgba_premultiplied(c.r, c.g, c.b, c.a)
}

/// Syntect theme name to use for dark themes.
const DARK_THEME: &str = "base16-ocean.dark";
/// Syntect theme name to use for the light (Solarized) theme.
const LIGHT_THEME: &str = "Solarized (light)";

/// Produce a fully-highlighted `LayoutJob` using syntect.
pub fn syntect_highlight(text: &str, extension: &str, font_size: f32, is_light: bool) -> egui::text::LayoutJob {
    // ── Check Highlight Cache first ──────────────────────────────────────────
    let cached = HL_CACHE.with(|cache| {
        if let Some(c) = &*cache.borrow() {
            if c.text == text && c.extension == extension && c.font_size == font_size && c.is_light == is_light {
                return Some(c.job.clone());
            }
        }
        None
    });
    if let Some(job) = cached {
        return job;
    }

    let ss = &SYNTECT.syntax_set;
    let ts = &SYNTECT.theme_set;

    // Pick theme
    let theme_name = if is_light { LIGHT_THEME } else { DARK_THEME };
    let theme = &ts.themes[theme_name];

    // Find syntax by extension
    let syntax = ss
        .find_syntax_by_extension(extension)
        .or_else(|| ss.find_syntax_by_extension("rs")) // fallback to Rust
        .unwrap_or_else(|| ss.find_syntax_plain_text());


    let mut h = HighlightLines::new(syntax, theme);

    let font_id = egui::FontId::monospace(font_size);
    let mut job = egui::text::LayoutJob::default();

    for line in LinesWithEndings::from(text) {
        if let Ok(ranges) = h.highlight_line(line, ss) {
            if ranges.is_empty() {
                job.append(line, 0.0, egui::text::TextFormat {
                    font_id: font_id.clone(),
                    color: if is_light { egui::Color32::BLACK } else { egui::Color32::WHITE },
                    ..Default::default()
                });
            } else {
                for (style, text_piece) in ranges {
                    let color = syntect_to_egui(style.foreground);
                    let italic = style.font_style.contains(syntect::highlighting::FontStyle::ITALIC);
                    let fmt = egui::text::TextFormat {
                        font_id: font_id.clone(),
                        color,
                        italics: italic,
                        ..Default::default()
                    };
                    job.append(text_piece, 0.0, fmt);
                }
            }
        } else {
            job.append(line, 0.0, egui::text::TextFormat {
                font_id: font_id.clone(),
                color: if is_light { egui::Color32::BLACK } else { egui::Color32::WHITE },
                ..Default::default()
            });
        }
    }

    // Ensure at least one section for empty files
    if job.sections.is_empty() {
        job.append(
            "",
            0.0,
            egui::text::TextFormat {
                font_id: font_id.clone(),
                color: egui::Color32::GRAY,
                ..Default::default()
            },
        );
    }

    // ── Safety Fallback: Guarantee 1:1 text match for egui cursor/typing ─────
    if job.text != text {
        let mut fallback_job = egui::text::LayoutJob::default();
        fallback_job.append(
            text,
            0.0,
            egui::text::TextFormat {
                font_id,
                color: if is_light { egui::Color32::BLACK } else { egui::Color32::WHITE },
                ..Default::default()
            },
        );
        // Save fallback to cache
        HL_CACHE.with(|cache| {
            *cache.borrow_mut() = Some(HighlightCache {
                text: text.to_string(),
                extension: extension.to_string(),
                font_size,
                is_light,
                job: fallback_job.clone(),
            });
        });
        return fallback_job;
    }

    // ── Save to cache before returning ──────────────────────────────────────
    HL_CACHE.with(|cache| {
        *cache.borrow_mut() = Some(HighlightCache {
            text: text.to_string(),
            extension: extension.to_string(),
            font_size,
            is_light,
            job: job.clone(),
        });
    });

    job
}

/// Safely convert a character index to a byte index in a string to prevent panics and corruption.
fn char_idx_to_byte_idx(text: &str, char_idx: usize) -> usize {
    text.char_indices()
        .map(|(b_idx, _)| b_idx)
        .nth(char_idx)
        .unwrap_or(text.len())
}