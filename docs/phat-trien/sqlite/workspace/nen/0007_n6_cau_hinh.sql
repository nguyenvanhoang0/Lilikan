-- Lilikan · workspace.sqlite3 · dãy nen · 0007
-- Chủ: N6 · Khung và cấu hình
-- Bật tắt mô-đun chỉ ghi module_preferences hoặc feature_overrides và một sự kiện scope.level_changed (LT-02).
-- Đích cấu hình là đối tượng Thư viện, Truyện hoặc Quyển; thiếu dòng nghĩa là kế thừa.

CREATE TABLE module_preferences (
  target_id      BLOB    NOT NULL,
  target_kind    TEXT    NOT NULL CHECK (target_kind IN ('library', 'story', 'volume')),
  module_code    TEXT    NOT NULL CHECK (module_code IN ('m01_idea', 'm02_wiki', 'm03_rel', 'm04_tl', 'm05_cal',
                                                         'm06_prop', 'm07_moc', 'm08_journey', 'm09_pub', 'm10_tr')),
  level          TEXT    NOT NULL CHECK (level IN ('off', 'basic', 'adv')),
  pinned         INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1)),
  updated_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (target_id, module_code),
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind)
) STRICT;

CREATE TABLE feature_overrides (
  target_id      BLOB    NOT NULL,
  target_kind    TEXT    NOT NULL CHECK (target_kind IN ('library', 'story', 'volume')),
  feature_key    TEXT    NOT NULL,
  enabled        INTEGER NOT NULL CHECK (enabled IN (0, 1)),
  pinned         INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1)),
  updated_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (target_id, feature_key),
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Thiết lập nghiệp vụ khác theo đích (ngôn ngữ mặc định, tập nhãn hiển thị, đánh số…).
CREATE TABLE scope_settings (
  target_id      BLOB    NOT NULL,
  target_kind    TEXT    NOT NULL CHECK (target_kind IN ('library', 'story', 'volume')),
  setting_key    TEXT    NOT NULL,
  value          TEXT    NOT NULL CHECK (json_valid(value)),
  updated_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (target_id, setting_key),
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Bộ mặc định Truyện đã nhận lúc tạo (ERD §2.2).
CREATE TABLE story_received_defaults (
  story_id         BLOB    NOT NULL REFERENCES stories (story_id),
  setting_key      TEXT    NOT NULL,
  value            TEXT    NOT NULL CHECK (json_valid(value)),
  defaults_version INTEGER NOT NULL,
  received_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (story_id, setting_key)
) STRICT;

-- Mức kiểm tra theo quy tắc và ngoại lệ có căn cứ.
CREATE TABLE policy_rules (
  target_id      BLOB    NOT NULL,
  target_kind    TEXT    NOT NULL CHECK (target_kind IN ('library', 'story', 'volume')),
  rule_code      TEXT    NOT NULL,
  rule_version   INTEGER NOT NULL,
  level          TEXT    NOT NULL CHECK (level IN ('off', 'record', 'warn', 'confirm')),
  updated_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (target_id, rule_code),
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind)
) STRICT;

CREATE TABLE policy_exceptions (
  exception_id   BLOB    PRIMARY KEY CHECK (length(exception_id) = 16),
  rule_code      TEXT    NOT NULL,
  rule_version   INTEGER NOT NULL,
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  object_id      BLOB    NOT NULL,
  object_kind    TEXT    NOT NULL,
  evidence_stamp TEXT    NOT NULL,
  reason         TEXT,
  created_utc_ms INTEGER NOT NULL,
  revoked_utc_ms INTEGER,
  FOREIGN KEY (object_id, object_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Bộ công cụ đã áp (A10): cách viết, gói, tự chỉnh, mức kiểm tra; để xem trước và hoàn tác một lượt.
CREATE TABLE kit_applies (
  apply_id       BLOB    PRIMARY KEY CHECK (length(apply_id) = 16),
  target_id      BLOB    NOT NULL,
  target_kind    TEXT    NOT NULL CHECK (target_kind IN ('library', 'story', 'volume')),
  kit            TEXT    NOT NULL CHECK (json_valid(kit)),
  prev_apply_id  BLOB    REFERENCES kit_applies (apply_id),
  applied_utc_ms INTEGER NOT NULL,
  undone_utc_ms  INTEGER,
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- “Bộ của tôi” ở phạm vi Thư viện.
CREATE TABLE user_kits (
  kit_id         BLOB    PRIMARY KEY CHECK (length(kit_id) = 16),
  name           TEXT    NOT NULL,
  description    TEXT,
  kit            TEXT    NOT NULL CHECK (json_valid(kit)),
  created_utc_ms INTEGER NOT NULL
) STRICT;

-- ===== Trên máy

CREATE TABLE local_settings (
  setting_key    TEXT    PRIMARY KEY,
  value          TEXT    NOT NULL CHECK (json_valid(value)),
  updated_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE local_keybindings (
  command_key    TEXT    PRIMARY KEY,
  keys           TEXT    NOT NULL,
  updated_utc_ms INTEGER NOT NULL
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_module_preferences_target_targetk ON module_preferences (target_id, target_kind);
CREATE INDEX ix_feature_overrides_target_targetk ON feature_overrides (target_id, target_kind);
CREATE INDEX ix_scope_settings_target_targetk ON scope_settings (target_id, target_kind);
CREATE INDEX ix_policy_rules_target_targetk ON policy_rules (target_id, target_kind);
CREATE INDEX ix_policy_exceptions_object_objectk ON policy_exceptions (object_id, object_kind);
CREATE INDEX ix_policy_exceptions_context ON policy_exceptions (context_id);
CREATE INDEX ix_kit_applies_target_targetk ON kit_applies (target_id, target_kind);
CREATE INDEX ix_kit_applies_prev_apply ON kit_applies (prev_apply_id);
