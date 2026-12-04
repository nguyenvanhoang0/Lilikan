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

Bản sửa vòng 2 khai tính năng giữ chính xác số JSON tại manifest Cargo của workspace và thêm trình đọc TOML cho bộ thử của crate lõi. `Cargo.lock` ghi các phụ thuộc của trình đọc. [Duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/15#pullrequestreview-6185565886)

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

- Commit hiện thực `a2d20e2` và commit sửa duyệt vòng 1 `433d52b`. Chủ dự án đã chấp nhận phạm vi `contracts/` của TL. [Duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/15#pullrequestreview-6185231687)
- Commit sửa duyệt vòng 2 `45070b7`. Bốn ca đọc văn bản JSON qua `Value` tái hiện lỗi ở commit đã duyệt và đạt với bản sửa. [Duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/15#pullrequestreview-6185565886)
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` và `cargo test --locked -q` đạt trên Linux (31 ca). Sinh lại kiểu TypeScript cho kết quả khớp bản commit.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.858 ca, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 200 ca, toàn bộ `tools/check_*.py` đạt (`check_boundaries.py`, 92 ca). Bộ thử Rust đối chiếu JSON tuần tự hóa với cả 12 ca mẫu đã được bộ kiểm hợp đồng xác nhận đạt schema.
- Kiểm thêm 8 đầu vào hồi quy theo JSON Schema, gồm hai số nguyên viết dạng thập phân và hai dạng trường tùy chọn cho ba kiểu Wiki và Timeline.
- Bản giả kiểm cận cả ba lô ID và giới hạn trang Wiki trước khi tra ca mẫu. Bộ thử đối chiếu cận và mặc định với giá trị TOML đã phân tích cú pháp.
- `serde_json` giữ biểu diễn số khi đọc vào `Value`. Chỉ số kể và thành phần nhãn kiểm phần lẻ và cận trên biểu diễn chính xác trước khi chuyển sang kiểu số nguyên Rust. Bộ thử đối chiếu kết quả theo giá trị số.
- Trên bản sao, đổi `index` từ `1` sang `1.0`, `ngay` từ `4` sang `4.0` và mô tả `find_by_name.limit` từ nháy kép sang nháy đơn. Cả 31 ca Rust và 200 ca kiểm hợp đồng Python đều đạt.
- Các bước pnpm chờ `app/package.json` từ P-B01. [Kết quả CI của PR](https://github.com/nguyenvanhoang0/Lilikan/pull/15/checks)
- Câu hỏi còn mở của P-D02
  - `timeline.v1` có dự định trả `volume_id` từ `scene_get` không? TOML liệt kê cột nguồn, nhưng schema của `Scene` không có trường này. Kiểu Rust theo schema.
  - Lịch cần biểu diễn cảnh không tìm thấy trong `scene_times` thế nào? §6 nói kết quả lô có `missing`, còn định nghĩa và bản giả của phương thức chỉ trả `SceneTime[]`. Kiểu Rust giữ mảng theo hợp đồng Lịch.
  - Có cần quy định mã riêng cho bộ tham số hợp lệ chưa có ca mẫu không? Bản giả dùng `internal.bug` cho trường hợp này và `input.invalid` cho tham số vượt cận.
  - Kiểu giao dịch đọc cụ thể sẽ do N1 cung cấp ở đâu? Trait nhận giao dịch qua tham số kiểu để bên cung cấp nối với API N1 khi có.
  - Có cần giữ nguyên sự khác biệt giữa trường vắng và `null` khi so JSON không? Các trường tùy chọn đang xét ở Wiki và Timeline đọc cả hai dạng vào `None` và ghi ra `null`. Bộ thử kiểm cả hai đầu vào theo cách chuẩn hóa này.
- Phiếu kế chưa có mã trực tiếp trong danh sách. Hợp đồng này mở đường cho M3, M5, M6 và M7 ở đợt sau.
- Hạn mức phiên chưa có số liệu.
