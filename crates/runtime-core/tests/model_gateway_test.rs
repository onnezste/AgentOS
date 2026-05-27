use runtime_core::model_gateway::ModelGatewayConfig;

#[test]
fn parses_deepseek_and_ollama_providers() {
    let config = r#"
        [providers.deepseek]
        kind = "openai_compatible"
        base_url = "https://api.deepseek.com"
        api_key_env = "DEEPSEEK_API_KEY"
        default_model = "deepseek-chat"

        [providers.ollama]
        kind = "ollama"
        base_url = "http://localhost:11434"
        default_model = "llama3.1"
    "#;

    let parsed: ModelGatewayConfig = toml::from_str(config).unwrap();

    assert_eq!(parsed.providers["deepseek"].kind, "openai_compatible");
    assert_eq!(
        parsed.providers["deepseek"].base_url,
        "https://api.deepseek.com"
    );
    assert_eq!(
        parsed.providers["deepseek"].api_key_env.as_deref(),
        Some("DEEPSEEK_API_KEY")
    );
    assert_eq!(parsed.providers["deepseek"].default_model, "deepseek-chat");
    assert_eq!(parsed.providers["ollama"].kind, "ollama");
    assert_eq!(
        parsed.providers["ollama"].base_url,
        "http://localhost:11434"
    );
    assert_eq!(parsed.providers["ollama"].api_key_env, None);
    assert_eq!(parsed.providers["ollama"].default_model, "llama3.1");
    assert_eq!(parsed.provider_names(), vec!["deepseek", "ollama"]);
}
