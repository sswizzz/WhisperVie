use crate::core::config::AppTheme;
use eframe::egui;

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub bg_canvas: egui::Color32,
    pub bg_surface: egui::Color32,
    pub bg_elevated: egui::Color32,
    pub bg_hover: egui::Color32,
    pub border: egui::Color32,
    pub border_subtle: egui::Color32,
    pub accent: egui::Color32,
    pub accent_hover: egui::Color32,
    pub accent_soft: egui::Color32,
    pub accent_text: egui::Color32,
    pub text_primary: egui::Color32,
    pub text_secondary: egui::Color32,
    pub text_muted: egui::Color32,
    pub green: egui::Color32,
    pub amber: egui::Color32,
    pub red: egui::Color32,
    pub is_light: bool,
}

impl ThemePalette {
    pub fn for_theme(theme: AppTheme) -> Self {
        match theme {
            AppTheme::Dark => Self {
                bg_canvas: egui::Color32::from_rgb(15, 17, 21),
                bg_surface: egui::Color32::from_rgb(22, 25, 32),
                bg_elevated: egui::Color32::from_rgb(30, 35, 46),
                bg_hover: egui::Color32::from_rgb(40, 47, 62),
                border: egui::Color32::from_rgb(38, 43, 56),
                border_subtle: egui::Color32::from_rgb(30, 34, 44),
                accent: egui::Color32::from_rgb(79, 140, 255),
                accent_hover: egui::Color32::from_rgb(107, 160, 255),
                accent_soft: egui::Color32::from_rgb(26, 40, 68),
                accent_text: egui::Color32::WHITE,
                text_primary: egui::Color32::from_rgb(243, 244, 246),
                text_secondary: egui::Color32::from_rgb(156, 163, 175),
                text_muted: egui::Color32::from_rgb(107, 114, 128),
                green: egui::Color32::from_rgb(52, 211, 153),
                amber: egui::Color32::from_rgb(251, 191, 36),
                red: egui::Color32::from_rgb(248, 113, 113),
                is_light: false,
            },
            AppTheme::DarkOled => Self {
                bg_canvas: egui::Color32::from_rgb(0, 0, 0),
                bg_surface: egui::Color32::from_rgb(13, 13, 16),
                bg_elevated: egui::Color32::from_rgb(23, 23, 27),
                bg_hover: egui::Color32::from_rgb(33, 33, 40),
                border: egui::Color32::from_rgb(36, 36, 42),
                border_subtle: egui::Color32::from_rgb(24, 24, 29),
                accent: egui::Color32::from_rgb(79, 140, 255),
                accent_hover: egui::Color32::from_rgb(107, 160, 255),
                accent_soft: egui::Color32::from_rgb(21, 34, 59),
                accent_text: egui::Color32::WHITE,
                text_primary: egui::Color32::from_rgb(245, 245, 247),
                text_secondary: egui::Color32::from_rgb(161, 161, 170),
                text_muted: egui::Color32::from_rgb(113, 113, 122),
                green: egui::Color32::from_rgb(52, 211, 153),
                amber: egui::Color32::from_rgb(251, 191, 36),
                red: egui::Color32::from_rgb(248, 113, 113),
                is_light: false,
            },
            AppTheme::Light => Self {
                bg_canvas: egui::Color32::from_rgb(244, 246, 249),
                bg_surface: egui::Color32::from_rgb(255, 255, 255),
                bg_elevated: egui::Color32::from_rgb(235, 238, 244),
                bg_hover: egui::Color32::from_rgb(223, 228, 237),
                border: egui::Color32::from_rgb(214, 220, 229),
                border_subtle: egui::Color32::from_rgb(228, 232, 239),
                accent: egui::Color32::from_rgb(37, 99, 235),
                accent_hover: egui::Color32::from_rgb(59, 130, 246),
                accent_soft: egui::Color32::from_rgb(219, 234, 254),
                accent_text: egui::Color32::WHITE,
                text_primary: egui::Color32::from_rgb(17, 24, 39),
                text_secondary: egui::Color32::from_rgb(75, 85, 99),
                text_muted: egui::Color32::from_rgb(107, 114, 128),
                green: egui::Color32::from_rgb(5, 150, 105),
                amber: egui::Color32::from_rgb(217, 119, 6),
                red: egui::Color32::from_rgb(220, 38, 38),
                is_light: true,
            },
        }
    }
}

pub fn apply_modern_theme(ctx: &egui::Context, theme: AppTheme) {
    let p = ThemePalette::for_theme(theme);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.slider_width = 130.0;

    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(17.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(13.5),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::proportional(13.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(12.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::monospace(12.0),
    );

    let mut visuals = if p.is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = p.bg_canvas;
    visuals.window_fill = p.bg_surface;
    visuals.extreme_bg_color = p.bg_surface;
    visuals.faint_bg_color = p.bg_elevated;
    visuals.override_text_color = Some(p.text_primary);
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, p.accent_hover);

    let r8 = egui::CornerRadius::same(8);
    visuals.widgets.noninteractive.bg_fill = p.bg_surface;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, p.text_secondary);
    visuals.widgets.noninteractive.corner_radius = r8;

    visuals.widgets.inactive.bg_fill = p.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = p.bg_elevated;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.corner_radius = r8;

    visuals.widgets.hovered.bg_fill = p.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_hover;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.corner_radius = r8;

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, p.accent_hover);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.corner_radius = r8;

    visuals.widgets.open.bg_fill = p.bg_elevated;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.corner_radius = r8;

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn card_frame(p: &ThemePalette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.bg_surface)
        .stroke(egui::Stroke::new(1.0_f32, p.border))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
}

pub fn status_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
}

pub fn primary_button(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    text: &str,
    enabled: bool,
) -> egui::Response {
    let text_color = if enabled {
        p.accent_text
    } else {
        p.text_muted
    };
    let btn = egui::Button::new(egui::RichText::new(text).color(text_color).strong())
        .fill(if enabled { p.accent } else { p.bg_elevated })
        .stroke(egui::Stroke::new(
            1.0_f32,
            if enabled { p.accent_hover } else { p.border },
        ))
        .corner_radius(egui::CornerRadius::same(8));
    ui.add_enabled(enabled, btn)
}

pub fn secondary_button(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    text: &str,
    enabled: bool,
) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(text).color(if enabled {
        p.text_primary
    } else {
        p.text_muted
    }))
    .fill(p.bg_elevated)
    .stroke(egui::Stroke::new(1.0_f32, p.border))
    .corner_radius(egui::CornerRadius::same(8));
    ui.add_enabled(enabled, btn)
}
