# P-D02 · Trait Rust của wiki.v1, timeline.v1, lich.v1 và bản giả

- **Làn** D · **Bước** S4 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** —

## Mục tiêu

`crates/lilikan-core/src/contracts/`: trait và kiểu theo `docs/phat-trien/hop-dong/doc/*.toml`; bản giả đọc `docs/phat-trien/hop-dong/gia/*.json` để mô-đun bên đọc dựng trước.

## Đọc

- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §6
- `docs/phat-trien/hop-dong/doc/`, `docs/phat-trien/hop-dong/json/`, `docs/phat-trien/hop-dong/gia/`

## Phạm vi sửa

`crates/lilikan-core/src/contracts/` (thư mục TL: cần người duyệt chấp nhận)

Bản sửa vòng 3 gỡ `arbitrary_precision` khỏi manifest Cargo của workspace theo quyết định của chủ dự án. Bộ thử vẫn dùng trình đọc TOML để đối chiếu tham số Wiki. [Quyết định vòng 3](https://github.com/nguyenvanhoang0/Lilikan/pull/15#issuecomment-7428673451)

## Hợp đồng

Không đổi định nghĩa; chỉ hiện thực hóa.

## Miền hỗ trợ

[MHT-01](../quy-trinh/mien-ho-tro.md) áp dụng cho `NarrativeUnit.index` và `Label.parts`. Schema và ca `HD-SO` đã cập nhật trên `main` trong PR #16.

## Dữ liệu

—

## Tiến độ

- [x] Kiểu Rust của ba hợp đồng
- [x] Trait bên cung cấp
- [x] Bản giả đọc `gia/*.json`
- [x] Bộ thử kiểu ra JSON đạt schema

## Nghiệm thu

- [x] Kiểu Rust tuần tự hóa ra JSON đạt schema `docs/phat-trien/hop-dong/json/*`
- [x] Bản giả trả đúng từng ca `gia/*.json`
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết bên cung cấp thật.

## Bàn giao

- Commit hiện thực `724892b`, sửa duyệt vòng 1 `89ac733` và sửa vòng 3 `4c9b59f`. Đã rebase lên `main` sau PR #16. Chủ dự án đã chấp nhận phạm vi `contracts/` của TL. [Duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/15#pullrequestreview-6185231687)
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test` đạt trên Linux (31 ca). Sinh lại kiểu TypeScript cho kết quả khớp bản commit.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.858 ca, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 206 ca, toàn bộ `tools/check_*.py` đạt (`check_boundaries.py`, 92 ca). Bộ thử Rust đối chiếu JSON tuần tự hóa với cả 12 ca mẫu đã được bộ kiểm hợp đồng xác nhận đạt schema.
- Bất biến đọc JSON đã kiểm gồm giữ tên khóa của `Label.parts`, từ chối object ở `NarrativeUnit.index`, nhận số nguyên viết dạng nguyên đúng cận và từ chối số vượt MHT-01. Hai ca `index = 1.0` và `parts.ngay = 4.0` vẫn đọc và ghi về số nguyên.
- Chạy `cargo test --locked contracts::fixture::tests` với ba ca hồi quy mới trên mã trước sửa ở `ec67d68`. Kết quả 14 đạt, 3 lỗi: khóa `$serde_json::private::Number` trong `parts` làm hỏng ca, object dùng khóa đó được đọc nhầm thành chỉ số `1`, và chỉ số `9007199254740992` được nhận. Sau sửa ở `4c9b59f`, cả 18 ca đạt, gồm hai phía của cận `parts` và cận trên của `index`.
- Bản giả kiểm cận cả ba lô ID và giới hạn trang Wiki trước khi tra ca mẫu. Bộ thử đối chiếu cận và mặc định với giá trị TOML đã phân tích cú pháp.
- Trên bản sao, đổi `index` từ `1` sang `1.0`, `ngay` từ `4` sang `4.0` và mô tả `find_by_name.limit` từ nháy kép sang nháy đơn. Cả 31 ca Rust và 206 ca kiểm hợp đồng Python đều đạt.
- Các bước pnpm chờ `app/package.json` từ P-B01. [Kết quả CI của PR](https://github.com/nguyenvanhoang0/Lilikan/pull/15/checks)
- Câu hỏi cho chủ dự án của P-D02
  - MHT-01 loại yêu cầu giữ nguyên `9007199254740993.0` và các ca ngoài miền vòng 2. Riêng `9007199254740991.0` nằm đúng cận và đạt schema, nhưng Serde mặc định đọc thành `9007199254740990.0` trước khi Rust kiểm cận. Tái hiện trên bản sao bằng cách đổi JSON cận trong `accepts_mht_01_boundaries_in_fixtures` sang dạng `.0`, chạy `cargo test --locked accepts_mht_01_boundaries_in_fixtures`. Chủ dự án cần chốt cách viết số nguyên ở nguồn JSON hoặc cho phép đổi cách đọc để giữ chính xác giá trị ở cận.
  - `timeline.v1` có dự định trả `volume_id` từ `scene_get` không? TOML liệt kê cột nguồn, nhưng schema của `Scene` không có trường này. Kiểu Rust theo schema.
  - Lịch cần biểu diễn cảnh không tìm thấy trong `scene_times` thế nào? §6 nói kết quả lô có `missing`, còn định nghĩa và bản giả của phương thức chỉ trả `SceneTime[]`. Kiểu Rust giữ mảng theo hợp đồng Lịch.
  - Có cần quy định mã riêng cho bộ tham số hợp lệ chưa có ca mẫu không? Bản giả dùng `internal.bug` cho trường hợp này và `input.invalid` cho tham số vượt cận.
  - Kiểu giao dịch đọc cụ thể sẽ do N1 cung cấp ở đâu? Trait nhận giao dịch qua tham số kiểu để bên cung cấp nối với API N1 khi có.
  - Có cần giữ nguyên sự khác biệt giữa trường vắng và `null` khi so JSON không? Các trường tùy chọn đang xét ở Wiki và Timeline đọc cả hai dạng vào `None` và ghi ra `null`. Bộ thử kiểm cả hai đầu vào theo cách chuẩn hóa này.
- Phiếu kế chưa có mã trực tiếp trong danh sách. Hợp đồng này mở đường cho M3, M5, M6 và M7 ở đợt sau.
- Hạn mức phiên chưa có số liệu.
