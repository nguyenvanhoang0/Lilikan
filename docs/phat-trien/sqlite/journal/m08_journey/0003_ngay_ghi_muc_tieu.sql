-- Lilikan · journal.sqlite3 · dãy m08_journey · 0003
-- Chủ: M8 · P-M29 vòng 1. Giữ ngày ghi đã biết khi đồng hồ lùi.

ALTER TABLE journey_goals ADD COLUMN last_written_day TEXT;

-- Giữ các ngày mà đoạn cũ đã ghi. Khoảng rỗng là đoạn chờ, chưa ghi ngày hiệu lực.
UPDATE journey_goals
SET last_written_day = (
  SELECT MAX(COALESCE(end_day, start_day))
  FROM journey_goal_periods AS period
  WHERE period.goal_id = journey_goals.goal_id
    AND (end_day IS NULL OR end_day >= start_day)
);
