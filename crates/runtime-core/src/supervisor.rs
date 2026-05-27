use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerRequest {
    pub task_id: String,
    pub kind: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerResponse {
    pub task_id: String,
    pub success: bool,
    pub payload: Value,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WorkerSupervisor {
    python_bin: String,
}

impl WorkerSupervisor {
    pub fn new(python_bin: impl Into<String>) -> Self {
        Self {
            python_bin: python_bin.into(),
        }
    }

    pub async fn run_once(
        &self,
        entrypoint: &str,
        request: WorkerRequest,
    ) -> Result<WorkerResponse> {
        let mut child = Command::new(&self.python_bin)
            .arg(entrypoint)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| anyhow!("worker stdin unavailable"))?;
        let line = serde_json::to_vec(&request)?;
        stdin.write_all(&line).await?;
        stdin.write_all(b"\n").await?;
        drop(stdin);

        let output = child.wait_with_output().await?;
        if !output.status.success() {
            return Err(anyhow!(
                "worker exited with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        let stdout = String::from_utf8(output.stdout)?;
        let first_line = stdout
            .lines()
            .next()
            .ok_or_else(|| anyhow!("worker returned no output"))?;
        Ok(serde_json::from_str(first_line)?)
    }
}
