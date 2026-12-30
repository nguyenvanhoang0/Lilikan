-- Lilikan · index.sqlite3 · dãy nen · 0002
-- Chủ: N5 · Tìm kiếm. Tập nguồn đã chiếu ở lần dựng gần nhất, để thêm nguồn mới thì tự dựng lại một lần (P-B87).
-- Mỗi nguồn một dòng "<source_part>/<source_kind>", xếp theo chữ nên không phụ thuộc thứ tự đăng ký.
-- NULL: chỉ mục dựng trước migration này, chưa biết đã chiếu những nguồn nào.

ALTER TABLE search_meta ADD COLUMN projected_sources TEXT;
