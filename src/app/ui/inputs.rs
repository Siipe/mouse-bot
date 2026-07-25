use crate::app::ui::components::*;
use crate::app::ui::{AppUi, InputRow};
use crate::automation::inputs::{ActionType, ALL_ACTIONS};

pub fn inputs_page(ui: &mut egui::Ui, app: &mut AppUi) {
    section_header(
        ui,
        "Input Schedule",
        "Configure timed inputs that fire automatically while running.",
    );

    ui.add_space(SPACING_MD);

    show_card(ui, |ui| {
        let mut to_remove: Option<usize> = None;
        let mut changed = false;

        for (i, input) in app.inputs.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("#{}", i + 1));

                ui.add_space(SPACING_XS);

                ui.label("Every");
                let mut ms = input.interval_ms;
                if ui
                    .add(
                        egui::DragValue::new(&mut ms)
                            .speed(1000)
                            .range(100..=3_600_000)
                            .suffix(" ms"),
                    )
                    .changed()
                {
                    input.interval_ms = ms;
                    changed = true;
                }

                ui.add_space(SPACING_XS);

                let mut selected = input.action;
                egui::ComboBox::from_id_salt(i)
                    .width(130.0)
                    .selected_text(selected.label())
                    .show_ui(ui, |ui| {
                        for &act in ALL_ACTIONS {
                            if ui.selectable_label(selected == act, act.label()).clicked() {
                                selected = act;
                            }
                        }
                    });
                if selected != input.action {
                    input.action = selected;
                    changed = true;
                }

                ui.add_space(SPACING_SM);

                if ui.button("Delete").clicked() {
                    to_remove = Some(i);
                }
            });

            ui.add_space(SPACING_XS);
        }

        if let Some(idx) = to_remove {
            app.inputs.remove(idx);
            changed = true;
        }

        ui.add_space(SPACING_SM);

        if ui.button("+ Add Input").clicked() {
            app.inputs.push(InputRow {
                interval_ms: 60000,
                action: ActionType::Jump,
            });
            changed = true;
        }

        if changed {
            app.send_inputs_config();
        }
    });
}
