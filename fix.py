import os

path = 'src/ui/mod.rs'
with open(path, 'r', encoding='utf-8') as f:
    lines = f.read().split('\n')

start_idx = -1
end_idx = -1

for i, line in enumerate(lines):
    if 'ui.label(egui::RichText::new(res.content.clone()).size(12.0).color(egui::Color32::GRAY));' in line:
        start_idx = i + 3
    if 'if ui.button(\"➕\").on_hover_text(\"New Terminal Tab\").clicked():' in line or 'if ui.button(\"➕\").on_hover_text' in line:
        end_idx = i

print(f'Start: {start_idx}, End: {end_idx}')

if start_idx != -1 and end_idx != -1:
    new_code = '''                }
            });
        }

        // ── Right Sidebar panel (Agent Chat) ──────────────────────────────────
        if engine.show_right_panel {
            let border_color = if engine.theme.is_neumorphic() { egui::Color32::from_rgb(30, 30, 42) } else { ctx.style().visuals.widgets.noninteractive.bg_stroke.color };
            egui::SidePanel::right(\"right_panel\")
                .resizable(true)
                .min_width(250.0)
                .default_width(300.0)
                .frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(8.0).stroke(egui::Stroke::new(1.0, border_color)))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(\"💬 Agent Chat\");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(\"✕\").clicked() {
                                engine.show_right_panel = false;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    crate::ui::copilot::render(ui, &mut engine.copilot_state, engine, &engine.file_tree.path, ctx);
                });
        }

        // ── Terminal panel ────────────────────────────────────────────────
        if engine.show_terminal {
            let border_color = if engine.theme.is_neumorphic() { egui::Color32::from_rgb(40, 40, 52) } else { ctx.style().visuals.widgets.noninteractive.bg_stroke.color };
            let bg_color = ctx.style().visuals.panel_fill;
            egui::TopBottomPanel::bottom(\"terminal_panel\")
                .resizable(true)
                .min_height(100.0)
                .default_height(200.0)
                .frame(egui::Frame::NONE.fill(bg_color).inner_margin(8.0).stroke(egui::Stroke::new(1.0, border_color)))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.horizontal(|ui| {
                            ui.heading(\"Terminal\");
                            ui.add_space(16.0);
                            let tab_count = engine.terminal_manager.terminals.len();
                            for i in 0..tab_count {
                                let is_active = engine.terminal_manager.active_tab == i;
                                let title = format!(\"Tab {}\", i + 1);
                                if ui.selectable_label(is_active, title).clicked() {
                                    engine.terminal_manager.active_tab = i;
                                }
                            }
'''
    final_lines = lines[:start_idx] + new_code.split('\n') + lines[end_idx:]
    with open(path, 'w', encoding='utf-8') as f:
        f.write('\n'.join(final_lines))
    print('Fixed!')
else:
    print('Could not find indices.')
