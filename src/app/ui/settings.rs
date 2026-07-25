use crate::app::ui::components::*;
use crate::app::ui::AppUi;

const HOTKEY_KEYS: &[egui::Key] = &[
    egui::Key::F1,
    egui::Key::F2,
    egui::Key::F3,
    egui::Key::F4,
    egui::Key::F5,
    egui::Key::F6,
    egui::Key::F7,
    egui::Key::F8,
    egui::Key::F9,
    egui::Key::F10,
    egui::Key::F11,
    egui::Key::F12,
];

pub fn hotkey_combo_ui(ui: &mut egui::Ui, hk: &mut crate::app::ui::HotkeyConfig) {
    ui.horizontal(|ui| {
        if ui
            .checkbox(&mut hk.ctrl, "Ctrl")
            .changed()
        {}

        if ui
            .checkbox(&mut hk.alt, "Alt")
            .changed()
        {}

        if ui
            .checkbox(&mut hk.shift, "Shift")
            .changed()
        {}
    });

    ui.add_space(SPACING_XS);

    let mut idx = HOTKEY_KEYS.iter().position(|&k| k == hk.key).unwrap_or(0);
    let key_names: Vec<String> = HOTKEY_KEYS.iter().map(|k| format!("{:?}", k)).collect();

    ui.horizontal(|ui| {
        ui.label("Key:");
        egui::ComboBox::from_id_salt("hotkey_key")
            .selected_text(key_names[idx].as_str())
            .show_ui(ui, |ui| {
                for (i, name) in key_names.iter().enumerate() {
                    if ui.selectable_label(i == idx, name.as_str()).clicked() {
                        idx = i;
                        hk.key = HOTKEY_KEYS[i];
                    }
                }
            });
    });
}

pub fn settings_page(ui: &mut egui::Ui, app: &mut AppUi) {
    section_header(
        ui,
        "Settings",
        "Configure global hotkey, start delay, and screenshots.",
    );

    ui.add_space(SPACING_MD);

    show_card(ui, |ui| {
        ui.label(
            egui::RichText::new("Global Hotkey")
                .size(14.0)
                .color(TEXT_PRIMARY),
        );
        ui.add_space(SPACING_XS);

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Current:")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(app.hotkey.display())
                        .size(13.0)
                        .color(ACCENT_PRIMARY),
                );
            });
        });

        hotkey_combo_ui(ui, &mut app.hotkey);

        ui.add_space(SPACING_MD);
        ui.separator();
        ui.add_space(SPACING_MD);

        ui.label(
            egui::RichText::new("Start Delay")
                .size(14.0)
                .color(TEXT_PRIMARY),
        );
        ui.add_space(SPACING_SM);

        labeled_slider_u64(
            ui,
            "Countdown before start",
            &mut app.start_delay_s,
            0u64..=15u64,
            "s",
        );

        ui.add_space(SPACING_MD);
        ui.separator();
        ui.add_space(SPACING_MD);

        ui.label(
            egui::RichText::new("Screenshots")
                .size(14.0)
                .color(TEXT_PRIMARY),
        );
        ui.add_space(SPACING_SM);

        ui.horizontal(|ui| {
            let mut enabled = app.screenshot_enabled;
            if ui
                .checkbox(&mut enabled, "Save periodic screenshots")
                .changed()
            {
                app.screenshot_enabled = enabled;
                app.send_screenshot_config();
            }
        });

        ui.add_space(SPACING_SM);

        let enabled = app.screenshot_enabled;
        ui.add_enabled_ui(enabled, |ui| {
            let resp = labeled_slider_u64(
                ui,
                "Interval",
                &mut app.screenshot_interval_s,
                5u64..=120u64,
                "s",
            );
            if resp.changed() {
                app.send_screenshot_config();
            }

            ui.add_space(SPACING_SM);

            let resp = labeled_slider_u64(
                ui,
                "Keep last",
                &mut app.screenshot_max_files,
                100u64..=20000u64,
                "files",
            );
            if resp.changed() {
                app.send_screenshot_config();
            }

            ui.horizontal(|ui| {
                ui.label("Location:");
                ui.label(egui::RichText::new("./screenshots/").color(TEXT_SECONDARY));
            });

            ui.horizontal(|ui| {
                ui.label("Saved:");
                ui.label(
                    egui::RichText::new(format!("{} files", app.screenshot_count))
                        .color(TEXT_PRIMARY),
                );
            });
        });

        if !enabled {
            ui.add_space(SPACING_SM);
            ui.label(egui::RichText::new("Screenshots are disabled.").color(TEXT_SECONDARY));
        }
    });
}
