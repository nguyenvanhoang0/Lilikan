-- Lilikan · workspace.sqlite3 · dãy m01_idea · 0002
-- Chủ: M1 · Ý tưởng. Dùng danh mục mã thay cho CHECK IN của tập có thể tăng.
ALTER TABLE ideas ADD COLUMN lifecycle_code TEXT NOT NULL DEFAULT 'new';

-- Gỡ lượt giữ lịch sử và các mốc. Trạng thái hiện tại có thể đổi sau lần Đã dùng.
ALTER TABLE idea_uses ADD COLUMN detached_utc_ms INTEGER;
ALTER TABLE idea_uses ADD COLUMN was_used INTEGER NOT NULL DEFAULT 0 CHECK (was_used IN (0, 1));
UPDATE idea_uses SET was_used = 1 WHERE use_code = 'used';

-- Đổi cột tại chỗ để giữ khóa ngoại từ idea_use_milestones qua lúc COMMIT.
ALTER TABLE idea_uses ADD COLUMN use_code_new TEXT NOT NULL DEFAULT 'reference';
UPDATE idea_uses SET use_code_new = use_code;
ALTER TABLE idea_uses DROP COLUMN use_code;
ALTER TABLE idea_uses RENAME COLUMN use_code_new TO use_code;
