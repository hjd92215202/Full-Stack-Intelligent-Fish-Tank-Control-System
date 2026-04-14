use std::sync::Arc;
use tokio::sync::RwLock;
use crate::state::AppState;
use tracing::info;

pub async fn start_monitor(state: Arc<RwLock<AppState>>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(5));

        loop {
            interval.tick().await;

            let mut state = state.write().await;
            state.check_offline_nodes(30);

            // Log node statuses
            for (node, status) in &state.nodes {
                info!("Node {}: {} (last seen: {})", node, status.status, status.last_seen);
            }

            // If any node is offline and emergency not already locked, could trigger alerts
            let any_offline = state.nodes.values().any(|n| n.status == "offline");
            if any_offline {
                info!("WARNING: One or more nodes are offline");
            }
        }
    });
}
