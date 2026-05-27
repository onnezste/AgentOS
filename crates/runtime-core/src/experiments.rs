use anyhow::Result;
use serde_json::json;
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
        let report = json!({
            "id": id,
            "proposal_id": proposal_id,
            "status": "created"
        });
        std::fs::write(
            path.join("report.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        Ok(Experiment { id, path })
    }
}
