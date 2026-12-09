//! Built-in Design Packs (Onyx, Celestial, OLED) + custom addon theme loader (`addons/*/theme.toml`).

use std::path::Path;

use egui::{Color32, Stroke, Visuals};
use serde::{Deserialize, Serialize};

/// Declarative color palette for a TTL ADVANCE Design Pack.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignPack {
    pub id: String,
    pub name: String,
    pub dark: bool,
    pub bg: [u8; 3],
    pub panel: [u8; 3],
    pub widget: [u8; 3],
    pub border: [u8; 3],
    pub text: [u8; 3],
    pub accent: [u8; 3],
}

#[derive(Clone, Copy, Serialize)]
pub struct StatusColors {
    pub ready: [u8; 3],
    pub focus: [u8; 3],
    pub error: [u8; 3],
    pub muted: [u8; 3],
    pub primary: [u8; 3],
}

impl DesignPack {
    pub fn status_colors(&self) -> StatusColors {
        StatusColors {
            ready: if self.dark { [70, 210, 120] } else { [22, 101, 52] },
            focus: if self.dark { [37, 244, 238] } else { [14, 116, 144] },
            error: if self.dark { [254, 80, 95] } else { [185, 28, 28] },
            muted: if self.dark { [176, 185, 206] } else { [71, 85, 105] },
            primary: [190, 18, 60],
        }
    }


    /// Returns the 3 built-in Design Packs: Onyx, Celestial (White), and OLED (Pure Black).
    #[must_use]
    pub fn built_ins() -> Vec<Self> {
        vec![
            Self {
                id: "onyx".to_owned(),
                name: "Onyx (Default)".to_owned(),
                dark: true,
                bg: [20, 21, 28],
                panel: [27, 29, 38],
                widget: [36, 39, 52],
                border: [48, 53, 70],
                text: [236, 240, 248],
                accent: [254, 44, 85],
            },
            Self {
                id: "celestial".to_owned(),
                name: "Celestial (White)".to_owned(),
                dark: false,
                bg: [244, 246, 251],
                panel: [255, 255, 255],
                widget: [234, 238, 247],
                border: [209, 215, 228],
                text: [20, 24, 34],
                accent: [225, 29, 72],
            },
            Self {
                id: "oled".to_owned(),
                name: "OLED (Pure Black)".to_owned(),
                dark: true,
                bg: [0, 0, 0],
                panel: [6, 6, 9],
                widget: [16, 16, 22],
                border: [32, 34, 44],
                text: [242, 244, 250],
                accent: [37, 244, 238],
            },
        ]
    }

    /// Loads built-in Design Packs plus any custom `addons/*/theme.toml` packs.
    #[must_use]
    pub fn all_packs(addons_dir: &Path) -> Vec<Self> {
        let mut packs = Self::built_ins();
        if let Ok(entries) = std::fs::read_dir(addons_dir) {
            for entry in entries.flatten() {
                let theme_path = entry.path().join("theme.toml");
                if let Ok(raw) = std::fs::read_to_string(&theme_path)
                    && let Ok(pack) = toml::from_str::<Self>(&raw)
                {
                    packs.push(pack);
                }
            }
        }
        packs
    }

    /// Applies this Design Pack to the `egui::Context`.
    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        let bg = rgb(self.bg);
        let panel = rgb(self.panel);
        let widget = rgb(self.widget);
        let border = rgb(self.border);
        let text = rgb(self.text);
        let accent = rgb(self.accent);

        visuals.window_fill = panel;
        visuals.panel_fill = bg;
        visuals.faint_bg_color = panel;
        visuals.extreme_bg_color = bg;
        visuals.override_text_color = Some(text);
        let roles = self.status_colors();
        let focus = rgb(roles.focus);
        visuals.selection.bg_fill = widget;
        visuals.hyperlink_color = focus;
        visuals.error_fg_color = rgb(roles.error);
        visuals.selection.stroke = Stroke::new(2.0_f32, focus);
        visuals.widgets.noninteractive.bg_fill = panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
        visuals.widgets.inactive.bg_fill = widget;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border);
        visuals.widgets.hovered.bg_fill = widget;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
        visuals.widgets.active.bg_fill = widget;
        visuals.widgets.active.bg_stroke = Stroke::new(2.0_f32, focus);
        visuals.widgets.open.bg_stroke = Stroke::new(2.0_f32, focus);
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
            style.spacing.button_padding = egui::vec2(8.0, 5.0);
            style.spacing.interact_size.y = 32.0;
            for (role, size) in [(egui::TextStyle::Body, 14.0), (egui::TextStyle::Button, 14.0),
                (egui::TextStyle::Small, 12.0), (egui::TextStyle::Heading, 18.0)] {
                style.text_styles.insert(role, egui::FontId::proportional(size));
            }
        });
        ctx.data_mut(|data| data.insert_temp(egui::Id::new("ttl-ready"), rgb(roles.ready)));
        ctx.set_visuals(visuals);
    }
}

const fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Parses a `#RRGGBB` hex string into an `egui::Color32` (falls back to cyan).
#[must_use]
pub fn hex_to_color(hex: &str) -> Color32 {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        )
    {
        return Color32::from_rgb(r, g, b);
    }
    Color32::from_rgb(37, 244, 238)
}

/// Loads system CJK fallback fonts (Japanese + Simplified/Traditional Chinese) into `egui`
/// so non-Latin scripts render crisply instead of missing-glyph squares (`□□□`).
pub fn install_chat_fallback_fonts(ctx: &egui::Context, language: &str) {
    let mut fonts = egui::FontDefinitions::default();
    let mut candidates = [
        ("ja-JP", "meiryo.ttc", 0.09),
        ("zh-CN", "msyh.ttc", 0.08),
        ("zh-TW", "msjh.ttc", 0.08),
        ("ja-JP", "YuGothR.ttc", 0.10),
        ("zh-TW", "mingliub.ttc", 0.08),
        ("zh-CN", "simhei.ttf", 0.06),
    ];
    candidates.sort_by_key(|(locale, _, _)| *locale != language);
    let root = Path::new(r"C:\Windows\Fonts");
    if let Ok(bytes) = std::fs::read(root.join("segoeui.ttf")) {
        fonts.font_data.insert("Segoe UI".into(), egui::FontData::from_owned(bytes).into());
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "Segoe UI".into());
    }
    let mut installed = Vec::new();
    for (locale, file, offset) in candidates {
        if installed.contains(&locale) {
            continue;
        }
        let Ok(bytes) = std::fs::read(root.join(file)) else { continue };
        installed.push(locale);
        // Shift the glyph ink down relative to the Latin baseline, keeping row metrics stable.
        let mut data = egui::FontData::from_owned(bytes);
        data.tweak.y_offset_factor = offset;
        fonts.font_data.insert(file.into(), data.into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push(file.into());
        }
    }
    // egui 0.31 draws monochrome outlines even when the system font contains color layers.
    for file in [
        "seguiemj.ttf", "seguisym.ttf", "cambria.ttc", "malgun.ttf",
        "Nirmala.ttc", "LeelawUI.ttf", "javatext.ttf", "ARIALUNI.TTF",
    ] {
        let Ok(bytes) = std::fs::read(root.join(file)) else { continue };
        fonts.font_data.insert(file.into(), egui::FontData::from_owned(bytes).into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push(file.into());
        }
    }
    ctx.set_fonts(fonts);
}

pub fn ready(ui: &egui::Ui) -> Color32 {
    ui.ctx().data(|data| data.get_temp(egui::Id::new("ttl-ready"))).unwrap_or_else(|| ui.visuals().text_color())
}

pub fn action(ui: &mut egui::Ui, alias: &str, label: &str) -> egui::Response {
    let id = egui::Id::new(("ttl-symbol", alias));
    let texture = ui.ctx().data_mut(|data| data.get_temp::<egui::TextureHandle>(id));
    let texture = texture.or_else(|| {
        let registry = include_str!("../overlays/symbols.json");
        let index = registry.lines().skip(1).position(|line| line.split('"').nth(1) == Some(alias))?;
        let bytes = include_bytes!("../overlays/symbols.alpha");
        let size = 48 * 48;
        let mask = bytes.get(index * size..(index + 1) * size)?;
        let rgba: Vec<u8> = mask.iter().flat_map(|&a| [255, 255, 255, a]).collect();
        let image = egui::ColorImage::from_rgba_unmultiplied([48, 48], &rgba);
        let handle = ui.ctx().load_texture(alias, image, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|data| data.insert_temp(id, handle.clone()));
        Some(handle)
    });
    if let Some(handle) = texture {
        let image = egui::Image::new((handle.id(), egui::vec2(20.0, 20.0))).tint(ui.visuals().text_color());
        ui.add(egui::Button::image_and_text(image, label))
    } else {
        ui.button(label)
    }
}
