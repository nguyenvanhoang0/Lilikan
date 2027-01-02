-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0008
-- Chủ M2 · Wiki. Mỗi lượt đổi tên hồ sơ, kèm các chỗ đã thay chữ trong bản văn, đủ để hoàn tác (P-F21).
-- Chỉ dùng ở máy này, không vào gói: sau phục hồi thì tên và chữ còn đủ, chỉ không hoàn tác được nữa.

CREATE TABLE local_wiki_rename_ops (
  op_id         BLOB    PRIMARY KEY CHECK (length(op_id) = 16),
  profile_id    BLOB    NOT NULL REFERENCES wiki_profiles (profile_id),
  old_title     TEXT    NOT NULL,
  new_title     TEXT    NOT NULL,                              -- bằng old_title khi chỉ thay chữ
  replaced_name TEXT    NOT NULL,                              -- chữ của tên được thay trong bản văn
  keeps_alias   INTEGER NOT NULL CHECK (keeps_alias IN (0, 1)),   -- giữ tên cũ ở Tên khác
  names         TEXT    NOT NULL CHECK (json_valid(names)),    -- hàng tên và liên kết trước lượt này
  places        TEXT    NOT NULL CHECK (json_valid(places)),   -- từng chỗ: Doc, revision trước và sau, neo, chữ cũ, chữ mới
  renamed_utc_ms INTEGER NOT NULL,
  undo_op_id    BLOB    UNIQUE CHECK (length(undo_op_id) = 16),
  undone        TEXT    CHECK (json_valid(undone)),            -- kết quả lượt hoàn tác, để trả lại khi gửi lại
  CHECK ((undo_op_id IS NULL) = (undone IS NULL))
) STRICT;
CREATE INDEX ix_local_wiki_rename_ops_profile ON local_wiki_rename_ops (profile_id);
