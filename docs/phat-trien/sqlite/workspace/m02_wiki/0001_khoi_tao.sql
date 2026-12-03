-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0001
-- Chủ: M2 · Wiki. Tiền tố: wiki_. FK chỉ tới bảng nền và bảng wiki_*.
-- Quan hệ thuộc M3 (rel_*), dữ kiện theo mốc thuộc M7 (moc_*), mệnh đề thuộc M6 (prop_*).

-- Danh mục nhãn hồ sơ theo phạm vi: bảy nhãn có sẵn và nhãn tác giả thêm.
CREATE TABLE wiki_type_catalog (
  scope_id  BLOB    NOT NULL REFERENCES scopes (scope_id),
  type_code TEXT    NOT NULL,     -- character, creature, item, place, organization, term, system, hoặc mã tự đặt
  name      TEXT    NOT NULL,
  builtin   INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  hidden    INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  PRIMARY KEY (scope_id, type_code)
) STRICT;

-- Danh mục Mục Wiki (A15): mục dùng chung và mục theo nhãn.
CREATE TABLE wiki_section_catalog (
  scope_id     BLOB    NOT NULL REFERENCES scopes (scope_id),
  section_code TEXT    NOT NULL,
  name         TEXT    NOT NULL,
  applies_to   TEXT    NOT NULL CHECK (json_valid(applies_to)),   -- ["*"] hoặc danh sách type_code
  feature_key  TEXT,                                               -- mục cần tính năng nào (vd. wiki.stat); tắt thì không có trong danh sách
  builtin      INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  sort         INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (scope_id, section_code)
) STRICT;

