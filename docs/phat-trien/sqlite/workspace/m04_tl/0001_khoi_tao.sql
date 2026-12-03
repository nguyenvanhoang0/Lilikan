-- Lilikan · workspace.sqlite3 · dãy m04_tl · 0001
-- Chủ: M4 · Timeline (trục được kể). Tiền tố: tl_. Không cần mô-đun nào.
-- Có mặt, được nhắc theo Chương và cảnh (TL-04) là tính năng kết hợp thuộc Timeline; chủ thể trỏ qua objects.
-- Sự kiện, thời gian thế giới thuộc M5 (cal_*).

-- Dòng Timeline: của Truyện, hoặc dòng ngoài truyện ở Thư viện (LIB-06).
CREATE TABLE tl_timelines (
  context_id    BLOB    NOT NULL REFERENCES contexts (context_id),
  timeline_id   BLOB    NOT NULL,
  timeline_kind TEXT    NOT NULL CHECK (timeline_kind IN ('story', 'standalone')),
  name          TEXT    NOT NULL,
  PRIMARY KEY (context_id, timeline_id)
) STRICT;

CREATE TABLE tl_scene_types (
  scope_id  BLOB    NOT NULL REFERENCES scopes (scope_id),
  type_code TEXT    NOT NULL,     -- action, dialogue, rest, info, flashback, transition, hoặc mã tự đặt
  name      TEXT    NOT NULL,
  color     TEXT,
  builtin   INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
  PRIMARY KEY (scope_id, type_code)
) STRICT;

-- Làn góc nhìn, mạch (Nâng cao).
CREATE TABLE tl_lanes (
  context_id   BLOB    NOT NULL REFERENCES contexts (context_id),
  lane_id      BLOB    NOT NULL,
  lane_kind    TEXT    NOT NULL CHECK (lane_kind <> '' AND lane_kind NOT GLOB '*[^a-z0-9_]*'),  -- mã mở: [ma_mo] tl_lane
  name         TEXT    NOT NULL,
  subject_id   BLOB,
  subject_kind TEXT,
  sort         INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (context_id, lane_id),
  FOREIGN KEY (subject_id, subject_kind) REFERENCES objects (object_id, kind)
) STRICT;

-- Cảnh; scene_id cũng là ID đối tượng (kind = 'tl_scene'). Có thể có 0 Chương, 0 Doc.
CREATE TABLE tl_scenes (
  context_id     BLOB    NOT NULL REFERENCES contexts (context_id),
  scene_id       BLOB    NOT NULL REFERENCES objects (object_id),
  timeline_id    BLOB,
  title          TEXT    NOT NULL,
  summary        TEXT,
  planning_code  TEXT    NOT NULL DEFAULT 'planned' CHECK (planning_code IN ('planned', 'drafted', 'written', 'cut')),
  volume_id      BLOB    REFERENCES volumes (volume_id),           -- vị trí lập kế hoạch
  type_code      TEXT,
  lane_id        BLOB,
  plan_sort_key  TEXT    NOT NULL DEFAULT '',                      -- thứ tự dự kiến khi chưa có bản văn
  created_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (context_id, scene_id),
  FOREIGN KEY (context_id, timeline_id) REFERENCES tl_timelines (context_id, timeline_id),
  FOREIGN KEY (context_id, lane_id) REFERENCES tl_lanes (context_id, lane_id)
) STRICT;

