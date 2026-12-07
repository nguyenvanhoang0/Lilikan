# P-C09 · Sinh tham số mặc định sang TypeScript

- **Làn** C · **Bước** 1 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** [P-B10](P-B10-noi-giao-dien-luong-viet.md)

## Mục tiêu

Giao diện đọc tham số từ `tham_so_mac_dinh.toml` qua mã sinh, không chép số vào mã (câu hỏi B05-Q4, [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6; AGENTS.md "Không tự đặt mã, số, tên").

## Đọc

- `tools/gen_ts.py`, `tools/check_generated_ts.py` (P-C01)
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml`

## Phạm vi sửa

`tools/`, `app/src/lib/types/gen/`

## Hợp đồng

Tệp sinh `params.ts` xuất hằng theo nhóm và khóa (ví dụ `PARAMS.luu.tu_luu_lang = 1500`), kèm đơn vị trong chú thích. Kiểm sinh mã báo lỗi khi tệp sinh lệch nguồn, như `codes.ts`.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: giá trị số, chuỗi, bool của `tham_so_mac_dinh.toml`.
- Ngoài miền: cấu trúc lồng sâu hơn nhóm → khóa.

## Tiến độ

- [x] Sinh `params.ts`, thêm vào kiểm sinh mã và CI

## Nghiệm thu

- [x] Đổi một giá trị trong TOML mà không sinh lại: `check_generated_ts.py` đỏ
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi cách lõi Rust đọc tham số.

## Bàn giao

- Commit triển khai `9607aa2`, commit bộ thử CI `7290963`.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` (300 ca trên Linux).
- Đạt `python3 docs/phat-trien/sqlite/kiem_tra.py`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` và mọi `tools/check_*.py` (`check_boundaries.py`, `check_generated_ts.py`).
- Đạt `pnpm run check`, `pnpm run lint` và `pnpm run format:check` trong `app/`.
- Ca lệch nguồn trên bản sao tạm: đổi `luu.tu_luu_lang` khiến `python3 tools/check_generated_ts.py` trả 1 và báo `params.ts` cũ. Chạy `python3 tools/gen_ts.py` rồi kiểm lại trả 0. Đối chiếu đủ 26 giá trị và chú thích đơn vị với TOML.
- CI lượt đầu tái hiện lỗi thiếu bản sao `tham_so_mac_dinh.toml` trong bộ thử. Sau khi bổ sung nguồn và ca hồi quy P-C09, `python3 -m unittest tools/test_generated_ts.py` đạt cả 10 ca.
- Phiếu kế [P-B10](P-B10-noi-giao-dien-luong-viet.md) dùng `PARAMS` khi nối giao diện luồng viết.
- Hạn mức đã dùng chưa có số đo.

### Câu hỏi cho chủ dự án

Phiếu dùng từ “số” và danh mục hiện hành gồm các số hữu hạn. Trình sinh dùng literal `number` hữu hạn. Nếu danh mục cần `inf` hoặc `nan`, dự án muốn chọn cách biểu diễn nào phía TypeScript?
