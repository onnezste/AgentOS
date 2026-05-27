use crate::messages::{requires_user_approval, RiskLevel};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    AutoApply,
    RequireUserApproval,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyConfig {
    #[serde(default)]
    pub risk: RiskPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RiskPolicy {
    #[serde(default = "default_true")]
    pub auto_apply_low_risk: bool,
    #[serde(default = "default_true")]
    pub require_approval_for_core: bool,
    #[serde(default = "default_true")]
    pub require_approval_for_recovery: bool,
    #[serde(default = "default_true")]
    pub require_approval_for_permission_expansion: bool,
}

impl Default for RiskPolicy {
    fn default() -> Self {
        Self {
            auto_apply_low_risk: true,
            require_approval_for_core: true,
            require_approval_for_recovery: true,
            require_approval_for_permission_expansion: true,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Default)]
pub struct PolicyEngine {
    config: PolicyConfig,
}

impl PolicyEngine {
    pub fn new(config: PolicyConfig) -> Self {
        Self { config }
    }

    pub fn decide(&self, target_area: &str, risk_level: RiskLevel) -> ApprovalDecision {
        if !self.config.risk.auto_apply_low_risk && risk_level == RiskLevel::Low {
            return ApprovalDecision::RequireUserApproval;
        }

        if requires_user_approval(target_area, risk_level) {
            ApprovalDecision::RequireUserApproval
        } else {
            ApprovalDecision::AutoApply
        }
    }
}
