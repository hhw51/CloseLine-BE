use uuid::Uuid;

use crate::{config::AppState, models::ScorecardResult};

pub async fn send_scorecard_summary(
    state: &AppState,
    session_id: Uuid,
    scorecard: &ScorecardResult,
) {
    let Some(webhook_url) = &state.whatsapp_webhook_url else {
        return;
    };

    let _ = state
        .http
        .post(webhook_url)
        .json(&serde_json::json!({
            "session_id": session_id,
            "overall_score": scorecard.overall_score,
            "weaknesses": scorecard.weaknesses,
            "best_rewrite": scorecard.best_rewrite,
            "summary": scorecard.summary
        }))
        .send()
        .await;
}
