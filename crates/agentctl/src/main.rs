use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use runtime_core::capability_registry::CapabilityRegistry;
use runtime_core::config::RuntimeConfig;
use runtime_core::messages::{ProposalStatus, Task};
use runtime_core::recovery::RecoveryLauncher;
use runtime_core::runtime::{ProcessOutcome, Runtime};
use runtime_core::store::RuntimeStore;
use serde_json::json;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Parser)]
#[command(name = "agentctl")]
#[command(about = "Local self-evolving agent runtime controller")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Status,
    Start,
    Stop,
    Runtime {
        #[command(subcommand)]
        command: RuntimeCommand,
    },
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    Proposals {
        #[command(subcommand)]
        command: ProposalCommand,
    },
    Mode {
        #[command(subcommand)]
        command: ModeCommand,
    },
    Capabilities {
        #[command(subcommand)]
        command: CapabilityCommand,
    },
}

#[derive(Debug, Subcommand)]
enum RuntimeCommand {
    Once,
    Run,
}

#[derive(Debug, Subcommand)]
enum TaskCommand {
    EnqueueShortfall {
        #[arg(long)]
        reason: String,
    },
    List {
        #[arg(long, default_value_t = 20)]
        limit: i64,
    },
}

#[derive(Debug, Subcommand)]
enum ProposalCommand {
    List {
        #[arg(long, default_value_t = 20)]
        limit: i64,
    },
    Show {
        id: String,
    },
    Approve {
        id: String,
    },
    Reject {
        id: String,
    },
    Apply {
        id: String,
    },
}

#[derive(Debug, Subcommand)]
enum ModeCommand {
    Research { mode: String },
}

#[derive(Debug, Subcommand)]
enum CapabilityCommand {
    List,
}

struct App {
    root: PathBuf,
    config: RuntimeConfig,
}

impl App {
    fn new() -> Result<Self> {
        let root = runtime_core::find_project_root();
        let config = RuntimeConfig::load(&root)?;
        Ok(Self { root, config })
    }

    async fn runtime(&self) -> Result<Runtime> {
        Runtime::bootstrap(self.config.clone()).await
    }

    async fn store(&self) -> Result<RuntimeStore> {
        let store = RuntimeStore::connect(&self.config.database_url).await?;
        store.initialize().await?;
        Ok(store)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();
    let app = App::new()?;

    match cli.command {
        Command::Status => app.status().await?,
        Command::Start => app.start()?,
        Command::Stop => app.stop()?,
        Command::Runtime { command } => match command {
            RuntimeCommand::Once => app.runtime_once().await?,
            RuntimeCommand::Run => app.runtime_run().await?,
        },
        Command::Task { command } => match command {
            TaskCommand::EnqueueShortfall { reason } => app.enqueue_shortfall(reason).await?,
            TaskCommand::List { limit } => app.list_tasks(limit).await?,
        },
        Command::Proposals { command } => match command {
            ProposalCommand::List { limit } => app.list_proposals(limit).await?,
            ProposalCommand::Show { id } => app.show_proposal(id).await?,
            ProposalCommand::Approve { id } => app.approve_proposal(id).await?,
            ProposalCommand::Reject { id } => app.reject_proposal(id).await?,
            ProposalCommand::Apply { id } => app.apply_proposal(id).await?,
        },
        Command::Mode { command } => match command {
            ModeCommand::Research { mode } => app.set_research_mode(mode).await?,
        },
        Command::Capabilities { command } => match command {
            CapabilityCommand::List => app.list_capabilities()?,
        },
    }

    Ok(())
}

impl App {
    async fn status(&self) -> Result<()> {
        let launcher = RecoveryLauncher::new(&self.config);
        let running = launcher.is_running(&self.config.pid_file());
        let store = self.store().await?;
        let tasks = store.list_tasks(100).await?;
        let proposals = store.list_proposals(100).await?;
        let queued = tasks
            .iter()
            .filter(|task| task.status == runtime_core::messages::TaskStatus::Queued)
            .count();
        let research_mode = store
            .get_setting("research.mode")
            .await?
            .unwrap_or_else(|| "scheduled".into());

        println!("{}", runtime_core::runtime_name());
        println!("root: {}", self.root.display());
        println!("database: {}", self.config.database_url);
        println!("runtime: {}", if running { "running" } else { "stopped" });
        println!("queued_tasks: {queued}");
        println!("proposals: {}", proposals.len());
        println!("research_mode: {research_mode}");
        println!(
            "autonomous: {} (interval {}s, web_search: {})",
            if self.config.autonomous.enabled {
                "enabled"
            } else {
                "disabled"
            },
            self.config.autonomous.audit_interval_secs,
            self.config.autonomous.web_search_enabled
        );
        if let Ok(Some(last)) = store.get_setting("autonomous.last_cycle_at").await {
            println!("autonomous_last_cycle: {last}");
        }
        Ok(())
    }

