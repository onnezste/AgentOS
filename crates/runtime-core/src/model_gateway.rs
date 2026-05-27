use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelGatewayConfig {
    pub providers: BTreeMap<String, ModelProviderConfig>,
}

impl Default for ModelGatewayConfig {
    fn default() -> Self {
        Self {
            providers: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProviderConfig {
    pub kind: String,
    pub base_url: String,
    pub default_model: String,
    #[serde(default)]
    pub api_key_env: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Clone, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Clone)]
pub struct ModelGateway {
    config: ModelGatewayConfig,
    client: reqwest::Client,
}

impl ModelGateway {
    pub fn new(config: ModelGatewayConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    pub fn provider_names(&self) -> Vec<&str> {
        self.config.providers.keys().map(String::as_str).collect()
    }

    pub fn provider(&self, name: &str) -> Option<&ModelProviderConfig> {
        self.config.providers.get(name)
    }

    pub async fn chat(&self, provider_name: &str, messages: Vec<ChatMessage>) -> Result<String> {
        let provider = self
            .config
            .providers
            .get(provider_name)
            .ok_or_else(|| anyhow!("unknown provider: {provider_name}"))?;

        match provider.kind.as_str() {
            "openai_compatible" => self.chat_openai_compatible(provider, messages).await,
            "ollama" => self.chat_ollama(provider, messages).await,
            other => Err(anyhow!("unsupported provider kind: {other}")),
        }
    }

    async fn chat_openai_compatible(
        &self,
        provider: &ModelProviderConfig,
        messages: Vec<ChatMessage>,
    ) -> Result<String> {
        let api_key = provider
            .api_key_env
            .as_ref()
            .map(|env| env::var(env))
            .transpose()
            .with_context(|| "read provider api key")?
            .unwrap_or_default();

        let url = format!(
            "{}/chat/completions",
            provider.base_url.trim_end_matches('/')
        );
        let request = ChatRequest {
            model: provider.default_model.clone(),
            messages,
        };

        let mut builder = self.client.post(url).json(&request);
        if !api_key.is_empty() {
            builder = builder.bearer_auth(api_key);
        }

        let response = builder.send().await?.error_for_status()?;
        let body: ChatResponse = response.json().await?;
        body.choices
            .into_iter()
            .next()
            .map(|choice| choice.message.content)
            .ok_or_else(|| anyhow!("model returned no choices"))
    }

    async fn chat_ollama(
        &self,
        provider: &ModelProviderConfig,
        messages: Vec<ChatMessage>,
    ) -> Result<String> {
        let url = format!("{}/api/chat", provider.base_url.trim_end_matches('/'));
        let response = self
            .client
            .post(url)
            .json(&serde_json::json!({
                "model": provider.default_model,
                "messages": messages,
                "stream": false,
            }))
            .send()
            .await?
            .error_for_status()?;

        let body: serde_json::Value = response.json().await?;
        body["message"]["content"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| anyhow!("ollama returned no message content"))
    }
}

impl ModelGatewayConfig {
    pub fn provider_names(&self) -> Vec<&str> {
        self.providers.keys().map(String::as_str).collect()
    }
}
