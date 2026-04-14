use rumqttc::{AsyncClient, MqttOptions, Event, Packet};
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::state::AppState;
use tracing::{info, error};

pub async fn setup_mqtt(
    state: Arc<RwLock<AppState>>,
) -> Result<AsyncClient, Box<dyn std::error::Error>> {
    let mqtt_host = std::env::var("MQTT_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let mqtt_port = std::env::var("MQTT_PORT")
        .unwrap_or_else(|_| "1883".to_string())
        .parse::<u16>()?;

    let mut mqttoptions = MqttOptions::new("fishtank-backend", mqtt_host, mqtt_port);
    mqttoptions.set_keep_alive(std::time::Duration::from_secs(5));

    let (client, mut eventloop) = AsyncClient::new(mqttoptions, 10);

    // Subscribe to all fishtank topics
    client.subscribe("fishtank/temp", rumqttc::QoS::AtMostOnce).await?;
    client.subscribe("fishtank/level", rumqttc::QoS::AtMostOnce).await?;
    client.subscribe("fishtank/pump/state", rumqttc::QoS::AtMostOnce).await?;
    client.subscribe("fishtank/nodeA/heartbeat", rumqttc::QoS::AtMostOnce).await?;
    client.subscribe("fishtank/nodeB/heartbeat", rumqttc::QoS::AtMostOnce).await?;
    client.subscribe("fishtank/nodeC/heartbeat", rumqttc::QoS::AtMostOnce).await?;

    info!("MQTT subscriptions established");

    // Spawn event loop handler
    let state_clone = state.clone();
    tokio::spawn(async move {
        loop {
            match eventloop.poll().await {
                Ok(Event::Incoming(Packet::Publish(p))) => {
                    handle_publish(&state_clone, &p.topic, &p.payload).await;
                }
                Ok(Event::Incoming(Packet::ConnAck(_))) => {
                    info!("MQTT connected");
                }
                Ok(Event::Incoming(Packet::Disconnect)) => {
                    error!("MQTT disconnected");
                }
                Err(e) => {
                    error!("MQTT error: {}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                }
                _ => {}
            }
        }
    });

    Ok(client)
}

async fn handle_publish(state: &Arc<RwLock<AppState>>, topic: &str, payload: &[u8]) {
    let payload_str = String::from_utf8_lossy(payload);
    let mut state = state.write().await;

    match topic {
        "fishtank/temp" => {
            if let Ok(temp) = payload_str.parse::<f32>() {
                state.temp = temp;
                info!("Temperature updated: {}", temp);
            }
        }
        "fishtank/level" => {
            state.level = payload_str.to_string();
            info!("Water level updated: {}", payload_str);
        }
        "fishtank/pump/state" => {
            state.pump_active = payload_str == "ON";
            info!("Pump state updated: {}", payload_str);
        }
        "fishtank/nodeA/heartbeat" => {
            state.update_node_heartbeat("A");
            info!("Node A heartbeat received");
        }
        "fishtank/nodeB/heartbeat" => {
            state.update_node_heartbeat("B");
            info!("Node B heartbeat received");
        }
        "fishtank/nodeC/heartbeat" => {
            state.update_node_heartbeat("C");
            info!("Node C heartbeat received");
        }
        _ => {}
    }
}
