-- Lilikan · journal.sqlite3 · dãy nen · 0002
-- Chủ: N6 · Khung và cấu hình (bộ ghi phiên). Quyết định 05/12 sau duyệt P-C03 (C03-4, C03-6).
-- Khoảng chưa đo: 17 §6.6 "Khoảng tắt được ghi là chưa đo". act_prefs chỉ giữ trạng thái hiện tại,
-- nên mỗi lần tắt ghi mở một dòng ở đây và lần bật lại điền mốc cuối. Đọc được cả khi kho chưa có phiên.
-- Phạm vi theo chuỗi cấu hình (library/story/volume, như module_preferences.target_kind): tắt ở một Truyện
-- vẫn ghi ở Truyện khác. Mã lý do: danh_muc_ma.toml [journal_gap_reason].

CREATE TABLE act_unmeasured (
  gap_id         BLOB    PRIMARY KEY CHECK (length(gap_id) = 16),
  start_utc_ms   INTEGER NOT NULL,
  end_utc_ms     INTEGER,                   -- NULL khi đang tắt
  tz_offset_min  INTEGER NOT NULL,          -- độ lệch lúc mở khoảng, để gom theo ngày (MHT-04)
  reason_code    TEXT    NOT NULL,
  scope_kind     TEXT    NOT NULL CHECK (scope_kind IN ('library', 'story', 'volume')),
  scope_id       BLOB    NOT NULL CHECK (length(scope_id) = 16),
  CHECK (end_utc_ms IS NULL OR end_utc_ms >= start_utc_ms)
) STRICT;

CREATE INDEX ix_act_unmeasured_start ON act_unmeasured (start_utc_ms);

-- Phạm vi lúc làm trên dòng đếm (17 §6.6 "Giữ phạm vi tại lúc làm"): Doc đổi Truyện giữa phiên
-- thì dòng đếm sau đó mang Truyện mới, không đổi ID phiên. NULL ở dòng cũ nghĩa là theo phạm vi của phiên.
ALTER TABLE act_counts ADD COLUMN scope_kind TEXT CHECK (scope_kind IS NULL OR scope_kind IN ('story', 'standalone'));
ALTER TABLE act_counts ADD COLUMN scope_id BLOB CHECK (scope_id IS NULL OR length(scope_id) = 16);