-- Hồ sơ; ID cũng là ID đối tượng (kind = 'wiki_profile').
CREATE TABLE wiki_profiles (
  profile_id     BLOB    PRIMARY KEY CHECK (length(profile_id) = 16) REFERENCES objects (object_id),
  title          TEXT    NOT NULL,
  summary        TEXT,
  body_doc_id    BLOB    REFERENCES docs (doc_id),
  cover_asset_id BLOB    REFERENCES asset_items (asset_id),
  created_utc_ms INTEGER NOT NULL,
  updated_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE wiki_profile_types (
  profile_id BLOB NOT NULL REFERENCES wiki_profiles (profile_id),
  type_code  TEXT NOT NULL,
  PRIMARY KEY (profile_id, type_code)
) STRICT;

-- Mục đã thêm vào trang hồ sơ (hồ sơ mới mở trang trống, A15).
CREATE TABLE wiki_sections (
  profile_id   BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  section_code TEXT    NOT NULL,
  position     INTEGER NOT NULL DEFAULT 0,
  collapsed    INTEGER NOT NULL DEFAULT 0 CHECK (collapsed IN (0, 1)),
  PRIMARY KEY (profile_id, section_code)
) STRICT;

-- Giá trị trường nền (tổng quan, không theo mốc). Kiểu và đơn vị theo từ điển thuộc tính trong app.
CREATE TABLE wiki_attributes (
  attribute_id   BLOB    PRIMARY KEY CHECK (length(attribute_id) = 16),
  profile_id     BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  section_code   TEXT    NOT NULL,
  attribute_code TEXT    NOT NULL,
  value          TEXT    NOT NULL CHECK (json_valid(value)),
  position       INTEGER NOT NULL DEFAULT 0,
  updated_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE wiki_names (
  name_id      BLOB    PRIMARY KEY CHECK (length(name_id) = 16),
  profile_id   BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  language_tag TEXT    NOT NULL,
  name_text    TEXT    NOT NULL,
  name_role    TEXT    NOT NULL CHECK (name_role IN ('primary', 'alias', 'title', 'nickname', 'translated')),
  review_code  TEXT    NOT NULL DEFAULT 'confirmed' CHECK (review_code IN ('confirmed', 'pending', 'rejected'))
) STRICT;

CREATE TABLE wiki_tags (
  tag_id   BLOB    PRIMARY KEY CHECK (length(tag_id) = 16),
  scope_id BLOB    NOT NULL REFERENCES scopes (scope_id),
  name     TEXT    NOT NULL,
  color    TEXT,
  builtin  INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  hidden   INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  UNIQUE (scope_id, name)
) STRICT;

CREATE TABLE wiki_tag_links (
  profile_id BLOB NOT NULL REFERENCES wiki_profiles (profile_id),
  tag_id     BLOB NOT NULL REFERENCES wiki_tags (tag_id),
  PRIMARY KEY (profile_id, tag_id)
) STRICT;

-- Nguồn tư liệu và trích dẫn (WIKI cite).
CREATE TABLE wiki_sources (
  source_id      BLOB    PRIMARY KEY CHECK (length(source_id) = 16),
  scope_id       BLOB    NOT NULL REFERENCES scopes (scope_id),
  title          TEXT    NOT NULL,
  author         TEXT,
  ref_text       TEXT,
  url            TEXT,
  created_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE wiki_citations (
  citation_id  BLOB    PRIMARY KEY CHECK (length(citation_id) = 16),
  profile_id   BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  attribute_id BLOB    REFERENCES wiki_attributes (attribute_id),
  source_id    BLOB    REFERENCES wiki_sources (source_id),
  doc_id       BLOB    REFERENCES docs (doc_id),
  anchor_id    BLOB,
  binding_no   INTEGER,
  locator      TEXT,
  note         TEXT,
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK (source_id IS NOT NULL OR doc_id IS NOT NULL)
) STRICT;

-- Liên kết trong bản văn đã xác nhận (tên ở đoạn → hồ sơ).
CREATE TABLE wiki_text_links (
  link_id        BLOB    PRIMARY KEY CHECK (length(link_id) = 16),
  profile_id     BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  anchor_id      BLOB    NOT NULL,
  binding_no     INTEGER NOT NULL,
  name_id        BLOB    REFERENCES wiki_names (name_id),
  confirm_code   TEXT    NOT NULL CHECK (confirm_code IN ('confirmed', 'rejected')),
  created_utc_ms INTEGER NOT NULL,
  UNIQUE (anchor_id, binding_no),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no)
) STRICT;

-- Gợi ý đã bỏ qua hoặc để sau; gợi ý mới là dẫn xuất, không lưu.
CREATE TABLE wiki_suggestion_marks (
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  doc_id         BLOB    NOT NULL REFERENCES docs (doc_id),
  suggestion_key TEXT    NOT NULL,
  mark           TEXT    NOT NULL CHECK (mark IN ('dismissed', 'later')),
  until_utc_ms   INTEGER,
  PRIMARY KEY (context_id, doc_id, suggestion_key)
) STRICT;

-- Duyệt Wiki sau Chương (A7): Chương đã duyệt tới revision nào.
CREATE TABLE wiki_chapter_reviews (
  context_id           BLOB    NOT NULL,
  chapter_id           BLOB    NOT NULL,
  doc_id               BLOB    NOT NULL,
  reviewed_revision_id BLOB    NOT NULL,
  reviewed_utc_ms      INTEGER NOT NULL,
  PRIMARY KEY (context_id, chapter_id, doc_id),
  FOREIGN KEY (context_id, chapter_id) REFERENCES chapter_placements (context_id, chapter_id),
  FOREIGN KEY (doc_id, reviewed_revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

-- Gộp hồ sơ (WIKI-15): hồ sơ bị gộp còn dòng objects và một chuyển hướng; nhật ký để hoàn tác.
CREATE TABLE wiki_merges (
  merge_id          BLOB    PRIMARY KEY CHECK (length(merge_id) = 16),
  kept_profile_id   BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  merged_profile_id BLOB    NOT NULL REFERENCES objects (object_id),
  field_choices     TEXT    NOT NULL CHECK (json_valid(field_choices)),
  moved_links       TEXT    NOT NULL CHECK (json_valid(moved_links)),
  dropped           TEXT    NOT NULL CHECK (json_valid(dropped)),
  merged_utc_ms     INTEGER NOT NULL,
  undone_utc_ms     INTEGER
) STRICT;

CREATE TABLE wiki_redirects (
  from_profile_id BLOB PRIMARY KEY REFERENCES objects (object_id),
  to_profile_id   BLOB NOT NULL REFERENCES wiki_profiles (profile_id),
  merge_id        BLOB NOT NULL REFERENCES wiki_merges (merge_id)
) STRICT;

-- Tiếp nhận Ý tưởng vào Wiki (WIKI-05, tính năng kết hợp thuộc Wiki). Ý tưởng trỏ qua objects.
CREATE TABLE wiki_adoptions (
  adoption_id        BLOB    PRIMARY KEY CHECK (length(adoption_id) = 16),
  idea_id            BLOB    NOT NULL,
  idea_kind          TEXT    NOT NULL DEFAULT 'idea' CHECK (idea_kind = 'idea'),
  profile_id         BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  context_id         BLOB    NOT NULL REFERENCES contexts (context_id),
  operation_id       BLOB    NOT NULL UNIQUE,
  source_doc_id      BLOB,
  source_revision_id BLOB,
  adopted_utc_ms     INTEGER NOT NULL,
  FOREIGN KEY (idea_id, idea_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (source_doc_id, source_revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

CREATE TABLE wiki_placements (
  context_id BLOB NOT NULL REFERENCES contexts (context_id),
  profile_id BLOB NOT NULL REFERENCES wiki_profiles (profile_id),
  volume_id  BLOB NOT NULL REFERENCES volumes (volume_id),
  PRIMARY KEY (context_id, profile_id)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_wiki_profiles_cover_asset ON wiki_profiles (cover_asset_id);
CREATE INDEX ix_wiki_profiles_body_doc ON wiki_profiles (body_doc_id);
CREATE INDEX ix_wiki_attributes_profile ON wiki_attributes (profile_id);
CREATE INDEX ix_wiki_names_profile ON wiki_names (profile_id);
CREATE INDEX ix_wiki_tag_links_tag ON wiki_tag_links (tag_id);
CREATE INDEX ix_wiki_sources_scope ON wiki_sources (scope_id);
CREATE INDEX ix_wiki_citations_anchor_binding_no ON wiki_citations (anchor_id, binding_no);
CREATE INDEX ix_wiki_citations_doc ON wiki_citations (doc_id);
CREATE INDEX ix_wiki_citations_source ON wiki_citations (source_id);
CREATE INDEX ix_wiki_citations_attribute ON wiki_citations (attribute_id);
CREATE INDEX ix_wiki_citations_profile ON wiki_citations (profile_id);
CREATE INDEX ix_wiki_text_links_name ON wiki_text_links (name_id);
CREATE INDEX ix_wiki_text_links_context ON wiki_text_links (context_id);
CREATE INDEX ix_wiki_text_links_profile ON wiki_text_links (profile_id);
CREATE INDEX ix_wiki_suggestion_marks_doc ON wiki_suggestion_marks (doc_id);
CREATE INDEX ix_wiki_chapter_reviews_doc_reviewed_revision ON wiki_chapter_reviews (doc_id, reviewed_revision_id);
CREATE INDEX ix_wiki_merges_merged_profile ON wiki_merges (merged_profile_id);
CREATE INDEX ix_wiki_merges_kept_profile ON wiki_merges (kept_profile_id);
CREATE INDEX ix_wiki_redirects_merge ON wiki_redirects (merge_id);
CREATE INDEX ix_wiki_redirects_to_profile ON wiki_redirects (to_profile_id);
CREATE INDEX ix_wiki_adoptions_source_doc_source_revision ON wiki_adoptions (source_doc_id, source_revision_id);
CREATE INDEX ix_wiki_adoptions_idea_ideak ON wiki_adoptions (idea_id, idea_kind);
CREATE INDEX ix_wiki_adoptions_context ON wiki_adoptions (context_id);
CREATE INDEX ix_wiki_adoptions_profile ON wiki_adoptions (profile_id);
CREATE INDEX ix_wiki_placements_volume ON wiki_placements (volume_id);
CREATE INDEX ix_wiki_placements_profile ON wiki_placements (profile_id);
