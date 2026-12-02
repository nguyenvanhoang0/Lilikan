-- Lilikan · workspace.sqlite3 · dãy m09_pub · 0001
-- Chủ: M9 · Tiến độ và đăng kỳ. Tiền tố: pub_. Không cần mô-đun nào.
-- Sáu nhãn trạng thái Chương thuộc N2 (work_progress); M9 thêm đích, lần đăng, lịch đăng.
-- M9 tắt: nhãn Sẵn sàng đăng, Đã đăng vẫn chọn được nhưng không kèm đích; lần đăng giữ nguyên.

-- Đích đăng; ID cũng là ID đối tượng (kind = 'pub_target').
CREATE TABLE pub_targets (
  target_id      BLOB    PRIMARY KEY CHECK (length(target_id) = 16) REFERENCES objects (object_id),
  story_id       BLOB    NOT NULL REFERENCES stories (story_id),
  name           TEXT    NOT NULL,
  platform_code  TEXT,
  is_default     INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0, 1)),
  created_utc_ms INTEGER NOT NULL
) STRICT;
CREATE UNIQUE INDEX ux_pub_targets_one_default ON pub_targets (story_id) WHERE is_default = 1;

CREATE TABLE pub_editions (
  edition_id   BLOB PRIMARY KEY CHECK (length(edition_id) = 16),
  target_id    BLOB NOT NULL REFERENCES pub_targets (target_id),
  name         TEXT NOT NULL,
  language_tag TEXT NOT NULL
) STRICT;

-- Đích của một xác nhận Sẵn sàng đăng (work_progress ở N2).
CREATE TABLE pub_readiness (
  progress_id BLOB PRIMARY KEY REFERENCES work_progress (progress_id),
  target_id   BLOB NOT NULL REFERENCES pub_targets (target_id)
) STRICT;

-- Lần đăng; gỡ, đăng lại là sự kiện mới giữ liên hệ tới bản trước.
CREATE TABLE pub_records (
  publication_id          BLOB    PRIMARY KEY CHECK (length(publication_id) = 16),
  context_id              BLOB    NOT NULL,
  chapter_id              BLOB    NOT NULL,
  target_id               BLOB    NOT NULL REFERENCES pub_targets (target_id),
  edition_id              BLOB    REFERENCES pub_editions (edition_id),
  language_tag            TEXT    NOT NULL,
  record_kind             TEXT    NOT NULL DEFAULT 'publish' CHECK (record_kind IN ('publish', 'unpublish', 'republish')),
  replaces_publication_id BLOB    REFERENCES pub_records (publication_id),
  published_utc_ms        INTEGER NOT NULL,
  published_link          TEXT,
  unbound                 INTEGER NOT NULL DEFAULT 0 CHECK (unbound IN (0, 1)),   -- “Có lần đăng đã xác nhận · Chưa gắn bản”
  FOREIGN KEY (context_id, chapter_id) REFERENCES chapter_placements (context_id, chapter_id)
) STRICT;

-- Tập revision đã công bố, theo thứ tự.
CREATE TABLE pub_record_revisions (
  publication_id BLOB    NOT NULL REFERENCES pub_records (publication_id),
  position       INTEGER NOT NULL,
  doc_id         BLOB    NOT NULL,
  revision_id    BLOB    NOT NULL,
  PRIMARY KEY (publication_id, position),
  FOREIGN KEY (doc_id, revision_id) REFERENCES doc_revisions (doc_id, revision_id)
) STRICT;

-- Lịch đăng (Nâng cao); dùng được khi Hành trình viết tắt.
CREATE TABLE pub_schedule (
  schedule_id BLOB PRIMARY KEY CHECK (length(schedule_id) = 16),
  target_id   BLOB NOT NULL REFERENCES pub_targets (target_id),
  chapter_id  BLOB REFERENCES chapters (chapter_id),
  due_day     TEXT,
  rule        TEXT CHECK (rule IS NULL OR json_valid(rule)),
  state       TEXT NOT NULL DEFAULT 'planned' CHECK (state IN ('planned', 'done', 'skipped')),
  CHECK (due_day IS NOT NULL OR rule IS NOT NULL)
) STRICT;

-- ===== Chỉ mục cho cột khóa ngoại (tra tham chiếu khi lưu trữ, dọn, bắt kịp)
CREATE INDEX ix_pub_editions_target ON pub_editions (target_id);
CREATE INDEX ix_pub_readiness_target ON pub_readiness (target_id);
CREATE INDEX ix_pub_records_context_chapter ON pub_records (context_id, chapter_id);
CREATE INDEX ix_pub_records_replaces_publication ON pub_records (replaces_publication_id);
CREATE INDEX ix_pub_records_edition ON pub_records (edition_id);
CREATE INDEX ix_pub_records_target ON pub_records (target_id);
CREATE INDEX ix_pub_record_revisions_doc_revision ON pub_record_revisions (doc_id, revision_id);
CREATE INDEX ix_pub_schedule_chapter ON pub_schedule (chapter_id);
CREATE INDEX ix_pub_schedule_target ON pub_schedule (target_id);
