use egui::{Color32, CornerRadius, Stroke, Vec2};

pub const SPACING_XS: f32 = 4.0;
pub const SPACING_SM: f32 = 8.0;
pub const SPACING_MD: f32 = 16.0;
pub const SPACING_LG: f32 = 24.0;

pub const NAV_WIDTH: f32 = 150.0;

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(220, 220, 228);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(150, 152, 162);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(100, 102, 112);

pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(82, 139, 255);
pub const ACCENT_DANGER: Color32 = Color32::from_rgb(230, 75, 75);
pub const ACCENT_WARNING: Color32 = Color32::from_rgb(230, 180, 40);
pub const ACCENT_SUCCESS: Color32 = Color32::from_rgb(72, 187, 120);

pub fn status_color(state: &crate::app::state::AppState) -> Color32 {
    match state {
        crate::app::state::AppState::Stopped => Color32::from_rgb(130, 130, 140),
        crate::app::state::AppState::Starting => ACCENT_WARNING,
        crate::app::state::AppState::Running => ACCENT_SUCCESS,
        crate::app::state::AppState::Stopping => ACCENT_WARNING,
        crate::app::state::AppState::Error => ACCENT_DANGER,
    }
}

pub fn card_frame() -> egui::Frame {
    egui::Frame {
        fill: Color32::from_rgba_premultiplied(32, 34, 40, 220),
        corner_radius: CornerRadius::same(6),
        stroke: Stroke::new(1.0_f32, Color32::from_rgba_premultiplied(48, 50, 58, 180)),
        inner_margin: egui::Margin::symmetric(16, 16),
        ..Default::default()
    }
}

pub fn show_card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    card_frame()
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}

pub fn status_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = color.linear_multiply(0.15);
    let frame = egui::Frame {
        fill: bg,
        corner_radius: CornerRadius::same(8),
        stroke: Stroke::new(1.0_f32, color),
        inner_margin: egui::Margin::symmetric(8, 3),
        ..Default::default()
    };
    frame.show(ui, |ui| {
        ui.label(egui::RichText::new(text).size(12.0).color(color));
    });
}

pub fn labeled_slider_u64(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut u64,
    range: std::ops::RangeInclusive<u64>,
    unit: &str,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.set_height(20.0);
        ui.label(label);
        let slider = egui::Slider::new(value, range).show_value(false);
        ui.add(slider);
        ui.add_sized(Vec2::new(50.0, 20.0), egui::DragValue::new(value).speed(1));
        ui.label(egui::RichText::new(unit).size(11.0).color(TEXT_MUTED));
    })
    .response
}

pub fn section_header(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.add_space(SPACING_SM);
    ui.label(egui::RichText::new(title).size(16.0).color(TEXT_PRIMARY));
    ui.label(
        egui::RichText::new(description)
            .size(12.0)
            .color(TEXT_SECONDARY),
    );
    ui.add_space(SPACING_SM);
}
