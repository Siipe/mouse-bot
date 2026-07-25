#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
}

impl AppState {
    pub fn label(&self) -> &'static str {
        match self {
            AppState::Stopped => "Stopped",
            AppState::Starting => "Starting...",
            AppState::Running => "Running",
            AppState::Stopping => "Stopping...",
            AppState::Error => "Error",
        }
    }

    pub fn can_start(&self) -> bool {
        matches!(self, AppState::Stopped)
    }

    pub fn can_stop(&self) -> bool {
        matches!(self, AppState::Starting | AppState::Running)
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            AppState::Starting | AppState::Running | AppState::Stopping
        )
    }

    pub fn is_running(&self) -> bool {
        matches!(self, AppState::Running)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateCommand {
    Start,
    Stop,
    ClearError,
}

pub struct StateMachine {
    state: AppState,
    error_message: Option<String>,
}

impl StateMachine {
    pub fn new() -> Self {
        Self {
            state: AppState::Stopped,
            error_message: None,
        }
    }

    pub fn state(&self) -> AppState {
        self.state
    }

    pub fn error_message(&self) -> Option<&str> {
        self.error_message.as_deref()
    }

    pub fn transition(&mut self, command: StateCommand) -> Result<AppState, String> {
        let new_state = match (self.state, command) {
            (AppState::Stopped, StateCommand::Start) => AppState::Starting,
            (AppState::Starting, StateCommand::Stop) => AppState::Stopping,
            (AppState::Running, StateCommand::Stop) => AppState::Stopping,
            (AppState::Error, StateCommand::ClearError) => AppState::Stopped,
            _ => {
                return Err(format!(
                    "Invalid transition: from {:?} with {:?}",
                    self.state, command
                ));
            }
        };

        self.state = new_state;
        Ok(new_state)
    }

    pub fn set_started(&mut self) {
        if self.state == AppState::Starting {
            self.state = AppState::Running;
            self.error_message = None;
        }
    }

    pub fn set_stopped(&mut self) {
        if self.state == AppState::Stopping {
            self.state = AppState::Stopped;
            self.error_message = None;
        }
    }

    pub fn set_error(&mut self, message: String) {
        self.error_message = Some(message);
        self.state = AppState::Error;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_transitions() {
        let mut sm = StateMachine::new();
        assert_eq!(sm.state(), AppState::Stopped);

        sm.transition(StateCommand::Start).unwrap();
        assert_eq!(sm.state(), AppState::Starting);

        sm.set_started();
        assert_eq!(sm.state(), AppState::Running);

        sm.transition(StateCommand::Stop).unwrap();
        assert_eq!(sm.state(), AppState::Stopping);

        sm.set_stopped();
        assert_eq!(sm.state(), AppState::Stopped);
    }

    #[test]
    fn test_stop_from_starting() {
        let mut sm = StateMachine::new();
        sm.transition(StateCommand::Start).unwrap();
        assert_eq!(sm.state(), AppState::Starting);

        sm.transition(StateCommand::Stop).unwrap();
        assert_eq!(sm.state(), AppState::Stopping);

        sm.set_stopped();
        assert_eq!(sm.state(), AppState::Stopped);
    }

    #[test]
    fn test_invalid_transitions() {
        let mut sm = StateMachine::new();
        assert!(sm.transition(StateCommand::Stop).is_err());

        sm.transition(StateCommand::Start).unwrap();
        assert!(sm.transition(StateCommand::Start).is_err());
    }

    #[test]
    fn test_error_state() {
        let mut sm = StateMachine::new();
        sm.set_error("test error".to_string());
        assert_eq!(sm.state(), AppState::Error);
        assert_eq!(sm.error_message(), Some("test error"));

        sm.transition(StateCommand::ClearError).unwrap();
        assert_eq!(sm.state(), AppState::Stopped);
    }
}
