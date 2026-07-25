pub mod hotkeys;
pub mod mock;
#[cfg(windows)]
mod win32;
#[cfg(windows)]
pub use win32::WindowsBackend;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::LinuxBackend;
#[cfg(not(any(windows, target_os = "linux")))]
mod windows;
#[cfg(not(any(windows, target_os = "linux")))]
pub use windows::WindowsBackend;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Rect {
    pub fn new(left: f64, top: f64, right: f64, bottom: f64) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(&self) -> f64 {
        self.right - self.left
    }

    pub fn height(&self) -> f64 {
        self.bottom - self.top
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    Space,
    W,
    A,
    S,
    D,
}

pub trait InputBackend: Send + Sync {
    fn mouse_down(&self, button: MouseButton) -> Result<(), String>;
    fn mouse_up(&self, button: MouseButton) -> Result<(), String>;
    fn key_down(&self, key: KeyCode) -> Result<(), String>;
    fn key_up(&self, key: KeyCode) -> Result<(), String>;
    fn capture_full_screen(&self) -> Result<Vec<u8>, String>;
}

pub trait WindowBackend: Send + Sync {
    fn primary_monitor_bounds(&self) -> Result<Rect, String>;
}
