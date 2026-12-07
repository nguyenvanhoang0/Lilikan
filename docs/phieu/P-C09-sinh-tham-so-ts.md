# P-C09 · Sinh tham số mặc định sang TypeScript

- **Làn** C · **Bước** 1 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Sinh `params.ts`, thêm vào kiểm sinh mã và CI

## Nghiệm thu

- [ ] Đổi một giá trị trong TOML mà không sinh lại: `check_generated_ts.py` đỏ
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi cách lõi Rust đọc tham số.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
