-- Lilikan · workspace.sqlite3 · dãy nen · 0004
-- Chủ: N4 · Phiên bản và nhánh (phiên bản, revision, blob, đầu, mốc ghim, nhánh, tuyến)

-- Blob nội dung: cây ProseMirror JSON UTF-8 ổn định, nén độc lập. content_key suy từ schema và hash.
CREATE TABLE content_blobs (
  content_key    TEXT    PRIMARY KEY,
  schema_version INTEGER NOT NULL,
  sha256         TEXT    NOT NULL CHECK (length(sha256) = 64),
  codec          TEXT    NOT NULL CHECK (codec IN ('zstd', 'none')),
  raw_bytes      INTEGER NOT NULL CHECK (raw_bytes >= 0),
  stored_bytes   INTEGER NOT NULL CHECK (stored_bytes >= 0),
  payload        BLOB    NOT NULL
) STRICT;

-- Phiên bản lớn của Doc (v1, v2, tên tác giả đặt). Phiên bản lưu trữ được nên có dòng objects.
CREATE TABLE doc_versions (
  version_id         BLOB    PRIMARY KEY CHECK (length(version_id) = 16) REFERENCES objects (object_id),
  doc_id             BLOB    NOT NULL REFERENCES docs (doc_id),
  version_no         INTEGER NOT NULL CHECK (version_no >= 1),
  label              TEXT,
  source_revision_id BLOB,
  created_utc_ms     INTEGER NOT NULL,
  UNIQUE (doc_id, version_id),
  UNIQUE (doc_id, version_no),
  FOREIGN KEY (doc_id, source_revision_id) REFERENCES doc_revisions (doc_id, revision_id) DEFERRABLE INITIALLY DEFERRED
) STRICT;

-- Revision bất biến. parent_revision_id là ID yếu (dấu cha kỹ thuật có thể đã dọn).
CREATE TABLE doc_revisions (
  revision_id        BLOB    PRIMARY KEY CHECK (length(revision_id) = 16),
  doc_id             BLOB    NOT NULL,
  version_id         BLOB    NOT NULL,
  context_id         BLOB    NOT NULL REFERENCES contexts (context_id),
  content_key        TEXT    NOT NULL REFERENCES content_blobs (content_key),
  parent_revision_id BLOB,
  save_kind          TEXT    NOT NULL CHECK (save_kind IN ('auto', 'session_end', 'manual', 'import', 'branch', 'restore')),
  is_content_write   INTEGER NOT NULL DEFAULT 1 CHECK (is_content_write IN (0, 1)),   -- Q-06: bản trắng mới tạo = 0
  saved_utc_ms       INTEGER NOT NULL,
  UNIQUE (doc_id, revision_id),
  UNIQUE (doc_id, version_id, revision_id),
  FOREIGN KEY (doc_id, version_id) REFERENCES doc_versions (doc_id, version_id)
) STRICT;

CREATE TRIGGER doc_revisions_immutable BEFORE UPDATE ON doc_revisions
BEGIN SELECT RAISE(ABORT, 'doc_revisions: revision bất biến'); END;

-- Tập ảnh xuất hiện trong mỗi blob (ERD §4). asset_items thuộc N2.
CREATE TABLE content_assets (
  content_key TEXT NOT NULL REFERENCES content_blobs (content_key),
  asset_id    BLOB NOT NULL REFERENCES asset_items (asset_id),
  PRIMARY KEY (content_key, asset_id)
) STRICT;

