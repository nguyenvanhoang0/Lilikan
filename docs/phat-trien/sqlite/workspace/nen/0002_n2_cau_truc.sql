-- Lilikan · workspace.sqlite3 · dãy nen · 0002
-- Chủ: N2 · Thư viện và cấu trúc (phần đầu: phạm vi, Truyện, nhánh, Quyển, Chương, nhãn)

-- Phạm vi: một Thư viện mỗi kho, một phạm vi mỗi Truyện. ID phạm vi cũng là ID đối tượng.
CREATE TABLE scopes (
  scope_id       BLOB    PRIMARY KEY CHECK (length(scope_id) = 16) REFERENCES objects (object_id),
  scope_kind     TEXT    NOT NULL CHECK (scope_kind IN ('library', 'story')),
  created_utc_ms INTEGER NOT NULL
) STRICT;
CREATE UNIQUE INDEX ux_scopes_one_library ON scopes (scope_kind) WHERE scope_kind = 'library';

CREATE TABLE stories (
  story_id       BLOB    PRIMARY KEY REFERENCES scopes (scope_id),
  title          TEXT    NOT NULL,
  description    TEXT,
  cover_asset_id BLOB    REFERENCES asset_items (asset_id),
  sort_key       TEXT    NOT NULL DEFAULT '',
  created_utc_ms INTEGER NOT NULL,
  updated_utc_ms INTEGER NOT NULL
) STRICT;

-- Ngữ cảnh: gốc Thư viện, nhánh chính và nhánh của từng Truyện. Chi tiết nhánh ở branch_meta (N4).
CREATE TABLE contexts (
  context_id        BLOB    PRIMARY KEY CHECK (length(context_id) = 16) REFERENCES objects (object_id),
  scope_id          BLOB    NOT NULL REFERENCES scopes (scope_id),
  parent_context_id BLOB    REFERENCES contexts (context_id),
  context_kind      TEXT    NOT NULL CHECK (context_kind IN ('library', 'main', 'branch')),
  name              TEXT,
  created_utc_ms    INTEGER NOT NULL,
  UNIQUE (context_id, scope_id),
  CHECK ((context_kind = 'branch') = (parent_context_id IS NOT NULL))
) STRICT;
CREATE UNIQUE INDEX ux_contexts_one_root ON contexts (scope_id) WHERE context_kind IN ('library', 'main');

CREATE TABLE volumes (
  volume_id      BLOB    PRIMARY KEY CHECK (length(volume_id) = 16) REFERENCES objects (object_id),
  story_id       BLOB    NOT NULL REFERENCES stories (story_id),
  title          TEXT    NOT NULL,
  sort_key       TEXT    NOT NULL,
  cover_asset_id BLOB    REFERENCES asset_items (asset_id),
  detached       INTEGER NOT NULL DEFAULT 0 CHECK (detached IN (0, 1)),   -- cờ rời mạch khi Quyển ở Lưu trữ
  created_utc_ms INTEGER NOT NULL,
  UNIQUE (volume_id, story_id)
) STRICT;

-- Loại Chương và cách đánh số theo Truyện (đặc tả 02/12 §3.3).
CREATE TABLE chapter_kinds (
  story_id        BLOB    NOT NULL REFERENCES stories (story_id),
  kind_id         TEXT    NOT NULL,
  name            TEXT    NOT NULL,
  counts_in_order INTEGER NOT NULL DEFAULT 1 CHECK (counts_in_order IN (0, 1)),
  numbering       TEXT    NOT NULL DEFAULT 'main_seq' CHECK (numbering IN ('main_seq', 'own_seq', 'none')),
  builtin         INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  sort            INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (story_id, kind_id)
) STRICT;

CREATE TABLE chapters (
  chapter_id     BLOB    PRIMARY KEY CHECK (length(chapter_id) = 16) REFERENCES objects (object_id),
  story_id       BLOB    NOT NULL REFERENCES stories (story_id),
  title          TEXT    NOT NULL,
  kind_id        TEXT    NOT NULL DEFAULT 'main',
  detached       INTEGER NOT NULL DEFAULT 0 CHECK (detached IN (0, 1)),
  created_utc_ms INTEGER NOT NULL,
  UNIQUE (chapter_id, story_id),
  FOREIGN KEY (story_id, kind_id) REFERENCES chapter_kinds (story_id, kind_id)
) STRICT;

