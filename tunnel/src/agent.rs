use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsConnector;
use std::sync::Arc;
use anyhow::Result;
use tracing::{info, error};
use crate::bridge::relay_tcp;

pub struct Agent {
    hub_addr: String,
    hub_port: u16,
    local_api_addr: String,
    local_video_addr: String,
    tls_connector: TlsConnector,
}

impl Agent {
    pub fn new(
        hub_addr: String,
        hub_port: u16,
        local_api_addr: String,
        local_video_addr: String,
        tls_connector: TlsConnector,
    ) -> Self {
        Agent {
            hub_addr,
            hub_port,
            local_api_addr,
            local_video_addr,
            tls_connector,
        }
    }

    pub async fn start(&self) -> Result<()> {
        // Connect to hub via mTLS
        let hub_socket = TcpStream::connect(format!("{}:{}", self.hub_addr, self.hub_port)).await?;

        let server_name = rustls::ServerName::try_from("hub.fishtank.local")
            .map_err(|_| anyhow::anyhow!("Invalid server name"))?;

        let tls_stream = self.tls_connector.connect(server_name, hub_socket).await?;
        info!("Connected to hub via mTLS");

        // Listen for local connections and forward through tunnel
        let api_listener = TcpListener::bind(&self.local_api_addr).await?;
        let video_listener = TcpListener::bind(&self.local_video_addr).await?;

        info!("Agent listening on {} (API) and {} (Video)", self.local_api_addr, self.local_video_addr);

        // Accept API connections
        let api_hub_addr = self.hub_addr.clone();
        tokio::spawn(async move {
            loop {
                match api_listener.accept().await {
                    Ok((socket, addr)) => {
                        info!("API request from {}", addr);
                        let hub_addr = api_hub_addr.clone();
                        tokio::spawn(async move {
                            if let Err(e) = Self::forward_to_hub(socket, &hub_addr, 8080).await {
                                error!("API forward error: {}", e);
                            }
                        });
                    }
                    Err(e) => error!("Accept error: {}", e),
                }
            }
        });

        // Accept video connections
        let video_hub_addr = self.hub_addr.clone();
        tokio::spawn(async move {
            loop {
                match video_listener.accept().await {
                    Ok((socket, addr)) => {
                        info!("Video request from {}", addr);
                        let hub_addr = video_hub_addr.clone();
                        tokio::spawn(async move {
                            if let Err(e) = Self::forward_to_hub(socket, &hub_addr, 8081).await {
                                error!("Video forward error: {}", e);
                            }
                        });
                    }
                    Err(e) => error!("Accept error: {}", e),
                }
            }
        });

        // Keep agent running
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
        }
    }

    async fn forward_to_hub(client: TcpStream, hub_addr: &str, hub_port: u16) -> Result<()> {
        let server = TcpStream::connect(format!("{}:{}", hub_addr, hub_port)).await?;
        relay_tcp(client, server).await?;
        Ok(())
    }
}
