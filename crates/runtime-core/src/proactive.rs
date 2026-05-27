#[derive(Debug, Clone, Copy, PartialEq)]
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
