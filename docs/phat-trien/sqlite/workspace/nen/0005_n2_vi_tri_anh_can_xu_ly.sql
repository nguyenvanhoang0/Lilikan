-- Lilikan · workspace.sqlite3 · dãy nen · 0005
-- Chủ: N2 · Thư viện và cấu trúc (phần sau: vị trí Doc, tiến độ Chương, Ảnh, Cần xử lý)
-- Chạy sau N3, N4 vì trỏ tới docs và doc_revisions.

-- Doc đặt trực tiếp ở Thư viện, Truyện hoặc Quyển.
CREATE TABLE doc_placements (
  context_id BLOB NOT NULL,
  doc_id     BLOB NOT NULL REFERENCES docs (doc_id),
  scope_id   BLOB NOT NULL,
  volume_id  BLOB,
  sort_key   TEXT NOT NULL,
  PRIMARY KEY (context_id, doc_id),
  FOREIGN KEY (context_id, scope_id) REFERENCES contexts (context_id, scope_id),
  FOREIGN KEY (volume_id, scope_id)  REFERENCES volumes (volume_id, story_id)
) STRICT;

-- Doc cấu thành Chương. Mỗi Doc tối đa một vị trí chính trong nhánh.
CREATE TABLE chapter_docs (
  context_id BLOB    NOT NULL,
  chapter_id BLOB    NOT NULL,
  doc_id     BLOB    NOT NULL REFERENCES docs (doc_id),
  role_code  TEXT    NOT NULL CHECK (role_code IN ('main', 'translation', 'part')),
  position   INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (context_id, chapter_id, doc_id),
  UNIQUE (context_id, doc_id),
  FOREIGN KEY (context_id, chapter_id) REFERENCES chapter_placements (context_id, chapter_id)
) STRICT;

-- doc_placements và chapter_docs loại trừ nhau cho cùng (context_id, doc_id).
CREATE TRIGGER doc_one_place_a BEFORE INSERT ON doc_placements
WHEN EXISTS (SELECT 1 FROM chapter_docs c WHERE c.context_id = NEW.context_id AND c.doc_id = NEW.doc_id)
BEGIN SELECT RAISE(ABORT, 'Doc đã là nội dung Chương trong nhánh này'); END;

CREATE TRIGGER doc_one_place_b BEFORE INSERT ON chapter_docs
WHEN EXISTS (SELECT 1 FROM doc_placements p WHERE p.context_id = NEW.context_id AND p.doc_id = NEW.doc_id)
BEGIN SELECT RAISE(ABORT, 'Doc đang đặt trực tiếp trong nhánh này; dùng lệnh Tạo Chương từ bản thảo'); END;

-- Tiến độ Chương: nhãn đã gán theo Chương, nhánh, ngôn ngữ, mốc. Đích đăng thuộc M9 (pub_readiness).
CREATE TABLE work_progress (
  progress_id      BLOB    PRIMARY KEY CHECK (length(progress_id) = 16),
  context_id       BLOB    NOT NULL,
  chapter_id       BLOB    NOT NULL,
  language_tag     TEXT    NOT NULL,
  stage_code       TEXT    NOT NULL CHECK (stage_code IN ('planned', 'writing', 'draft_done', 'edited', 'ready', 'published')),
  doc_id           BLOB,
  revision_id      BLOB,
  confirmed_utc_ms INTEGER NOT NULL,
  revoked_utc_ms   INTEGER,
  FOREIGN KEY (context_id, chapter_id) REFERENCES chapter_placements (context_id, chapter_id),
  FOREIGN KEY (doc_id, revision_id) REFERENCES doc_revisions (doc_id, revision_id),
  CHECK (stage_code IN ('planned', 'writing') OR revision_id IS NOT NULL),
  CHECK ((doc_id IS NULL) = (revision_id IS NULL))
) STRICT;

-- ===== Ảnh (D-12). Byte ở asset_objects (N1).

-- Gói tài nguyên bản đồ: có sẵn, tải về hoặc người dùng tự tạo. Chỉ gói 'user' vào bản sao lưu.
CREATE TABLE asset_packs (
  pack_id           BLOB    PRIMARY KEY CHECK (length(pack_id) = 16),
  origin            TEXT    NOT NULL CHECK (origin IN ('builtin', 'downloaded', 'user')),
  name              TEXT    NOT NULL,
  pack_version      TEXT    NOT NULL,
  source_url        TEXT,
  installed_utc_ms  INTEGER NOT NULL,
  backed_up         INTEGER GENERATED ALWAYS AS (origin = 'user') VIRTUAL
) STRICT;

CREATE TABLE asset_pack_items (
  pack_id  BLOB NOT NULL REFERENCES asset_packs (pack_id),
  item_key TEXT NOT NULL,
  sha256   TEXT NOT NULL REFERENCES asset_objects (sha256),
  name     TEXT NOT NULL,
  PRIMARY KEY (pack_id, item_key)
) STRICT;