-- Mốc phiên (v1.1, v1.2…).
CREATE TABLE doc_checkpoints (
  checkpoint_id   BLOB    PRIMARY KEY CHECK (length(checkpoint_id) = 16),
  doc_id          BLOB    NOT NULL,
  revision_id     BLOB    NOT NULL,
  checkpoint_kind TEXT    NOT NULL CHECK (checkpoint_kind IN ('session_start', 'session_end', 'daily', 'weekly')),
  label           TEXT,
  created_utc_ms  INTEGER NOT NULL,
  FOREIGN KEY (doc_id, revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

-- Lý do giữ một revision khi rút gọn lịch sử (17 §5.3). reason_ref trỏ bản ghi giữ (lượt rà, lần đăng…).
CREATE TABLE doc_pins (
  revision_id    BLOB    NOT NULL REFERENCES doc_revisions (revision_id),
  reason_code    TEXT    NOT NULL CHECK (reason_code IN ('author_pin', 'version_source', 'fork_point', 'review', 'feedback',
                                                         'sent', 'published', 'anchor_basis', 'export')),
  reason_part    TEXT    NOT NULL,
  reason_ref     BLOB    NOT NULL DEFAULT x'' CHECK (length(reason_ref) IN (0, 16)),
  note           TEXT,
  pinned_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (revision_id, reason_code, reason_ref)
) STRICT;

-- Tip của phiên bản theo ngữ cảnh.
CREATE TABLE doc_version_tips (
  context_id  BLOB NOT NULL REFERENCES contexts (context_id),
  doc_id      BLOB NOT NULL,
  version_id  BLOB NOT NULL,
  revision_id BLOB NOT NULL,
  PRIMARY KEY (context_id, doc_id, version_id),
  FOREIGN KEY (doc_id, version_id) REFERENCES doc_versions (doc_id, version_id),
  FOREIGN KEY (doc_id, version_id, revision_id) REFERENCES doc_revisions (doc_id, version_id, revision_id)
) STRICT;

-- Đầu Doc theo ngữ cảnh: bản chính (tự động hoặc tác giả đặt, Q-06) và mốc đang viết.
CREATE TABLE doc_heads (
  context_id                BLOB    NOT NULL REFERENCES contexts (context_id),
  doc_id                    BLOB    NOT NULL REFERENCES docs (doc_id),
  main_version_id           BLOB    NOT NULL,
  main_auto                 INTEGER NOT NULL DEFAULT 1 CHECK (main_auto IN (0, 1)),
  working_revision_id       BLOB    NOT NULL,
  last_content_write_utc_ms INTEGER,
  PRIMARY KEY (context_id, doc_id),
  FOREIGN KEY (context_id, doc_id, main_version_id) REFERENCES doc_version_tips (context_id, doc_id, version_id),
  FOREIGN KEY (doc_id, working_revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

-- Nhánh và tuyến (Q-03): loại đường đọc và tính chính thống là hai thuộc tính độc lập.
CREATE TABLE branch_meta (
  context_id        BLOB    PRIMARY KEY REFERENCES contexts (context_id),
  branch_kind       TEXT    NOT NULL CHECK (branch_kind IN ('branch', 'route')),
  canon_code        TEXT    NOT NULL CHECK (canon_code IN ('canon', 'hypothetical')),
  fork_context_id   BLOB    NOT NULL REFERENCES contexts (context_id),
  fork_after_chapter_id BLOB REFERENCES chapters (chapter_id),
  fork_anchor_id    BLOB,
  fork_binding_no   INTEGER,
  carry_code        TEXT    NOT NULL DEFAULT 'confirmed' CHECK (carry_code IN ('confirmed', 'confirmed_and_plans')),
  created_utc_ms    INTEGER NOT NULL,
  FOREIGN KEY (fork_anchor_id, fork_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no)
) STRICT;

-- Tập mốc của nhánh cha được chọn lúc rẽ (ERD §1 · branch_fork_heads).
CREATE TABLE branch_fork_heads (
  context_id  BLOB NOT NULL REFERENCES branch_meta (context_id),
  doc_id      BLOB NOT NULL,
  revision_id BLOB NOT NULL,
  PRIMARY KEY (context_id, doc_id, revision_id),
  FOREIGN KEY (doc_id, revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

-- Tuyến có lựa chọn, cờ và điều kiện (A13 Dạng 2). Nút cảnh trỏ yếu tới cảnh của Timeline qua objects.
CREATE TABLE route_nodes (
  context_id  BLOB NOT NULL REFERENCES branch_meta (context_id),
  node_id     TEXT NOT NULL,
  node_kind   TEXT NOT NULL CHECK (node_kind IN ('chapter', 'scene', 'ending')),
  chapter_id  BLOB REFERENCES chapters (chapter_id),
  scene_id    BLOB,
  scene_kind  TEXT,
  title       TEXT NOT NULL,
  PRIMARY KEY (context_id, node_id),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind)
) STRICT;

CREATE TABLE route_flags (
  context_id    BLOB    NOT NULL REFERENCES branch_meta (context_id),
  flag_key      TEXT    NOT NULL,
  name          TEXT    NOT NULL,
  default_value INTEGER NOT NULL DEFAULT 0 CHECK (default_value IN (0, 1)),
  PRIMARY KEY (context_id, flag_key)
) STRICT;

CREATE TABLE route_edges (
  context_id    BLOB NOT NULL,
  edge_id       TEXT NOT NULL,
  from_node_id  TEXT NOT NULL,
  to_node_id    TEXT NOT NULL,
  choice_label  TEXT,
  requires_flag TEXT,
  requires_value INTEGER CHECK (requires_value IN (0, 1)),
  sets_flag     TEXT,
  sets_value    INTEGER CHECK (sets_value IN (0, 1)),
  PRIMARY KEY (context_id, edge_id),
  FOREIGN KEY (context_id, from_node_id) REFERENCES route_nodes (context_id, node_id),
  FOREIGN KEY (context_id, to_node_id)   REFERENCES route_nodes (context_id, node_id),
  FOREIGN KEY (context_id, requires_flag) REFERENCES route_flags (context_id, flag_key),
  FOREIGN KEY (context_id, sets_flag)     REFERENCES route_flags (context_id, flag_key)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_doc_versions_doc_source_revision ON doc_versions (doc_id, source_revision_id);
CREATE INDEX ix_doc_revisions_content_key ON doc_revisions (content_key);
CREATE INDEX ix_doc_revisions_context ON doc_revisions (context_id);
CREATE INDEX ix_content_assets_asset ON content_assets (asset_id);
CREATE INDEX ix_doc_checkpoints_doc_revision ON doc_checkpoints (doc_id, revision_id);
CREATE INDEX ix_doc_version_tips_doc_version_revision ON doc_version_tips (doc_id, version_id, revision_id);
CREATE INDEX ix_doc_heads_context_doc_main_version ON doc_heads (context_id, doc_id, main_version_id);
CREATE INDEX ix_doc_heads_doc_working_revision ON doc_heads (doc_id, working_revision_id);
CREATE INDEX ix_branch_meta_fork_anchor_fork_binding_no ON branch_meta (fork_anchor_id, fork_binding_no);
CREATE INDEX ix_branch_meta_fork_after_chapter ON branch_meta (fork_after_chapter_id);
CREATE INDEX ix_branch_meta_fork_context ON branch_meta (fork_context_id);
CREATE INDEX ix_branch_fork_heads_doc_revision ON branch_fork_heads (doc_id, revision_id);
CREATE INDEX ix_route_nodes_scene_scenek ON route_nodes (scene_id, scene_kind);
CREATE INDEX ix_route_nodes_chapter ON route_nodes (chapter_id);
CREATE INDEX ix_route_edges_context_sets_flag ON route_edges (context_id, sets_flag);
CREATE INDEX ix_route_edges_context_requires_flag ON route_edges (context_id, requires_flag);
CREATE INDEX ix_route_edges_context_to_node ON route_edges (context_id, to_node_id);
CREATE INDEX ix_route_edges_context_from_node ON route_edges (context_id, from_node_id);
