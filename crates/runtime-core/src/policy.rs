use crate::messages::{requires_user_approval, RiskLevel};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    AutoApply,
    RequireUserApproval,
}

#[derive(Default)]
pub struct PolicyEngine;

impl PolicyEngine {
    pub fn decide(&self, target_area: &str, risk_level: RiskLevel) -> ApprovalDecision {
        if requires_user_approval(target_area, risk_level) {
            ApprovalDecision::RequireUserApproval
        } else {
            ApprovalDecision::AutoApply
        }
    }
}