-- Mục Ảnh mã cố định; thay tệp tạo phiên bản mới.
CREATE TABLE asset_items (
  asset_id       BLOB    PRIMARY KEY CHECK (length(asset_id) = 16) REFERENCES objects (object_id),
  owner_scope_id BLOB    NOT NULL REFERENCES scopes (scope_id),
  folder         TEXT    NOT NULL DEFAULT 'images' CHECK (folder IN ('images', 'map_resources')),
  display_name   TEXT    NOT NULL,
  alt_text       TEXT,
  pack_id        BLOB,
  pack_item_key  TEXT,
  current_ver    INTEGER NOT NULL DEFAULT 1,
  created_utc_ms INTEGER NOT NULL,
  FOREIGN KEY (pack_id, pack_item_key) REFERENCES asset_pack_items (pack_id, item_key),
  CHECK ((pack_id IS NULL) = (pack_item_key IS NULL))
) STRICT;

CREATE TABLE asset_versions (
  asset_id       BLOB    NOT NULL REFERENCES asset_items (asset_id),
  ver            INTEGER NOT NULL CHECK (ver >= 1),
  sha256         TEXT    NOT NULL REFERENCES asset_objects (sha256),
  width          INTEGER,
  height         INTEGER,
  exif_stripped  INTEGER NOT NULL DEFAULT 1 CHECK (exif_stripped IN (0, 1)),
  created_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (asset_id, ver)
) STRICT;

-- Chỗ dùng ảnh ngoài cây Doc: bìa, chân dung, bản đồ nơi chốn… Đích trỏ qua objects.
CREATE TABLE asset_uses (
  use_id      BLOB    PRIMARY KEY CHECK (length(use_id) = 16),
  asset_id    BLOB    NOT NULL REFERENCES asset_items (asset_id),
  pinned_ver  INTEGER,
  use_kind    TEXT    NOT NULL CHECK (use_kind IN ('cover', 'portrait', 'scene_art', 'moodboard', 'place_map', 'reference', 'icon')),
  target_id   BLOB    NOT NULL,
  target_kind TEXT    NOT NULL,
  caption     TEXT,
  sort        INTEGER NOT NULL DEFAULT 0,
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (asset_id, pinned_ver) REFERENCES asset_versions (asset_id, ver)
) STRICT;

-- ===== Cần xử lý: hàng việc chung. Mô-đun gửi việc qua lệnh của N2; dòng của mô-đun đang tắt giữ nguyên (LT-08).
CREATE TABLE review_queue (
  item_id         BLOB    PRIMARY KEY CHECK (length(item_id) = 16),
  scope_id        BLOB    NOT NULL REFERENCES scopes (scope_id),
  context_id      BLOB    REFERENCES contexts (context_id),
  source_part     TEXT    NOT NULL,
  item_kind       TEXT    NOT NULL,
  dedupe_key      TEXT    NOT NULL,
  target_id       BLOB,
  target_kind     TEXT,
  evidence_id     BLOB    REFERENCES relation_evidence (evidence_id),
  state           TEXT    NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'done', 'dismissed', 'stale')),
  payload         TEXT    CHECK (payload IS NULL OR json_valid(payload)),
  created_utc_ms  INTEGER NOT NULL,
  resolved_utc_ms INTEGER,
  UNIQUE (source_part, dedupe_key),
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_doc_placements_volume_scope ON doc_placements (volume_id, scope_id);
CREATE INDEX ix_doc_placements_context_scope ON doc_placements (context_id, scope_id);
CREATE INDEX ix_doc_placements_doc ON doc_placements (doc_id);
CREATE INDEX ix_chapter_docs_doc ON chapter_docs (doc_id);
CREATE INDEX ix_work_progress_doc_revision ON work_progress (doc_id, revision_id);
CREATE INDEX ix_work_progress_context_chapter ON work_progress (context_id, chapter_id);
CREATE INDEX ix_asset_pack_items_sha256 ON asset_pack_items (sha256);
CREATE INDEX ix_asset_items_pack_pack_item_key ON asset_items (pack_id, pack_item_key);
CREATE INDEX ix_asset_items_owner_scope ON asset_items (owner_scope_id);
CREATE INDEX ix_asset_versions_sha256 ON asset_versions (sha256);
CREATE INDEX ix_asset_uses_asset_pinned_ver ON asset_uses (asset_id, pinned_ver);
CREATE INDEX ix_asset_uses_target_targetk ON asset_uses (target_id, target_kind);
CREATE INDEX ix_review_queue_target_targetk ON review_queue (target_id, target_kind);
CREATE INDEX ix_review_queue_evidence ON review_queue (evidence_id);
CREATE INDEX ix_review_queue_context ON review_queue (context_id);
CREATE INDEX ix_review_queue_scope ON review_queue (scope_id);

-- ===== Chỉ mục tra cứu
CREATE INDEX ix_review_queue_open ON review_queue (scope_id, source_part) WHERE state = 'open';   -- Cần xử lý
CREATE INDEX ix_work_progress_current ON work_progress (context_id, chapter_id, language_tag) WHERE revoked_utc_ms IS NULL;
