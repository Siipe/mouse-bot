use crate::platform::KeyCode;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionType {
    Jump,
    LeftClick,
    KeyW,
    KeyA,
    KeyS,
    KeyD,
}

impl ActionType {
    pub fn label(&self) -> &'static str {
        match self {
            ActionType::Jump => "Jump (Space)",
            ActionType::LeftClick => "Left Click",
            ActionType::KeyW => "Key W",
            ActionType::KeyA => "Key A",
            ActionType::KeyS => "Key S",
            ActionType::KeyD => "Key D",
        }
    }

    pub fn key_code(&self) -> Option<KeyCode> {
        match self {
            ActionType::Jump => Some(KeyCode::Space),
            ActionType::LeftClick => None,
            ActionType::KeyW => Some(KeyCode::W),
            ActionType::KeyA => Some(KeyCode::A),
            ActionType::KeyS => Some(KeyCode::S),
            ActionType::KeyD => Some(KeyCode::D),
        }
    }
}

pub const ALL_ACTIONS: &[ActionType] = &[
    ActionType::Jump,
    ActionType::LeftClick,
    ActionType::KeyW,
    ActionType::KeyA,
    ActionType::KeyS,
    ActionType::KeyD,
];

#[derive(Debug, Clone)]
pub struct InputAction {
    pub interval_ms: u64,
    pub action: ActionType,
    pub last_fired: Instant,
}

impl InputAction {
    pub fn new(interval_ms: u64, action: ActionType) -> Self {
        Self {
            interval_ms,
            action,
            last_fired: Instant::now(),
        }
    }
}
