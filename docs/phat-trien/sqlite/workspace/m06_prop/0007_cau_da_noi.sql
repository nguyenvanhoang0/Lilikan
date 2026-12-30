-- Lilikan · workspace.sqlite3 · dãy m06_prop · 0007
-- P-G09. Câu đã nói của một sự việc, giữ đúng chữ đã gõ. Sự việc có trước để trống.
ALTER TABLE prop_turns ADD COLUMN quote TEXT NOT NULL DEFAULT '';
