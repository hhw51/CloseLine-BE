CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS playbooks (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name TEXT NOT NULL,
    product_summary TEXT NOT NULL,
    rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS call_sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    playbook_id UUID REFERENCES playbooks(id) ON DELETE SET NULL,
    rep_name TEXT NOT NULL DEFAULT 'Rep',
    prospect_label TEXT NOT NULL DEFAULT 'Prospect',
    status TEXT NOT NULL DEFAULT 'active',
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ended_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS call_turns (
    id BIGSERIAL PRIMARY KEY,
    session_id UUID NOT NULL REFERENCES call_sessions(id) ON DELETE CASCADE,
    speaker TEXT NOT NULL,
    transcript TEXT NOT NULL,
    detected_intent TEXT,
    rebuttal_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS call_scorecards (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    session_id UUID NOT NULL UNIQUE REFERENCES call_sessions(id) ON DELETE CASCADE,
    overall_score INT NOT NULL CHECK (overall_score BETWEEN 0 AND 100),
    discovery_score INT NOT NULL CHECK (discovery_score BETWEEN 0 AND 100),
    objection_score INT NOT NULL CHECK (objection_score BETWEEN 0 AND 100),
    control_score INT NOT NULL CHECK (control_score BETWEEN 0 AND 100),
    weaknesses JSONB NOT NULL DEFAULT '[]'::jsonb,
    best_rewrite TEXT NOT NULL,
    summary TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO playbooks (name, product_summary, rules)
VALUES (
    'Default B2B Discovery & Objection Playbook',
    'Operational workflow & AI call-assist platform that reduces missed follow-ups and speeds up deal qualification.',
    '[
      {"objection": "Too expensive / no budget", "rebuttal": "Anchor on cost of stalled pipeline or missed leads first, then ask what monthly budget they have allocated to fix it."},
      {"objection": "Send me an email / deck", "rebuttal": "Offer a focused 60-second summary only after confirming what specific problem they want solved this quarter."},
      {"objection": "We already have a tool", "rebuttal": "Acknowledge it, then ask where reps still lose time manually between calls, notes, and follow-ups."}
    ]'::jsonb
)
ON CONFLICT DO NOTHING;
