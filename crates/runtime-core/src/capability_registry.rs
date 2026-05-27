use crate::capabilities::CapabilityManifest;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct CapabilityRegistry {
    capabilities: BTreeMap<String, CapabilityManifest>,
}

impl CapabilityRegistry {
    pub fn load_from_dir(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref();
        let mut registry = Self::default();
        if !dir.exists() {
            return Ok(registry);
        }

        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("toml") {
                continue;
            }
            let raw = std::fs::read_to_string(&path)
                .with_context(|| format!("read capability manifest {}", path.display()))?;
            let manifest: CapabilityManifest = toml::from_str(&raw)
                .with_context(|| format!("parse capability manifest {}", path.display()))?;
            registry
                .capabilities
                .insert(manifest.capability.id.clone(), manifest);
        }

        Ok(registry)
    }

    pub fn get(&self, id: &str) -> Option<&CapabilityManifest> {
        self.capabilities.get(id)
    }

    pub fn list(&self) -> Vec<&CapabilityManifest> {
        self.capabilities.values().collect()
    }

    pub fn entrypoint_for(&self, id: &str) -> Option<PathBuf> {
        self.get(id)
            .map(|manifest| PathBuf::from(&manifest.capability.entrypoint))
    }
}
