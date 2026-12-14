use eframe::egui::{self, Color32, Margin, Rounding, Stroke, Visuals};

pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(16, 185, 129);
pub const ACCENT_BLUE: Color32 = Color32::from_rgb(56, 189, 248);
pub const BG_CARD: Color32 = Color32::from_rgb(24, 30, 41);
pub const BG_PANEL: Color32 = Color32::from_rgb(17, 24, 39);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(51, 65, 85);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
pub const DANGER_RED: Color32 = Color32::from_rgb(239, 68, 68);

pub fn apply_custom_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.window_margin = Margin::same(16.0);
    style.spacing.indent = 18.0;

    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(19.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );

    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG_PANEL;
    visuals.window_fill = BG_CARD;
    visuals.window_rounding = Rounding::same(10.0);
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.menu_rounding = Rounding::same(8.0);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.rounding = Rounding::same(6.0);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 41, 59);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.rounding = Rounding::same(6.0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(51, 65, 85);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_BLUE);
    visuals.widgets.hovered.rounding = Rounding::same(6.0);

    visuals.widgets.active.bg_fill = Color32::from_rgb(15, 118, 110);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_PRIMARY);
    visuals.widgets.active.rounding = Rounding::same(6.0);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(16, 185, 129, 65);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_PRIMARY);

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn primary_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(text).strong().color(Color32::from_rgb(10, 15, 25)))
        .fill(ACCENT_PRIMARY)
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(12.0))
}
