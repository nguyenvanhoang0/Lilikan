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

## Hợp đồng

Không đổi định nghĩa; chỉ hiện thực hóa.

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

- Commit hiện thực `a2d20e2`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đạt (18 bộ thử).
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.858 ca, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 200 ca, toàn bộ `tools/check_*.py` đạt (`check_boundaries.py`, 92 ca). Bộ thử Rust đối chiếu JSON tuần tự hóa với cả 12 ca mẫu đã được bộ kiểm hợp đồng xác nhận đạt schema.
- Đã thử `pnpm run check`, `pnpm run lint` và `pnpm run format:check`. Cả ba dừng vì `app/` chưa có `package.json` (P-B01).
- Câu hỏi còn mở của P-D02
  - `timeline.v1` có dự định trả `volume_id` từ `scene_get` không? TOML liệt kê cột nguồn, nhưng schema của `Scene` không có trường này. Kiểu Rust theo schema.
  - Lịch cần biểu diễn cảnh không tìm thấy trong `scene_times` thế nào? §6 nói kết quả lô có `missing`, còn định nghĩa và bản giả của phương thức chỉ trả `SceneTime[]`. Kiểu Rust giữ mảng theo hợp đồng Lịch.
  - Có cần quy định mã riêng cho bộ tham số chưa có ca mẫu không? Bản giả dùng mã sẵn có `internal.bug` cho trường hợp này, vì không thể suy ra kết quả từ bộ mẫu.
  - Kiểu giao dịch đọc cụ thể sẽ do N1 cung cấp ở đâu? Trait nhận giao dịch qua tham số kiểu để bên cung cấp nối với API N1 khi có.
- Phiếu kế chưa có mã trực tiếp trong danh sách. Hợp đồng này mở đường cho M3, M5, M6 và M7 ở đợt sau.
- Hạn mức phiên chưa có số liệu.
