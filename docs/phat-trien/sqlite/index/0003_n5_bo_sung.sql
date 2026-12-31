-- Lilikan · index.sqlite3 · dãy nen · 0003
-- Chủ: N5 · Tìm kiếm. Chữ gốc của nguồn mô-đun khi khóa có dấu khác cách đặt dấu tác giả đã gõ (P-G16):
-- body lưu «Hoà» để tìm, kết quả vẫn phải hiện «Hòa».
-- NULL: body chính là chữ gốc (NFC), hoặc nguồn là bản văn, vốn hiện chữ đọc từ kho.

ALTER TABLE search_sources ADD COLUMN original_text TEXT;

-- Sự kiện nền cuối cùng mà chỉ mục này đã chứa, ghi cùng giao dịch với chính lô đó (P-G16 Phần 2).
-- Tệp này không ghi bền từng lô, còn con trỏ `search` ở workspace thì có: mất điện có thể mất lô cuối mà
-- con trỏ đã tiến. Lúc mở so hai số, lệch thì làm lại phần thiếu.
-- NULL: chỉ mục dựng trước migration này, chưa biết chứa tới đâu nên phải dựng lại một lần.

ALTER TABLE search_meta ADD COLUMN indexed_seq INTEGER;
