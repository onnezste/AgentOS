use anyhow::Result;
use clap::{Parser, Subcommand};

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
    Proposals {
        #[command(subcommand)]
        command: ProposalCommand,
    },
    Mode {
        #[command(subcommand)]
        command: ModeCommand,
    },
}

#[derive(Debug, Subcommand)]
enum ProposalCommand {
    List,
    Show { id: String },
    Approve { id: String },
    Reject { id: String },
}

#[derive(Debug, Subcommand)]
enum ModeCommand {
    Research { mode: String },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();
    match cli.command {
        Command::Status => {
            println!("{}", runtime_core::runtime_name());
        }
        Command::Proposals { command } => match command {
            ProposalCommand::List => println!("proposal listing will use the runtime store"),
            ProposalCommand::Show { id } => println!("show proposal {id}"),
            ProposalCommand::Approve { id } => println!("approve proposal {id}"),
            ProposalCommand::Reject { id } => println!("reject proposal {id}"),
        },
        Command::Mode { command } => match command {
            ModeCommand::Research { mode } => println!("research mode set request: {mode}"),
        },
    }
    Ok(())
}
