use crate::platform::{InputBackend, KeyCode, MouseButton, Rect, WindowBackend};
use std::mem;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HDC, SRCCOPY,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_SCANCODE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSE_EVENT_FLAGS,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

pub struct WindowsBackend;

impl WindowsBackend {
    pub fn new() -> Self {
        Self
    }
}

impl InputBackend for WindowsBackend {
    fn mouse_down(&self, _button: MouseButton) -> Result<(), String> {
        send_mouse_button(MOUSEEVENTF_LEFTDOWN)
    }

    fn mouse_up(&self, _button: MouseButton) -> Result<(), String> {
        send_mouse_button(MOUSEEVENTF_LEFTUP)
    }

    fn key_down(&self, key: KeyCode) -> Result<(), String> {
        send_key(key_to_scan(key), false)
    }

    fn key_up(&self, key: KeyCode) -> Result<(), String> {
        send_key(key_to_scan(key), true)
    }

    fn capture_full_screen(&self) -> Result<Vec<u8>, String> {
        unsafe {
            let width = GetSystemMetrics(SM_CXSCREEN);
            let height = GetSystemMetrics(SM_CYSCREEN);
            capture_screen_rect(0, 0, width, height)
        }
    }
}

fn capture_screen_rect(x: i32, y: i32, width: i32, height: i32) -> Result<Vec<u8>, String> {
    if width <= 0 || height <= 0 {
        return Err("Invalid capture dimensions".to_string());
    }
    unsafe {
        let hdc_screen: HDC = GetDC(HWND(std::ptr::null_mut()));
        if hdc_screen.is_invalid() {
            return Err("GetDC failed".to_string());
        }

        let hdc_mem = CreateCompatibleDC(hdc_screen);
        if hdc_mem.is_invalid() {
            let _ = ReleaseDC(HWND(std::ptr::null_mut()), hdc_screen);
            return Err("CreateCompatibleDC failed".to_string());
        }

        let hbitmap = CreateCompatibleBitmap(hdc_screen, width, height);
        if hbitmap.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(HWND(std::ptr::null_mut()), hdc_screen);
            return Err("CreateCompatibleBitmap failed".to_string());
        }

        let old_obj = SelectObject(hdc_mem, hbitmap);
        let result = BitBlt(hdc_mem, 0, 0, width, height, hdc_screen, x, y, SRCCOPY);

        if result.is_err() {
            let _ = SelectObject(hdc_mem, old_obj);
            let _ = DeleteObject(hbitmap);
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(HWND(std::ptr::null_mut()), hdc_screen);
            return Err("BitBlt failed".to_string());
        }

        let row_size = ((width * 24 + 31) / 32) * 4;
        let data_size = (row_size * height) as usize;
        let mut pixels = vec![0u8; data_size];

        let bi_header = BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 24,
            biCompression: 0,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };

        let mut bi = BITMAPINFO {
            bmiHeader: bi_header,
            bmiColors: [windows::Win32::Graphics::Gdi::RGBQUAD {
                rgbBlue: 0,
                rgbGreen: 0,
                rgbRed: 0,
                rgbReserved: 0,
            }],
        };

        let lines = GetDIBits(
            hdc_mem,
            hbitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bi as *mut BITMAPINFO,
            DIB_RGB_COLORS,
        );

        let _ = SelectObject(hdc_mem, old_obj);
        let _ = DeleteObject(hbitmap);
        let _ = DeleteDC(hdc_mem);
        let _ = ReleaseDC(HWND(std::ptr::null_mut()), hdc_screen);

        if lines == 0 {
            return Err("GetDIBits failed".to_string());
        }

        let mut rgb = Vec::with_capacity((width * height * 3) as usize);
        for row in 0..height as usize {
            let row_start = row * row_size as usize;
            for col in 0..width as usize {
                let idx = row_start + col * 3;
                rgb.push(pixels[idx + 2]);
                rgb.push(pixels[idx + 1]);
                rgb.push(pixels[idx]);
            }
        }

        Ok(rgb)
    }
}

fn send_mouse_button(dw_flags: MOUSE_EVENT_FLAGS) -> Result<(), String> {
    let mut input: INPUT = unsafe { std::mem::zeroed() };
    input.r#type = INPUT_MOUSE;
    unsafe {
        input.Anonymous.mi = windows::Win32::UI::Input::KeyboardAndMouse::MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: 0,
            dwFlags: dw_flags,
            time: 0,
            dwExtraInfo: 0,
        };
        SendInput(&[input], mem::size_of::<INPUT>() as i32);
    }
    Ok(())
}

fn key_to_scan(key: KeyCode) -> u16 {
    match key {
        KeyCode::Space => 0x39,
        KeyCode::W => 0x11,
        KeyCode::A => 0x1E,
        KeyCode::S => 0x1F,
        KeyCode::D => 0x20,
    }
}

fn send_key(scan: u16, key_up: bool) -> Result<(), String> {
    let mut dw_flags = KEYEVENTF_SCANCODE;
    if key_up {
        dw_flags |= KEYEVENTF_KEYUP;
    }
    let mut input: INPUT = unsafe { std::mem::zeroed() };
    input.r#type = INPUT_KEYBOARD;
    unsafe {
        input.Anonymous.ki = KEYBDINPUT {
            wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(0),
            wScan: scan,
            dwFlags: dw_flags,
            time: 0,
            dwExtraInfo: 0,
        };
        SendInput(&[input], mem::size_of::<INPUT>() as i32);
    }
    Ok(())
}

impl WindowBackend for WindowsBackend {
    fn primary_monitor_bounds(&self) -> Result<Rect, String> {
        unsafe {
            let width = GetSystemMetrics(SM_CXSCREEN) as f64;
            let height = GetSystemMetrics(SM_CYSCREEN) as f64;
            Ok(Rect::new(0.0, 0.0, width, height))
        }
    }
}
