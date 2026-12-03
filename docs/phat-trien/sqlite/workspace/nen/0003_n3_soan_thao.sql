-- Lilikan · workspace.sqlite3 · dãy nen · 0003
-- Chủ: N3 · Soạn thảo (Doc, neo, căn cứ, ghi chú, bộ định dạng, trạng thái làm việc trên máy)

-- Bộ định dạng vai trò (A14): theo phạm vi; bộ có sẵn có builtin = 1.
CREATE TABLE format_role_sets (
  set_id         BLOB    PRIMARY KEY CHECK (length(set_id) = 16),
  scope_id       BLOB    NOT NULL REFERENCES scopes (scope_id),
  name           TEXT    NOT NULL,
  builtin        INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  created_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE format_role_rules (
  set_id    BLOB    NOT NULL REFERENCES format_role_sets (set_id),
  rule_no   INTEGER NOT NULL,
  role_code TEXT    NOT NULL,          -- lời thoại, suy nghĩ, thư, tin nhắn, hệ thống…
  marker    TEXT,                      -- ký hiệu mở/đóng: “ ”, ‘ ’, 『 』, [ ]…
  style     TEXT    CHECK (style IS NULL OR json_valid(style)),
  PRIMARY KEY (set_id, rule_no)
) STRICT;

-- Doc: bản thảo, phần của Chương, ghi chép, tư liệu. Vị trí tổ chức ở doc_placements, chapter_docs (N2).
CREATE TABLE docs (
  doc_id         BLOB    PRIMARY KEY CHECK (length(doc_id) = 16) REFERENCES objects (object_id),
  title          TEXT    NOT NULL,
  doc_kind       TEXT    NOT NULL CHECK (doc_kind IN ('prose', 'outline', 'material', 'body')),  -- body: nội dung dài của ý tưởng, hồ sơ
  language_tag   TEXT    NOT NULL,                        -- BCP 47
  count_rule     TEXT    NOT NULL DEFAULT 'words' CHECK (count_rule IN ('words', 'chars')),
  format_set_id  BLOB    REFERENCES format_role_sets (set_id),
  created_utc_ms INTEGER NOT NULL,
  updated_utc_ms INTEGER NOT NULL
) STRICT;

-- Neo văn bản; lần gắn ở anchor_revisions. owner_part ghi bên tạo neo.
CREATE TABLE text_anchors (
  anchor_id          BLOB    PRIMARY KEY CHECK (length(anchor_id) = 16),
  doc_id             BLOB    NOT NULL REFERENCES docs (doc_id),
  context_id         BLOB    NOT NULL REFERENCES contexts (context_id),
  current_binding_no INTEGER,
  anchor_role        TEXT    NOT NULL,
  owner_part         TEXT    NOT NULL,
  created_utc_ms     INTEGER NOT NULL,
  UNIQUE (anchor_id, doc_id),
  FOREIGN KEY (anchor_id, current_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no) DEFERRABLE INITIALLY DEFERRED
) STRICT;

-- Mỗi lần gắn neo vào một revision. Offset theo Unicode scalar, đầu gồm, cuối loại trừ.
CREATE TABLE anchor_revisions (
  anchor_id          BLOB    NOT NULL,
  binding_no         INTEGER NOT NULL,
  doc_id             BLOB    NOT NULL,
  revision_id        BLOB    NOT NULL,
  start_paragraph_id TEXT    NOT NULL,
  start_offset       INTEGER NOT NULL CHECK (start_offset >= 0),
  end_paragraph_id   TEXT    NOT NULL,
  end_offset         INTEGER NOT NULL CHECK (end_offset >= 0),
  boundary_excerpt   TEXT,
  attachment_code    TEXT    NOT NULL CHECK (attachment_code IN ('exact', 'relinked', 'fuzzy', 'lost')),
  bound_utc_ms       INTEGER NOT NULL,
  PRIMARY KEY (anchor_id, binding_no),
  FOREIGN KEY (anchor_id, doc_id) REFERENCES text_anchors (anchor_id, doc_id),
  FOREIGN KEY (doc_id, revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

-- Căn cứ trong bản văn cho một liên kết, quan hệ hoặc dữ kiện đã đăng ký ở objects.
CREATE TABLE relation_evidence (
  evidence_id    BLOB    PRIMARY KEY CHECK (length(evidence_id) = 16),
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  link_object_id BLOB    NOT NULL,
  link_kind      TEXT    NOT NULL,
  anchor_id      BLOB,
  binding_no     INTEGER,
  basis_role     TEXT    NOT NULL,
  note           TEXT,
  created_utc_ms INTEGER NOT NULL,
  FOREIGN KEY (link_object_id, link_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((anchor_id IS NULL) = (binding_no IS NULL))
) STRICT;

-- Ghi chú gắn đoạn.
CREATE TABLE doc_notes (
  note_id        BLOB    PRIMARY KEY CHECK (length(note_id) = 16),
  doc_id         BLOB    NOT NULL REFERENCES docs (doc_id),
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  anchor_id      BLOB    REFERENCES text_anchors (anchor_id),
  body           TEXT    NOT NULL,
  done           INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1)),
  created_utc_ms INTEGER NOT NULL,
  updated_utc_ms INTEGER NOT NULL
) STRICT;

-- ===== Trạng thái làm việc trên máy (local_*): không vào gói, không vào bản sao lưu kho.

CREATE TABLE local_resume_points (
  workspace_key  TEXT    NOT NULL,
  resume_kind    TEXT    NOT NULL CHECK (resume_kind IN ('doc', 'space')),
  resume_key     TEXT    NOT NULL,
  context_id     BLOB,
  doc_id         BLOB,
  version_id     BLOB,
  revision_id    BLOB,
  caret          TEXT    CHECK (caret IS NULL OR json_valid(caret)),
  scroll_ratio   REAL,
  updated_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (workspace_key, resume_kind, resume_key)
) STRICT;

CREATE TABLE local_workspace_tabs (
  workspace_key TEXT    NOT NULL,
  tab_no        INTEGER NOT NULL,
  name          TEXT    NOT NULL,
  layout_code   TEXT    NOT NULL,
  tab_kind      TEXT    NOT NULL DEFAULT 'write',
  is_active     INTEGER NOT NULL DEFAULT 0 CHECK (is_active IN (0, 1)),
  PRIMARY KEY (workspace_key, tab_no)
) STRICT;

CREATE TABLE local_panes (
  workspace_key TEXT    NOT NULL,
  pane_id       TEXT    NOT NULL,
  tab_no        INTEGER,
  pane_role     TEXT    NOT NULL CHECK (pane_role IN ('main', 'side', 'reference')),
  target_kind   TEXT,
  target_id     BLOB,
  context_id    BLOB,
  version_id    BLOB,
  revision_id   BLOB,
  read_pos      TEXT    CHECK (read_pos IS NULL OR json_valid(read_pos)),
  locked        INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0, 1)),
  PRIMARY KEY (workspace_key, pane_id),
  FOREIGN KEY (workspace_key, tab_no) REFERENCES local_workspace_tabs (workspace_key, tab_no) ON DELETE CASCADE
) STRICT;

