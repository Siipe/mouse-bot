#![cfg_attr(windows, windows_subsystem = "windows")]

use siipe_99_afk_engine::app::ui::AppUi;
use siipe_99_afk_engine::automation::controller::AutomationController;
use siipe_99_afk_engine::platform::hotkeys::GlobalHotkeyConfig;
#[cfg(windows)]
use siipe_99_afk_engine::platform::WindowsBackend;
#[cfg(windows)]
type Backend = WindowsBackend;
#[cfg(target_os = "linux")]
use siipe_99_afk_engine::platform::LinuxBackend;
#[cfg(target_os = "linux")]
type Backend = LinuxBackend;
#[cfg(not(any(windows, target_os = "linux")))]
use siipe_99_afk_engine::platform::mock::MockBackend;
#[cfg(not(any(windows, target_os = "linux")))]
type Backend = MockBackend;

fn main() -> eframe::Result {
    let backend: Box<dyn siipe_99_afk_engine::platform::InputBackend> = Box::new(Backend::new());
    let window_backend: Box<dyn siipe_99_afk_engine::platform::WindowBackend> = Box::new(Backend::new());

    let hotkey = GlobalHotkeyConfig::from_modifiers_key(false, false, true, 0x70); // Shift+F1
    let controller = AutomationController::new(backend, window_backend, hotkey);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([740.0, 620.0])
            .with_resizable(false)
            .with_maximized(false)
            .with_maximize_button(false),
        ..Default::default()
    };

    eframe::run_native(
        "Siipe's 99 AFK Engine",
        options,
        Box::new(move |_cc| Ok(Box::new(AppUi::new(controller)))),
    )
}
