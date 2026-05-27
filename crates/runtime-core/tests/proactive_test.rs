use runtime_core::proactive::{OutreachChannel, ProactivePolicy, SuggestionScore};
use runtime_core::user_context::{SignalScope, UserSignal};

#[test]
fn default_signals_are_low_risk() {
    let signal = UserSignal::new(SignalScope::RuntimeTaskLog, "task failed twice");
    assert!(signal.enabled_by_default());
}

#[test]
fn sensitive_signals_are_not_enabled_by_default() {
    let signal = UserSignal::new(SignalScope::ScreenUnderstanding, "screen summary");
    assert!(!signal.enabled_by_default());
}

#[test]
fn high_value_low_privacy_suggestion_alerts_immediately() {
    let policy = ProactivePolicy::default();
    let channel = policy.choose_channel(SuggestionScore {
        helpfulness: 0.95,
        urgency: 0.9,
        confidence: 0.9,
        privacy_risk: 0.1,
        interruption_cost: 0.2,
    });
    assert_eq!(channel, OutreachChannel::ImmediateAlert);
}
