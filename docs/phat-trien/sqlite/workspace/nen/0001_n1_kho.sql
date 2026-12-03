-- Lilikan · workspace.sqlite3 · dãy nen · 0001
-- Chủ: N1 · Kho và dữ liệu
-- Quy ước: ID là UUID dạng BLOB 16 byte; thời điểm *_utc_ms là UTC mili giây; cột JSON là TEXT có json_valid.
-- Bảng nền không có FK tới bảng mô-đun (LT-03). Đối tượng lưu trữ được đều có dòng objects cùng ID (LT-05).

PRAGMA application_id = 1280068439;  -- 'LLKW'
PRAGMA user_version = 1;                 -- phiên bản định dạng tệp

-- Thông tin kho: một dòng.
CREATE TABLE vault_info (
  singleton           INTEGER PRIMARY KEY CHECK (singleton = 1),
  vault_id            BLOB    NOT NULL CHECK (length(vault_id) = 16),
  format_version      INTEGER NOT NULL,
  vault_folder        TEXT,
  folder_state        TEXT    NOT NULL DEFAULT 'ok' CHECK (folder_state IN ('ok', 'missing', 'rebuilding')),
  opened_read_only    INTEGER NOT NULL DEFAULT 0 CHECK (opened_read_only IN (0, 1)),
  created_utc_ms      INTEGER NOT NULL,
  created_app_version TEXT    NOT NULL
) STRICT;

-- Migration đã chạy, theo chủ: 'nen', 'm01_idea'…'m10_tr'.
CREATE TABLE schema_migrations (
  owner          TEXT    NOT NULL,
  seq            INTEGER NOT NULL,
  name           TEXT    NOT NULL,
  checksum       TEXT    NOT NULL,
  app_version    TEXT    NOT NULL,
  applied_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (owner, seq)
) STRICT;

-- Khả năng đã dùng trong kho (tương thích tiến). Bản app mới ghi một dòng trước lần đầu ghi dữ liệu kiểu mới.
-- Bản app gặp khóa lạ: need_to_open = 1 thì từ chối mở; need_to_write = 1 thì chỉ mở đọc; còn lại mở bình thường
-- và giữ nguyên dữ liệu không hiểu. Khóa đặt theo '<chủ>.<khả năng>', ví dụ 'm11_ai.suggestions', 'n4.route_merge'.
CREATE TABLE vault_capabilities (
  capability_key   TEXT    PRIMARY KEY CHECK (capability_key GLOB '[a-z]*.[a-z]*' AND capability_key NOT GLOB '*[^a-z0-9_.]*'),
  owner_part       TEXT    NOT NULL CHECK (owner_part <> '' AND owner_part NOT GLOB '*[^a-z0-9_]*'),
  format_version   INTEGER NOT NULL,
  need_to_open     INTEGER NOT NULL DEFAULT 0 CHECK (need_to_open IN (0, 1)),
  need_to_write    INTEGER NOT NULL DEFAULT 0 CHECK (need_to_write IN (0, 1)),
  first_app_version TEXT   NOT NULL,
  added_utc_ms     INTEGER NOT NULL,
  CHECK (need_to_open = 0 OR need_to_write = 1)
) STRICT;

-- Sổ đối tượng: đầu mút liên mô-đun và vòng đời Lưu trữ.
-- kind lấy từ danh mục loại của app; owner_part là phần hoặc mô-đun sở hữu bản ghi chi tiết.
CREATE TABLE objects (
  object_id      BLOB    PRIMARY KEY CHECK (length(object_id) = 16),
  kind           TEXT    NOT NULL,
  owner_part     TEXT    NOT NULL,
  owner_scope_id BLOB    REFERENCES scopes (scope_id) DEFERRABLE INITIALLY DEFERRED,
  lifecycle      TEXT    NOT NULL DEFAULT 'active' CHECK (lifecycle IN ('active', 'archived', 'purged_stub')),
  archive_op_id  BLOB    REFERENCES archive_ops (op_id) DEFERRABLE INITIALLY DEFERRED,
  presence       TEXT    NOT NULL DEFAULT 'present' CHECK (presence IN ('present', 'outside_package', 'missing')),
  created_utc_ms INTEGER NOT NULL,
  updated_utc_ms INTEGER NOT NULL,
  UNIQUE (object_id, kind),
  CHECK ((lifecycle = 'archived') = (archive_op_id IS NOT NULL))
) STRICT;

-- Đối tượng không bao giờ bị xóa dòng: xóa vĩnh viễn để lại purged_stub cho tham chiếu cũ.
CREATE TRIGGER objects_no_delete BEFORE DELETE ON objects
BEGIN SELECT RAISE(ABORT, 'objects: dùng lifecycle = purged_stub thay vì xóa'); END;

