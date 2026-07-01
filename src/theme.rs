use eframe::egui;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ThemeMode {
    OneDarkPro,
    SolarizedLight,
    Monokai,
    Dracula,
    Nord,
    Gruvbox,
}

pub struct ThemeEngine {
    pub mode: ThemeMode,
}

pub struct SyntaxColors {
    pub keyword: egui::Color32,
    pub string: egui::Color32,
    pub types: egui::Color32,
    pub function: egui::Color32,
    pub variable: egui::Color32,
    pub comment: egui::Color32,
    pub punctuation: egui::Color32,
    pub text: egui::Color32,
}

impl ThemeEngine {
    pub fn new() -> Self {
        Self { mode: ThemeMode::OneDarkPro }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = match self.mode {
            ThemeMode::OneDarkPro => {
                let mut v = egui::Visuals::dark();
                v.window_fill = egui::Color32::from_rgb(40, 44, 52);
                v.panel_fill = egui::Color32::from_rgb(33, 37, 43);
                v.extreme_bg_color = egui::Color32::from_rgb(28, 31, 36);
                v
            }
            ThemeMode::SolarizedLight => {
                let mut v = egui::Visuals::light();
                v.window_fill = egui::Color32::from_rgb(253, 246, 227);
                v.panel_fill = egui::Color32::from_rgb(238, 232, 213);
                v.extreme_bg_color = egui::Color32::from_rgb(253, 246, 227);
                v
            }
            ThemeMode::Monokai => {
                let mut v = egui::Visuals::dark();
                v.window_fill = egui::Color32::from_rgb(39, 40, 34);
                v.panel_fill = egui::Color32::from_rgb(30, 31, 28);
                v.extreme_bg_color = egui::Color32::from_rgb(20, 20, 20);
                v
            }
            ThemeMode::Dracula => {
                let mut v = egui::Visuals::dark();
                v.window_fill = egui::Color32::from_rgb(40, 42, 54);
                v.panel_fill = egui::Color32::from_rgb(30, 31, 41);
                v.extreme_bg_color = egui::Color32::from_rgb(25, 26, 33);
                v
            }
            ThemeMode::Nord => {
                let mut v = egui::Visuals::dark();
                v.window_fill = egui::Color32::from_rgb(46, 52, 64);
                v.panel_fill = egui::Color32::from_rgb(59, 66, 82);
                v.extreme_bg_color = egui::Color32::from_rgb(46, 52, 64);
                v
            }
            ThemeMode::Gruvbox => {
                let mut v = egui::Visuals::dark();
                v.window_fill = egui::Color32::from_rgb(40, 40, 40);
                v.panel_fill = egui::Color32::from_rgb(50, 48, 47);
                v.extreme_bg_color = egui::Color32::from_rgb(29, 32, 33);
                v
            }
        };

        // Flatten the UI: remove button backgrounds for a text-centric look
        visuals.widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(100, 100, 100).linear_multiply(0.3);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(100, 100, 100).linear_multiply(0.5);

        ctx.set_visuals(visuals);
    }

    pub fn syntax_colors(&self) -> SyntaxColors {
        match self.mode {
            ThemeMode::OneDarkPro => SyntaxColors {
                keyword: egui::Color32::from_rgb(198, 120, 221),
                string: egui::Color32::from_rgb(152, 195, 121),
                types: egui::Color32::from_rgb(229, 192, 123),
                function: egui::Color32::from_rgb(97, 175, 239),
                variable: egui::Color32::from_rgb(224, 108, 117),
                comment: egui::Color32::from_rgb(92, 99, 112),
                punctuation: egui::Color32::from_rgb(171, 178, 191),
                text: egui::Color32::from_rgb(171, 178, 191),
            },
            ThemeMode::SolarizedLight => SyntaxColors {
                keyword: egui::Color32::from_rgb(133, 153, 0),
                string: egui::Color32::from_rgb(42, 161, 152),
                types: egui::Color32::from_rgb(181, 137, 0),
                function: egui::Color32::from_rgb(38, 139, 210),
                variable: egui::Color32::from_rgb(211, 1, 2),
                comment: egui::Color32::from_rgb(147, 161, 161),
                punctuation: egui::Color32::from_rgb(101, 123, 131),
                text: egui::Color32::from_rgb(101, 123, 131),
            },
            ThemeMode::Monokai => SyntaxColors {
                keyword: egui::Color32::from_rgb(249, 38, 114),
                string: egui::Color32::from_rgb(230, 219, 116),
                types: egui::Color32::from_rgb(102, 217, 239),
                function: egui::Color32::from_rgb(166, 226, 46),
                variable: egui::Color32::from_rgb(253, 151, 31),
                comment: egui::Color32::from_rgb(117, 113, 94),
                punctuation: egui::Color32::from_rgb(248, 248, 242),
                text: egui::Color32::from_rgb(248, 248, 242),
            },
            ThemeMode::Dracula => SyntaxColors {
                keyword: egui::Color32::from_rgb(255, 121, 198),
                string: egui::Color32::from_rgb(241, 250, 140),
                types: egui::Color32::from_rgb(139, 233, 253),
                function: egui::Color32::from_rgb(80, 250, 123),
                variable: egui::Color32::from_rgb(255, 184, 108),
                comment: egui::Color32::from_rgb(98, 114, 164),
                punctuation: egui::Color32::from_rgb(248, 248, 242),
                text: egui::Color32::from_rgb(248, 248, 242),
            },
            ThemeMode::Nord => SyntaxColors {
                keyword: egui::Color32::from_rgb(129, 161, 193),
                string: egui::Color32::from_rgb(163, 190, 140),
                types: egui::Color32::from_rgb(143, 188, 187),
                function: egui::Color32::from_rgb(136, 192, 208),
                variable: egui::Color32::from_rgb(208, 135, 112),
                comment: egui::Color32::from_rgb(76, 86, 106),
                punctuation: egui::Color32::from_rgb(236, 239, 244),
                text: egui::Color32::from_rgb(216, 222, 233),
            },
            ThemeMode::Gruvbox => SyntaxColors {
                keyword: egui::Color32::from_rgb(251, 73, 52),
                string: egui::Color32::from_rgb(184, 187, 38),
                types: egui::Color32::from_rgb(250, 189, 47),
                function: egui::Color32::from_rgb(142, 192, 124),
                variable: egui::Color32::from_rgb(131, 165, 152),
                comment: egui::Color32::from_rgb(146, 131, 116),
                punctuation: egui::Color32::from_rgb(235, 219, 178),
                text: egui::Color32::from_rgb(235, 219, 178),
            },
        }
    }
}