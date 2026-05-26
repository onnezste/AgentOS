use crate::messages::RiskLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    AutoApply,
    RequireUserApproval,
}

#[derive(Default)]
pub struct PolicyEngine;

impl PolicyEngine {
    pub fn decide(&self, target_area: &str, risk_level: RiskLevel) -> ApprovalDecision {
        if risk_level == RiskLevel::High || is_high_risk_area(target_area) {
            ApprovalDecision::RequireUserApproval
        } else {
            ApprovalDecision::AutoApply
        }
    }
}

fn is_high_risk_area(target_area: &str) -> bool {
    target_area.starts_with("core")
        || target_area.starts_with("recovery")
        || target_area.contains("policy")
        || target_area.contains("credentials")
        || target_area.contains("permissions")
}
