use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub proposal_id: String,
    pub backup_dir: PathBuf,
    pub files: Vec<String>,
}

pub fn backup_files(root: &Path, proposal_id: &str, relative_files: &[String]) -> Result<BackupManifest> {
    let backup_dir = root.join("state/backups").join(proposal_id);
    std::fs::create_dir_all(&backup_dir)?;

    let mut backed_up = Vec::new();
    for relative in relative_files {
        let source = root.join(relative);
        if !source.exists() {
            continue;
        }
        let target = backup_dir.join(relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&source, &target)?;
        backed_up.push(relative.clone());
    }

    Ok(BackupManifest {
        proposal_id: proposal_id.to_string(),
        backup_dir,
        files: backed_up,
    })
}

pub fn restore_backup(root: &Path, manifest: &BackupManifest) -> Result<Vec<String>> {
    let mut restored = Vec::new();
    for relative in &manifest.files {
        let backup_path = manifest.backup_dir.join(relative);
        let target = root.join(relative);
        if !backup_path.exists() {
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&backup_path, &target)?;
        restored.push(relative.clone());
    }
    Ok(restored)
}

pub fn remove_applied_files(root: &Path, applied_files: &[String]) -> Result<()> {
    for relative in applied_files {
        let path = root.join(relative);
        if path.exists() {
            std::fs::remove_file(&path).with_context(|| format!("remove applied file {}", path.display()))?;
        }
    }
    Ok(())
}

pub fn rollback_proposal(
    root: &Path,
    proposal_id: &str,
    applied_files: &[String],
) -> Result<Vec<String>> {
    let manifest_path = root
        .join("state/backups")
        .join(proposal_id)
        .join("MANIFEST.json");

    if manifest_path.exists() {
        let raw = std::fs::read_to_string(&manifest_path)?;
        let manifest: BackupManifest = serde_json::from_str(&raw)?;
        return restore_backup(root, &manifest);
    }

    remove_applied_files(root, applied_files)?;
    Ok(Vec::new())
}

pub fn write_backup_manifest(manifest: &BackupManifest) -> Result<()> {
    std::fs::write(
        manifest.backup_dir.join("MANIFEST.json"),
        serde_json::to_vec_pretty(manifest)?,
    )?;
    Ok(())
}

pub fn apply_patches_from_experiment(
    root: &Path,
    proposal: &crate::messages::Proposal,
) -> Result<(Vec<String>, BackupManifest)> {
    let experiment_path = proposal
        .evidence
        .get("experiment_path")
        .and_then(|value| value.as_str())
        .map(PathBuf::from)
        .ok_or_else(|| anyhow!("proposal missing experiment_path evidence"))?;

    let patches_dir = experiment_path.join("patches");
    if !patches_dir.exists() {
        return Ok((
            Vec::new(),
            BackupManifest {
                proposal_id: proposal.id.to_string(),
                backup_dir: root.join("state/backups").join(proposal.id.to_string()),
                files: Vec::new(),
            },
        ));
    }

    let mut to_apply = Vec::new();
    for entry in walk_files(&patches_dir)? {
        let relative = entry
            .strip_prefix(&patches_dir)
            .unwrap_or(entry.as_path())
            .to_string_lossy()
            .replace('\\', "/");

        if relative == "MANIFEST.json" || relative.ends_with("README.md") {
            continue;
        }
        to_apply.push(relative);
    }

    let mut pre_existing = Vec::new();
    for relative in &to_apply {
        if root.join(relative).exists() {
            pre_existing.push(relative.clone());
        }
    }

    let backup = backup_files(root, &proposal.id.to_string(), &pre_existing)?;
    write_backup_manifest(&backup)?;

    let mut applied = Vec::new();
    for relative in to_apply {
        let source = patches_dir.join(&relative);
        let target = root.join(&relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&source, &target)?;
        applied.push(relative);
    }

    Ok((applied, backup))
}

fn walk_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !dir.exists() {
        return Ok(files);
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk_files(&path)?);
        } else {
            files.push(path);
        }
    }
    Ok(files)
}
