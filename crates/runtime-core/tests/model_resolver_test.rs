use runtime_core::model_resolver::{extract_json_payload, resolve_available_provider};
use runtime_core::model_gateway::ModelGatewayConfig;

#[test]
fn resolves_provider_with_api_key_env() {
    std::env::set_var("TEST_PROVIDER_KEY", "secret");
    let config = ModelGatewayConfig {
        providers: [(
            "test".into(),
            runtime_core::model_gateway::ModelProviderConfig {
                kind: "openai_compatible".into(),
                base_url: "https://example.com".into(),
                default_model: "test-model".into(),
                api_key_env: Some("TEST_PROVIDER_KEY".into()),
            },
        )]
        .into(),
    };

    assert_eq!(
        resolve_available_provider(&config, None).as_deref(),
        Some("test")
    );
}

#[test]
fn extracts_json_from_model_text() {
    let text = r#"Here is the plan:
{"summary":"ok","files":[]}"#;
    let json = extract_json_payload(text).expect("json");
    assert_eq!(json["summary"], "ok");
}
