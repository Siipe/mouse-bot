# Product Requirements Document

## Project: Siipe's 99 AFK Engine

**Status:** v2 — MVP Complete
**Target platform:** Windows (Linux supported)
**Implementation language:** Rust
**UI framework:** `eframe` / `egui`

---

## 1. Product Summary

A native desktop utility that keeps a game session active by:
- Firing configurable timed inputs (key presses, mouse clicks) at custom intervals
- Saving periodic screenshots for activity logging

One global hotkey toggles everything on/off. Configurable delay before start.

---

## 2. Primary Goal

Prevent AFK timeouts in-game by simulating periodic user activity.

Supported features:

* Configurable list of timed inputs — each with its own interval and action type
* Action types: Jump (Space), Left Click, W, A, S, D
* Periodic PNG screenshots (rolling buffer, configurable max files, default 5000)
* Global start/stop toggle hotkey (configurable, Shift+F1 default)
* Configurable countdown before start
* Transparent UI panels with custom background wallpaper

---

## 3. Non-Goals

* No cursor movement or bezier paths
* No food/health bar detection
* No recording, replay, or macros
* No process injection or memory reading
* No network communication, telemetry, or data collection
* No anti-cheat bypass or computer vision ML
* No automatic startup with Windows
* No profiles or persistent configuration

---

## 4. UI Layout

Two tabs via left sidebar navigation:

- **Inputs** — scrollable list of timed actions. Each row: interval (ms) + action dropdown + Delete button. "+ Add Input" button.
- **Settings** — global hotkey (Ctrl/Alt/Shift + F1–F12), start delay (0–15s), screenshots (enable/interval/max files)

Header shows title, status badge, Start/Stop button, and live info:
- Running input count, screenshot count
- Error messages

Center panel shows a large countdown number during the start delay.

---

## 5. Input Scheduling

Each input has:
- `interval_ms` — time between fires (100ms–1 hour)
- `action` — one of: Jump (Space), Left Click, W, A, S, D
- Internal `last_fired` timestamp

Worker ticks at ~60Hz. For each input where `elapsed >= interval`, the action fires:
- Keys: press for 50ms via `SendInput` with hardware scan codes (Windows) or X11 (Linux)
- Left Click: mouse down for 50ms via `SendInput`

Multiple inputs can fire in the same tick if intervals align.

Default: one input — Jump every 60000ms (1 minute).

---

## 6. Screenshots

PNG screenshots saved to `./screenshots/` via the `image` crate. Rolling buffer of configurable maximum files (default 5000). Active when Running.

---

## 7. Global Hotkey

Single configurable hotkey toggles everything. Works globally via `RegisterHotKey` (Windows) or X11 key grab (Linux). Configurable modifiers (Ctrl/Alt/Shift) plus function key (F1–F12).

Default: **Shift + F1**

---

## 8. Application States

```
Stopped → Starting → Running
Running → Stopping → Stopped
```

- **Stopped** — idle, no input generation
- **Starting** — countdown in progress
- **Running** — inputs and screenshots active
- **Stopping** — cleaning up
- **Error** — recoverable error, can clear to Stopped

Input generation only in **Running** state.

---

## 9. Technical Architecture

### Stack

* Language: Rust
* GUI: `eframe` / `egui` 0.31
* Windows input: `windows` crate (SendInput, BitBlt, GetDIBits)
* Linux input: `x11rb` (get_image)
* Image encoding: `image` crate (PNG screenshots)

### Modules

```
src/
├── main.rs                     — entry point, eframe window
├── lib.rs                      — library root
├── app/
│   ├── mod.rs
│   ├── state.rs                — state machine
│   └── ui/
│       ├── mod.rs              — AppUi struct, eframe::App, layout
│       ├── components.rs       — theme, reusable widgets
│       ├── inputs.rs           — input schedule page
│       └── settings.rs         — settings page, hotkey config
├── automation/
│   ├── mod.rs
│   ├── controller.rs           — worker thread, commands/events
│   ├── inputs.rs               — ActionType enum, InputAction struct
│   └── screenshots.rs          — ScreenshotLogger (PNG + rolling buffer)
└── platform/
    ├── mod.rs                  — InputBackend / WindowBackend traits, Point, Rect
    ├── hotkeys.rs              — global hotkey listener (RegisterHotKey / X11)
    ├── win32.rs                — Windows backend
    ├── linux.rs                — Linux backend
    ├── mock.rs                 — test backend
    └── windows.rs              — stub for unsupported platforms
```

### Thread Model

* **Main thread**: egui event loop + hotkey polling
* **Worker thread**: input scheduling, screenshots
* **Hotkey listener thread**: global OS-level hotkey message pump (Windows only)
* **Communication**: `mpsc` channels — commands → worker, events → UI, hotkey actions → eframe loop

### Traits

```rust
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
```

---

## 10. Acceptance Criteria

1. ✅ Launches as a native executable (no console on Windows)
2. ✅ Configurable timed input list with add/remove
3. ✅ Action types: Jump, Left Click, W, A, S, D
4. ✅ Single Start/Stop button and global hotkey
5. ✅ Global hotkey works while window is unfocused
6. ✅ Countdown timer before input starts
7. ✅ Screenshots saved on interval, configurable rolling buffer (default 5000)
8. ✅ No network requests, no data collection
9. ✅ No profiles, recording, or complex modes
10. ✅ Translucent panels with custom background wallpaper
11. ✅ Fixed-size window, no maximize
