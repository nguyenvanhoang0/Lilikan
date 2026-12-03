-- Lilikan · journal.sqlite3 · dãy m08_journey · 0001
-- Chủ: M8 · Hành trình viết. Tiền tố: journey_. FK chỉ tới bảng nền cùng tệp (act_sessions).
-- Tắt M8: dữ liệu giữ nguyên; bộ ghi phiên N6 vẫn ghi; bật lại đọc thẳng act_*.

CREATE TABLE journey_prefs (
  singleton      INTEGER PRIMARY KEY CHECK (singleton = 1),
  streak_enabled INTEGER NOT NULL DEFAULT 0 CHECK (streak_enabled IN (0, 1)),
  streak_rule    TEXT    NOT NULL DEFAULT 'session' CHECK (streak_rule IN ('session', 'goal')),
  rest_days      INTEGER NOT NULL DEFAULT 0 CHECK (rest_days BETWEEN 0 AND 2),
  updated_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE journey_goals (
  goal_id        BLOB    PRIMARY KEY CHECK (length(goal_id) = 16),
  measure        TEXT    NOT NULL CHECK (measure IN ('words', 'minutes', 'sessions', 'chapters')),
  scope_kind     TEXT    NOT NULL CHECK (scope_kind IN ('all', 'story', 'volume')),
  scope_id       BLOB,
  period_kind    TEXT    NOT NULL CHECK (period_kind IN ('day', 'week', 'month', 'custom')),
  state          TEXT    NOT NULL DEFAULT 'active' CHECK (state IN ('active', 'paused', 'done', 'archived')),
  created_utc_ms INTEGER NOT NULL
) STRICT;

-- Đổi chỉ tiêu tạo kỳ mới, giữ lịch sử kỳ trước.
CREATE TABLE journey_goal_periods (
  goal_id   BLOB    NOT NULL REFERENCES journey_goals (goal_id),
  period_no INTEGER NOT NULL,
  start_day TEXT    NOT NULL,
  end_day   TEXT,
  target    REAL    NOT NULL CHECK (target > 0),
  paused    INTEGER NOT NULL DEFAULT 0 CHECK (paused IN (0, 1)),
  PRIMARY KEY (goal_id, period_no)
) STRICT;

CREATE TABLE journey_milestones (
  milestone_id   BLOB    PRIMARY KEY CHECK (length(milestone_id) = 16),
  name           TEXT    NOT NULL,
  scope_kind     TEXT    NOT NULL CHECK (scope_kind IN ('personal', 'story')),
  scope_id       BLOB,
  reached_day    TEXT,
  hidden         INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  created_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE journey_pins (
  pin_kind  TEXT    NOT NULL CHECK (pin_kind IN ('goal', 'milestone', 'summary')),
  target_id BLOB    NOT NULL DEFAULT x'',
  sort      INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (pin_kind, target_id)
) STRICT;

CREATE TABLE journey_session_notes (
  session_id     BLOB    NOT NULL REFERENCES act_sessions (session_id),
  note_no        INTEGER NOT NULL,
  body           TEXT    NOT NULL,
  created_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (session_id, note_no)
) STRICT;

CREATE TABLE journey_manual_entries (
  entry_id       BLOB    PRIMARY KEY CHECK (length(entry_id) = 16),
  day            TEXT    NOT NULL,
  minutes        INTEGER NOT NULL CHECK (minutes >= 0),
  work_kind      TEXT    NOT NULL,
  scope_kind     TEXT    NOT NULL CHECK (scope_kind IN ('all', 'story', 'volume')),
  scope_id       BLOB,
  note           TEXT,
  created_utc_ms INTEGER NOT NULL
) STRICT;
