-- Lilikan · index.sqlite3 · dãy nen · 0001
-- Chủ: N5 · Tìm kiếm. Dựng lại được từ workspace.sqlite3; không sao lưu.
-- Kết quả có source_part của mô-đun đang tắt bị lọc khi tra, không xóa (LT-08).

PRAGMA application_id = 1280068425;  -- 'LLKI'
PRAGMA user_version = 1;                 -- phiên bản định dạng tệp

CREATE TABLE schema_migrations (
  owner TEXT NOT NULL, seq INTEGER NOT NULL, name TEXT NOT NULL, checksum TEXT NOT NULL,
  app_version TEXT NOT NULL, applied_utc_ms INTEGER NOT NULL, PRIMARY KEY (owner, seq)
) STRICT;

CREATE TABLE search_meta (
  singleton        INTEGER PRIMARY KEY CHECK (singleton = 1),
  vault_id         BLOB    NOT NULL CHECK (length(vault_id) = 16),
  generation       INTEGER NOT NULL,
  analyzer_version INTEGER NOT NULL,
  built_utc_ms     INTEGER NOT NULL
) STRICT;

-- Một dòng mỗi đoạn được lập chỉ mục; fts_rowid nối với search_postings.rowid.
CREATE TABLE search_sources (
  fts_rowid          INTEGER PRIMARY KEY,
  source_part        TEXT    NOT NULL,     -- n3 (bản văn), m02_wiki, m04_tl, m01_idea…
  source_kind        TEXT    NOT NULL,
  source_id          BLOB    NOT NULL,
  context_id         BLOB,
  source_revision_id BLOB,
  segment_key        TEXT    NOT NULL,     -- ID đoạn hoặc khóa vùng
  source_stamp       TEXT    NOT NULL,
  generation         INTEGER NOT NULL,
  rule_version       INTEGER NOT NULL,
  UNIQUE (source_kind, source_id, context_id, segment_key)
) STRICT;

-- body giữ dấu; body_folded là bản bỏ dấu dựng sẵn để tìm không dấu.
CREATE VIRTUAL TABLE search_postings USING fts5 (
  body, body_folded,
  tokenize = 'unicode61 remove_diacritics 0'
);
