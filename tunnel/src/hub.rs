use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::TlsAcceptor;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use anyhow::Result;
use tracing::{info, error};
use crate::bridge::relay_tcp;

pub struct Hub {
    agents: Arc<RwLock<HashMap<String, TcpStream>>>,
    tls_acceptor: TlsAcceptor,
}

impl Hub {
    pub fn new(tls_acceptor: TlsAcceptor) -> Self {
        Hub {
            agents: Arc::new(RwLock::new(HashMap::new())),
            tls_acceptor,
        }
    }

    pub async fn start(&self, control_port: u16, api_port: u16, video_port: u16) -> Result<()> {
        let agents = self.agents.clone();
        let tls_acceptor = self.tls_acceptor.clone();

        // Control channel listener (agent connections)
        let control_agents = agents.clone();
        let control_tls = tls_acceptor.clone();
        tokio::spawn(async move {
            if let Err(e) = Self::listen_control(control_port, control_agents, control_tls).await {
                error!("Control listener error: {}", e);
            }
        });

        // API forwarding listener
        let api_agents = agents.clone();
        tokio::spawn(async move {
            if let Err(e) = Self::listen_forward(api_port, api_agents, "api").await {
                error!("API listener error: {}", e);
            }
        });

        // Video forwarding listener
        let video_agents = agents.clone();
        tokio::spawn(async move {
            if let Err(e) = Self::listen_forward(video_port, video_agents, "video").await {
                error!("Video listener error: {}", e);
            }
        });

        info!("Hub started: control={}, api={}, video={}", control_port, api_port, video_port);
        Ok(())
    }

    async fn listen_control(
        port: u16,
        agents: Arc<RwLock<HashMap<String, TcpStream>>>,
        tls_acceptor: TlsAcceptor,
    ) -> Result<()> {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
        info!("Control listener on port {}", port);

        loop {
            let (socket, addr) = listener.accept().await?;
            info!("New connection from {}", addr);

            let tls_stream = match tls_acceptor.accept(socket).await {
                Ok(stream) => stream,
                Err(e) => {
                    error!("TLS handshake failed: {}", e);
                    continue;
                }
            };

            let agent_id = format!("agent-{}", addr);
            let mut agents_map = agents.write().await;
            agents_map.insert(agent_id.clone(), TcpStream::from_std(
                std::net::TcpStream::from(tls_stream)
            )?);

            info!("Agent registered: {}", agent_id);
        }
    }

    async fn listen_forward(
        port: u16,
        agents: Arc<RwLock<HashMap<String, TcpStream>>>,
        service: &str,
    ) -> Result<()> {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
        info!("{} listener on port {}", service, port);

        loop {
            let (socket, addr) = listener.accept().await?;
            info!("New {} request from {}", service, addr);

            let agents = agents.clone();
            tokio::spawn(async move {
                if let Err(e) = Self::forward_to_agent(socket, agents, service).await {
                    error!("Forward error: {}", e);
                }
            });
        }
    }

    async fn forward_to_agent(
        client: TcpStream,
        agents: Arc<RwLock<HashMap<String, TcpStream>>>,
        _service: &str,
    ) -> Result<()> {
        let agents_map = agents.read().await;

        // Get first available agent (in production, use load balancing)
        if let Some((agent_id, _)) = agents_map.iter().next() {
            info!("Forwarding to agent: {}", agent_id);
            // In production, establish connection to agent and relay
            // For now, just log the connection
        } else {
            error!("No agents available");
        }

        Ok(())
    }
}
