use anyhow::{anyhow, Result};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolPermission {
    Shell,
    Filesystem,
    Network,
    Git,
    Web,
    Mcp,
    ComputerUse,
}

#[derive(Debug, Clone)]
pub struct ToolGateway {
    shell_allowlist: Vec<String>,
}

impl ToolGateway {
    pub fn new(shell_allowlist: Vec<String>) -> Self {
        Self { shell_allowlist }
    }

    pub fn check_shell(&self, command: &[String]) -> Result<()> {
        let program = command
            .first()
            .ok_or_else(|| anyhow!("shell command is empty"))?;
        let base = Path::new(program)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(program.as_str());

        if self.shell_allowlist.iter().any(|allowed| allowed == base) {
            Ok(())
        } else {
            Err(anyhow!("shell command '{base}' is not in the allowlist"))
        }
    }

    pub fn check_permission(&self, permission: ToolPermission, payload: &str) -> Result<()> {
        match permission {
            ToolPermission::Shell => {
                let command: Vec<String> = payload.split_whitespace().map(str::to_string).collect();
                self.check_shell(&command)
            }
            ToolPermission::Filesystem | ToolPermission::Git => Ok(()),
            ToolPermission::Network
            | ToolPermission::Web
            | ToolPermission::Mcp
            | ToolPermission::ComputerUse => Err(anyhow!(
                "permission {permission:?} requires explicit approval"
            )),
        }
    }
}

impl std::fmt::Display for ToolPermission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
