use crate::app::state::{AppState, StateCommand, StateMachine};
use crate::automation::inputs::{ActionType, InputAction};
use crate::automation::screenshots::ScreenshotLogger;
use crate::platform::hotkeys::{GlobalHotkeyConfig, HotkeyAction};
use crate::platform::{InputBackend, MouseButton, Rect, WindowBackend};
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct InputDef {
    pub interval_ms: u64,
    pub action: ActionType,
}

#[derive(Debug, Clone)]
pub enum AutomationCommand {
    Start {
        start_delay_s: u64,
    },
    Stop,
    SetInputs {
        inputs: Vec<InputDef>,
    },
    SetScreenshotConfig {
        enabled: bool,
        interval_s: u64,
        max_files: usize,
    },
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum AutomationEvent {
    StateChanged(AppState),
    StartingCountdown { remaining_s: u64 },
    ScreenshotSaved { path: String },
    Error(String),
}

pub struct AutomationController {
    command_tx: mpsc::Sender<AutomationCommand>,
    event_rx: mpsc::Receiver<AutomationEvent>,
    hotkey_rx: mpsc::Receiver<HotkeyAction>,
    state: Arc<Mutex<AppState>>,
}

impl AutomationController {
    pub fn new(
        backend: Box<dyn InputBackend + 'static>,
        window_backend: Box<dyn WindowBackend + 'static>,
        hotkey: GlobalHotkeyConfig,
    ) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (evt_tx, evt_rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(AppState::Stopped));
        let state_clone = state.clone();

        let hotkey_rx = crate::platform::hotkeys::start_global_hotkey_listener(hotkey);

        thread::spawn(move || {
            run_worker(cmd_rx, evt_tx, state_clone, backend, window_backend);
        });

        Self {
            command_tx: cmd_tx,
            event_rx: evt_rx,
            hotkey_rx,
            state,
        }
    }

    pub fn state(&self) -> AppState {
        *self.state.lock().unwrap()
    }

    pub fn send_command(&self, cmd: AutomationCommand) -> Result<(), String> {
        self.command_tx
            .send(cmd)
            .map_err(|e| format!("send failed: {}", e))
    }

    pub fn poll_events(&self) -> Vec<AutomationEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.event_rx.try_recv() {
            if let AutomationEvent::StateChanged(s) = &event {
                *self.state.lock().unwrap() = *s;
            }
            events.push(event);
        }
        events
    }

    pub fn poll_hotkeys(&self) -> Vec<HotkeyAction> {
        let mut actions = Vec::new();
        while let Ok(action) = self.hotkey_rx.try_recv() {
            actions.push(action);
        }
        actions
    }
}

struct Worker {
    state_machine: StateMachine,
    inputs: Vec<InputAction>,
    screenshot_logger: ScreenshotLogger,
    backend: Box<dyn InputBackend + 'static>,
    command_rx: mpsc::Receiver<AutomationCommand>,
    event_tx: mpsc::Sender<AutomationEvent>,
    start_delay_s: u64,
    countdown_until: Option<Instant>,
    countdown_last_sent: u64,
}

fn run_worker(
    cmd_rx: mpsc::Receiver<AutomationCommand>,
    evt_tx: mpsc::Sender<AutomationEvent>,
    _state: Arc<Mutex<AppState>>,
    backend: Box<dyn InputBackend + 'static>,
    window_backend: Box<dyn WindowBackend + 'static>,
) {
    let bounds = window_backend
        .primary_monitor_bounds()
        .unwrap_or_else(|_| Rect::new(0.0, 0.0, 1920.0, 1080.0));

    let screenshot_dir = PathBuf::from("screenshots");

    let mut worker = Worker {
        state_machine: StateMachine::new(),
        inputs: vec![InputAction::new(60000, ActionType::Jump)],
        screenshot_logger: ScreenshotLogger::new(
            true,
            10,
            5000,
            screenshot_dir,
            bounds.width() as u32,
            bounds.height() as u32,
        ),
        backend,
        command_rx: cmd_rx,
        event_tx: evt_tx,
        start_delay_s: 5,
        countdown_until: None,
        countdown_last_sent: 0,
    };

    let tick_interval = Duration::from_millis(16);
    let mut last_tick = Instant::now();

    loop {
        while let Ok(cmd) = worker.command_rx.try_recv() {
            match cmd {
                AutomationCommand::Shutdown => return,
                _ => {
                    if let Err(e) = worker.handle_command(cmd) {
                        let _ = worker.event_tx.send(AutomationEvent::Error(e));
                    }
                }
            }
        }

        if worker.state_machine.state() == AppState::Running {
            worker.tick_inputs();
        }

        if worker.state_machine.state() == AppState::Starting {
            worker.tick_countdown();
        }

        if worker.state_machine.state() == AppState::Running {
            worker.tick_screenshots();
        }

        let elapsed = last_tick.elapsed();
        if elapsed < tick_interval {
            thread::sleep(tick_interval - elapsed);
        }
        last_tick = Instant::now();
    }
}

