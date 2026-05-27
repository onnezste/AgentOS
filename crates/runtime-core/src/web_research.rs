use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebResearchBundle {
    pub query: String,
    pub duckduckgo: Option<WebResearchReport>,
    pub github: Option<GitHubResearchReport>,
    pub ranked_insights: Vec<RankedInsight>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebResearchReport {
    pub query: String,
    pub abstract_text: String,
    pub topics: Vec<WebTopic>,
    pub raw_related: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubResearchReport {
    pub query: String,
    pub repositories: Vec<GitHubRepository>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubRepository {
    pub name: String,
    pub url: String,
    pub description: String,
    pub stars: u64,
    pub credibility: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebTopic {
    pub title: String,
    pub snippet: String,
    pub url: Option<String>,
    pub credibility: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedInsight {
    pub source: String,
    pub title: String,
    pub detail: String,
    pub url: Option<String>,
    pub credibility: f32,
}

pub struct WebResearchClient {
    client: reqwest::Client,
    github_search_enabled: bool,
}

impl WebResearchClient {
    pub fn new(github_search_enabled: bool) -> Self {
        Self {
            client: reqwest::Client::new(),
            github_search_enabled,
        }
    }

    pub async fn research_query(&self, query: &str) -> Result<WebResearchBundle> {
        let duckduckgo = self.search_duckduckgo(query).await.ok();
        let github = if self.github_search_enabled {
            self.search_github(query).await.ok()
        } else {
            None
        };

        Ok(WebResearchBundle {
            query: query.to_string(),
            ranked_insights: rank_insights(duckduckgo.as_ref(), github.as_ref()),
            duckduckgo,
            github,
        })
    }

    pub async fn search_many(&self, queries: &[String]) -> Result<Vec<WebResearchBundle>> {
        let mut bundles = Vec::new();
        for query in queries {
            bundles.push(self.research_query(query).await?);
        }
        Ok(bundles)
    }

    async fn search_duckduckgo(&self, query: &str) -> Result<WebResearchReport> {
        let url = format!(
            "https://api.duckduckgo.com/?q={}&format=json&no_html=1&skip_disambig=1",
            urlencoding(query)
        );

        let response = self
            .client
            .get(url)
            .header("User-Agent", "self-evolving-agent-runtime/0.1")
            .send()
            .await
            .context("duckduckgo request failed")?
            .error_for_status()?;

        let body: Value = response.json().await?;
        let abstract_text = body["AbstractText"].as_str().unwrap_or_default().to_string();
        let mut topics = Vec::new();
        if let Some(related) = body["RelatedTopics"].as_array() {
            for item in related {
                collect_topics(item, &mut topics);
            }
        }

        Ok(WebResearchReport {
            query: query.to_string(),
            abstract_text,
            topics,
            raw_related: body["RelatedTopics"].clone(),
        })
    }

    async fn search_github(&self, query: &str) -> Result<GitHubResearchReport> {
        let url = format!(
            "https://api.github.com/search/repositories?q={}&sort=stars&order=desc&per_page=5",
            urlencoding(query)
        );

        let mut request = self
            .client
            .get(url)
            .header("User-Agent", "self-evolving-agent-runtime/0.1")
            .header("Accept", "application/vnd.github+json");

        if let Ok(token) = env::var("GITHUB_TOKEN") {
            request = request.bearer_auth(token);
        }

        let response = request.send().await.context("github request failed")?;
        let body: Value = response.json().await?;
        let mut repositories = Vec::new();

        if let Some(items) = body["items"].as_array() {
            for item in items {
                let stars = item["stargazers_count"].as_u64().unwrap_or(0);
                repositories.push(GitHubRepository {
                    name: item["full_name"].as_str().unwrap_or_default().to_string(),
                    url: item["html_url"].as_str().unwrap_or_default().to_string(),
                    description: item["description"].as_str().unwrap_or_default().to_string(),
                    stars,
                    credibility: github_credibility(stars),
                });
            }
        }

        Ok(GitHubResearchReport {
            query: query.to_string(),
            repositories,
        })
    }
}

fn rank_insights(
    duck: Option<&WebResearchReport>,
    github: Option<&GitHubResearchReport>,
) -> Vec<RankedInsight> {
    let mut insights = Vec::new();

    if let Some(duck) = duck {
        if !duck.abstract_text.is_empty() {
            insights.push(RankedInsight {
                source: "duckduckgo".into(),
                title: duck.query.clone(),
                detail: duck.abstract_text.clone(),
                url: None,
                credibility: 0.55,
            });
        }
        for topic in &duck.topics {
            insights.push(RankedInsight {
                source: "duckduckgo".into(),
                title: topic.title.clone(),
                detail: topic.snippet.clone(),
                url: topic.url.clone(),
                credibility: topic.credibility,
            });
        }
    }

    if let Some(github) = github {
        for repo in &github.repositories {
            insights.push(RankedInsight {
                source: "github".into(),
                title: repo.name.clone(),
                detail: repo.description.clone(),
                url: Some(repo.url.clone()),
                credibility: repo.credibility,
            });
        }
    }

    insights.sort_by(|a, b| {
        b.credibility
            .partial_cmp(&a.credibility)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    insights
}

fn github_credibility(stars: u64) -> f32 {
    if stars >= 10_000 {
        0.95
    } else if stars >= 1_000 {
        0.85
    } else if stars >= 100 {
        0.7
    } else {
        0.5
    }
}

fn collect_topics(item: &Value, topics: &mut Vec<WebTopic>) {
    if let Some(nested) = item["Topics"].as_array() {
        for child in nested {
            collect_topics(child, topics);
        }
        return;
    }

    let title = item["Text"].as_str().unwrap_or_default();
    if title.is_empty() {
        return;
    }

    topics.push(WebTopic {
        title: title.to_string(),
        snippet: title.to_string(),
        url: item["FirstURL"].as_str().map(str::to_string),
        credibility: 0.5,
    });
}

fn urlencoding(input: &str) -> String {
    input
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "+".into(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
