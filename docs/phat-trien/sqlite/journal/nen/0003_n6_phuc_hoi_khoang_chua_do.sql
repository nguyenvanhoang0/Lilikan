-- Lilikan · journal.sqlite3 · dãy nen · 0003
-- Chủ: N6 · Khung và cấu hình (bộ ghi phiên).
-- 17 §6.6, P-C07: khép khoảng bị ngắt theo mốc quan sát bền cuối.
-- NULL ở hàng cũ: chỉ còn mốc đầu làm dấu vết bền.
ALTER TABLE act_unmeasured ADD COLUMN last_seen_utc_ms INTEGER;
ALTER TABLE act_unmeasured ADD COLUMN end_estimated INTEGER NOT NULL DEFAULT 0 CHECK (end_estimated IN (0, 1));
