-- Lilikan · workspace.sqlite3 · dãy m01_idea · 0001
-- Chủ: M1 · Ý tưởng. Tiền tố: idea. FK chỉ tới bảng nền và bảng idea* (LT-03).
-- Trỏ sang mô-đun khác bằng (id, kind) qua objects: đích dùng, cảnh gieo/thu hoạch (M4).

-- Ý tưởng; ID cũng là ID đối tượng (kind = 'idea').
CREATE TABLE ideas (
  idea_id        BLOB    PRIMARY KEY CHECK (length(idea_id) = 16) REFERENCES objects (object_id),
  title          TEXT    NOT NULL,
  body_doc_id    BLOB    REFERENCES docs (doc_id),
  status_code    TEXT    NOT NULL DEFAULT 'unused' CHECK (status_code IN ('unused', 'planned', 'used', 'set_aside')),
  created_utc_ms INTEGER NOT NULL,
  updated_utc_ms INTEGER NOT NULL
) STRICT;

CREATE TABLE idea_tags (
  tag_id   BLOB    PRIMARY KEY CHECK (length(tag_id) = 16),
  scope_id BLOB    NOT NULL REFERENCES scopes (scope_id),
  name     TEXT    NOT NULL,
  color    TEXT,
  UNIQUE (scope_id, name)
) STRICT;

CREATE TABLE idea_tag_links (
  idea_id BLOB NOT NULL REFERENCES ideas (idea_id),
  tag_id  BLOB NOT NULL REFERENCES idea_tags (tag_id),
  PRIMARY KEY (idea_id, tag_id)
) STRICT;

-- Lượt dùng theo đích: cùng ý có thể Đã dùng ở A và Dự định dùng ở B.
CREATE TABLE idea_uses (
  use_id         BLOB    PRIMARY KEY CHECK (length(use_id) = 16),
  idea_id        BLOB    NOT NULL REFERENCES ideas (idea_id),
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  target_id      BLOB    NOT NULL,
  target_kind    TEXT    NOT NULL,
  use_code       TEXT    NOT NULL CHECK (use_code IN ('planned', 'used')),
  anchor_id      BLOB,
  binding_no     INTEGER,
  operation_id   BLOB    NOT NULL UNIQUE,
  created_utc_ms INTEGER NOT NULL,
  FOREIGN KEY (target_id, target_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((anchor_id IS NULL) = (binding_no IS NULL))
) STRICT;

-- Gieo, thu hoạch (IDEA-10). Cảnh là tham chiếu qua objects; Timeline tắt thì gắn theo Doc, đoạn.
CREATE TABLE idea_use_milestones (
  milestone_id    BLOB    PRIMARY KEY CHECK (length(milestone_id) = 16),
  use_id          BLOB    NOT NULL REFERENCES idea_uses (use_id),
  milestone_kind  TEXT    NOT NULL CHECK (milestone_kind IN ('seed', 'harvest')),
  scene_id        BLOB,
  scene_kind      TEXT,
  anchor_id       BLOB,
  binding_no      INTEGER,
  recorded_utc_ms INTEGER NOT NULL,
  FOREIGN KEY (scene_id, scene_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((scene_id IS NULL) = (scene_kind IS NULL)),
  CHECK ((anchor_id IS NULL) = (binding_no IS NULL))
) STRICT;

-- Vị trí theo Quyển (17 §2.4).
CREATE TABLE idea_placements (
  context_id BLOB NOT NULL REFERENCES contexts (context_id),
  idea_id    BLOB NOT NULL REFERENCES ideas (idea_id),
  volume_id  BLOB NOT NULL REFERENCES volumes (volume_id),
  PRIMARY KEY (context_id, idea_id)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_ideas_body_doc ON ideas (body_doc_id);
CREATE INDEX ix_idea_tag_links_tag ON idea_tag_links (tag_id);
CREATE INDEX ix_idea_uses_anchor_binding_no ON idea_uses (anchor_id, binding_no);
CREATE INDEX ix_idea_uses_target_targetk ON idea_uses (target_id, target_kind);
CREATE INDEX ix_idea_uses_context ON idea_uses (context_id);
CREATE INDEX ix_idea_uses_idea ON idea_uses (idea_id);
CREATE INDEX ix_idea_use_milestones_anchor_binding_no ON idea_use_milestones (anchor_id, binding_no);
CREATE INDEX ix_idea_use_milestones_scene_scenek ON idea_use_milestones (scene_id, scene_kind);
CREATE INDEX ix_idea_use_milestones_use ON idea_use_milestones (use_id);
CREATE INDEX ix_idea_placements_volume ON idea_placements (volume_id);
CREATE INDEX ix_idea_placements_idea ON idea_placements (idea_id);
