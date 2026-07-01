use eframe::egui;

/// Call once at startup — registers JetBrains Mono as the primary font
/// and adds emoji support as a fallback.
pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // ── JetBrains Mono Regular ──────────────────────────────────────────────
    fonts.font_data.insert(
        "JetBrainsMono-Regular".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/JetBrainsMono-Regular.ttf"
        ))),
    );

    // ── JetBrains Mono Bold ─────────────────────────────────────────────────
    fonts.font_data.insert(
        "JetBrainsMono-Bold".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/JetBrainsMono-Bold.ttf"
        ))),
    );

    // ── Emoji / symbol fallback (Noto Emoji / Source Code Pro subset) ───────
    fonts.font_data.insert(
        "EmojiFont".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/NotoEmoji-Regular.ttf"
        ))),
    );

    // ── Register as Proportional (UI labels, menus, status bar) ────────────
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "JetBrainsMono-Regular".to_owned());

    // Emoji as proportional fallback
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("EmojiFont".to_owned());

    // ── Register as Monospace (code editor) ──────────────────────────────────
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "JetBrainsMono-Regular".to_owned());

    // Emoji as monospace fallback too (for terminal output, etc.)
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("EmojiFont".to_owned());

    ctx.set_fonts(fonts);

    // ── Global text style sizes ──────────────────────────────────────────────
    let mut style = (*ctx.style()).clone();

    style.text_styles = {
        use egui::{FontId, TextStyle};
        [
            (TextStyle::Small,   FontId::new(11.0, egui::FontFamily::Proportional)),
            (TextStyle::Body,    FontId::new(13.0, egui::FontFamily::Proportional)),
            (TextStyle::Button,  FontId::new(13.0, egui::FontFamily::Proportional)),
            (TextStyle::Heading, FontId::new(18.0, egui::FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(14.0, egui::FontFamily::Monospace)),
        ]
        .into()
    };

    ctx.set_style(style);
}
