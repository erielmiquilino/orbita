use eframe::egui::{
    self, Button, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Margin, Rect, RichText, Stroke, TextStyle, Visuals, pos2, vec2,
};
use std::{path::PathBuf, sync::Arc};

pub const BACKGROUND: Color32 = Color32::from_rgb(16, 17, 23);
pub const SURFACE: Color32 = Color32::from_rgb(25, 27, 36);
pub const SUBTLE: Color32 = Color32::from_rgb(31, 33, 44);
pub const BORDER: Color32 = Color32::from_rgb(47, 50, 65);
pub const TEXT: Color32 = Color32::from_rgb(241, 240, 248);
pub const MUTED: Color32 = Color32::from_rgb(162, 165, 186);
pub const ACCENT: Color32 = Color32::from_rgb(205, 191, 255);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(37, 27, 64);
pub const ERROR: Color32 = Color32::from_rgb(255, 174, 184);
pub const SUCCESS: Color32 = Color32::from_rgb(153, 217, 190);
const SEMIBOLD: &str = "Órbita Semibold";

pub fn configure(ctx: &Context) {
    let mut definitions = FontDefinitions::default();
    let mut semibold = Vec::new();
    if let Some(windows) = std::env::var_os("WINDIR") {
        let fonts = PathBuf::from(windows).join("Fonts");
        for (name, path, family) in [
            ("Segoe UI", "segoeui.ttf", Some(FontFamily::Proportional)),
            ("Segoe UI Semibold", "seguisb.ttf", None),
            (
                "Cascadia Mono",
                "CascadiaMono.ttf",
                Some(FontFamily::Monospace),
            ),
        ] {
            if let Ok(bytes) = std::fs::read(fonts.join(path)) {
                definitions
                    .font_data
                    .insert(name.into(), Arc::new(FontData::from_owned(bytes)));
                if let Some(family) = family {
                    definitions
                        .families
                        .entry(family)
                        .or_default()
                        .insert(0, name.into());
                } else {
                    semibold.push(name.into());
                }
            }
        }
    }
    semibold.extend(
        definitions.families[&FontFamily::Proportional]
            .iter()
            .cloned(),
    );
    definitions
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), semibold);
    ctx.set_fonts(definitions);
    ctx.set_theme(egui::ThemePreference::Dark);

    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.weak_text_color = Some(MUTED);
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = Color32::from_rgb(19, 20, 28);
    visuals.selection.bg_fill = Color32::from_rgb(76, 64, 119);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.hyperlink_color = ACCENT;
    visuals.error_fg_color = ERROR;
    visuals.faint_bg_color = SUBTLE;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.bg_fill = SUBTLE;
    visuals.widgets.inactive.weak_bg_fill = SUBTLE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(43, 44, 61);
    visuals.widgets.hovered.weak_bg_fill = visuals.widgets.hovered.bg_fill;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(111, 103, 149));
    visuals.widgets.active.bg_fill = Color32::from_rgb(48, 42, 72);
    visuals.widgets.active.weak_bg_fill = visuals.widgets.active.bg_fill;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, ACCENT);
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(9);
    }

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.spacing.button_padding = vec2(11.0, 6.0);
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(15.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(14.0));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::monospace(14.0));
    ctx.set_style_of(egui::Theme::Dark, style);
}

pub fn heading(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, FontFamily::Name(SEMIBOLD.into())))
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).size(13.0).color(MUTED)
}

pub fn primary(text: &str) -> Button<'_> {
    Button::new(heading(text, 14.0).color(ACCENT_DARK))
        .fill(ACCENT)
        .corner_radius(9.0)
}

pub fn danger(text: &str) -> Button<'_> {
    Button::new(heading(text, 14.0).color(Color32::from_rgb(47, 19, 26)))
        .fill(ERROR)
        .corner_radius(9.0)
}

pub fn card() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(12.0)
}

pub fn pill(ui: &mut egui::Ui, text: &str) {
    Frame::new()
        .fill(SUBTLE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(6.0)
        .inner_margin(Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.label(muted(text).size(11.0));
        });
}

pub fn terminal_mark(painter: &egui::Painter, rect: Rect, color: Color32) {
    let center = rect.center();
    painter.line(
        vec![
            center + vec2(-6.0, -4.0),
            center + vec2(-2.0, 0.0),
            center + vec2(-6.0, 4.0),
        ],
        Stroke::new(1.5, color),
    );
    painter.line_segment(
        [center + vec2(0.5, 4.0), center + vec2(6.0, 4.0)],
        Stroke::new(1.5, color),
    );
}

pub fn search_mark(painter: &egui::Painter, rect: Rect) {
    let center = pos2(rect.center().x - 1.0, rect.center().y - 1.0);
    painter.circle_stroke(center, 5.3, Stroke::new(1.5, MUTED));
    painter.line_segment(
        [center + vec2(3.8, 3.8), center + vec2(7.1, 7.1)],
        Stroke::new(1.5, MUTED),
    );
}

pub fn icon() -> egui::IconData {
    let pixels: &[u8; 64 * 64 * 4] = include_bytes!(concat!(env!("OUT_DIR"), "/orbita.rgba"));
    egui::IconData {
        rgba: pixels.to_vec(),
        width: 64,
        height: 64,
    }
}
