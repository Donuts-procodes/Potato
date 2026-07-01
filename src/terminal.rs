use egui_term::{BackendSettings, PtyEvent, TerminalBackend, TerminalView, TerminalTheme};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender, Receiver};

/// Wraps egui_term's `TerminalBackend` and wires up the PTY event channel.
pub struct TerminalState {
    /// The alacritty-based backend that owns the PTY and terminal state.
    pub backend: TerminalBackend,
    /// Receives PTY lifecycle events (title changes, bell, exit, etc.)
    pub event_rx: Receiver<(u64, PtyEvent)>,
    /// Used to send commands like cargo run into the shell.
    pub event_tx: Sender<(u64, PtyEvent)>,
    /// Track local focus state to prevent focus fights
    pub is_focused: bool,
}

static TERMINAL_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl TerminalState {
    /// Spawns a new terminal session rooted at `dir`.
    pub fn new(ctx: egui::Context, dir: PathBuf) -> std::io::Result<Self> {
        let id = TERMINAL_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (event_tx, event_rx) = mpsc::channel::<(u64, PtyEvent)>();

        #[cfg(target_os = "windows")]
        let shell = "powershell.exe".to_string();
        #[cfg(not(target_os = "windows"))]
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "sh".to_string());

        let settings = BackendSettings {
            shell,
            working_directory: Some(dir),
            ..BackendSettings::default()
        };

        let backend = TerminalBackend::new(id, ctx, event_tx.clone(), settings)?;

        Ok(Self {
            backend,
            event_rx,
            event_tx,
            is_focused: false,
        })
    }

    /// Send raw bytes to the shell (used by Run/Debug buttons).
    pub fn inject_command(&mut self, cmd: &str) {
        use egui_term::BackendCommand;
        self.backend.process_command(BackendCommand::Write(cmd.as_bytes().to_vec()));
    }

    /// Drain any pending PTY events (title change, bell, exit…).
    pub fn process_events(&mut self) {
        while let Ok((_id, event)) = self.event_rx.try_recv() {
            match event {
                PtyEvent::Exit => {
                    // shell exited – nothing to do for now
                }
                _ => {}
            }
        }
    }

    /// Renders the full-featured alacritty terminal widget.
    pub fn render(&mut self, ui: &mut egui::Ui, _settings: &crate::settings::IdeSettings) {
        self.process_events();

        // Build a theme
        let theme = build_theme();

        let available = ui.available_size();

        let view = TerminalView::new(ui, &mut self.backend)
            .set_focus(self.is_focused)
            .set_size(available)
            .set_theme(theme);

        let response = ui.add(view);

        // Update local focus state
        if response.clicked() {
            self.is_focused = true;
        } else {
            self.is_focused = response.has_focus();
        }
    }
}

/// Build a default dark terminal color palette.
fn build_theme() -> TerminalTheme {
    TerminalTheme::default()
}