#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalScope {
    RuntimeTaskLog,
    RuntimeConversation,
    WorkspaceFileChange,
    CliCommandResult,
    AgentOutcome,
    ActiveWindowTitle,
    ScreenUnderstanding,
    BrowserHistory,
    Clipboard,
    Calendar,
    Messages,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSignal {
    pub scope: SignalScope,
    pub summary: String,
}

impl UserSignal {
    pub fn new(scope: SignalScope, summary: impl Into<String>) -> Self {
        Self {
            scope,
            summary: summary.into(),
        }
    }

    pub fn enabled_by_default(&self) -> bool {
        matches!(
            self.scope,
            SignalScope::RuntimeTaskLog
                | SignalScope::RuntimeConversation
                | SignalScope::WorkspaceFileChange
                | SignalScope::CliCommandResult
                | SignalScope::AgentOutcome
        )
    }
}
