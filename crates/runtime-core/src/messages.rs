use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    Pending,
    Approved,
    Verifying,
    Rejected,
    Applied,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub kind: String,
    pub status: TaskStatus,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Task {
    pub fn new(kind: impl Into<String>, payload: Value) -> Self {
        let now = Utc::now();

        Self {
            id: Uuid::new_v4(),
            kind: kind.into(),
            status: TaskStatus::Queued,
            payload,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    pub id: Uuid,
    pub title: String,
    pub target_area: String,
    pub risk_level: RiskLevel,
    pub evidence: Value,
    pub requires_user_approval: bool,
    pub status: ProposalStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Proposal {
    pub fn new(
        title: impl Into<String>,
        target_area: impl Into<String>,
        risk_level: RiskLevel,
        evidence: Value,
    ) -> Self {
        let target_area = target_area.into();
        let now = Utc::now();

        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            requires_user_approval: requires_user_approval(target_area.as_str(), risk_level),
            target_area,
            risk_level,
            evidence,
            status: ProposalStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }
}

pub(crate) fn requires_user_approval(target_area: &str, risk_level: RiskLevel) -> bool {
    risk_level == RiskLevel::High || is_sensitive_target_area(target_area)
}

pub(crate) fn is_sensitive_target_area(target_area: &str) -> bool {
    target_area.starts_with("core")
        || target_area.starts_with("recovery")
        || target_area.contains("policy")
        || target_area.contains("credentials")
        || target_area.contains("permissions")
}
