# P-B09 · Ô lọc và nhảy chữ đầu của bộ chọn không phân biệt dấu

- **Làn** B · **Bước** 2 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B07](P-B07-lop-phu-va-bo-chon.md) · **Mở khóa** —

## Mục tiêu

Gõ `chuong` hoặc `d` trong ô lọc và khi nhảy theo chữ đầu của dropdown khớp được `Chương`, `Đoạn`. Quy tắc bỏ dấu đúng `bo_dau.py` phiên bản 1 (AGENTS.md), qua một bản TypeScript kiểm bằng chính `bo_dau_mau.json` (câu hỏi B07-Q1 ở [Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md)).

## Đọc

- `docs/phat-trien/sqlite/bo_dau.py`, `bo_dau_mau.json`
- [A11 · Các dạng cửa sổ](../thiet-ke/van-ban/A11-Cac-dang-cua-so.md) phần gõ lọc và nhảy chữ đầu
- Mã `app/src/lib/ui/overlay/` của P-B07

## Phạm vi sửa

`app/src/lib/text/` (mới), `app/src/lib/ui/overlay/`, `app/tests/`

## Hợp đồng

`foldVi(text: string): string` cho kết quả giống `bo_dau.py` v1 trên mọi ca của `bo_dau_mau.json`.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: chuỗi NFC và NFD; chữ Việt, chữ Latinh, số.
- Ngoài miền: chữ ngoài các khối mà `bo_dau.py` v1 xử lý giữ nguyên như bản Python.

## Tiến độ

- [ ] `foldVi` và bộ thử đọc `bo_dau_mau.json`
- [ ] Ô lọc và nhảy chữ đầu của dropdown dùng `foldVi`

## Nghiệm thu

- [ ] Mọi ca của `bo_dau_mau.json` đạt
- [ ] Gõ `chuong` lọc ra `Chương 12`; nhấn `d` khi dropdown mở nhảy tới mục bắt đầu bằng `Đ` hoặc `D` kế tiếp
- [ ] Bộ thử P-B07 vẫn đạt; `pnpm run check`, `lint`, `format:check` đạt

## Không làm

Không đổi `bo_dau.py`. Không dùng cho tìm kiếm toàn kho (P-C04 làm ở lõi).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