-- Phần cảnh và hai neo độc lập: Dàn ý và Bản văn (ERD §7.1).
CREATE TABLE tl_scene_parts (
  context_id         BLOB    NOT NULL,
  scene_part_id      BLOB    NOT NULL,
  scene_id           BLOB    NOT NULL,
  part_order         INTEGER NOT NULL,
  outline_anchor_id  BLOB,
  outline_binding_no INTEGER,
  prose_anchor_id    BLOB,
  prose_binding_no   INTEGER,
  PRIMARY KEY (context_id, scene_part_id),
  UNIQUE (context_id, scene_id, scene_part_id),
  FOREIGN KEY (context_id, scene_id) REFERENCES tl_scenes (context_id, scene_id),
  FOREIGN KEY (outline_anchor_id, outline_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  FOREIGN KEY (prose_anchor_id, prose_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((outline_anchor_id IS NULL) = (outline_binding_no IS NULL)),
  CHECK ((prose_anchor_id IS NULL) = (prose_binding_no IS NULL))
) STRICT;

CREATE TABLE tl_arcs (
  context_id BLOB NOT NULL REFERENCES contexts (context_id),
  arc_id     BLOB NOT NULL,
  title      TEXT NOT NULL,
  color      TEXT,
  open_mark  TEXT CHECK (open_mark IS NULL OR json_valid(open_mark)),
  close_mark TEXT CHECK (close_mark IS NULL OR json_valid(close_mark)),
  PRIMARY KEY (context_id, arc_id)
) STRICT;

-- Thành viên Arc: đúng một đích, cảnh hoặc Chương.
CREATE TABLE tl_arc_members (
  member_id  BLOB    PRIMARY KEY CHECK (length(member_id) = 16),
  context_id BLOB    NOT NULL,
  arc_id     BLOB    NOT NULL,
  scene_id   BLOB,
  chapter_id BLOB,
  sort       INTEGER NOT NULL DEFAULT 0,
  FOREIGN KEY (context_id, arc_id) REFERENCES tl_arcs (context_id, arc_id),
  FOREIGN KEY (context_id, scene_id) REFERENCES tl_scenes (context_id, scene_id),
  FOREIGN KEY (context_id, chapter_id) REFERENCES chapter_placements (context_id, chapter_id),
  CHECK ((scene_id IS NULL) <> (chapter_id IS NULL))
) STRICT;
CREATE UNIQUE INDEX ux_tl_arc_members_target ON tl_arc_members (context_id, arc_id, coalesce(scene_id, chapter_id));

-- Có mặt, được nhắc, góc nhìn theo Chương hoặc cảnh (TL-04). Wiki tắt: dòng giữ, chủ thể mở bản đọc.
CREATE TABLE tl_mentions (
  mention_id    BLOB    PRIMARY KEY CHECK (length(mention_id) = 16),
  context_id    BLOB    NOT NULL REFERENCES contexts (context_id),
  subject_id    BLOB    NOT NULL,
  subject_kind  TEXT    NOT NULL,
  mention_code  TEXT    NOT NULL CHECK (mention_code IN ('present', 'mentioned', 'pov')),
  chapter_id    BLOB,
  scene_id      BLOB,
  scene_part_id BLOB,
  anchor_id     BLOB,
  binding_no    INTEGER,
  confirm_code  TEXT    NOT NULL DEFAULT 'confirmed' CHECK (confirm_code IN ('confirmed', 'suggested', 'rejected')),
  FOREIGN KEY (subject_id, subject_kind) REFERENCES objects (object_id, kind),
  FOREIGN KEY (context_id, chapter_id) REFERENCES chapter_placements (context_id, chapter_id),
  FOREIGN KEY (context_id, scene_id) REFERENCES tl_scenes (context_id, scene_id),
  FOREIGN KEY (context_id, scene_id, scene_part_id) REFERENCES tl_scene_parts (context_id, scene_id, scene_part_id),
  FOREIGN KEY (anchor_id, binding_no) REFERENCES anchor_revisions (anchor_id, binding_no),
  CHECK ((chapter_id IS NULL) <> (scene_id IS NULL)),
  CHECK (scene_part_id IS NULL OR scene_id IS NOT NULL)
) STRICT;

-- Cần gắn lại: neo của phần cảnh mất căn cứ an toàn.
CREATE TABLE tl_anchor_issues (
  issue_id            BLOB    PRIMARY KEY CHECK (length(issue_id) = 16),
  context_id          BLOB    NOT NULL,
  scene_part_id       BLOB    NOT NULL,
  anchor_role         TEXT    NOT NULL CHECK (anchor_role IN ('outline', 'prose')),
  original_anchor_id  BLOB    NOT NULL,
  original_binding_no INTEGER NOT NULL,
  issue_code          TEXT    NOT NULL,
  resolution_code     TEXT,
  created_utc_ms      INTEGER NOT NULL,
  resolved_utc_ms     INTEGER,
  UNIQUE (context_id, scene_part_id, anchor_role, original_anchor_id, original_binding_no),
  FOREIGN KEY (context_id, scene_part_id) REFERENCES tl_scene_parts (context_id, scene_part_id),
  FOREIGN KEY (original_anchor_id, original_binding_no) REFERENCES anchor_revisions (anchor_id, binding_no)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_tl_lanes_subject_subjectk ON tl_lanes (subject_id, subject_kind);
CREATE INDEX ix_tl_scenes_context_lane ON tl_scenes (context_id, lane_id);
CREATE INDEX ix_tl_scenes_context_timeline ON tl_scenes (context_id, timeline_id);
CREATE INDEX ix_tl_scenes_volume ON tl_scenes (volume_id);
CREATE INDEX ix_tl_scenes_scene ON tl_scenes (scene_id);
CREATE INDEX ix_tl_scene_parts_prose_anchor_prose_binding_no ON tl_scene_parts (prose_anchor_id, prose_binding_no);
CREATE INDEX ix_tl_scene_parts_outline_anchor_outline_binding_no ON tl_scene_parts (outline_anchor_id, outline_binding_no);
CREATE INDEX ix_tl_arc_members_context_chapter ON tl_arc_members (context_id, chapter_id);
CREATE INDEX ix_tl_arc_members_context_scene ON tl_arc_members (context_id, scene_id);
CREATE INDEX ix_tl_mentions_context_scene_scene_part ON tl_mentions (context_id, scene_id, scene_part_id);
CREATE INDEX ix_tl_mentions_anchor_binding_no ON tl_mentions (anchor_id, binding_no);
CREATE INDEX ix_tl_mentions_context_chapter ON tl_mentions (context_id, chapter_id);
CREATE INDEX ix_tl_mentions_subject_subjectk ON tl_mentions (subject_id, subject_kind);
CREATE INDEX ix_tl_anchor_issues_original_anchor_original_binding_no ON tl_anchor_issues (original_anchor_id, original_binding_no);
