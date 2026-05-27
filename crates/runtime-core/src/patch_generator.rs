use crate::audit::AuditGap;
use crate::model_gateway::{ChatMessage, ModelGateway};
use crate::model_resolver::extract_json_payload;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchGenerationResult {
    pub created_files: Vec<String>,
    pub summary: String,
    pub used_model: bool,
}

#[derive(Debug, Deserialize)]
struct PatchResponse {
    files: Vec<PatchFile>,
    summary: String,
}

#[derive(Debug, Deserialize)]
struct PatchFile {
    path: String,
    content: String,
}

pub struct PatchGenerator {
    gateway: ModelGateway,
    provider: String,
}

impl PatchGenerator {
    pub fn new(gateway: ModelGateway, provider: impl Into<String>) -> Self {
        Self {
            gateway,
            provider: provider.into(),
        }
    }

    pub async fn generate(
        &self,
        root: &Path,
        experiment_path: &Path,
        gap: &AuditGap,
        title: &str,
        evidence: &serde_json::Value,
        web_support: &[String],
    ) -> Result<PatchGenerationResult> {
        let patches_dir = experiment_path.join("patches");
        std::fs::create_dir_all(&patches_dir)?;

        let source_context = collect_source_context(root, &gap.target_area)?;
        let prompt = format!(
            "You are an expert coding agent improving a self-evolving local agent runtime.\n\
             Gap: {}\nTitle: {}\nTarget area: {}\nEvidence: {}\nWeb research: {}\n\
             Existing source:\n{}\n\
             Respond with JSON only:\n\
             {{\"summary\":\"...\",\"files\":[{{\"path\":\"relative/path/from/project/root\",\"content\":\"full file content\"}}]}}\n\
             Rules:\n\
             - paths must be under the target area when possible\n\
             - produce working, minimal, tested-quality code\n\
             - for missing workers, create workers/<name>/main.py using the JSON-line worker protocol\n\
             - do not modify core/ or recovery/ paths",
            gap.description,
            title,
            gap.target_area,
            evidence,
            web_support.join("\n"),
            source_context
        );

        let response = self
            .gateway
            .chat(
                &self.provider,
                vec![
                    ChatMessage {
                        role: "system".into(),
                        content: "You generate precise code patches as JSON.".into(),
                    },
                    ChatMessage {
                        role: "user".into(),
                        content: prompt,
                    },
                ],
            )
            .await?;

        let parsed = extract_json_payload(&response)
            .ok_or_else(|| anyhow!("model did not return parseable JSON patch plan"))?;
        let patch: PatchResponse = serde_json::from_value(parsed)?;

        let mut created = Vec::new();
        for file in patch.files {
            let relative = file.path.replace('\\', "/");
            let target = patches_dir.join(&relative);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&target, file.content)?;
            created.push(relative);
        }

        let manifest = serde_json::json!({
            "target_area": gap.target_area,
            "summary": patch.summary,
            "created_files": created,
            "generator": "llm",
        });
        std::fs::write(
            patches_dir.join("MANIFEST.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;

        Ok(PatchGenerationResult {
            created_files: created,
            summary: patch.summary,
            used_model: true,
        })
    }
}

fn collect_source_context(root: &Path, target_area: &str) -> Result<String> {
    let mut chunks = Vec::new();
    let direct = root.join(target_area);
    if direct.is_file() {
        chunks.push(format!(
            "=== {} ===\n{}",
            target_area,
            std::fs::read_to_string(direct)?
        ));
        return Ok(chunks.join("\n\n"));
    }

    if direct.is_dir() {
        for entry in std::fs::read_dir(direct)? {
            let entry = entry?;
            if entry.path().extension().and_then(|ext| ext.to_str()) == Some("py") {
                let path = entry.path();
                let content = std::fs::read_to_string(&path)?;
                let relative = path.strip_prefix(root).unwrap_or(&path);
                chunks.push(format!(
                    "=== {} ===\n{}",
                    relative.display(),
                    content
                ));
            }
        }
    } else {
        let file_path = if target_area.ends_with(".rs") || target_area.ends_with(".py") {
            root.join(target_area)
        } else {
            root.join(format!("{target_area}.rs"))
        };
        if file_path.exists() {
            chunks.push(format!(
                "=== {} ===\n{}",
                file_path.strip_prefix(root).unwrap_or(&file_path).display(),
                std::fs::read_to_string(&file_path)?
            ));
        }
    }

    if chunks.is_empty() {
        Ok("(no existing source files)".into())
    } else {
        Ok(chunks.join("\n\n"))
    }
}

pub fn read_gap_from_evidence(evidence: &serde_json::Value, fallback_target: &str) -> AuditGap {
    if let Ok(gap) = serde_json::from_value(evidence.get("audit").cloned().unwrap_or_default()) {
        return gap;
    }

    AuditGap {
        id: evidence
            .get("gap_id")
            .and_then(|value| value.as_str())
            .unwrap_or("unknown")
            .into(),
        category: "evolution".into(),
        description: evidence
            .get("reason")
            .and_then(|value| value.as_str())
            .unwrap_or("unspecified gap")
            .into(),
        target_area: evidence
            .get("target_area")
            .and_then(|value| value.as_str())
            .unwrap_or(fallback_target)
            .into(),
        severity: "medium".into(),
    }
}

pub fn read_web_support(evidence: &serde_json::Value) -> Vec<String> {
    evidence
        .get("web_support")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}
