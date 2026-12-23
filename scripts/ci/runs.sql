-- Table d'historique des étapes. Une ligne par étape exécutée, succès ou échec.
-- Les tokens et le coût des agents sont ajoutés par l'orchestrateur (autres colonnes ou autre table).
CREATE TABLE IF NOT EXISTS runs (
  id          bigserial PRIMARY KEY,
  created_at  timestamptz NOT NULL DEFAULT now(),
  platform    text NOT NULL,          -- gitlab | github | local
  pipeline_id text,
  job         text,
  step        text NOT NULL,          -- precommit, commits, lint, unit, e2e, audit, docs
  sha         text NOT NULL,
  ref         text,
  status      text NOT NULL,          -- green | red
  exit_code   int  NOT NULL,
  duration_s  int  NOT NULL,
  task_id     text,                   -- trailer Task-Id
  req_id      text,                   -- trailer Req
  agent_role  text,                   -- trailer Agent-Role : tests | implementation | review
  model       text,                   -- trailer Model
  attempt     int                     -- trailer Attempt
);
CREATE INDEX IF NOT EXISTS runs_task_idx ON runs (task_id, created_at);
