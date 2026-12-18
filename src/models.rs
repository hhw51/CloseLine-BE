use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateSessionRequest {
    pub playbook_id: Option<Uuid>,
    pub rep_name: Option<String>,
    pub prospect_label: Option<String>,
}

#[derive(Serialize)]
pub struct CreateSessionResponse {
    pub session_id: Uuid,
    pub status: String,
}

#[derive(Deserialize)]
pub struct WsIncomingTurn {
    pub speaker: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct RebuttalPayload {
    pub intent: String,
    pub primary_rebuttal: String,
    pub follow_up_question: String,
    pub coaching_tip: String,
}

#[derive(Serialize)]
pub struct WsOutgoingEvent {
    pub event_type: String,
    pub speaker: Option<String>,
    pub transcript: Option<String>,
    pub rebuttal: Option<RebuttalPayload>,
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ScorecardResult {
    pub overall_score: i32,
    pub discovery_score: i32,
    pub objection_score: i32,
    pub control_score: i32,
    pub weaknesses: Vec<String>,
    pub best_rewrite: String,
    pub summary: String,
}

#[derive(sqlx::FromRow)]
pub struct TurnRow {
    pub speaker: String,
    pub transcript: String,
}
