use tracing::error;
use uuid::Uuid;

use crate::{config::AppState, models::RebuttalPayload};

pub async fn generate_rebuttal(
    state: &AppState,
    session_id: Uuid,
    prospect_line: &str,
) -> RebuttalPayload {
    let playbook_rules = sqlx::query_scalar::<_, serde_json::Value>(
        r#"
        SELECT COALESCE(p.rules, '[]'::jsonb)
        FROM call_sessions s
        LEFT JOIN playbooks p ON s.playbook_id = p.id
        WHERE s.id = $1
        "#,
    )
    .bind(session_id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .unwrap_or_else(|| serde_json::json!([]));

    if state.llm_api_key.trim().is_empty() {
        return RebuttalPayload {
            intent: "Objection / Question".into(),
            primary_rebuttal: "Acknowledge the concern calmly, tie it to their current bottleneck, and ask what impact leaving it unsolved has this month.".into(),
            follow_up_question: "If we could solve that without adding workflow overhead, what would that change for your team?".into(),
            coaching_tip: "Keep your response under two sentences and hand the floor back with a question.".into(),
        };
    }

    let prompt = format!(
        "You are a real-time sales call co-pilot. Analyze the prospect's statement and return ONLY valid JSON with keys: intent, primary_rebuttal, follow_up_question, coaching_tip.\nPlaybook rules: {}\nProspect statement: \"{}\"",
        playbook_rules, prospect_line
    );

    match call_llm_json(state, &prompt).await {
        Ok(raw_json) => serde_json::from_str::<RebuttalPayload>(&raw_json).unwrap_or_else(|_| RebuttalPayload {
            intent: "Live Prospect Line".into(),
            primary_rebuttal: raw_json,
            follow_up_question: "What matters most to you before deciding next steps?".into(),
            coaching_tip: "Confirm understanding before pitching.".into(),
        }),
        Err(e) => {
            error!("LLM rebuttal error: {}", e);
            RebuttalPayload {
                intent: "Fallback Assist".into(),
                primary_rebuttal: "Clarify their priority first before defending pricing or features.".into(),
                follow_up_question: "Which part of that is your biggest concern right now?".into(),
                coaching_tip: "Avoid pitching features too early.".into(),
            }
        }
    }
}

pub async fn call_llm_json(state: &AppState, prompt: &str) -> Result<String, String> {
    let body = serde_json::json!({
        "model": state.llm_model,
        "temperature": 0.2,
        "response_format": { "type": "json_object" },
        "messages": [
            { "role": "system", "content": "Return compact, valid JSON only." },
            { "role": "user", "content": prompt }
        ]
    });

    let res = state
        .http
        .post(&state.llm_api_url)
        .bearer_auth(&state.llm_api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !res.status().is_success() {
        let status = res.status();
        let err_body = res.text().await.unwrap_or_default();
        return Err(format!("LLM HTTP {}: {}", status, err_body));
    }

    let json_val: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    let content = json_val["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| "Missing message content in LLM response".to_string())?
        .trim()
        .to_string();

    Ok(content)
}
