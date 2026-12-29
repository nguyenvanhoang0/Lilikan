-- Từ điển trường mẫu của Wiki (P-K13). Nạp sau workspace.sql, vào kho có M2 từ bản 0002.
-- Để riêng vì workspace.sql còn được nạp vào kho M2 bản 0001, lúc chưa có bảng từ điển.
-- Truyện 10 có đủ năm kiểu và một trường ẩn; `homeland` chỉ có ở Thư viện 01.

BEGIN;

INSERT INTO wiki_attribute_defs (scope_id, attribute_code, name, value_kind, ref_kind, unit, hidden, builtin, sort, created_utc_ms) VALUES
 (X'00000000000000000000000000000010', 'role',       'Vai trong dàn', 'text',   NULL,           NULL,   0, 1, 0, 1),
 (X'00000000000000000000000000000010', 'age',        'Tuổi',      'number', NULL,           'tuổi', 0, 0, 1, 1),
 (X'00000000000000000000000000000010', 'birth_date', 'Ngày sinh', 'date',   NULL,           NULL,   0, 0, 2, 1),
 (X'00000000000000000000000000000010', 'sect',       'Môn phái',  'option', NULL,           NULL,   0, 0, 3, 1),
 (X'00000000000000000000000000000010', 'mentor',     'Sư phụ',    'ref',    'wiki_profile', NULL,   0, 0, 4, 1),
 (X'00000000000000000000000000000010', 'old_note',   'Ghi chú cũ', 'text',  NULL,           NULL,   1, 0, 5, 1),
 (X'00000000000000000000000000000001', 'homeland',   'Quê quán',  'text',   NULL,           NULL,   0, 0, 0, 1);

-- Chèn ngược thứ tự trả về; 152 và 153 cùng `sort` nên xếp theo option_id.
INSERT INTO wiki_attribute_options (option_id, scope_id, attribute_code, name, sort, hidden) VALUES
 (X'00000000000000000000000000000153', X'00000000000000000000000000000010', 'sect', 'Bến Đò',     1, 0),
 (X'00000000000000000000000000000152', X'00000000000000000000000000000010', 'sect', 'Gió Chướng', 1, 1),
 (X'00000000000000000000000000000154', X'00000000000000000000000000000010', 'sect', 'Vô phái',    0, 0);

COMMIT;
