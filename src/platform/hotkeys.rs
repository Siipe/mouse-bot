use std::sync::mpsc;

pub enum HotkeyAction {
    Toggle,
}

#[derive(Clone)]
pub struct GlobalHotkeyConfig {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key_code: u32,
}

impl GlobalHotkeyConfig {
    pub fn from_modifiers_key(ctrl: bool, alt: bool, shift: bool, key_code: u32) -> Self {
        Self {
            ctrl,
            alt,
            shift,
            key_code,
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::GlobalHotkeyConfig;
    use std::sync::mpsc;
    use std::thread;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL,
        MOD_NOREPEAT, MOD_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetWindowLongPtrW,
        PostQuitMessage, RegisterClassW, SetWindowLongPtrW, GWLP_USERDATA, HWND_MESSAGE, MSG,
        WM_CREATE, WM_DESTROY, WM_HOTKEY, WNDCLASSW,
    };

    const TOGGLE_HOTKEY_ID: i32 = 1;

    struct HotkeyState {
        tx: mpsc::Sender<super::HotkeyAction>,
        registered: bool,
        config: GlobalHotkeyConfig,
    }

    pub fn start_listener(config: GlobalHotkeyConfig, tx: mpsc::Sender<super::HotkeyAction>) {
        thread::spawn(move || {
            let hinstance = unsafe {
                windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default()
            };

            let class_name = windows::core::w!("SiipeAFKHK");

            let wc = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                ..Default::default()
            };

            if unsafe { RegisterClassW(&wc) } == 0 {
                return;
            }

            let state = Box::new(HotkeyState {
                tx,
                registered: false,
                config,
            });

            let _hwnd = match unsafe {
                CreateWindowExW(
                    Default::default(),
                    class_name,
                    windows::core::w!(""),
                    Default::default(),
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    None,
                    hinstance,
                    Some(Box::into_raw(state) as *mut _),
                )
            } {
                Ok(h) => h,
                Err(_) => return,
            };

            let mut msg = MSG::default();
            loop {
                let result = unsafe { GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0) };
                if result.0 <= 0 {
                    break;
                }
                unsafe {
                    DispatchMessageW(&msg);
                }
            }
        });
    }

    fn apply_modifiers(config: &GlobalHotkeyConfig) -> HOT_KEY_MODIFIERS {
        let mut m = MOD_NOREPEAT;
        if config.ctrl {
            m |= MOD_CONTROL;
        }
        if config.alt {
            m |= MOD_ALT;
        }
        if config.shift {
            m |= MOD_SHIFT;
        }
        m
    }

    unsafe extern "system" fn wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_CREATE {
            let create_struct =
                &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
            let state_ptr = create_struct.lpCreateParams as *mut HotkeyState;
            if !state_ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

                let state = &mut *state_ptr;
                let mods = apply_modifiers(&state.config);
                let _ = RegisterHotKey(hwnd, TOGGLE_HOTKEY_ID, mods, state.config.key_code);
                state.registered = true;
            }
            return LRESULT(0);
        }

        if msg == WM_HOTKEY {
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeyState;
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                let _ = state.tx.send(super::HotkeyAction::Toggle);
            }
            return LRESULT(0);
        }

        if msg == WM_DESTROY {
            let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HotkeyState;
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                if state.registered {
                    let _ = UnregisterHotKey(hwnd, TOGGLE_HOTKEY_ID);
                }
                drop(Box::from_raw(state_ptr));
            }
            PostQuitMessage(0);
            return LRESULT(0);
        }

        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::GlobalHotkeyConfig;
    use std::sync::mpsc;
    use std::thread;

    pub fn start_listener(_config: GlobalHotkeyConfig, _tx: mpsc::Sender<super::HotkeyAction>) {
        thread::spawn(move || {
            thread::park();
        });
    }
}

pub fn start_global_hotkey_listener(config: GlobalHotkeyConfig) -> mpsc::Receiver<HotkeyAction> {
    let (tx, rx) = mpsc::channel();
    platform::start_listener(config, tx);
    rx
}