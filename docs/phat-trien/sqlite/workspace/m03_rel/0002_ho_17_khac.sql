-- Lilikan · workspace.sqlite3 · dãy m03_rel · 0002
-- Chủ: M3 · Quan hệ và thế giới. Họ hợp lệ lấy từ danh_muc_ma.toml.
-- Đổi cột ngay trên bảng để hai khóa ngoại và chỉ mục tiếp tục trỏ tới cùng bảng.

ALTER TABLE rel_types
  ADD COLUMN family_no_new INTEGER NOT NULL DEFAULT 1 CHECK (family_no_new >= 1);
UPDATE rel_types SET family_no_new = family_no;
ALTER TABLE rel_types DROP COLUMN family_no;
ALTER TABLE rel_types RENAME COLUMN family_no_new TO family_no;
