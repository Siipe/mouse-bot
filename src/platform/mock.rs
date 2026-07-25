use crate::platform::{InputBackend, KeyCode, MouseButton, Rect, WindowBackend};

pub struct MockBackend {
    bounds: Rect,
}

impl MockBackend {
    pub fn new() -> Self {
        Self {
            bounds: Rect::new(0.0, 0.0, 1920.0, 1080.0),
        }
    }
}

impl InputBackend for MockBackend {
    fn mouse_down(&self, _button: MouseButton) -> Result<(), String> {
        Ok(())
    }
    fn mouse_up(&self, _button: MouseButton) -> Result<(), String> {
        Ok(())
    }
    fn key_down(&self, _key: KeyCode) -> Result<(), String> {
        Ok(())
    }
    fn key_up(&self, _key: KeyCode) -> Result<(), String> {
        Ok(())
    }
    fn capture_full_screen(&self) -> Result<Vec<u8>, String> {
        let w = self.bounds.width() as usize;
        let h = self.bounds.height() as usize;
        Ok(vec![128u8; w * h * 3])
    }
}

impl WindowBackend for MockBackend {
    fn primary_monitor_bounds(&self) -> Result<Rect, String> {
        Ok(self.bounds)
    }
}
