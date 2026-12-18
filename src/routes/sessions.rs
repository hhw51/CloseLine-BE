use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::{
    config::AppState,
    error::AppError,
    models::{CreateSessionRequest, CreateSessionResponse, TurnRow},
    services::{grader, whatsapp},
};

pub async fn create_session(
    State(state): State<AppState>,
    Json(payload): Json<CreateSessionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let playbook_id = match payload.playbook_id {
        Some(id) => Some(id),
        None => {
            sqlx::query_scalar::<_, Uuid>("SELECT id FROM playbooks ORDER BY created_at ASC LIMIT 1")
                .fetch_optional(&state.db)
                .await?
        }
    };

    let rep_name = payload.rep_name.unwrap_or_else(|| "Rep".to_string());
    let prospect_label = payload.prospect_label.unwrap_or_else(|| "Prospect".to_string());

    let session_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        INSERT INTO call_sessions (playbook_id, rep_name, prospect_label, status)
        VALUES ($1, $2, $3, 'active')
        RETURNING id
        "#,
    )
    .bind(playbook_id)
    .bind(rep_name)
    .bind(prospect_label)
    .fetch_one(&state.db)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(CreateSessionResponse {
            session_id,
            status: "active".to_string(),
        }),
    ))
}

pub async fn end_session(
    Path(session_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let turns = sqlx::query_as::<_, TurnRow>(
        r#"
        SELECT speaker, transcript
        FROM call_turns
        WHERE session_id = $1
        ORDER BY id ASC
        "#,
    )
    .bind(session_id)
    .fetch_all(&state.db)
    .await?;

    let scorecard = grader::grade_session(&state, &turns).await?;

    sqlx::query(
        r#"
        UPDATE call_sessions
        SET status = 'completed', ended_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .execute(&state.db)
    .await?;

    let weaknesses_json = serde_json::to_value(&scorecard.weaknesses)?;

    sqlx::query(
        r#"
        INSERT INTO call_scorecards (
            session_id, overall_score, discovery_score, objection_score,
            control_score, weaknesses, best_rewrite, summary
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        ON CONFLICT (session_id) DO UPDATE SET
            overall_score = EXCLUDED.overall_score,
            discovery_score = EXCLUDED.discovery_score,
            objection_score = EXCLUDED.objection_score,
            control_score = EXCLUDED.control_score,
            weaknesses = EXCLUDED.weaknesses,
            best_rewrite = EXCLUDED.best_rewrite,
            summary = EXCLUDED.summary
        "#,
    )
    .bind(session_id)
    .bind(scorecard.overall_score)
    .bind(scorecard.discovery_score)
    .bind(scorecard.objection_score)
    .bind(scorecard.control_score)
    .bind(weaknesses_json)
    .bind(&scorecard.best_rewrite)
    .bind(&scorecard.summary)
    .execute(&state.db)
    .await?;

    whatsapp::send_scorecard_summary(&state, session_id, &scorecard).await;

    Ok((StatusCode::OK, Json(scorecard)))
}
