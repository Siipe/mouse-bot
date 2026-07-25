# Siipe's 99 AFK Engine

A native desktop utility that prevents AFK timeouts by firing configurable timed inputs — key presses and mouse clicks — at custom intervals. Saves periodic screenshots while active.

## Features

- **Timed inputs** — configurable list of actions (Jump, Left Click, WASD keys), each with its own interval
- **Global hotkey** — single configurable shortcut (Shift+F1 default) starts/stops everything, works globally
- **Screenshots** — periodic PNG screenshots saved to `./screenshots/` with configurable rolling buffer (default 5000)
- **Countdown timer** — configurable delay before inputs start, so you can Alt+Tab to the game
- **Background wallpaper** — custom `assets/wallpaper.jpg` with translucent UI panels

## Requirements

- [Rust](https://rustup.rs) (1.80+)

### Ubuntu / Debian packages

```bash
sudo apt install libx11-dev libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libgtk-3-dev pkg-config
```

### Windows cross-compile (from Ubuntu)

```bash
sudo apt install mingw-w64
rustup target add x86_64-pc-windows-gnu
```

## Build

Linux native:
```bash
cargo build --release
```

Windows (cross-compile from Linux):
```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Binary at `target/release/siipe-99-afk-engine` (Linux) or `target/x86_64-pc-windows-gnu/release/siipe-99-afk-engine.exe` (Windows).

## Hotkey

| Default     | Action     |
| ----------- | ---------- |
| Shift + F1  | Toggle all |

Hotkey is configurable in the Settings tab. Works globally — no need to focus the window.

## How it works

1. In the **Inputs** tab, configure your timed actions — add intervals and choose actions (Jump, Left Click, WASD)
2. In **Settings**, set the hotkey, start delay, and screenshot options
3. Press **Start** — countdown begins, then inputs fire on schedule
4. Screenshots are saved to `./screenshots/` while running

## Tests

```bash
cargo test
```