CREATE TRIGGER objects_kind_fixed BEFORE UPDATE OF kind, owner_part ON objects
WHEN NEW.kind <> OLD.kind OR NEW.owner_part <> OLD.owner_part
BEGIN SELECT RAISE(ABORT, 'objects: loại và chủ không đổi sau khi tạo'); END;

-- Một lượt lưu trữ, khôi phục hoặc xóa vĩnh viễn, kèm các mục đi cùng (Quyển kèm Chương…).
CREATE TABLE archive_ops (
  op_id            BLOB    PRIMARY KEY CHECK (length(op_id) = 16),
  op_kind          TEXT    NOT NULL CHECK (op_kind IN ('archive', 'restore', 'purge')),
  root_object_id   BLOB    NOT NULL REFERENCES objects (object_id),
  undo_of_op_id    BLOB    REFERENCES archive_ops (op_id),
  reason           TEXT,
  requested_utc_ms INTEGER NOT NULL,
  done_utc_ms      INTEGER
) STRICT;

CREATE TABLE archive_op_items (
  op_id          BLOB NOT NULL REFERENCES archive_ops (op_id),
  object_id      BLOB NOT NULL REFERENCES objects (object_id),
  item_role      TEXT NOT NULL CHECK (item_role IN ('root', 'child')),
  prev_lifecycle TEXT NOT NULL CHECK (prev_lifecycle IN ('active', 'archived', 'purged_stub')),
  PRIMARY KEY (op_id, object_id)
) STRICT;

-- Sự kiện nền bền; ghi cùng giao dịch với thay đổi (§6). Không FK để sự kiện sống qua xóa vĩnh viễn.
CREATE TABLE core_events (
  seq             INTEGER PRIMARY KEY AUTOINCREMENT,
  event_kind      TEXT    NOT NULL CHECK (event_kind GLOB '[a-z]*.[a-z]*' AND event_kind NOT GLOB '*[^a-z0-9_.]*'),  -- mã mở: danh_muc_ma.toml [event_kind]
  scope_id        BLOB,
  context_id      BLOB,
  object_id       BLOB,
  object_kind     TEXT,
  payload         TEXT    CHECK (payload IS NULL OR json_valid(payload)),
  committed_utc_ms INTEGER NOT NULL
) STRICT;

-- Con trỏ của từng bên nhận: mô-đun, 'search', 'backup'.
CREATE TABLE event_consumers (
  consumer_key   TEXT    PRIMARY KEY,
  last_seq       INTEGER NOT NULL DEFAULT 0,
  state          TEXT    NOT NULL DEFAULT 'running' CHECK (state IN ('running', 'paused', 'rebuild_needed')),
  pending_scopes TEXT    CHECK (pending_scopes IS NULL OR json_valid(pending_scopes)),
  updated_utc_ms INTEGER NOT NULL
) STRICT;

-- Dấu nguồn của sao chép, dời, nhập, rẽ nhánh, gộp.
CREATE TABLE provenance (
  provenance_id      BLOB    PRIMARY KEY CHECK (length(provenance_id) = 16),
  dest_object_id     BLOB    NOT NULL REFERENCES objects (object_id),
  source_object_id   BLOB,
  source_kind        TEXT,
  source_vault_id    BLOB,
  source_revision_id BLOB,
  operation_kind     TEXT    NOT NULL CHECK (operation_kind IN ('copy', 'move', 'import', 'branch', 'merge')),
  operation_id       BLOB,
  recorded_utc_ms    INTEGER NOT NULL
) STRICT;

-- Đầu mới nhất của phạm vi, để đo độ phủ sao lưu.
CREATE TABLE scope_heads (
  scope_id   BLOB    PRIMARY KEY REFERENCES scopes (scope_id),
  commit_seq INTEGER NOT NULL
) STRICT;

-- Thế hệ sao lưu đã công bố.
CREATE TABLE backup_publications (
  generation_id        BLOB    PRIMARY KEY CHECK (length(generation_id) = 16),
  scope_id             BLOB    NOT NULL REFERENCES scopes (scope_id),
  source_vault_id      BLOB    NOT NULL,
  snapshot_commit_seq  INTEGER NOT NULL,
  shared_deps_stamp    TEXT,
  manifest_hash        TEXT    NOT NULL,
  policy_code          TEXT    NOT NULL CHECK (policy_code IN ('session_end', 'catch_up', 'manual', 'full_library')),
  journal_included     INTEGER NOT NULL DEFAULT 0 CHECK (journal_included IN (0, 1)),
  published_utc_ms     INTEGER NOT NULL,
  verified_read_utc_ms INTEGER,
  verified_restore_utc_ms INTEGER
) STRICT;

