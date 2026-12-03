-- Lilikan · journal.sqlite3 · dãy nen · 0001
-- Chủ: N6 · Khung và cấu hình (bộ ghi phiên). Vẫn ghi khi tắt Hành trình viết (LT-10).
-- Tệp đi theo kho: vào bản sao lưu kho thành tệp riêng (mặc định bật), không bao giờ vào gói chia sẻ.
-- ID Truyện, Doc là tham chiếu yếu tới workspace.sqlite3 (khác tệp, không FK).

PRAGMA application_id = 1280068426;  -- 'LLKJ'
PRAGMA user_version = 1;                 -- phiên bản định dạng tệp

CREATE TABLE journal_info (
  singleton      INTEGER PRIMARY KEY CHECK (singleton = 1),
  vault_id       BLOB    NOT NULL CHECK (length(vault_id) = 16),
  format_version INTEGER NOT NULL,
  created_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE schema_migrations (
  owner          TEXT    NOT NULL,
  seq            INTEGER NOT NULL,
  name           TEXT    NOT NULL,
  checksum       TEXT    NOT NULL,
  app_version    TEXT    NOT NULL,
  applied_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (owner, seq)
) STRICT;

-- Tùy chọn ghi và giữ (đặc tả 02/12 §9). Thuộc N6 để còn hiệu lực khi M8 tắt.
CREATE TABLE act_prefs (
  singleton          INTEGER PRIMARY KEY CHECK (singleton = 1),
  recording_enabled  INTEGER NOT NULL DEFAULT 1 CHECK (recording_enabled IN (0, 1)),
  detail_keep        TEXT    NOT NULL DEFAULT '12m' CHECK (detail_keep IN ('3m', '12m', 'all')),
  backup_journal     INTEGER NOT NULL DEFAULT 1 CHECK (backup_journal IN (0, 1)),
  updated_utc_ms     INTEGER NOT NULL
) STRICT;

-- Phiên sử dụng và phiên viết.
CREATE TABLE act_sessions (
  session_id       BLOB    PRIMARY KEY CHECK (length(session_id) = 16),
  usage_session_id BLOB    REFERENCES act_sessions (session_id),
  session_kind     TEXT    NOT NULL CHECK (session_kind IN ('usage', 'writing')),
  source_code      TEXT    NOT NULL,
  started_utc_ms   INTEGER NOT NULL,
  ended_utc_ms     INTEGER,
  local_day        TEXT    NOT NULL,          -- YYYY-MM-DD theo múi giờ lúc bắt đầu
  tz_offset_min    INTEGER NOT NULL,
  rule_version     INTEGER NOT NULL,
  end_reason       TEXT,
  scope_id         BLOB,
  doc_id           BLOB
) STRICT;

-- Quãng viết: gộp trong bộ nhớ (nghỉ quá 60 giây hoặc đổi Doc thì sang quãng mới). Giữ theo act_prefs.detail_keep.
CREATE TABLE act_spans (
  session_id    BLOB    NOT NULL REFERENCES act_sessions (session_id),
  span_no       INTEGER NOT NULL,
  start_utc_ms  INTEGER NOT NULL,
  end_utc_ms    INTEGER NOT NULL,
  measured_ms   INTEGER NOT NULL CHECK (measured_ms >= 0),
  tz_offset_min INTEGER NOT NULL,
  area_code     TEXT    NOT NULL,
  activity_code TEXT    NOT NULL,
  scope_id      BLOB,
  doc_id        BLOB,
  PRIMARY KEY (session_id, span_no),
  CHECK (end_utc_ms >= start_utc_ms)
) STRICT;

-- Số đã gộp theo lô; khóa lô bền qua thử lại.
CREATE TABLE act_counts (
  session_id   BLOB    NOT NULL REFERENCES act_sessions (session_id),
  batch_seq    INTEGER NOT NULL,
  item_no      INTEGER NOT NULL,
  day          TEXT    NOT NULL,
  txn_kind     TEXT    NOT NULL CHECK (txn_kind IN ('typing', 'paste', 'delete', 'import', 'undo')),
  added        INTEGER NOT NULL DEFAULT 0 CHECK (added >= 0),
  removed      INTEGER NOT NULL DEFAULT 0 CHECK (removed >= 0),
  rule_version INTEGER NOT NULL,
  doc_id       BLOB,
  version_id   BLOB,
  PRIMARY KEY (session_id, batch_seq, item_no)
) STRICT;

-- Tổng theo ngày, giữ mãi; nhận phần gộp khi quá hạn chi tiết. scope_id = x'' cho phạm vi “tất cả”.
CREATE TABLE act_daily_totals (
  day           TEXT    NOT NULL,
  scope_kind    TEXT    NOT NULL CHECK (scope_kind IN ('all', 'story', 'standalone')),
  scope_id      BLOB    NOT NULL DEFAULT x'' CHECK (length(scope_id) IN (0, 16)),
  active_min    INTEGER NOT NULL DEFAULT 0,
  words_added   INTEGER NOT NULL DEFAULT 0,
  words_removed INTEGER NOT NULL DEFAULT 0,
  sessions      INTEGER NOT NULL DEFAULT 0,
  hour_hist     TEXT    NOT NULL DEFAULT '[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]'
                CHECK (json_valid(hour_hist) AND json_array_length(hour_hist) = 24),
  rule_version  INTEGER NOT NULL,
  PRIMARY KEY (day, scope_kind, scope_id)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại
CREATE INDEX ix_act_sessions_usage_session ON act_sessions (usage_session_id);
CREATE INDEX ix_act_sessions_day ON act_sessions (local_day);
CREATE INDEX ix_act_spans_start ON act_spans (start_utc_ms);                                     -- gộp khi quá hạn chi tiết
