use axum::extract::ws::{Message, WebSocket};
use tracing::error;
use uuid::Uuid;

use crate::{
    config::AppState,
    models::{RebuttalPayload, WsIncomingTurn, WsOutgoingEvent},
    services::llm,
};

pub async fn handle_socket(mut socket: WebSocket, session_id: Uuid, state: AppState) {
    while let Some(Ok(msg)) = socket.recv().await {
        let raw_text = match msg {
            Message::Text(t) => t.to_string(),
            Message::Close(frame) => {
                let _ = socket.send(Message::Close(frame)).await;
                break;
            }
            _ => continue,
        };

        let incoming: WsIncomingTurn = match serde_json::from_str(&raw_text) {
            Ok(v) => v,
            Err(e) => {
                let _ = send_ws_event(
                    &mut socket,
                    &WsOutgoingEvent {
                        event_type: "error".into(),
                        speaker: None,
                        transcript: None,
                        rebuttal: None,
                        message: Some(format!("Invalid JSON payload: {}", e)),
                    },
                )
                .await;
                continue;
            }
        };

        let speaker = incoming.speaker.trim().to_lowercase();
        let text = incoming.text.trim().to_string();
        if text.is_empty() {
            continue;
        }

        let mut rebuttal_json_val: Option<serde_json::Value> = None;
        let mut rebuttal_struct: Option<RebuttalPayload> = None;

        if speaker == "prospect" {
            let reb = llm::generate_rebuttal(&state, session_id, &text).await;
            rebuttal_json_val = serde_json::to_value(&reb).ok();
            rebuttal_struct = Some(reb);
        }

        let intent_label = rebuttal_struct.as_ref().map(|r| r.intent.clone());

        if let Err(e) = sqlx::query(
            r#"
            INSERT INTO call_turns (session_id, speaker, transcript, detected_intent, rebuttal_json)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(session_id)
        .bind(&speaker)
        .bind(&text)
        .bind(intent_label)
        .bind(rebuttal_json_val)
        .execute(&state.db)
        .await
        {
            error!("Failed to persist turn: {}", e);
            continue;
        }

        let _ = send_ws_event(
            &mut socket,
            &WsOutgoingEvent {
                event_type: "turn_saved".into(),
                speaker: Some(speaker),
                transcript: Some(text),
                rebuttal: None,
                message: None,
            },
        )
        .await;

        if let Some(reb) = rebuttal_struct {
            let _ = send_ws_event(
                &mut socket,
                &WsOutgoingEvent {
                    event_type: "rebuttal".into(),
                    speaker: Some("prospect".into()),
                    transcript: None,
                    rebuttal: Some(reb),
                    message: None,
                },
            )
            .await;
        }
    }
}

async fn send_ws_event(socket: &mut WebSocket, event: &WsOutgoingEvent) -> Result<(), axum::Error> {
    let serialized = serde_json::to_string(event).unwrap_or_else(|_| "{}".into());
    socket.send(Message::Text(serialized.into())).await
}