-- Việc nền, lần thử, kết quả từng mục (ERD §12).
CREATE TABLE op_jobs (
  job_id                BLOB    PRIMARY KEY CHECK (length(job_id) = 16),
  scope_id              BLOB    REFERENCES scopes (scope_id),
  job_kind              TEXT    NOT NULL,
  format_code           TEXT,
  phase                 TEXT    NOT NULL DEFAULT 'queued' CHECK (phase IN ('queued', 'running', 'done', 'failed', 'cancelled')),
  final_result          TEXT,
  item_count            INTEGER,
  checked_generation_id BLOB    REFERENCES backup_publications (generation_id),
  receipt               TEXT    CHECK (receipt IS NULL OR json_valid(receipt)),
  requested_utc_ms      INTEGER NOT NULL
) STRICT;

CREATE TABLE op_attempts (
  attempt_id      BLOB    PRIMARY KEY CHECK (length(attempt_id) = 16),
  job_id          BLOB    NOT NULL REFERENCES op_jobs (job_id),
  queued_utc_ms   INTEGER NOT NULL,
  started_utc_ms  INTEGER,
  usable_utc_ms   INTEGER,
  ended_utc_ms    INTEGER,
  result          TEXT,
  error_code      TEXT
) STRICT;

CREATE TABLE op_item_results (
  job_id      BLOB NOT NULL REFERENCES op_jobs (job_id),
  item_key    TEXT NOT NULL,
  result      TEXT NOT NULL,
  target_id   BLOB,
  target_kind TEXT,
  PRIMARY KEY (job_id, item_key)
) STRICT;

-- Byte ảnh theo hash; tệp ở assets/<2 ký tự đầu>/<sha256>. Danh mục Ảnh thuộc N2.
CREATE TABLE asset_objects (
  sha256           TEXT    PRIMARY KEY CHECK (length(sha256) = 64),
  byte_size        INTEGER NOT NULL CHECK (byte_size >= 0),
  mime_type        TEXT    NOT NULL,
  purge_state      TEXT    NOT NULL DEFAULT 'kept' CHECK (purge_state IN ('kept', 'candidate', 'removed')),
  first_seen_utc_ms INTEGER NOT NULL
) STRICT;

-- Biên nhận nhập gói, nhập tệp.
CREATE TABLE import_receipts (
  receipt_id      BLOB    PRIMARY KEY CHECK (length(receipt_id) = 16),
  job_id          BLOB    REFERENCES op_jobs (job_id),
  source_kind     TEXT    NOT NULL CHECK (source_kind <> '' AND source_kind NOT GLOB '*[^a-z0-9_]*'),  -- mã mở: [ma_mo] import_source
  source_name     TEXT    NOT NULL,
  source_hash     TEXT,
  target_scope_id BLOB    REFERENCES scopes (scope_id),
  result          TEXT    NOT NULL,
  imported_utc_ms INTEGER NOT NULL
) STRICT;

-- Bản ghi trong gói của mô-đun mà bản app chưa biết; giữ nguyên để nhập lại (LT-11).
CREATE TABLE pkg_foreign_records (
  package_id       BLOB    NOT NULL,
  module_code      TEXT    NOT NULL,
  record_key       TEXT    NOT NULL,
  codec_version    INTEGER NOT NULL,
  scope_id         BLOB,
  payload          TEXT    NOT NULL CHECK (json_valid(payload)),
  received_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (package_id, module_code, record_key)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_objects_archive_op ON objects (archive_op_id);
CREATE INDEX ix_objects_owner_scope ON objects (owner_scope_id);
CREATE INDEX ix_archive_ops_undo_of_op ON archive_ops (undo_of_op_id);
CREATE INDEX ix_archive_ops_root_object ON archive_ops (root_object_id);
CREATE INDEX ix_archive_op_items_object ON archive_op_items (object_id);
CREATE INDEX ix_provenance_dest_object ON provenance (dest_object_id);
CREATE INDEX ix_backup_publications_scope ON backup_publications (scope_id);
CREATE INDEX ix_op_jobs_checked_generation ON op_jobs (checked_generation_id);
CREATE INDEX ix_op_jobs_scope ON op_jobs (scope_id);
CREATE INDEX ix_op_attempts_job ON op_attempts (job_id);
CREATE INDEX ix_import_receipts_target_scope ON import_receipts (target_scope_id);
CREATE INDEX ix_import_receipts_job ON import_receipts (job_id);

-- ===== Chỉ mục tra cứu
CREATE INDEX ix_objects_not_active ON objects (lifecycle, kind) WHERE lifecycle <> 'active';   -- trang Lưu trữ
CREATE INDEX ix_core_events_time ON core_events (committed_utc_ms);                            -- cắt sự kiện quá hạn
