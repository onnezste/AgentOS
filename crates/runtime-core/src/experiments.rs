use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Experiment {
    pub id: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ExperimentManager {
    root: PathBuf,
}

impl ExperimentManager {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    pub fn create(&self, proposal_id: &str) -> Result<Experiment> {
        std::fs::create_dir_all(&self.root)?;
        let id = format!("exp-{}", Uuid::new_v4());
        let path = self.root.join(&id);
        std::fs::create_dir_all(&path)?;
        self.write_report(
            &path,
            json!({
                "id": id,
                "proposal_id": proposal_id,
                "status": "created",
            }),
        )?;
        Ok(Experiment { id, path })
    }

    pub fn update_report(&self, experiment: &Experiment, patch: Value) -> Result<()> {
        let report_path = experiment.path.join("report.json");
        let mut report = if report_path.exists() {
            let raw = std::fs::read_to_string(&report_path)?;
            serde_json::from_str(&raw)?
        } else {
            json!({})
        };

        if let (Some(existing), Some(extra)) = (report.as_object_mut(), patch.as_object()) {
            for (key, value) in extra {
                existing.insert(key.clone(), value.clone());
            }
        } else {
            report = patch;
        }

        self.write_report(&experiment.path, report)
    }

    pub fn write_artifact(&self, experiment: &Experiment, name: &str, content: &str) -> Result<()> {
        std::fs::write(experiment.path.join(name), content)
            .with_context(|| format!("write experiment artifact {name}"))
    }

    fn write_report(&self, path: &Path, report: Value) -> Result<()> {
        std::fs::write(
            path.join("report.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        Ok(())
    }
}
