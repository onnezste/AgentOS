use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpgradeManifest {
    pub from_version: String,
    pub to_version: String,
    pub binary_path: String,
    pub rollback_version: String,
    pub requires_user_approval: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeHealth {
    Healthy,
    Unhealthy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryDecision {
    PromoteCandidate,
    RollbackToPrevious,
}

impl UpgradeManifest {
    pub fn new(
        from_version: impl Into<String>,
        to_version: impl Into<String>,
        binary_path: impl Into<String>,
    ) -> Self {
        let from_version = from_version.into();
        Self {
            rollback_version: from_version.clone(),
            from_version,
            to_version: to_version.into(),
            binary_path: binary_path.into(),
            requires_user_approval: true,
        }
    }

    pub fn decide_after_health(&self, health: UpgradeHealth) -> RecoveryDecision {
        match health {
            UpgradeHealth::Healthy => RecoveryDecision::PromoteCandidate,
            UpgradeHealth::Unhealthy => RecoveryDecision::RollbackToPrevious,
        }
    }
}
