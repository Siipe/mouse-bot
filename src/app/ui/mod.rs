mod components;
mod inputs;
mod settings;

use egui::Color32;

use crate::app::state::AppState;
use crate::automation::controller::{AutomationCommand, AutomationController, AutomationEvent, InputDef};
use crate::automation::inputs::ActionType;
use crate::platform::hotkeys::HotkeyAction;
use components::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Inputs,
    Settings,
}

impl Page {
    fn label(&self) -> &'static str {
        match self {
            Page::Inputs => "Inputs",
            Page::Settings => "Settings",
        }
    }
}

pub struct HotkeyConfig {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: egui::Key,
}

impl Clone for HotkeyConfig {
    fn clone(&self) -> Self {
        Self {
            ctrl: self.ctrl,
            alt: self.alt,
            shift: self.shift,
            key: self.key,
        }
    }
}

impl HotkeyConfig {
    pub fn display(&self) -> String {
        let key_name = format!("{:?}", self.key);
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(&key_name);
        parts.join(" + ")
    }

    pub fn matches(&self, ctx: &egui::Context) -> bool {
        ctx.input(|i| {
            i.modifiers.ctrl == self.ctrl
                && i.modifiers.alt == self.alt
                && i.modifiers.shift == self.shift
                && i.key_pressed(self.key)
        })
    }
}

#[derive(Clone)]
pub struct InputRow {
    pub interval_ms: u64,
    pub action: ActionType,
}

pub struct AppUi {
    controller: AutomationController,
    state: AppState,
    selected_page: Page,
    start_delay_s: u64,
    countdown_remaining: Option<u64>,
    hotkey: HotkeyConfig,
    inputs: Vec<InputRow>,
    screenshot_enabled: bool,
    screenshot_interval_s: u64,
    screenshot_max_files: u64,
    screenshot_count: u32,
    status_message: String,
    bg_texture: Option<egui::TextureHandle>,
}

impl AppUi {
    pub fn new(controller: AutomationController) -> Self {
        Self {
            controller,
            state: AppState::Stopped,
            selected_page: Page::Inputs,
            start_delay_s: 5,
            countdown_remaining: None,
            hotkey: HotkeyConfig {
                ctrl: false,
                alt: false,
                shift: true,
                key: egui::Key::F1,
            },
            inputs: vec![InputRow {
                interval_ms: 60000,
                action: ActionType::Jump,
            }],
            screenshot_enabled: true,
            screenshot_interval_s: 10,
            screenshot_max_files: 5000,
            screenshot_count: 0,
            status_message: String::new(),
            bg_texture: None,
        }
    }

    fn ensure_bg_texture(&mut self, ctx: &egui::Context) {
        if self.bg_texture.is_some() {
            return;
        }

        let img = match image::load_from_memory(include_bytes!("../../../assets/wallpaper.jpg")) {
            Ok(img) => img.to_rgba8(),
            Err(_) => return,
        };

        let (w, h) = img.dimensions();
        let pixels = img.into_raw();

        let color_image =
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels);

        self.bg_texture =
            Some(ctx.load_texture("wallpaper", color_image, egui::TextureOptions::LINEAR));
    }

    fn poll_events(&mut self) {
        for event in self.controller.poll_events() {
            match event {
                AutomationEvent::StateChanged(state) => {
                    self.state = state;
                    if state == AppState::Running || state == AppState::Stopped {
                        self.countdown_remaining = None;
                    }
                }
                AutomationEvent::StartingCountdown { remaining_s } => {
                    self.countdown_remaining = Some(remaining_s);
                }
                AutomationEvent::ScreenshotSaved { .. } => self.screenshot_count += 1,
                AutomationEvent::Error(msg) => self.status_message = format!("Error: {}", msg),
            }
        }
    }

    fn send_start(&mut self) {
        self.countdown_remaining = None;
        let _ = self.controller.send_command(AutomationCommand::Start {
            start_delay_s: self.start_delay_s,
        });
    }

    fn send_stop(&mut self) {
        let _ = self.controller.send_command(AutomationCommand::Stop);
    }

    fn toggle(&mut self) {
        if self.state.can_start() {
            self.send_start();
        } else if self.state.can_stop() {
            self.send_stop();
        }
    }

    pub fn send_inputs_config(&mut self) {
        let inputs: Vec<InputDef> = self
            .inputs
            .iter()
            .map(|r| InputDef {
                interval_ms: r.interval_ms,
                action: r.action,
            })
            .collect();
        let _ = self.controller.send_command(AutomationCommand::SetInputs { inputs });
    }

    pub fn send_screenshot_config(&mut self) {
        let _ = self
            .controller
            .send_command(AutomationCommand::SetScreenshotConfig {
                enabled: self.screenshot_enabled,
                interval_s: self.screenshot_interval_s,
                max_files: self.screenshot_max_files as usize,
            });
    }
}

impl eframe::App for AppUi {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ensure_bg_texture(ctx);

        ctx.style_mut(|s| {
            s.visuals.panel_fill = Color32::TRANSPARENT;
            s.visuals.window_fill = Color32::TRANSPARENT;
        });

        render_background(ctx, &self.bg_texture);

        let prev_state = self.state;
        self.poll_events();

        if self.state != AppState::Stopped && prev_state == AppState::Stopped {
            self.screenshot_count = 0;
        }

        if self.hotkey.matches(ctx) {
            self.toggle();
        }

        for action in self.controller.poll_hotkeys() {
            if matches!(action, HotkeyAction::Toggle) {
                self.toggle();
            }
        }

