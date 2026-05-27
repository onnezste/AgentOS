use runtime_core::messages::{Proposal, RiskLevel};
use runtime_core::rollback::{apply_patches_from_experiment, backup_files, rollback_proposal, write_backup_manifest};
use serde_json::json;
use std::fs;
use tempfile::tempdir;

#[test]
fn backup_and_rollback_restores_original_content() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let target = root.join("state/patch.txt");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "original").unwrap();

    let relative = vec!["state/patch.txt".into()];
    let manifest = backup_files(root, "prop-1", &relative).unwrap();
    write_backup_manifest(&manifest).unwrap();
    fs::write(&target, "modified").unwrap();

    let restored = rollback_proposal(root, "prop-1", &relative).unwrap();
    assert_eq!(restored, relative);
    assert_eq!(fs::read_to_string(&target).unwrap(), "original");
}

#[test]
fn apply_patches_from_experiment_writes_files() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let experiment = root.join("state/experiments/exp-1");
    let patches = experiment.join("patches");
    fs::create_dir_all(&patches).unwrap();
    fs::write(patches.join("note.txt"), "hello").unwrap();

    let proposal = Proposal::new(
        "test",
        "note.txt",
        RiskLevel::Low,
        json!({ "experiment_path": experiment.to_string_lossy() }),
    );

    let (applied, _backup) = apply_patches_from_experiment(root, &proposal).unwrap();
    assert!(applied.contains(&"note.txt".into()));
    assert_eq!(
        fs::read_to_string(root.join("note.txt")).unwrap(),
        "hello"
    );
}
