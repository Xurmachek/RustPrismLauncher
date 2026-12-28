use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

pub const BG_WINDOW: Color32 = Color32::from_rgb(30, 32, 36);
pub const BG_PANEL: Color32 = Color32::from_rgb(37, 40, 46);
pub const BG_WIDGET: Color32 = Color32::from_rgb(47, 51, 59);
pub const BG_WIDGET_HOVER: Color32 = Color32::from_rgb(58, 63, 73);
pub const BG_WIDGET_ACTIVE: Color32 = Color32::from_rgb(68, 74, 86);
pub const BG_SELECTED: Color32 = Color32::from_rgb(42, 74, 112);

pub const BORDER: Color32 = Color32::from_rgb(60, 65, 75);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(232, 235, 240);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(160, 168, 180);
pub const ACCENT: Color32 = Color32::from_rgb(61, 155, 233);
pub const ACCENT_RUST: Color32 = Color32::from_rgb(217, 119, 54);
pub const STATUS_RUNNING: Color32 = Color32::from_rgb(80, 200, 120);
pub const STATUS_ERROR: Color32 = Color32::from_rgb(224, 86, 86);

pub fn apply_dark_theme(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut visuals = Visuals::dark();

    visuals.window_fill = BG_WINDOW;
    visuals.panel_fill = BG_PANEL;
    visuals.faint_bg_color = BG_WIDGET;
    visuals.extreme_bg_color = Color32::from_rgb(22, 24, 28);
    visuals.code_bg_color = Color32::from_rgb(20, 22, 26);

    visuals.selection.bg_fill = BG_SELECTED;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);

    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);

    visuals.widgets.inactive.bg_fill = BG_WIDGET;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);

    visuals.widgets.hovered.bg_fill = BG_WIDGET_HOVER;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);

    visuals.widgets.active.bg_fill = BG_WIDGET_ACTIVE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_RUST);
    visuals.widgets.active.corner_radius = CornerRadius::same(4);

    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.window_stroke = Stroke::new(1.0, BORDER);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(6.0, 5.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}
