use eframe::egui;

#[derive(Clone)]
pub struct IdeSettings {
    pub font_size: f32,
    pub tab_spaces: usize,
    pub word_wrap: bool,
    pub line_height: f32,
    pub show_minimap: bool,
    pub auto_save: bool,
    pub show_whitespace: bool,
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
        }
    }
}

/// Renders a full-panel settings page (VSCode-style tab).
pub fn render_settings_tab(
    ui: &mut egui::Ui,
    settings: &mut IdeSettings,
    theme: &mut crate::theme::ThemeEngine,
) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(12.0);

        // ─── Header ─────────────────────────────────────────────────────────
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("⚙  Settings").size(22.0).strong());
        });
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);

        // ─── Editor section ─────────────────────────────────────────────────
        section_header(ui, "Editor");

        setting_row(ui, "Font Size", |ui| {
            ui.add(
                egui::Slider::new(&mut settings.font_size, 8.0..=32.0)
                    .suffix(" px")
                    .clamping(egui::SliderClamping::Always),
            );
        });

        setting_row(ui, "Tab Width", |ui| {
            ui.add(egui::Slider::new(&mut settings.tab_spaces, 2..=8).suffix(" spaces"));
        });

        setting_row(ui, "Line Height", |ui| {
            ui.add(egui::Slider::new(&mut settings.line_height, 14.0..=36.0).suffix(" px"));
        });

        setting_row(ui, "Word Wrap", |ui| {
            toggle_switch(ui, &mut settings.word_wrap);
        });

        setting_row(ui, "Show Whitespace", |ui| {
            toggle_switch(ui, &mut settings.show_whitespace);
        });

        setting_row(ui, "Auto Save", |ui| {
            toggle_switch(ui, &mut settings.auto_save);
        });

        setting_row(ui, "Show Minimap", |ui| {
            toggle_switch(ui, &mut settings.show_minimap);
        });

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);

        // ─── Theme section ────────────────────────────────────────────────
        section_header(ui, "Color Theme");
        ui.add_space(4.0);

        let themes = [
            (crate::theme::ThemeMode::OneDarkPro,    "🌙  One Dark Pro"),
            (crate::theme::ThemeMode::Dracula,        "🧛  Dracula"),
            (crate::theme::ThemeMode::Monokai,        "🎨  Monokai"),
            (crate::theme::ThemeMode::Nord,           "❄️  Nord"),
            (crate::theme::ThemeMode::Gruvbox,        "🟫  Gruvbox"),
            (crate::theme::ThemeMode::SolarizedLight, "☀️  Solarized Light"),
        ];

        ui.horizontal_wrapped(|ui| {
            for (mode, label) in &themes {
                let selected = theme.mode == *mode;
                let btn = egui::Button::new(egui::RichText::new(*label).size(13.0))
                    .selected(selected)
                    .min_size(egui::vec2(160.0, 36.0));
                if ui.add(btn).clicked() {
                    theme.mode = *mode;
                }
            }
        });

        ui.add_space(24.0);
    });
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn section_header(ui: &mut egui::Ui, title: &str) {
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(title).size(15.0).strong());
    });
    ui.add_space(6.0);
}

fn setting_row(ui: &mut egui::Ui, label: &str, widget: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.set_min_width(200.0);
        ui.label(egui::RichText::new(label).size(13.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(16.0);
            widget(ui);
        });
    });
    ui.add_space(4.0);
}

/// Simple on/off toggle that looks like a VS Code toggle.
fn toggle_switch(ui: &mut egui::Ui, value: &mut bool) {
    let desired_size = egui::vec2(36.0, 18.0);
    let (rect, response) =
        ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *value = !*value;
    }

    let t = if *value { 1.0_f32 } else { 0.0_f32 };
    let on_color = egui::Color32::from_rgb(0, 122, 204);
    let off_color = egui::Color32::from_gray(80);
    let bg = egui::Color32::from_rgb(
        lerp_u8(off_color.r(), on_color.r(), t),
        lerp_u8(off_color.g(), on_color.g(), t),
        lerp_u8(off_color.b(), on_color.b(), t),
    );

    let painter = ui.painter();
    // High-contrast border outline (especially for dark/off states)
    let border_color = if *value {
        egui::Color32::from_rgb(0, 100, 180)
    } else {
        egui::Color32::from_gray(140)
    };
    painter.rect(rect, egui::Rounding::same(9), bg, egui::Stroke::new(1.0, border_color), egui::StrokeKind::Inside);

    let knob_x = rect.min.x + 2.0 + t * (desired_size.x - 18.0);
    let knob_center = egui::pos2(knob_x + 7.0, rect.center().y);
    painter.circle_filled(knob_center, 7.0, egui::Color32::WHITE);
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t) as u8
}