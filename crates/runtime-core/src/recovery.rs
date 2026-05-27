use crate::config::RuntimeConfig;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpgradeManifest {
    pub from_version: String,
    pub to_version: String,
    pub binary_path: String,
    pub rollback_version: String,
    pub requires_user_approval: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeHealth {
    Healthy,
    Unhealthy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryDecision {
    PromoteCandidate,
    RollbackToPrevious,
}

impl UpgradeManifest {
    pub fn new(
        from_version: impl Into<String>,
        to_version: impl Into<String>,
        binary_path: impl Into<String>,
    ) -> Self {
        let from_version = from_version.into();
        Self {
            rollback_version: from_version.clone(),
            from_version,
            to_version: to_version.into(),
            binary_path: binary_path.into(),
            requires_user_approval: true,
        }
    }

    pub fn decide_after_health(&self, health: UpgradeHealth) -> RecoveryDecision {
        match health {
            UpgradeHealth::Healthy => RecoveryDecision::PromoteCandidate,
            UpgradeHealth::Unhealthy => RecoveryDecision::RollbackToPrevious,
        }
    }
}

pub struct RecoveryLauncher {
    root: PathBuf,
    data_dir: PathBuf,
}

impl RecoveryLauncher {
    pub fn new(config: &RuntimeConfig) -> Self {
        Self {
            root: config.root.clone(),
            data_dir: config.data_dir.clone(),
        }
    }

    pub fn start_runtime_daemon(&self) -> Result<u32> {
        let exe = std::env::current_exe().context("resolve current executable")?;
        let child = Command::new(exe)
            .args(["runtime", "run"])
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("spawn runtime daemon")?;

        Ok(child.id())
    }

    pub fn stop_runtime(&self, pid_file: &Path) -> Result<()> {
        let raw = std::fs::read_to_string(pid_file)
            .with_context(|| format!("read pid file {}", pid_file.display()))?;
        let pid: i32 = raw.trim().parse().context("parse runtime pid")?;
        send_signal(pid, libc::SIGTERM)?;
        std::fs::remove_file(pid_file).ok();
        Ok(())
    }

    pub fn write_pid_file(&self, pid_file: &Path, pid: u32) -> Result<()> {
        if let Some(parent) = pid_file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(pid_file, pid.to_string())?;
        Ok(())
    }

    pub fn is_running(&self, pid_file: &Path) -> bool {
        let Ok(raw) = std::fs::read_to_string(pid_file) else {
            return false;
        };
        let Ok(pid) = raw.trim().parse::<i32>() else {
            return false;
        };
        process_alive(pid)
    }

    pub fn active_binary(&self) -> PathBuf {
        self.data_dir.join("active-runtime.json")
    }

    pub fn record_active_binary(&self, path: impl AsRef<Path>, version: &str) -> Result<()> {
        std::fs::create_dir_all(&self.data_dir)?;
        let payload = serde_json::json!({
            "binary_path": path.as_ref(),
            "version": version,
            "recorded_at": chrono::Utc::now(),
        });
        std::fs::write(self.active_binary(), serde_json::to_vec_pretty(&payload)?)?;
        Ok(())
    }
}

#[cfg(unix)]
fn send_signal(pid: i32, signal: i32) -> Result<()> {
    let result = unsafe { libc::kill(pid, signal) };
    if result == 0 {
        Ok(())
    } else {
        Err(anyhow::anyhow!("failed to send signal to pid {pid}"))
    }
}

#[cfg(not(unix))]
fn send_signal(_pid: i32, _signal: i32) -> Result<()> {
    Err(anyhow::anyhow!("signal delivery is only supported on unix"))
}

#[cfg(unix)]
fn process_alive(pid: i32) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

#[cfg(not(unix))]
fn process_alive(_pid: i32) -> bool {
    false
}
