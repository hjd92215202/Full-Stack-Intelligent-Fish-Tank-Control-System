mod tls;
mod bridge;
mod hub;
mod agent;

use clap::{Parser, Subcommand};
use dotenv::dotenv;
use tracing_subscriber;
use anyhow::Result;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "Fish Tank Tunnel")]
#[command(about = "Private network penetration tunnel with mTLS")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(global = true, long, default_value = "info")]
    log_level: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Run as Hub (cloud-side)
    Hub {
        #[arg(long, default_value = "8000")]
        control_port: u16,

        #[arg(long, default_value = "8080")]
        api_port: u16,

        #[arg(long, default_value = "8081")]
        video_port: u16,

        #[arg(long)]
        cert: PathBuf,

        #[arg(long)]
        key: PathBuf,
    },

    /// Run as Agent (local-side)
    Agent {
        #[arg(long)]
        hub_addr: String,

        #[arg(long, default_value = "8000")]
        hub_port: u16,

        #[arg(long, default_value = "127.0.0.1:3000")]
        local_api: String,

        #[arg(long, default_value = "127.0.0.1:81")]
        local_video: String,

        #[arg(long)]
        ca_cert: PathBuf,

        #[arg(long)]
        cert: PathBuf,

        #[arg(long)]
        key: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    let cli = Cli::parse();

    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(cli.log_level.parse()?)
        .init();

    match cli.command {
        Commands::Hub { control_port, api_port, video_port, cert, key } => {
            run_hub(control_port, api_port, video_port, cert, key).await?;
        }
        Commands::Agent { hub_addr, hub_port, local_api, local_video, ca_cert, cert, key } => {
            run_agent(hub_addr, hub_port, local_api, local_video, ca_cert, cert, key).await?;
        }
    }

    Ok(())
}

async fn run_hub(
    control_port: u16,
    api_port: u16,
    video_port: u16,
    cert_path: PathBuf,
    key_path: PathBuf,
) -> Result<()> {
    let server_config = tls::load_server_config(
        cert_path.to_str().unwrap(),
        key_path.to_str().unwrap(),
    )?;

    let tls_acceptor = tokio_rustls::TlsAcceptor::from(server_config);
    let hub = hub::Hub::new(tls_acceptor);

    hub.start(control_port, api_port, video_port).await?;

    // Keep running
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
    }
}

async fn run_agent(
    hub_addr: String,
    hub_port: u16,
    local_api: String,
    local_video: String,
    ca_cert_path: PathBuf,
    cert_path: PathBuf,
    key_path: PathBuf,
) -> Result<()> {
    let client_config = tls::load_client_config(
        ca_cert_path.to_str().unwrap(),
        cert_path.to_str().unwrap(),
        key_path.to_str().unwrap(),
    )?;

    let tls_connector = tokio_rustls::TlsConnector::from(client_config);
    let agent = agent::Agent::new(hub_addr, hub_port, local_api, local_video, tls_connector);

    agent.start().await?;

    Ok(())
}
