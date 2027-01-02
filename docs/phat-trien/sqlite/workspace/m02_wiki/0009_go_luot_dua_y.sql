-- Lilikan · workspace.sqlite3 · dãy m02_wiki · 0009
-- Chủ M2 · Wiki. Gỡ một lượt đưa ý: giữ hàng để Hoàn tác trả lại đủ, kể cả chỗ trích (P-K50).
-- Trống là lượt đang có hiệu lực.

ALTER TABLE wiki_adoptions ADD COLUMN removed_utc_ms INTEGER;
