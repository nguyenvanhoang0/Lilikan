-- Lilikan · workspace.sqlite3 · dãy m06_prop · 0006
-- P-K16. Ghi chú riêng của tác giả cho mệnh đề, giữ đúng chữ đã gõ. Mệnh đề có trước để trống.
ALTER TABLE prop_propositions ADD COLUMN note TEXT NOT NULL DEFAULT '';