CREATE TABLE local_pane_history (
  workspace_key  TEXT    NOT NULL,
  pane_id        TEXT    NOT NULL,
  entry_no       INTEGER NOT NULL,
  target_kind    TEXT    NOT NULL,
  target_id      BLOB    NOT NULL,
  revision_id    BLOB,
  return_pos     TEXT    CHECK (return_pos IS NULL OR json_valid(return_pos)),
  opened_utc_ms  INTEGER NOT NULL,
  PRIMARY KEY (workspace_key, pane_id, entry_no),
  FOREIGN KEY (workspace_key, pane_id) REFERENCES local_panes (workspace_key, pane_id) ON DELETE CASCADE
) STRICT;

-- Lần mở thành công ở khung chính, cho “Mở gần nhất” (LIB-05, LIB-08).
CREATE TABLE local_doc_opens (
  doc_id              BLOB    NOT NULL,
  context_id          BLOB    NOT NULL,
  last_opened_utc_ms  INTEGER NOT NULL,
  open_count          INTEGER NOT NULL DEFAULT 1,
  PRIMARY KEY (doc_id, context_id)
) STRICT;

-- Bản cứu phần đệm sau ngắt (17 §5.2).
CREATE TABLE local_rescue_buffers (
  workspace_key    TEXT    NOT NULL,
  pane_id          TEXT    NOT NULL,
  doc_id           BLOB    NOT NULL,
  context_id       BLOB    NOT NULL,
  base_revision_id BLOB    NOT NULL,
  content          TEXT    NOT NULL CHECK (json_valid(content)),
  saved_utc_ms     INTEGER NOT NULL,
  PRIMARY KEY (workspace_key, pane_id)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_format_role_sets_scope ON format_role_sets (scope_id);
CREATE INDEX ix_docs_format_set ON docs (format_set_id);
CREATE INDEX ix_text_anchors_anchor_current_binding_no ON text_anchors (anchor_id, current_binding_no);
CREATE INDEX ix_text_anchors_context ON text_anchors (context_id);
CREATE INDEX ix_text_anchors_doc ON text_anchors (doc_id);
CREATE INDEX ix_anchor_revisions_doc_revision ON anchor_revisions (doc_id, revision_id);
CREATE INDEX ix_anchor_revisions_anchor_doc ON anchor_revisions (anchor_id, doc_id);
CREATE INDEX ix_relation_evidence_anchor_binding_no ON relation_evidence (anchor_id, binding_no);
CREATE INDEX ix_relation_evidence_link_object_linkk ON relation_evidence (link_object_id, link_kind);
CREATE INDEX ix_relation_evidence_context ON relation_evidence (context_id);
CREATE INDEX ix_doc_notes_anchor ON doc_notes (anchor_id);
CREATE INDEX ix_doc_notes_context ON doc_notes (context_id);
CREATE INDEX ix_doc_notes_doc ON doc_notes (doc_id);
CREATE INDEX ix_local_panes_workspace_key_tab_no ON local_panes (workspace_key, tab_no);

-- ===== Chỉ mục tra cứu
CREATE INDEX ix_local_doc_opens_recent ON local_doc_opens (last_opened_utc_ms DESC);             -- Mở gần nhất
