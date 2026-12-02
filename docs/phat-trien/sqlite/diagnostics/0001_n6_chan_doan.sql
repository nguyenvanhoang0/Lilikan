-- Lilikan · diagnostics.sqlite3 · dãy nen · 0001
-- Chủ: N6. Tùy chọn, theo máy; giữ 14 ngày, tối đa 32 MiB (17 §6.4). Chỉ mã và số đã lọc.

PRAGMA application_id = 1280068420;  -- 'LLKD'
PRAGMA user_version = 1;                 -- phiên bản định dạng tệp

CREATE TABLE schema_migrations (
  owner TEXT NOT NULL, seq INTEGER NOT NULL, name TEXT NOT NULL, checksum TEXT NOT NULL,
  app_version TEXT NOT NULL, applied_utc_ms INTEGER NOT NULL, PRIMARY KEY (owner, seq)
) STRICT;

CREATE TABLE diag_runs (
  run_id           BLOB    PRIMARY KEY CHECK (length(run_id) = 16),
  run_kind         TEXT    NOT NULL,
  app_version      TEXT    NOT NULL,
  platform         TEXT    NOT NULL,
  started_utc_ms   INTEGER NOT NULL,
  ready_ms         INTEGER,
  outcome          TEXT
) STRICT;

CREATE TABLE diag_samples (
  sample_kind          TEXT    NOT NULL,
  sample_id            BLOB    NOT NULL CHECK (length(sample_id) = 16),
  run_id               BLOB    REFERENCES diag_runs (run_id) ON DELETE CASCADE,
  event_schema_version INTEGER NOT NULL,
  metric_rule_version  INTEGER NOT NULL,
  value_num            REAL,
  value_ms             INTEGER,
  result_code          TEXT,
  recorded_utc_ms      INTEGER NOT NULL,
  PRIMARY KEY (sample_kind, sample_id)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại
CREATE INDEX ix_diag_samples_run ON diag_samples (run_id);
CREATE INDEX ix_diag_samples_recorded ON diag_samples (recorded_utc_ms);
