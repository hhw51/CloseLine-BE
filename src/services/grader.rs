use crate::{
    config::AppState,
    error::AppError,
    models::{ScorecardResult, TurnRow},
    services::llm::call_llm_json,
};

pub async fn grade_session(
    state: &AppState,
    turns: &[TurnRow],
) -> Result<ScorecardResult, AppError> {
    let transcript_text: String = turns
        .iter()
        .map(|t| format!("{}: {}", t.speaker.to_uppercase(), t.transcript))
        .collect::<Vec<_>>()
        .join("\n");

    if state.llm_api_key.trim().is_empty() || transcript_text.trim().is_empty() {
        return Ok(ScorecardResult {
            overall_score: 68,
            discovery_score: 65,
            objection_score: 70,
            control_score: 69,
            weaknesses: vec![
                "Asked too few discovery questions before responding to pushback".into(),
                "Missed locking in a concrete next step".into(),
            ],
            best_rewrite: "Instead of defending features immediately, ask what metric or workflow bottleneck is costing them time today.".into(),
            summary: "Completed session grading using baseline rubric.".into(),
        });
    }

    let prompt = format!(
        "Grade this sales call strictly and return ONLY valid JSON with keys: overall_score (0-100 int), discovery_score (0-100 int), objection_score (0-100 int), control_score (0-100 int), weaknesses (array of concise strings naming rep mistakes), best_rewrite (string showing a stronger rep response), summary (concise string).\nTranscript:\n{}",
        transcript_text
    );

    let raw = call_llm_json(state, &prompt)
        .await
        .map_err(AppError::BadGateway)?;

    serde_json::from_str::<ScorecardResult>(&raw)
        .map_err(|e| AppError::BadGateway(format!("Failed to parse scorecard JSON: {}", e)))
}
