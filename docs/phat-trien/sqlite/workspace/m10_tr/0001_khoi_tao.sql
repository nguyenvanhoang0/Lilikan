-- Lilikan · workspace.sqlite3 · dãy m10_tr · 0001
-- Chủ: M10 · Đối chiếu bản dịch. Tiền tố: tr_. Không cần mô-đun nào.
-- Bản gốc và bản dịch là hai Doc riêng (N3). Tên, thuật ngữ trỏ hồ sơ Wiki qua objects (kết hợp với M2);
-- giới hạn tiết lộ của gói ngữ cảnh đọc M7 khi bật, không có M7 thì tác giả chọn dữ kiện bằng tay.

-- Nguồn của một phiên bản dịch; một nguồn hiệu lực theo phiên bản dịch và ngữ cảnh.
CREATE TABLE tr_sources (
  source_binding_id     BLOB    PRIMARY KEY CHECK (length(source_binding_id) = 16),
  context_id            BLOB    NOT NULL REFERENCES contexts (context_id),
  translated_doc_id     BLOB    NOT NULL,
  translated_version_id BLOB    NOT NULL,
  source_doc_id         BLOB,
  source_revision_id    BLOB,
  external_source_ref   TEXT    CHECK (external_source_ref IS NULL OR json_valid(external_source_ref)),
  active                INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
  confirmed_utc_ms      INTEGER NOT NULL,
  FOREIGN KEY (translated_doc_id, translated_version_id) REFERENCES doc_versions (doc_id, version_id),
  FOREIGN KEY (source_doc_id, source_revision_id) REFERENCES doc_revisions (doc_id, revision_id),
  CHECK (source_revision_id IS NOT NULL OR external_source_ref IS NOT NULL)
) STRICT;
CREATE UNIQUE INDEX ux_tr_sources_active ON tr_sources (context_id, translated_version_id) WHERE active = 1;

CREATE TABLE tr_alignment_groups (
  group_id          BLOB PRIMARY KEY CHECK (length(group_id) = 16),
  source_binding_id BLOB NOT NULL REFERENCES tr_sources (source_binding_id),
  split_code        TEXT NOT NULL DEFAULT 'one_to_one' CHECK (split_code IN ('one_to_one', 'split', 'merge'))
) STRICT;

CREATE TABLE tr_alignment_members (
  group_id   BLOB    NOT NULL REFERENCES tr_alignment_groups (group_id),
  member_no  INTEGER NOT NULL,
  side_code  TEXT    NOT NULL CHECK (side_code IN ('source', 'target')),
  anchor_id  BLOB,
  binding_no INTEGER,
  scene_id   BLOB,
  scene_kind TEXT,
  PRIMARY KEY (group_id, member_no),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  CHECK (anchor_id IS NOT NULL OR scene_id IS NOT NULL)
) STRICT;

-- Cặp mốc đã rà; so với mốc hiện hành để tính “Cần rà”.
CREATE TABLE tr_reviews (
  review_id              BLOB    PRIMARY KEY CHECK (length(review_id) = 16),
  source_binding_id      BLOB    NOT NULL REFERENCES tr_sources (source_binding_id),
  source_doc_id          BLOB    NOT NULL,
  source_revision_id     BLOB    NOT NULL,
  translated_doc_id      BLOB    NOT NULL,
  translated_revision_id BLOB    NOT NULL,
  review_scope           TEXT    CHECK (review_scope IS NULL OR json_valid(review_scope)),
  reviewed_utc_ms        INTEGER NOT NULL,
  FOREIGN KEY (source_doc_id, source_revision_id) REFERENCES doc_revisions (doc_id, revision_id),
  FOREIGN KEY (translated_doc_id, translated_revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

-- Gói ngữ cảnh cho người dịch, có giới hạn tiết lộ.
CREATE TABLE tr_context_packages (
  package_id      BLOB    PRIMARY KEY CHECK (length(package_id) = 16),
  context_id      BLOB    NOT NULL REFERENCES contexts (context_id),
  recipient       TEXT,
  reveal_limit    TEXT    CHECK (reveal_limit IS NULL OR json_valid(reveal_limit)),
  created_utc_ms  INTEGER NOT NULL,
  exported_utc_ms INTEGER
) STRICT;

CREATE TABLE tr_context_items (
  package_id        BLOB    NOT NULL REFERENCES tr_context_packages (package_id),
  item_no           INTEGER NOT NULL,
  item_kind         TEXT    NOT NULL CHECK (item_kind <> '' AND item_kind NOT GLOB '*[^a-z0-9_]*'),  -- mã mở: [ma_mo] tr_context_item
  source_id         BLOB,
  source_kind       TEXT,
  approved_snapshot TEXT    NOT NULL CHECK (json_valid(approved_snapshot)),
  PRIMARY KEY (package_id, item_no),
  FOREIGN KEY (source_id, source_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Tên và thuật ngữ đa ngôn ngữ (NDO-06).
CREATE TABLE tr_terms (
  term_id      BLOB PRIMARY KEY CHECK (length(term_id) = 16),
  scope_id     BLOB NOT NULL REFERENCES scopes (scope_id),
  profile_id   BLOB,
  profile_kind TEXT,
  source_lang  TEXT NOT NULL,
  source_text  TEXT NOT NULL,
  target_lang  TEXT NOT NULL,
  target_text  TEXT NOT NULL,
  status       TEXT NOT NULL DEFAULT 'approved' CHECK (status IN ('approved', 'pending', 'rejected')),
  note         TEXT,
  FOREIGN KEY (profile_id, profile_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_tr_sources_source_doc_source_revision ON tr_sources (source_doc_id, source_revision_id);
CREATE INDEX ix_tr_sources_translated_doc_translated_version ON tr_sources (translated_doc_id, translated_version_id);
CREATE INDEX ix_tr_alignment_groups_source_binding ON tr_alignment_groups (source_binding_id);
CREATE INDEX ix_tr_alignment_members_scene_scenek ON tr_alignment_members (scene_id, scene_kind);
CREATE INDEX ix_tr_alignment_members_anchor_binding_no ON tr_alignment_members (anchor_id, binding_no);
CREATE INDEX ix_tr_reviews_translated_doc_translated_revision ON tr_reviews (translated_doc_id, translated_revision_id);
CREATE INDEX ix_tr_reviews_source_doc_source_revision ON tr_reviews (source_doc_id, source_revision_id);
CREATE INDEX ix_tr_reviews_source_binding ON tr_reviews (source_binding_id);
CREATE INDEX ix_tr_context_packages_context ON tr_context_packages (context_id);
CREATE INDEX ix_tr_context_items_source_sourcek ON tr_context_items (source_id, source_kind);
CREATE INDEX ix_tr_terms_profile_profilek ON tr_terms (profile_id, profile_kind);
CREATE INDEX ix_tr_terms_scope ON tr_terms (scope_id);
