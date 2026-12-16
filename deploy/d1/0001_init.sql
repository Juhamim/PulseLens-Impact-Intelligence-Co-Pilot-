CREATE TABLE IF NOT EXISTS pulselens_runs (
    run_id TEXT PRIMARY KEY,
    created_at TEXT NOT NULL,
    ngo_name TEXT NOT NULL,
    r2_csv_key TEXT,
    chat_history TEXT NOT NULL,
    run_payload TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_pulselens_runs_created_at
    ON pulselens_runs (created_at DESC);
