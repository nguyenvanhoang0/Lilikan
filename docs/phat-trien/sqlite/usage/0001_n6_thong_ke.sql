-- Lilikan · usage.sqlite3 · dãy nen · 0001
-- Chủ: N6. Theo máy, không vào bản sao lưu; không ghi nội dung (đặc tả 02/12 §10–11).

PRAGMA application_id = 1280068437;  -- 'LLKU'
PRAGMA user_version = 1;                 -- phiên bản định dạng tệp

CREATE TABLE schema_migrations (
  owner TEXT NOT NULL, seq INTEGER NOT NULL, name TEXT NOT NULL, checksum TEXT NOT NULL,
  app_version TEXT NOT NULL, applied_utc_ms INTEGER NOT NULL, PRIMARY KEY (owner, seq)
) STRICT;

-- Theo ngày 12 tháng rồi gộp theo tháng (day = 'YYYY-MM' sau khi gộp).
CREATE TABLE usage_feature_daily (
  day         TEXT    NOT NULL,
  feature_key TEXT    NOT NULL,
  entry_key   TEXT    NOT NULL,     -- lối mở: toolbar, ray, kbd, tab_new, cmd, auto_end…
  opened      INTEGER NOT NULL DEFAULT 0 CHECK (opened >= 0),
  used_ok     INTEGER NOT NULL DEFAULT 0 CHECK (used_ok >= 0),
  PRIMARY KEY (day, feature_key, entry_key)
) STRICT;

CREATE TABLE usage_feature_totals (
  feature_key    TEXT    PRIMARY KEY,
  first_used_utc INTEGER,
  last_used_utc  INTEGER,
  used_ok_total  INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE telemetry_state (
  singleton       INTEGER PRIMARY KEY CHECK (singleton = 1),
  install_id      BLOB    NOT NULL CHECK (length(install_id) = 16),
  consent         TEXT    NOT NULL DEFAULT 'not_asked' CHECK (consent IN ('not_asked', 'yes', 'no', 'dismissed')),
  consent_version INTEGER,
  asked_utc       INTEGER,
  decided_utc     INTEGER,
  recording_on    INTEGER NOT NULL DEFAULT 1 CHECK (recording_on IN (0, 1))
) STRICT;

-- Gửi xong xóa payload; lỗi giữ 4 tuần; tắt gửi là xóa hết.
CREATE TABLE telemetry_outbox (
  batch_id     BLOB    PRIMARY KEY CHECK (length(batch_id) = 16),
  period       TEXT    NOT NULL,
  payload      TEXT    CHECK (payload IS NULL OR json_valid(payload)),
  attempts     INTEGER NOT NULL DEFAULT 0,
  created_utc  INTEGER NOT NULL,
  sent_utc     INTEGER
) STRICT;
