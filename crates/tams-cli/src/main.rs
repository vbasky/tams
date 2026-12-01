//! Simple CLI to exercise a TAMS store.
//!
//! Set `TAMS_URL` (and optionally `TAMS_TOKEN`) or pass `--url` / `--token`.

use std::process::ExitCode;

use clap::{Parser, Subcommand};
use tams::Client;
use uuid::Uuid;

#[derive(Parser)]
#[command(name = "tams", about = "Talk to a TAMS store")]
struct Cli {
    /// TAMS base URL (or set TAMS_URL)
    #[arg(long, env = "TAMS_URL")]
    url: String,

    /// Bearer token (or set TAMS_TOKEN)
    #[arg(long, env = "TAMS_TOKEN")]
    token: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// GET /service
    Service,
    /// GET /sources
    Sources,
    /// GET /sources/{id}
    Source { id: Uuid },
    /// GET /flows
    Flows,
    /// GET /flows/{id}
    Flow { id: Uuid },
    /// GET /flows/{id}/segments
    Segments {
        flow_id: Uuid,
        /// Timerange, e.g. [0:0_60:0)
        #[arg(long)]
        timerange: Option<String>,
    },
    /// GET /service/storage-backends
    Storage,
    /// GET /service/profiles
    Profiles,
}

#[tokio::main]
async fn main() -> ExitCode {
    if let Err(e) = run().await {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

async fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let client = match &cli.token {
        Some(token) => Client::with_bearer_token(&cli.url, token)?,
        None => Client::new(&cli.url)?,
    };

    match cli.command {
        Command::Service => {
            let service = client.get_service().await?;
            println!("{}", serde_json::to_string_pretty(&service)?);
        }
        Command::Sources => {
            let sources = client.list_sources().await?;
            println!("{}", serde_json::to_string_pretty(&sources)?);
        }
        Command::Source { id } => {
            let source = client.get_source(id).await?;
            println!("{}", serde_json::to_string_pretty(&source)?);
        }
        Command::Flows => {
            let flows = client.list_flows().await?;
            println!("{}", serde_json::to_string_pretty(&flows)?);
        }
        Command::Flow { id } => {
            let flow = client.get_flow(id).await?;
            println!("{}", serde_json::to_string_pretty(&flow)?);
        }
        Command::Segments { flow_id, timerange } => {
            let segs = client
                .list_segments(flow_id, timerange.as_deref())
                .await?;
            println!("{}", serde_json::to_string_pretty(&segs)?);
        }
        Command::Storage => {
            let backends = client.list_storage_backends().await?;
            println!("{}", serde_json::to_string_pretty(&backends)?);
        }
        Command::Profiles => {
            let profiles = client.list_profiles().await?;
            println!("{}", serde_json::to_string_pretty(&profiles)?);
        }
    }
    Ok(())
}
