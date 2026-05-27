pub mod audit;
pub mod autonomous;
pub mod capabilities;
pub mod capability_registry;
pub mod config;
pub mod evolution;
pub mod experiments;
pub mod gap_analysis;
pub mod messages;
pub mod model_gateway;
pub mod model_resolver;
pub mod patch_generator;
pub mod policy;
pub mod proactive;
pub mod proactive_engine;
pub mod recovery;
pub mod rollback;
pub mod runtime;
pub mod store;
pub mod supervisor;
pub mod tool_gateway;
pub mod user_context;
pub mod web_research;

pub fn runtime_name() -> &'static str {
    "self-evolving-agent-runtime"
}

pub fn find_project_root() -> std::path::PathBuf {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for ancestor in manifest_dir.ancestors() {
        if ancestor.join("capabilities/installed").exists() {
            return ancestor.to_path_buf();
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("capabilities/installed").exists() {
            return cwd;
        }
    }

    manifest_dir
        .ancestors()
        .find(|ancestor| ancestor.join("Cargo.toml").exists())
        .unwrap_or(manifest_dir)
        .to_path_buf()
}
