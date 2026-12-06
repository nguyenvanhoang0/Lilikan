-- Lilikan · workspace.sqlite3 · dãy nen · 0008
-- Chủ: N6 · Khung và cấu hình. Quyết định 06/12 sau duyệt vòng 1 P-C02 (C02-Q1, C02-4).
-- Lựa chọn cục bộ của tác giả tại một Truyện hoặc Quyển, cho khóa [setting.local] được phép theo phạm vi
-- (v0 chỉ journal.enabled; khóa khác trả input.invalid). Cấp Thư viện vẫn là dòng ở local_settings.
-- Thiếu dòng nghĩa là kế thừa: Quyển → Truyện → local_settings → mặc định danh mục (17 §6.6).
-- Không có khóa ngoại tới đối tượng: dòng của Truyện hoặc Quyển đã xóa vĩnh viễn bị bỏ qua khi đọc.

CREATE TABLE local_scope_settings (
  setting_key    TEXT    NOT NULL,
  target_kind    TEXT    NOT NULL CHECK (target_kind IN ('story', 'volume')),
  target_id      BLOB    NOT NULL CHECK (length(target_id) = 16),
  value          TEXT    NOT NULL CHECK (json_valid(value)),
  updated_utc_ms INTEGER NOT NULL,
  PRIMARY KEY (setting_key, target_kind, target_id)
) STRICT;
