use crate::audit::{AuditGap, AuditReport};
use crate::config::AutonomousConfig;
use crate::model_gateway::{ChatMessage, ModelGateway};
use crate::model_resolver::extract_json_payload;
use crate::web_research::WebResearchBundle;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GapAnalysisReport {
    pub prioritized_gaps: Vec<PrioritizedGap>,
    pub web_insights: Vec<String>,
    pub used_model: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrioritizedGap {
    pub gap: AuditGap,
    pub score: f32,
    pub web_support: Vec<String>,
    pub shortfall_reason: String,
}

#[derive(Debug, Deserialize)]
struct LlmGapItem {
    gap_id: String,
    shortfall_reason: String,
    priority_score: f32,
    recommended_target_area: Option<String>,
    web_evidence: Option<Vec<String>>,
}

pub struct GapAnalyzer {
    config: AutonomousConfig,
    model_gateway: Option<ModelGateway>,
    model_provider: Option<String>,
}

impl GapAnalyzer {
    pub fn new(
        config: AutonomousConfig,
        model_gateway: Option<ModelGateway>,
        model_provider: Option<String>,
    ) -> Self {
        Self {
            config,
            model_gateway,
            model_provider,
        }
    }

    pub async fn analyze(
        &self,
        audit: &AuditReport,
        web_bundles: &[WebResearchBundle],
    ) -> Result<GapAnalysisReport> {
        let web_insights = extract_web_insights(web_bundles);
        let mut prioritized = Vec::new();

        for gap in &audit.gaps {
            let web_support = matching_web_support(gap, web_bundles);
            let score = score_gap(gap, &web_support);
            prioritized.push(PrioritizedGap {
                shortfall_reason: format!(
                    "[autonomous] {} (category: {}, severity: {})",
                    gap.description, gap.category, gap.severity
                ),
                gap: gap.clone(),
                score,
                web_support,
            });
        }

        prioritized.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        prioritized.truncate(self.config.max_gaps_per_cycle);

        let used_model = if self.config.use_model_for_analysis {
            self.enrich_with_model(&mut prioritized, audit, web_bundles)
                .await
                .unwrap_or(false)
        } else {
            false
        };

        Ok(GapAnalysisReport {
            prioritized_gaps: prioritized,
            web_insights,
            used_model,
        })
    }

    async fn enrich_with_model(
        &self,
        prioritized: &mut [PrioritizedGap],
        audit: &AuditReport,
        web_bundles: &[WebResearchBundle],
    ) -> Result<bool> {
        let Some(gateway) = &self.model_gateway else {
            return Ok(false);
        };
        let Some(provider) = &self.model_provider else {
            return Ok(false);
        };

        let prompt = format!(
            "You are the evolution planner for a self-evolving local agent runtime.\n\
             Compare local audit gaps with external web research and return JSON only:\n\
             {{\"gaps\":[{{\"gap_id\":\"...\",\"shortfall_reason\":\"...\",\"priority_score\":0.0,\
             \"recommended_target_area\":\"...\",\"web_evidence\":[\"...\"]}}]}}\n\
             Audit: {}\nWeb: {}",
            serde_json::to_string(audit)?,
            serde_json::to_string(web_bundles)?
        );

        let response = gateway
            .chat(
                provider,
                vec![
                    ChatMessage {
                        role: "system".into(),
                        content: "You prioritize autonomous runtime improvements with rigorous JSON output.".into(),
                    },
                    ChatMessage {
                        role: "user".into(),
                        content: prompt,
                    },
                ],
            )
            .await?;

        let Some(json) = extract_json_payload(&response) else {
            return Ok(false);
        };

        let items = json["gaps"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|item| serde_json::from_value::<LlmGapItem>(item).ok())
            .collect::<Vec<_>>();

        for item in items {
            if let Some(entry) = prioritized.iter_mut().find(|gap| gap.gap.id == item.gap_id) {
                entry.shortfall_reason = item.shortfall_reason;
                entry.score = item.priority_score.max(entry.score);
                if let Some(target) = item.recommended_target_area {
                    entry.gap.target_area = target;
                }
                if let Some(evidence) = item.web_evidence {
                    entry.web_support = evidence;
                }
            }
        }

        prioritized.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(true)
    }
}

fn extract_web_insights(bundles: &[WebResearchBundle]) -> Vec<String> {
    let mut insights = Vec::new();
    for bundle in bundles {
        for insight in &bundle.ranked_insights {
            insights.push(format!(
                "[{} {:.2}] {}: {}",
                insight.source, insight.credibility, insight.title, insight.detail
            ));
        }
    }
    insights.sort();
    insights.dedup();
    insights
}

fn matching_web_support(gap: &AuditGap, bundles: &[WebResearchBundle]) -> Vec<String> {
    let mut matches = Vec::new();
    let keywords: Vec<String> = gap
        .description
        .split_whitespace()
        .chain(gap.category.split_whitespace())
        .filter(|word| word.len() > 4)
        .map(|word| word.to_lowercase())
        .collect();

    for bundle in bundles {
        for insight in &bundle.ranked_insights {
            let corpus = format!("{} {}", insight.title, insight.detail).to_lowercase();
            if keywords.iter().any(|word| corpus.contains(word)) {
                matches.push(format!(
                    "[{} {:.2}] {} — {}",
                    insight.source, insight.credibility, insight.title, insight.detail
                ));
            }
        }
    }

    matches.sort();
    matches.dedup();
    matches
}

fn score_gap(gap: &AuditGap, web_support: &[String]) -> f32 {
    let severity = match gap.severity.as_str() {
        "high" => 1.0,
        "medium" => 0.7,
        _ => 0.4,
    };
    let web_bonus = (web_support.len() as f32 * 0.12).min(0.48);
    severity + web_bonus
}
