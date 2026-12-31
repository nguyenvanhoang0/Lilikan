-- Lilikan · index.sqlite3 · dãy nen · 0003
-- Chủ: N5 · Tìm kiếm. Chữ gốc của nguồn mô-đun khi khóa có dấu khác cách đặt dấu tác giả đã gõ (P-G16):
-- body lưu «Hoà» để tìm, kết quả vẫn phải hiện «Hòa».
-- NULL: body chính là chữ gốc (NFC), hoặc nguồn là bản văn, vốn hiện chữ đọc từ kho.

ALTER TABLE search_sources ADD COLUMN original_text TEXT;