impl Worker {
    fn handle_command(&mut self, cmd: AutomationCommand) -> Result<(), String> {
        match cmd {
            AutomationCommand::Start { start_delay_s } => {
                self.state_machine.transition(StateCommand::Start)?;
                self.start_delay_s = start_delay_s;

                let _ = self
                    .event_tx
                    .send(AutomationEvent::StateChanged(AppState::Starting));

                if start_delay_s > 0 {
                    self.countdown_until =
                        Some(Instant::now() + Duration::from_secs(start_delay_s));
                    self.countdown_last_sent = start_delay_s + 1;
                } else {
                    self.start_running();
                }
            }
            AutomationCommand::Stop => {
                self.countdown_until = None;
                self.state_machine.transition(StateCommand::Stop)?;
                self.state_machine.set_stopped();
                let _ = self
                    .event_tx
                    .send(AutomationEvent::StateChanged(AppState::Stopped));
            }
            AutomationCommand::SetInputs { inputs } => {
                self.inputs = inputs
                    .into_iter()
                    .map(|d| InputAction::new(d.interval_ms, d.action))
                    .collect();
            }
            AutomationCommand::SetScreenshotConfig {
                enabled,
                interval_s,
                max_files,
            } => {
                self.screenshot_logger
                    .set_config(enabled, interval_s, max_files);
            }
            AutomationCommand::Shutdown => {}
        }
        Ok(())
    }

    fn tick_inputs(&mut self) {
        let now = Instant::now();
        let mut to_fire: Vec<ActionType> = Vec::new();
        for input in &mut self.inputs {
            let elapsed_ms = input.last_fired.elapsed().as_millis() as u64;
            if elapsed_ms >= input.interval_ms {
                to_fire.push(input.action);
                input.last_fired = now;
            }
        }
        for action in to_fire {
            self.fire_action(action);
        }
    }

    fn fire_action(&self, action: ActionType) {
        match action {
            ActionType::Jump => {
                let _ = self.backend.key_down(crate::platform::KeyCode::Space);
                thread::sleep(Duration::from_millis(50));
                let _ = self.backend.key_up(crate::platform::KeyCode::Space);
            }
            ActionType::LeftClick => {
                let _ = self.backend.mouse_down(MouseButton::Left);
                thread::sleep(Duration::from_millis(50));
                let _ = self.backend.mouse_up(MouseButton::Left);
            }
            ActionType::KeyW
            | ActionType::KeyA
            | ActionType::KeyS
            | ActionType::KeyD => {
                if let Some(kc) = action.key_code() {
                    let _ = self.backend.key_down(kc);
                    thread::sleep(Duration::from_millis(50));
                    let _ = self.backend.key_up(kc);
                }
            }
        }
    }

    fn start_running(&mut self) {
        self.state_machine.set_started();
        let _ = self
            .event_tx
            .send(AutomationEvent::StateChanged(AppState::Running));
    }

    fn tick_countdown(&mut self) {
        if let Some(until) = self.countdown_until {
            let now = Instant::now();
            if now >= until {
                self.countdown_until = None;
                self.start_running();
                return;
            }
            let secs = (until - now).as_secs_f64().ceil() as u64;
            if secs != self.countdown_last_sent {
                self.countdown_last_sent = secs;
                let _ = self.event_tx.send(AutomationEvent::StartingCountdown { remaining_s: secs });
            }
        }
    }

    fn tick_screenshots(&mut self) {
        match self.screenshot_logger.tick(&*self.backend) {
            Ok(Some(path)) => {
                let _ = self.event_tx.send(AutomationEvent::ScreenshotSaved {
                    path: path.to_string_lossy().to_string(),
                });
            }
            Err(e) => {
                let _ = self.event_tx.send(AutomationEvent::Error(e));
            }
            _ => {}
        }
    }
}
