use crate::audit::SelfAuditor;
use crate::config::AutonomousConfig;
use crate::gap_analysis::GapAnalyzer;
use crate::messages::Task;
use crate::model_gateway::ModelGateway;
use crate::model_resolver::resolve_available_provider;
use crate::proactive_engine::ProactiveEngine;
use crate::store::RuntimeStore;
use crate::web_research::WebResearchClient;
use anyhow::Result;
use chrono::Utc;
use serde_json::json;
use std::path::Path;

pub struct AutonomousEvolution {
    config: AutonomousConfig,
    web: WebResearchClient,
    model_gateway: Option<ModelGateway>,
    model_provider: Option<String>,
    proactive: Option<ProactiveEngine>,
}

impl AutonomousEvolution {
    pub fn new(
        config: AutonomousConfig,
        models: &crate::model_gateway::ModelGatewayConfig,
        proactive: Option<ProactiveEngine>,
    ) -> Self {
        let model_provider = resolve_available_provider(
            models,
            config.model_provider.as_deref(),
        );
        let use_model = config.use_model_for_analysis || config.use_model_for_patches;
        let model_gateway = if use_model && model_provider.is_some() {
            Some(ModelGateway::new(models.clone()))
        } else {
            None
        };

        Self {
            web: WebResearchClient::new(config.github_search_enabled),
            config,
            model_gateway,
            model_provider,
            proactive,
        }
    }

    pub fn model_gateway(&self) -> Option<&ModelGateway> {
        self.model_gateway.as_ref()
    }

    pub fn model_provider(&self) -> Option<&str> {
        self.model_provider.as_deref()
    }

    pub fn use_model_for_patches(&self) -> bool {
        self.config.use_model_for_patches && self.model_gateway.is_some()
    }

    pub async fn run_cycle(&self, root: &Path, store: &RuntimeStore) -> Result<serde_json::Value> {
        let auditor = SelfAuditor::new(root);
        let audit = auditor.audit()?;

        let web_bundles = if self.config.web_search_enabled {
            self.web.search_many(&self.config.search_queries).await?
        } else {
            Vec::new()
        };

        let analyzer = GapAnalyzer::new(
            self.config.clone(),
            self.model_gateway.clone(),
            self.model_provider.clone(),
        );
        let analysis = analyzer.analyze(&audit, &web_bundles).await?;

        let mut enqueued = Vec::new();
        for item in &analysis.prioritized_gaps {
            let task = Task::new(
                "research.shortfall",
                json!({
                    "reason": item.shortfall_reason,
                    "target_area": item.gap.target_area,
                    "autonomous": true,
                    "gap_id": item.gap.id,
                    "audit": item.gap,
                    "web_support": item.web_support,
                }),
            );
            store.enqueue_task(&task).await?;
            enqueued.push(task.id);
        }

        store
            .set_setting("autonomous.last_cycle_at", &Utc::now().to_rfc3339())
            .await?;

        if let Some(proactive) = &self.proactive {
            let _ = proactive.on_autonomous_cycle_complete(audit.gaps.len(), enqueued.len());
        }

        let report = json!({
            "audit_gap_count": audit.gaps.len(),
            "web_bundle_count": web_bundles.len(),
            "enqueued_shortfalls": enqueued,
            "analysis": analysis,
            "model_provider": self.model_provider,
        });

        let report_dir = root.join("state/autonomous");
        std::fs::create_dir_all(&report_dir)?;
        std::fs::write(
            report_dir.join(format!("cycle-{}.json", Utc::now().timestamp())),
            serde_json::to_vec_pretty(&report)?,
        )?;

        Ok(report)
    }

    pub async fn should_schedule_cycle(&self, store: &RuntimeStore) -> Result<bool> {
        if !self.config.enabled {
            return Ok(false);
        }

        if store.has_queued_task_kind("autonomous.cycle").await? {
            return Ok(false);
        }

        let last = store.get_setting("autonomous.last_cycle_at").await?;
        let Some(last) = last else {
            return Ok(true);
        };

        let last_at = chrono::DateTime::parse_from_rfc3339(&last)?.with_timezone(&Utc);
        let elapsed = Utc::now().signed_duration_since(last_at);
        Ok(elapsed.num_seconds() as u64 >= self.config.audit_interval_secs)
    }
}
