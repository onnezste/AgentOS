use crate::messages::Task;
use crate::proactive::{OutreachChannel, ProactivePolicy, SuggestionScore};
use crate::user_context::{SignalScope, UserSignal};
use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProactiveSuggestion {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub channel: String,
    pub score: SuggestionScore,
    pub created_at: String,
}

pub struct ProactiveEngine {
    policy: ProactivePolicy,
    inbox_dir: PathBuf,
}

impl ProactiveEngine {
    pub fn new(data_dir: impl AsRef<Path>, policy: ProactivePolicy) -> Self {
        Self {
            policy,
            inbox_dir: data_dir.as_ref().join("inbox"),
        }
    }

    pub fn on_task_failed(&self, task: &Task, error: &str) -> Result<ProactiveSuggestion> {
        let signal = UserSignal::new(
            SignalScope::RuntimeTaskLog,
            format!("task {} failed: {error}", task.kind),
        );

        let score = SuggestionScore {
            helpfulness: if signal.enabled_by_default() { 0.8 } else { 0.4 },
            urgency: 0.75,
            confidence: 0.85,
            privacy_risk: if signal.enabled_by_default() { 0.1 } else { 0.8 },
            interruption_cost: 0.3,
        };

        let channel = self.policy.choose_channel(score);
        let suggestion = ProactiveSuggestion {
            id: Uuid::new_v4(),
            title: format!("Runtime task failed: {}", task.kind),
            body: format!(
                "Task `{}` failed while running autonomously.\n\nError:\n{error}\n\n\
                 The runtime will continue, but you may want to inspect proposals and logs.",
                task.kind
            ),
            channel: format!("{channel:?}"),
            score,
            created_at: Utc::now().to_rfc3339(),
        };

        self.deliver(&suggestion, channel)?;
        Ok(suggestion)
    }

    pub fn on_proposal_rolled_back(
        &self,
        proposal_id: Uuid,
        reason: &str,
    ) -> Result<ProactiveSuggestion> {
        let score = SuggestionScore {
            helpfulness: 0.9,
            urgency: 0.85,
            confidence: 0.9,
            privacy_risk: 0.1,
            interruption_cost: 0.35,
        };
        let channel = self.policy.choose_channel(score);
        let suggestion = ProactiveSuggestion {
            id: Uuid::new_v4(),
            title: "Autonomous upgrade rolled back".into(),
            body: format!(
                "Proposal `{proposal_id}` was rolled back after verification failed.\n\nReason:\n{reason}"
            ),
            channel: format!("{channel:?}"),
            score,
            created_at: Utc::now().to_rfc3339(),
        };
        self.deliver(&suggestion, channel)?;
        Ok(suggestion)
    }

    pub fn on_autonomous_cycle_complete(&self, gap_count: usize, enqueued: usize) -> Result<()> {
        if gap_count == 0 {
            return Ok(());
        }

        let score = SuggestionScore {
            helpfulness: 0.7,
            urgency: 0.45,
            confidence: 0.8,
            privacy_risk: 0.1,
            interruption_cost: 0.15,
        };
        let channel = self.policy.choose_channel(score);
        let suggestion = ProactiveSuggestion {
            id: Uuid::new_v4(),
            title: "Autonomous self-audit completed".into(),
            body: format!(
                "The runtime completed an autonomous audit cycle.\n\
                 Gaps found: {gap_count}\nShortfall tasks enqueued: {enqueued}"
            ),
            channel: format!("{channel:?}"),
            score,
            created_at: Utc::now().to_rfc3339(),
        };
        self.deliver(&suggestion, channel)?;
        Ok(())
    }

    fn deliver(&self, suggestion: &ProactiveSuggestion, channel: OutreachChannel) -> Result<()> {
        std::fs::create_dir_all(&self.inbox_dir)?;
        let path = self.inbox_dir.join(format!("{}.json", suggestion.id));
        std::fs::write(path, serde_json::to_vec_pretty(suggestion)?)?;

        if channel == OutreachChannel::ImmediateAlert {
            tracing::warn!(
                title = %suggestion.title,
                "proactive immediate alert delivered to inbox"
            );
        }

        Ok(())
    }
}
