-- Lilikan · journal.sqlite3 · dãy nen · 0006
-- Chủ: N6 · Tiếng gõ thêm của từng ngày, tách khỏi chữ dán, nhập, hoàn tác (P-C31).
-- NULL là hàng của ngày có số từ trước migration này: đọc words_added như cũ trọn ngày.

ALTER TABLE act_daily_totals ADD COLUMN words_typed INTEGER CHECK (words_typed >= 0);