        render_header(ctx, self);
        render_nav(ctx, self);
        render_main(ctx, self);

        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

fn render_background(ctx: &egui::Context, texture: &Option<egui::TextureHandle>) {
    if let Some(tex) = texture {
        egui::Area::new("background".into())
            .order(egui::Order::Background)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.screen_rect();
                ui.image((tex.id(), egui::Vec2::new(screen.width(), screen.height())));
            });
    }
}

fn panel_frame() -> egui::Frame {
    egui::Frame {
        fill: Color32::from_rgba_premultiplied(24, 26, 31, 220),
        corner_radius: egui::CornerRadius::same(0),
        stroke: egui::Stroke::new(1.0_f32, Color32::from_rgba_premultiplied(48, 50, 58, 180)),
        inner_margin: egui::Margin::symmetric(12, 6),
        ..Default::default()
    }
}

fn render_header(ctx: &egui::Context, app: &mut AppUi) {
    egui::TopBottomPanel::top("header")
        .min_height(48.0)
        .frame(panel_frame())
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Siipe's 99 AFK Engine")
                            .size(18.0)
                            .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new("AFK input automation")
                            .size(11.0)
                            .color(TEXT_SECONDARY),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_badge(ui, app.state.label(), status_color(&app.state));

                    ui.add_space(SPACING_SM);

                    if app.state == AppState::Starting {
                        if let Some(remaining) = app.countdown_remaining {
                            let btn = egui::Button::new(
                                egui::RichText::new(format!("Starting in {}...", remaining))
                                    .size(13.0),
                            )
                            .min_size(egui::Vec2::new(150.0, 30.0));
                            ui.add_enabled(false, btn);
                        } else {
                            ui.add_enabled_ui(false, |ui| {
                                let _ = ui.add_sized([150.0, 30.0], egui::Button::new("..."));
                            });
                        }
                    } else if app.state.can_start() {
                        let btn = egui::Button::new(egui::RichText::new("Start").size(13.0))
                            .fill(ACCENT_PRIMARY.linear_multiply(0.2))
                            .min_size(egui::Vec2::new(120.0, 30.0));
                        if ui.add(btn).clicked() {
                            app.send_start();
                        }
                    } else if app.state.can_stop() {
                        let btn = egui::Button::new(egui::RichText::new("Stop").size(13.0))
                            .fill(ACCENT_DANGER.linear_multiply(0.2))
                            .min_size(egui::Vec2::new(100.0, 30.0));
                        if ui.add(btn).clicked() {
                            app.send_stop();
                        }
                    } else {
                        ui.add_enabled_ui(false, |ui| {
                            let _ = ui.add_sized([100.0, 30.0], egui::Button::new("..."));
                        });
                    }
                });
            });

            if app.state.is_active() {
                ui.add_space(SPACING_XS);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Running {} inputs", app.inputs.len()))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );

                    ui.add_space(SPACING_MD);

                    if app.screenshot_count > 0 {
                        ui.label(
                            egui::RichText::new(format!("Shots: {}", app.screenshot_count))
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    }

                    if !app.status_message.is_empty() {
                        ui.add_space(SPACING_MD);
                        ui.label(
                            egui::RichText::new(&app.status_message)
                                .size(11.0)
                                .color(ACCENT_DANGER),
                        );
                    }
                });
            }
        });
}

fn render_nav(ctx: &egui::Context, app: &mut AppUi) {
    egui::SidePanel::left("nav")
        .resizable(false)
        .min_width(NAV_WIDTH)
        .default_width(NAV_WIDTH)
        .frame(panel_frame())
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.add_space(SPACING_MD);

                for &page in &[Page::Inputs, Page::Settings] {
                    if ui
                        .selectable_label(app.selected_page == page, page.label())
                        .clicked()
                    {
                        app.selected_page = page;
                    }
                    ui.add_space(SPACING_XS);
                }
            });
        });
}

fn render_main(ctx: &egui::Context, app: &mut AppUi) {
    egui::CentralPanel::default()
        .frame(egui::Frame {
            fill: Color32::TRANSPARENT,
            inner_margin: egui::Margin::symmetric(12, 0),
            ..Default::default()
        })
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if app.state == AppState::Starting {
                    if let Some(remaining) = app.countdown_remaining {
                        ui.add_space(SPACING_LG);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{}", remaining))
                                    .font(egui::FontId::proportional(56.0))
                                    .color(ACCENT_WARNING),
                            );
                            ui.add_space(SPACING_SM);
                            ui.label(
                                egui::RichText::new("Move to game window...")
                                    .font(egui::FontId::proportional(12.0))
                                    .color(TEXT_MUTED),
                            );
                            ui.add_space(SPACING_MD);
                            if ui
                                .add_sized([120.0, 30.0], egui::Button::new("Cancel"))
                                .clicked()
                            {
                                app.send_stop();
                            }
                        });
                        ui.add_space(SPACING_LG);
                        return;
                    }
                    ui.add_space(SPACING_MD);
                    ui.vertical_centered(|ui| {
                        ui.spinner();
                        ui.add_space(SPACING_SM);
                        ui.label("Starting...");
                    });
                    return;
                }

                ui.add_space(SPACING_MD);

                match app.selected_page {
                    Page::Inputs => inputs::inputs_page(ui, app),
                    Page::Settings => settings::settings_page(ui, app),
                }

                ui.add_space(SPACING_LG);

                if !app.status_message.is_empty() {
                    ui.separator();
                    ui.add_space(SPACING_SM);
                    ui.colored_label(ACCENT_DANGER, &app.status_message);
                }
            });
        });
}
