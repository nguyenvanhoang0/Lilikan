# P-C04 · Tìm ngoại tuyến có dấu và không dấu trên bản văn đã lưu

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A04](P-A04-vong-ghi-ban-van.md) · **Mở khóa** —

## Mục tiêu

`index.sqlite3` cập nhật từ sự kiện `doc.saved` qua con trỏ `search`; hàm bỏ dấu Rust khớp `bo_dau_mau.json`; `search_query`, `search_status`.

## Đọc

- [09 · N5](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-06)
- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §12.3
- `docs/phat-trien/sqlite/index/0001_n5_tim_kiem.sql`, `docs/phat-trien/sqlite/bo_dau.py`, `bo_dau_mau.json`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`

## Hợp đồng

Không đổi.

## Dữ liệu

Chỉ mục dựng lại được; đổi bộ phân tích thì tăng `analyzer_version` và dựng lại.

## Tiến độ

- [x] Hàm bỏ dấu Rust và 17 ca mẫu
- [x] Cập nhật chỉ mục từ `doc.saved` qua con trỏ `search`
- [x] `search_query`, `search_status`
- [x] Lọc nguồn của mô-đun đang tắt

## Nghiệm thu

- [x] 17 ca `bo_dau_mau.json` khớp từng trường
- [x] "duong" và "Đường" ra cùng đoạn, "dương" không ra "đường"
- [x] Lưu Doc rồi tìm thấy trong một chu kỳ con trỏ
- [x] Nguồn của mô-đun đang tắt bị lọc, không xóa
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không tìm cảnh, tìm theo mốc.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
