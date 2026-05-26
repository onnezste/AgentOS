use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelGatewayConfig {
    pub providers: BTreeMap<String, ModelProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProviderConfig {
    pub kind: String,
    pub base_url: String,
    pub default_model: String,
    #[serde(default)]
    pub api_key_env: Option<String>,
}

impl ModelGatewayConfig {
    pub fn provider_names(&self) -> Vec<&str> {
        self.providers.keys().map(String::as_str).collect()
    }
}
