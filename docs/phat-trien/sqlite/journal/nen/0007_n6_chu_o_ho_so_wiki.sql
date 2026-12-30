-- Lilikan · journal.sqlite3 · dãy nen · 0007
-- Chủ: N6 · Chữ và thời lượng ở bài viết của hồ sơ Wiki, tách khỏi mọi bảng của bản văn (P-C32).
-- session_id là phiên sử dụng, vì viết hồ sơ không sinh phiên viết.
-- story_id rỗng (x'') là hồ sơ Dùng chung, chỉ tính cho cả Thư viện.

CREATE TABLE act_wiki_counts (
  session_id   BLOB    NOT NULL REFERENCES act_sessions (session_id),
  batch_seq    INTEGER NOT NULL,
  item_no      INTEGER NOT NULL,
  day          TEXT    NOT NULL,
  txn_kind     TEXT    NOT NULL,          -- mã ở danh_muc_ma.toml [n6.journal] txn_kind
  added        INTEGER NOT NULL DEFAULT 0 CHECK (added >= 0),
  removed      INTEGER NOT NULL DEFAULT 0 CHECK (removed >= 0),
  rule_version INTEGER NOT NULL,
  story_id     BLOB    NOT NULL CHECK (length(story_id) IN (0, 16)),
  doc_id       BLOB    NOT NULL CHECK (length(doc_id) = 16),
  version_id   BLOB,
  PRIMARY KEY (session_id, batch_seq, item_no)
) STRICT;

-- Ghi khi khép phiên sử dụng. NULL là thiếu căn cứ sau ngắt, 0 là đã đo nhưng không có thời lượng.
CREATE TABLE act_wiki_day_totals (
  session_id BLOB    NOT NULL REFERENCES act_sessions (session_id),
  day        TEXT    NOT NULL,
  story_id   BLOB    NOT NULL CHECK (length(story_id) IN (0, 16)),
  active_ms  INTEGER CHECK (active_ms >= 0),
  PRIMARY KEY (session_id, day, story_id)
) STRICT;

-- Phiên sử dụng không có giới hạn 4 giờ như phiên viết, nên Sản lượng đọc thẳng theo ngày.
CREATE INDEX ix_act_wiki_counts_day ON act_wiki_counts (day);
CREATE INDEX ix_act_wiki_day_totals_day ON act_wiki_day_totals (day);
