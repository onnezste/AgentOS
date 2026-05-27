use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SuggestionScore {
    pub helpfulness: f32,
    pub urgency: f32,
    pub confidence: f32,
    pub privacy_risk: f32,
    pub interruption_cost: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutreachChannel {
    Inbox,
    Digest,
    ImmediateAlert,
    RequestPermission,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProactiveConfig {
    #[serde(default)]
    pub proactive_assistance: ProactiveAssistanceSection,
}

impl Default for ProactiveConfig {
    fn default() -> Self {
        Self {
            proactive_assistance: ProactiveAssistanceSection::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProactiveAssistanceSection {
    #[serde(default = "default_channel")]
    pub default_channel: String,
    #[serde(default = "default_digest")]
    pub digest_schedule: String,
    #[serde(default = "default_alert_score")]
    pub immediate_alert_min_score: f32,
    #[serde(default)]
    pub quiet_hours: Vec<String>,
    #[serde(default)]
    pub signals: ProactiveSignals,
}

impl Default for ProactiveAssistanceSection {
    fn default() -> Self {
        Self {
            default_channel: default_channel(),
            digest_schedule: default_digest(),
            immediate_alert_min_score: default_alert_score(),
            quiet_hours: vec!["23:00-08:00".into()],
            signals: ProactiveSignals::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ProactiveSignals {
    #[serde(default = "default_true")]
    pub workspace_activity: bool,
    #[serde(default = "default_true")]
    pub runtime_task_logs: bool,
    #[serde(default = "default_true")]
    pub runtime_conversation: bool,
    #[serde(default)]
    pub active_window_title: bool,
    #[serde(default)]
    pub screen_understanding: bool,
    #[serde(default)]
    pub browser_history: bool,
    #[serde(default)]
    pub clipboard: bool,
    #[serde(default)]
    pub calendar: bool,
    #[serde(default)]
    pub messages: bool,
}

fn default_true() -> bool {
    true
}

fn default_channel() -> String {
    "inbox".into()
}

fn default_digest() -> String {
    "daily".into()
}

fn default_alert_score() -> f32 {
    0.85
}

#[derive(Debug, Clone)]
pub struct ProactivePolicy {
    pub immediate_alert_min_score: f32,
    pub high_privacy_risk: f32,
}

impl Default for ProactivePolicy {
    fn default() -> Self {
        Self {
            immediate_alert_min_score: 0.85,
            high_privacy_risk: 0.65,
        }
    }
}

impl ProactivePolicy {
    pub fn from_config(config: &ProactiveConfig) -> Self {
        Self {
            immediate_alert_min_score: config.proactive_assistance.immediate_alert_min_score,
            ..Self::default()
        }
    }

    pub fn choose_channel(&self, score: SuggestionScore) -> OutreachChannel {
        if score.privacy_risk >= self.high_privacy_risk {
            return OutreachChannel::RequestPermission;
        }

        let value = (score.helpfulness + score.urgency + score.confidence) / 3.0
            - (score.interruption_cost * 0.25);

        if value >= self.immediate_alert_min_score {
            OutreachChannel::ImmediateAlert
        } else if value >= 0.5 {
            OutreachChannel::Digest
        } else {
            OutreachChannel::Inbox
        }
    }
}