    fn start(&self) -> Result<()> {
        let launcher = RecoveryLauncher::new(&self.config);
        if launcher.is_running(&self.config.pid_file()) {
            println!("runtime already running");
            return Ok(());
        }

        let pid = launcher.start_runtime_daemon()?;
        launcher.write_pid_file(&self.config.pid_file(), pid)?;
        println!("runtime started with pid {pid}");
        Ok(())
    }

    fn stop(&self) -> Result<()> {
        let launcher = RecoveryLauncher::new(&self.config);
        if !self.config.pid_file().exists() {
            println!("runtime is not running");
            return Ok(());
        }

        launcher.stop_runtime(&self.config.pid_file())?;
        println!("runtime stopped");
        Ok(())
    }

    async fn runtime_once(&self) -> Result<()> {
        let runtime = self.runtime().await?;
        match runtime.process_once().await? {
            ProcessOutcome::Idle => println!("no queued tasks"),
            ProcessOutcome::Processed {
                task_id,
                kind,
                status,
            } => println!("processed task {task_id} ({kind}) -> {status:?}"),
        }
        Ok(())
    }

    async fn runtime_run(&self) -> Result<()> {
        let runtime = self.runtime().await?;
        let pid = std::process::id();
        let launcher = RecoveryLauncher::new(&self.config);
        launcher.write_pid_file(&self.config.pid_file(), pid)?;

        let pid_file = self.config.pid_file();
        tokio::spawn(async move {
            if let Ok(()) = tokio::signal::ctrl_c().await {
                let _ = std::fs::remove_file(pid_file);
                std::process::exit(0);
            }
        });

        if let Err(error) = runtime.run_foreground().await {
            let _ = std::fs::remove_file(self.config.pid_file());
            return Err(error);
        }

        Ok(())
    }

    async fn enqueue_shortfall(&self, reason: String) -> Result<()> {
        let runtime = self.runtime().await?;
        let task = Task::new("research.shortfall", json!({ "reason": reason }));
        let id = runtime.enqueue(task).await?;
        println!("enqueued task {id}");
        Ok(())
    }

    async fn list_tasks(&self, limit: i64) -> Result<()> {
        let store = self.store().await?;
        for task in store.list_tasks(limit).await? {
            println!(
                "{} {} {:?} {}",
                task.id, task.kind, task.status, task.created_at
            );
        }
        Ok(())
    }

    async fn list_proposals(&self, limit: i64) -> Result<()> {
        let store = self.store().await?;
        for proposal in store.list_proposals(limit).await? {
            println!(
                "{} [{:?}] {} ({:?})",
                proposal.id, proposal.status, proposal.title, proposal.risk_level
            );
        }
        Ok(())
    }

    async fn show_proposal(&self, id: String) -> Result<()> {
        let store = self.store().await?;
        let uuid = Uuid::parse_str(&id).context("invalid proposal id")?;
        let proposal = store
            .get_proposal(uuid)
            .await?
            .ok_or_else(|| anyhow::anyhow!("proposal not found"))?;
        println!("{}", serde_json::to_string_pretty(&proposal)?);
        Ok(())
    }

    async fn approve_proposal(&self, id: String) -> Result<()> {
        let store = self.store().await?;
        let uuid = Uuid::parse_str(&id).context("invalid proposal id")?;
        store
            .update_proposal_status(uuid, ProposalStatus::Approved)
            .await?;
        println!("approved proposal {uuid}");
        Ok(())
    }

    async fn reject_proposal(&self, id: String) -> Result<()> {
        let store = self.store().await?;
        let uuid = Uuid::parse_str(&id).context("invalid proposal id")?;
        store
            .update_proposal_status(uuid, ProposalStatus::Rejected)
            .await?;
        println!("rejected proposal {uuid}");
        Ok(())
    }

    async fn apply_proposal(&self, id: String) -> Result<()> {
        let runtime = self.runtime().await?;
        let uuid = Uuid::parse_str(&id).context("invalid proposal id")?;
        let task = Task::new("proposal.apply", json!({ "proposal_id": uuid }));
        let task_id = runtime.enqueue(task).await?;
        println!("enqueued apply task {task_id}");
        Ok(())
    }

    async fn set_research_mode(&self, mode: String) -> Result<()> {
        let store = self.store().await?;
        store.set_setting("research.mode", &mode).await?;
        println!("research mode set to {mode}");
        Ok(())
    }

    fn list_capabilities(&self) -> Result<()> {
        let registry = CapabilityRegistry::load_from_dir(&self.config.capabilities_dir)?;
        for manifest in registry.list() {
            println!(
                "{} {} ({}) -> {}",
                manifest.capability.id,
                manifest.capability.version,
                manifest.capability.risk_level,
                manifest.capability.entrypoint
            );
        }
        Ok(())
    }
}
