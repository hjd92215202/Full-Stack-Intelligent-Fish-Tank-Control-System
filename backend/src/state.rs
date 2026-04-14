use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeStatus {
    pub status: String, // "online" or "offline"
    pub last_seen: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub temp: f32,
    pub level: String, // "low", "normal", "high", "critical"
    pub pump_active: bool,
    pub auto_mode: bool,
    pub nodes: HashMap<String, NodeStatus>,
    pub emergency_locked: bool,
}

impl Default for AppState {
    fn default() -> Self {
        let mut nodes = HashMap::new();
        let now = Utc::now();
        nodes.insert("A".to_string(), NodeStatus {
            status: "offline".to_string(),
            last_seen: now,
        });
        nodes.insert("B".to_string(), NodeStatus {
            status: "offline".to_string(),
            last_seen: now,
        });
        nodes.insert("C".to_string(), NodeStatus {
            status: "offline".to_string(),
            last_seen: now,
        });

        AppState {
            temp: 0.0,
            level: "normal".to_string(),
            pump_active: false,
            auto_mode: true,
            nodes,
            emergency_locked: false,
        }
    }
}

impl AppState {
    pub fn update_node_heartbeat(&mut self, node: &str) {
        if let Some(node_status) = self.nodes.get_mut(node) {
            node_status.last_seen = Utc::now();
            node_status.status = "online".to_string();
        }
    }

    pub fn check_offline_nodes(&mut self, timeout_secs: i64) {
        let now = Utc::now();
        for node_status in self.nodes.values_mut() {
            let elapsed = (now - node_status.last_seen).num_seconds();
            if elapsed > timeout_secs {
                node_status.status = "offline".to_string();
            }
        }
    }
}
