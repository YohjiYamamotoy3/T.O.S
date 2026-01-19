use axum::{
    extract::{ws::WebSocket, Extension, WebSocketUpgrade},
    response::Response,
};
use futures::{SinkExt, StreamExt};
use serde_json::json;
use std::sync::Arc;

use crate::api::AppState;

pub async fn ws_handler(ws: WebSocketUpgrade, Extension(state): Extension<Arc<AppState>>) -> Response {
    ws.on_upgrade(|socket| handle(socket, state))
}

async fn handle(socket: WebSocket, state: Arc<AppState>) {
    let (mut tx, mut rx) = socket.split();

    let tick_state = state.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));
        loop {
            interval.tick().await;

            let sats = tick_state.satellites.read().await;
            let payload: Vec<_> = sats
                .iter()
                .map(|s| {
                    json!({
                        "id": s.id.to_string(),
                        "name": s.name,
                        "color": s.color,
                        "position": [s.state.r.x, s.state.r.y, s.state.r.z],
                        "velocity": [s.state.v.x, s.state.v.y, s.state.v.z]
                    })
                })
                .collect();

            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis();

            let msg = json!({ "type": "update", "satellites": payload, "ts": now_ms });
            let text = serde_json::to_string(&msg).unwrap();

            if tx
                .send(axum::extract::ws::Message::Text(text))
                .await
                .is_err()
            {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = rx.next().await {
        if let axum::extract::ws::Message::Text(_text) = msg {
            // ignoring client messages for now
        }
    }
}

