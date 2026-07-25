use crate::platform::{InputBackend, KeyCode, MouseButton, Rect, WindowBackend};
use std::sync::Mutex;
use x11rb::connection::Connection;
use x11rb::protocol::xproto;
use x11rb::rust_connection::RustConnection;

pub struct LinuxBackend {
    conn: Mutex<RustConnection>,
    screen_num: usize,
}

impl LinuxBackend {
    pub fn new() -> Self {
        let (conn, screen_num) = RustConnection::connect(None)
            .expect("Failed to connect to X11 server. Is DISPLAY set?");
        Self {
            conn: Mutex::new(conn),
            screen_num,
        }
    }
}

impl InputBackend for LinuxBackend {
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
        let bounds = self.primary_monitor_bounds()?;
        let conn = self.conn.lock().unwrap();
        let w = bounds.width() as u16;
        let h = bounds.height() as u16;
        let reply = xproto::get_image(
            &*conn,
            xproto::ImageFormat::Z_PIXMAP,
            conn.setup().roots[self.screen_num].root,
            0,
            0,
            w,
            h,
            u32::MAX,
        )
        .map_err(|e| format!("get_image: {}", e))?
        .reply()
        .map_err(|e| format!("get_image reply: {}", e))?;

        let data = reply.data;
        let bits_per_pixel = reply.depth;
        let bytes_per_pixel = (bits_per_pixel / 8) as usize;
        let row_padding = (4 - (w as usize * bytes_per_pixel) % 4) % 4;
        let expected_row_size = w as usize * bytes_per_pixel + row_padding;

        let mut rgb = Vec::with_capacity((w as usize * h as usize * 3) as usize);
        for row in 0..h as usize {
            let row_start = row * expected_row_size;
            for col in 0..w as usize {
                let pixel_start = row_start + col * bytes_per_pixel;
                if pixel_start + bytes_per_pixel > data.len() {
                    break;
                }
                if bytes_per_pixel == 4 {
                    rgb.push(data[pixel_start + 2]);
                    rgb.push(data[pixel_start + 1]);
                    rgb.push(data[pixel_start]);
                } else if bytes_per_pixel == 3 {
                    rgb.push(data[pixel_start + 2]);
                    rgb.push(data[pixel_start + 1]);
                    rgb.push(data[pixel_start]);
                } else if bytes_per_pixel == 2 {
                    let pixel = u16::from_ne_bytes([data[pixel_start], data[pixel_start + 1]]);
                    let r = ((pixel >> 11) & 0x1F) as u8 * 8;
                    let g = ((pixel >> 5) & 0x3F) as u8 * 4;
                    let b = (pixel & 0x1F) as u8 * 8;
                    rgb.push(r);
                    rgb.push(g);
                    rgb.push(b);
                }
            }
        }

        Ok(rgb)
    }
}

impl WindowBackend for LinuxBackend {
    fn primary_monitor_bounds(&self) -> Result<Rect, String> {
        let conn = self.conn.lock().unwrap();
        let screen = &conn.setup().roots[self.screen_num];
        Ok(Rect::new(
            0.0,
            0.0,
            screen.width_in_pixels as f64,
            screen.height_in_pixels as f64,
        ))
    }
}