-- Vị trí Chương theo nhánh. Cột story_id để khóa ghép bảo đảm cùng Truyện.
CREATE TABLE chapter_placements (
  context_id BLOB NOT NULL,
  chapter_id BLOB NOT NULL,
  story_id   BLOB NOT NULL,
  volume_id  BLOB,
  sort_key   TEXT NOT NULL,
  PRIMARY KEY (context_id, chapter_id),
  FOREIGN KEY (context_id, story_id) REFERENCES contexts (context_id, scope_id),
  FOREIGN KEY (chapter_id, story_id) REFERENCES chapters (chapter_id, story_id),
  FOREIGN KEY (volume_id, story_id)  REFERENCES volumes (volume_id, story_id)
) STRICT;

-- Phạm vi dùng mục Dùng chung.
CREATE TABLE scope_shared_refs (
  using_scope_id BLOB    NOT NULL REFERENCES scopes (scope_id),
  object_id      BLOB    NOT NULL,
  object_kind    TEXT    NOT NULL,
  added_utc_ms   INTEGER NOT NULL,
  PRIMARY KEY (using_scope_id, object_id),
  FOREIGN KEY (object_id, object_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Nhãn trạng thái Chương theo phạm vi; đổi tên giữ label_id (F8 §5).
CREATE TABLE chapter_status_labels (
  scope_id  BLOB    NOT NULL REFERENCES scopes (scope_id),
  label_id  TEXT    NOT NULL,
  axis      TEXT    NOT NULL CHECK (axis IN ('work', 'release')),
  base_code TEXT    NOT NULL CHECK (base_code IN ('planned', 'writing', 'draft_done', 'edited', 'ready', 'published', 'custom')),
  name      TEXT    NOT NULL,
  shown     INTEGER NOT NULL DEFAULT 1 CHECK (shown IN (0, 1)),
  sort      INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (scope_id, label_id)
) STRICT;

-- Lịch sử lệnh cấu trúc: dời, gom, đánh số lại, tạo Chương từ bản thảo; hoàn tác theo nhóm.
CREATE TABLE structure_ops (
  op_id           BLOB    PRIMARY KEY CHECK (length(op_id) = 16),
  operation_id    BLOB    NOT NULL UNIQUE,
  context_id      BLOB    NOT NULL REFERENCES contexts (context_id),
  op_kind         TEXT    NOT NULL CHECK (op_kind IN ('move', 'group_move', 'gather', 'renumber', 'chapter_from_doc',
                                                     'volume_add', 'volume_archive', 'volume_restore', 'chapter_archive', 'chapter_restore')),
  undo_of_op_id   BLOB    REFERENCES structure_ops (op_id),
  recorded_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE structure_op_items (
  op_id       BLOB NOT NULL REFERENCES structure_ops (op_id),
  item_no     INTEGER NOT NULL,
  object_id   BLOB NOT NULL,
  object_kind TEXT NOT NULL,
  before      TEXT CHECK (before IS NULL OR json_valid(before)),
  after       TEXT CHECK (after IS NULL OR json_valid(after)),
  neighbors   TEXT CHECK (neighbors IS NULL OR json_valid(neighbors)),
  PRIMARY KEY (op_id, item_no),
  FOREIGN KEY (object_id, object_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_stories_cover_asset ON stories (cover_asset_id);
CREATE INDEX ix_contexts_parent_context ON contexts (parent_context_id);
CREATE INDEX ix_volumes_cover_asset ON volumes (cover_asset_id);
CREATE INDEX ix_volumes_story ON volumes (story_id);
CREATE INDEX ix_chapters_story_kind ON chapters (story_id, kind_id);
CREATE INDEX ix_chapter_placements_volume_story ON chapter_placements (volume_id, story_id);
CREATE INDEX ix_chapter_placements_chapter_story ON chapter_placements (chapter_id, story_id);
CREATE INDEX ix_chapter_placements_context_story ON chapter_placements (context_id, story_id);
CREATE INDEX ix_scope_shared_refs_object_objectk ON scope_shared_refs (object_id, object_kind);
CREATE INDEX ix_structure_ops_undo_of_op ON structure_ops (undo_of_op_id);
CREATE INDEX ix_structure_ops_context ON structure_ops (context_id);
CREATE INDEX ix_structure_op_items_object_objectk ON structure_op_items (object_id, object_kind);
