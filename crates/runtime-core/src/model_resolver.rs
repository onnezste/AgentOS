use crate::model_gateway::{ModelGatewayConfig, ModelProviderConfig};
use std::env;

pub fn resolve_available_provider(
    config: &ModelGatewayConfig,
    preferred: Option<&str>,
) -> Option<String> {
    if let Some(name) = preferred {
        if config.providers.contains_key(name) && provider_ready(config.providers.get(name)?) {
            return Some(name.to_string());
        }
    }

    for (name, provider) in &config.providers {
        if provider_ready(provider) {
            return Some(name.clone());
        }
    }

    None
}

fn provider_ready(provider: &ModelProviderConfig) -> bool {
    if provider.kind == "ollama" {
        return true;
    }

    provider
        .api_key_env
        .as_ref()
        .is_some_and(|env| env::var(env).is_ok())
}

pub fn extract_json_payload(text: &str) -> Option<serde_json::Value> {
    if let Ok(value) = serde_json::from_str(text) {
        return Some(value);
    }

    if let Some(start) = text.find('{') {
        if let Some(end) = text.rfind('}') {
            let slice = &text[start..=end];
            if let Ok(value) = serde_json::from_str(slice) {
                return Some(value);
            }
        }
    }

    if let Some(start) = text.find('[') {
        if let Some(end) = text.rfind(']') {
            let slice = &text[start..=end];
            if let Ok(value) = serde_json::from_str(slice) {
                return Some(value);
            }
        }
    }

    None
}
