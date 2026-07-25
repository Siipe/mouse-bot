use crate::platform::{InputBackend, KeyCode, MouseButton, Rect, WindowBackend};

pub struct WindowsBackend;

impl WindowsBackend {
    pub fn new() -> Self {
        Self
    }
}

fn err() -> String {
    "Windows backend not available on this platform".to_string()
}

impl InputBackend for WindowsBackend {
    fn mouse_down(&self, _button: MouseButton) -> Result<(), String> {
        Err(err())
    }
    fn mouse_up(&self, _button: MouseButton) -> Result<(), String> {
        Err(err())
    }
    fn key_down(&self, _key: KeyCode) -> Result<(), String> {
        Err(err())
    }
    fn key_up(&self, _key: KeyCode) -> Result<(), String> {
        Err(err())
    }
    fn capture_full_screen(&self) -> Result<Vec<u8>, String> {
        Err(err())
    }
}

impl WindowBackend for WindowsBackend {
    fn primary_monitor_bounds(&self) -> Result<Rect, String> {
        Err(err())
    }
}
