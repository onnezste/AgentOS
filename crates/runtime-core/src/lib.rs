pub mod capabilities;
pub mod config;
pub mod evolution;
pub mod experiments;
pub mod messages;
pub mod model_gateway;
pub mod policy;
pub mod proactive;
pub mod recovery;
pub mod store;
pub mod supervisor;
pub mod tool_gateway;
pub mod user_context;

pub fn runtime_name() -> &'static str {
    "self-evolving-agent-runtime"
}
