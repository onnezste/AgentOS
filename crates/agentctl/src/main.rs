use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "agentctl")]
#[command(about = "Self-evolving agent runtime control CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Status,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Status => {
            println!("{}", runtime_core::runtime_name());
        }
    }

    Ok(())
}
