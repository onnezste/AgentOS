use crate::model_gateway::ModelGatewayConfig;
use crate::policy::PolicyConfig;
use crate::proactive::ProactiveConfig;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeConfigFile {
    pub runtime: RuntimeSection,
    #[serde(default)]
    pub paths: PathsSection,
    #[serde(default)]
    pub tools: ToolSection,
    #[serde(default)]
    pub autonomous: AutonomousSection,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutonomousSection {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub audit_on_start: bool,
    #[serde(default = "default_audit_interval_secs")]
    pub audit_interval_secs: u64,
    #[serde(default = "default_true")]
    pub web_search_enabled: bool,
    #[serde(default = "default_search_queries")]
    pub search_queries: Vec<String>,
    #[serde(default = "default_max_gaps_per_cycle")]
    pub max_gaps_per_cycle: usize,
    #[serde(default)]
    pub use_model_for_analysis: bool,
    #[serde(default = "default_true")]
    pub use_model_for_patches: bool,
    #[serde(default = "default_true")]
    pub github_search_enabled: bool,
    #[serde(default = "default_true")]
    pub auto_rollback_on_verify_fail: bool,
    #[serde(default)]
    pub model_provider: Option<String>,
}

impl Default for AutonomousSection {
    fn default() -> Self {
        Self {
            enabled: true,
            audit_on_start: true,
            audit_interval_secs: default_audit_interval_secs(),
            web_search_enabled: true,
            search_queries: default_search_queries(),
            max_gaps_per_cycle: default_max_gaps_per_cycle(),
            use_model_for_analysis: true,
            use_model_for_patches: true,
            github_search_enabled: true,
            auto_rollback_on_verify_fail: true,
            model_provider: None,
        }
    }
}

fn default_audit_interval_secs() -> u64 {
    1800
}

fn default_max_gaps_per_cycle() -> usize {
    3
}

fn default_search_queries() -> Vec<String> {
    vec![
        "autonomous AI agent self-improvement runtime".into(),
        "self-evolving agent architecture 2026".into(),
        "AI agent capability gap analysis".into(),
    ]
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeSection {
    #[serde(default = "default_data_dir")]
    pub data_dir: String,
    #[serde(default = "default_python_bin")]
    pub python_bin: String,
    #[serde(default = "default_poll_interval_secs")]
    pub poll_interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PathsSection {
    #[serde(default = "default_capabilities_dir")]
    pub capabilities_dir: String,
    #[serde(default = "default_experiments_dir")]
    pub experiments_dir: String,
    #[serde(default = "default_configs_dir")]
    pub configs_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ToolSection {
    #[serde(default)]
    pub shell_allowlist: Vec<String>,
}

impl Default for ToolSection {
    fn default() -> Self {
        Self {
            shell_allowlist: vec![
                "cargo".into(),
                "python3".into(),
                "pytest".into(),
                "git".into(),
            ],
        }
    }
}

impl Default for RuntimeSection {
    fn default() -> Self {
        Self {
            data_dir: default_data_dir(),
            python_bin: default_python_bin(),
            poll_interval_secs: default_poll_interval_secs(),
        }
    }
}

impl Default for PathsSection {
    fn default() -> Self {
        Self {
            capabilities_dir: default_capabilities_dir(),
            experiments_dir: default_experiments_dir(),
            configs_dir: default_configs_dir(),
        }
    }
}

impl Default for RuntimeConfigFile {
    fn default() -> Self {
        Self {
            runtime: RuntimeSection::default(),
            paths: PathsSection::default(),
            tools: ToolSection::default(),
            autonomous: AutonomousSection::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub root: PathBuf,
    pub data_dir: PathBuf,
    pub database_url: String,
    pub python_bin: String,
    pub poll_interval_secs: u64,
    pub capabilities_dir: PathBuf,
    pub experiments_dir: PathBuf,
    pub configs_dir: PathBuf,
    pub models: ModelGatewayConfig,
    pub policy: PolicyConfig,
    pub proactive: ProactiveConfig,
    pub shell_allowlist: Vec<String>,
    pub autonomous: AutonomousConfig,
}

#[derive(Debug, Clone)]
pub struct AutonomousConfig {
    pub enabled: bool,
    pub audit_on_start: bool,
    pub audit_interval_secs: u64,
    pub web_search_enabled: bool,
    pub search_queries: Vec<String>,
    pub max_gaps_per_cycle: usize,
    pub use_model_for_analysis: bool,
    pub use_model_for_patches: bool,
    pub github_search_enabled: bool,
    pub auto_rollback_on_verify_fail: bool,
    pub model_provider: Option<String>,
}

impl From<AutonomousSection> for AutonomousConfig {
    fn from(section: AutonomousSection) -> Self {
        Self {
            enabled: section.enabled,
            audit_on_start: section.audit_on_start,
            audit_interval_secs: section.audit_interval_secs,
            web_search_enabled: section.web_search_enabled,
            search_queries: section.search_queries,
            max_gaps_per_cycle: section.max_gaps_per_cycle,
            use_model_for_analysis: section.use_model_for_analysis,
            use_model_for_patches: section.use_model_for_patches,
            github_search_enabled: section.github_search_enabled,
            auto_rollback_on_verify_fail: section.auto_rollback_on_verify_fail,
            model_provider: section.model_provider,
        }
    }
}

impl RuntimeConfig {
    pub fn load(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        let config_path = root.join("configs/runtime.toml");
        let file = if config_path.exists() {
            let raw = std::fs::read_to_string(&config_path)
                .with_context(|| format!("read {}", config_path.display()))?;
            toml::from_str(&raw).with_context(|| format!("parse {}", config_path.display()))?
        } else {
            RuntimeConfigFile::default()
        };

        let data_dir = root.join(&file.runtime.data_dir);
        std::fs::create_dir_all(&data_dir)?;
        let database_path = data_dir.join("runtime.db");
        let database_url = sqlite_database_url(&database_path);

        let configs_dir = root.join(&file.paths.configs_dir);
        let models = load_models(&configs_dir)?;
        let policy = load_policy(&configs_dir)?;
        let proactive = load_proactive(&configs_dir)?;

        Ok(Self {
            root: root.clone(),
            data_dir: data_dir.clone(),
            database_url,
            python_bin: file.runtime.python_bin,
            poll_interval_secs: file.runtime.poll_interval_secs,
            capabilities_dir: root.join(&file.paths.capabilities_dir),
            experiments_dir: root.join(&file.paths.experiments_dir),
            configs_dir,
            models,
            policy,
            proactive,
            shell_allowlist: file.tools.shell_allowlist,
            autonomous: file.autonomous.into(),
        })
    }

    pub fn pid_file(&self) -> PathBuf {
        self.data_dir.join("runtime.pid")
    }

    pub fn with_data_dir(mut self, data_dir: PathBuf) -> Self {
        std::fs::create_dir_all(&data_dir).ok();
        std::fs::create_dir_all(data_dir.join("experiments")).ok();
        self.experiments_dir = data_dir.join("experiments");
        self.database_url = sqlite_database_url(&data_dir.join("runtime.db"));
        self.data_dir = data_dir;
        self
    }
}

fn sqlite_database_url(path: &Path) -> String {
    if path.is_absolute() {
        format!("sqlite:///{}?mode=rwc", path.display())
    } else {
        format!("sqlite:{}?mode=rwc", path.display())
    }
}

fn load_models(configs_dir: &Path) -> Result<ModelGatewayConfig> {
    let path = configs_dir.join("models.toml");
    if !path.exists() {
        return Ok(ModelGatewayConfig {
            providers: Default::default(),
        });
    }
    let raw = std::fs::read_to_string(&path)?;
    Ok(toml::from_str(&raw)?)
}

fn load_policy(configs_dir: &Path) -> Result<PolicyConfig> {
    let path = configs_dir.join("policy.toml");
    if !path.exists() {
        return Ok(PolicyConfig::default());
    }
    let raw = std::fs::read_to_string(&path)?;
    Ok(toml::from_str(&raw)?)
}

fn load_proactive(configs_dir: &Path) -> Result<ProactiveConfig> {
    let path = configs_dir.join("proactive_assistance.toml");
    if !path.exists() {
        return Ok(ProactiveConfig::default());
    }
    let raw = std::fs::read_to_string(&path)?;
    Ok(toml::from_str(&raw)?)
}

fn default_data_dir() -> String {
    "state".into()
}

fn default_python_bin() -> String {
    "python3".into()
}

fn default_poll_interval_secs() -> u64 {
    2
}

fn default_capabilities_dir() -> String {
    "capabilities/installed".into()
}

fn default_experiments_dir() -> String {
    "state/experiments".into()
}

fn default_configs_dir() -> String {
    "configs".into()
}
