use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub scanned_at: DateTime<Utc>,
    pub root: PathBuf,
    pub modules_scanned: usize,
    pub files_scanned: usize,
    pub gaps: Vec<AuditGap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditGap {
    pub id: String,
    pub category: String,
    pub description: String,
    pub target_area: String,
    pub severity: String,
}

const EXPECTED_WORKERS: &[(&str, &str, &str)] = &[
    (
        "coding_agent",
        "Coding agent should generate real patches from audit and web research context",
        "workers/coding_agent",
    ),
    (
        "web_research_agent",
        "Dedicated web research worker for external capability discovery",
        "workers/web_research_agent",
    ),
    (
        "architect_agent",
        "Architect agent should plan structural improvements before patching",
        "workers/architect_agent",
    ),
];

const DESIGN_CHECKLIST: &[(&str, &str, &str, &str)] = &[
    (
        "proactive_not_wired",
        "proactive",
        "Proactive assistance is not wired into runtime failure handling or inbox delivery",
        "crates/runtime-core/src/proactive_engine",
    ),
    (
        "verify_missing",
        "evolution",
        "Post-apply verification and rollback path is missing or incomplete",
        "crates/runtime-core/src/rollback",
    ),
    (
        "llm_patch_missing",
        "evolution",
        "LLM-driven patch generation is not used during experiment.patch",
        "crates/runtime-core/src/patch_generator",
    ),
];

pub struct SelfAuditor {
    root: PathBuf,
}

impl SelfAuditor {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    pub fn audit(&self) -> Result<AuditReport> {
        let mut gaps = Vec::new();
        let mut files_scanned = 0;

        self.check_missing_workers(&mut gaps);
        self.check_design_checklist(&mut gaps);
        self.check_capability_coverage(&mut gaps);
        files_scanned += self.scan_tree(&self.root.join("crates/runtime-core/src"), &mut gaps, "rust")?;
        files_scanned += self.scan_tree(&self.root.join("workers"), &mut gaps, "python")?;
        self.check_todos_and_fixmes(&mut gaps, &mut files_scanned);

        Ok(AuditReport {
            scanned_at: Utc::now(),
            root: self.root.clone(),
            modules_scanned: gaps.len(),
            files_scanned,
            gaps,
        })
    }

    fn check_missing_workers(&self, gaps: &mut Vec<AuditGap>) {
        for (name, description, target) in EXPECTED_WORKERS {
            let path = self.root.join("workers").join(name).join("main.py");
            if !path.exists() {
                gaps.push(AuditGap {
                    id: format!("missing_worker_{name}"),
                    category: "worker".into(),
                    description: (*description).into(),
                    target_area: (*target).into(),
                    severity: "high".into(),
                });
            }
        }
    }

    fn check_design_checklist(&self, gaps: &mut Vec<AuditGap>) {
        let runtime_src = std::fs::read_to_string(
            self.root.join("crates/runtime-core/src/runtime.rs"),
        )
        .unwrap_or_default();

        if !runtime_src.contains("ProactiveEngine") {
            gaps.push(AuditGap {
                id: "proactive_not_wired".into(),
                category: "proactive".into(),
                description: DESIGN_CHECKLIST[0].2.into(),
                target_area: "crates/runtime-core/src/proactive_engine".into(),
                severity: "high".into(),
            });
        }
        if !runtime_src.contains("proposal.verify") {
            gaps.push(AuditGap {
                id: "verify_missing".into(),
                category: "evolution".into(),
                description: DESIGN_CHECKLIST[1].2.into(),
                target_area: "crates/runtime-core/src/rollback".into(),
                severity: "high".into(),
            });
        }
        if !runtime_src.contains("PatchGenerator") {
            gaps.push(AuditGap {
                id: "llm_patch_missing".into(),
                category: "evolution".into(),
                description: DESIGN_CHECKLIST[2].2.into(),
                target_area: "crates/runtime-core/src/patch_generator".into(),
                severity: "high".into(),
            });
        }
    }

    fn check_capability_coverage(&self, gaps: &mut Vec<AuditGap>) {
        let cap_dir = self.root.join("capabilities/installed");
        let count = cap_dir
            .exists()
            .then(|| {
                std::fs::read_dir(&cap_dir)
                    .map(|entries| entries.filter_map(Result::ok).count())
                    .unwrap_or(0)
            })
            .unwrap_or(0);

        if count < 3 {
            gaps.push(AuditGap {
                id: "low_capability_coverage".into(),
                category: "capability".into(),
                description: format!(
                    "Only {count} capability manifest(s) installed; add manifests for autonomous workers"
                ),
                target_area: "capabilities/installed".into(),
                severity: "medium".into(),
            });
        }
    }

    fn scan_tree(&self, dir: &Path, gaps: &mut Vec<AuditGap>, kind: &str) -> Result<usize> {
        let mut count = 0;
        if !dir.exists() {
            return Ok(0);
        }

        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                count += self.scan_tree(&path, gaps, kind)?;
                continue;
            }

            let ext = path.extension().and_then(|value| value.to_str()).unwrap_or("");
            let expected_ext = if kind == "rust" { "rs" } else { "py" };
            if ext != expected_ext {
                continue;
            }

            count += 1;
            let content = std::fs::read_to_string(&path)?;
            if content.contains("ModuleReady") {
                gaps.push(AuditGap {
                    id: format!("stub_{}", path.file_name().unwrap().to_string_lossy()),
                    category: "stub".into(),
                    description: format!(
                        "Placeholder stub detected in {}",
                        path.strip_prefix(&self.root)
                            .unwrap_or(&path)
                            .display()
                    ),
                    target_area: path
                        .strip_prefix(&self.root)
                        .unwrap_or(&path)
                        .display()
                        .to_string(),
                    severity: "medium".into(),
                });
            }
        }

        Ok(count)
    }

    fn check_todos_and_fixmes(&self, gaps: &mut Vec<AuditGap>, files_scanned: &mut usize) {
        let mut seen = HashSet::new();
        for dir in [
            self.root.join("crates/runtime-core/src"),
            self.root.join("workers"),
        ] {
            if !dir.exists() {
                continue;
            }
            for entry in walk_files(&dir) {
                *files_scanned += 1;
                let Ok(content) = std::fs::read_to_string(&entry) else {
                    continue;
                };
                for (idx, line) in content.lines().enumerate() {
                    let upper = line.to_uppercase();
                    if upper.contains("TODO") || upper.contains("FIXME") {
                        let relative = entry
                            .strip_prefix(&self.root)
                            .unwrap_or(&entry)
                            .display()
                            .to_string();
                        let id = format!("todo_{relative}_{idx}");
                        if seen.insert(id.clone()) {
                            gaps.push(AuditGap {
                                id,
                                category: "debt".into(),
                                description: format!("Technical debt marker in {relative}: {}", line.trim()),
                                target_area: relative,
                                severity: "low".into(),
                            });
                        }
                    }
                }
            }
        }
    }
}

fn walk_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if !dir.exists() {
        return files;
    }
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk_files(&path));
        } else {
            files.push(path);
        }
    }
    files
}
