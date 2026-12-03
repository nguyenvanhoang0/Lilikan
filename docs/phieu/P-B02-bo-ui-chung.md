# P-B02 · Token, chủ đề, kiểu trình bày và trang catalog

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B01](P-B01-dung-vo-tauri-svelte.md) · **Mở khóa** [P-B06](P-B06-thanh-phan-co-ban.md), [P-B07](P-B07-lop-phu-va-bo-chon.md)

## Mục tiêu

`app/src/lib/ui/`: token màu, chữ, khoảng cách, bo góc, bóng cho 3 chủ đề và 3 kiểu trình bày; trang catalog tự gom ví dụ của từng thành phần, đổi chủ đề và kiểu trình bày ngay trên trang.

## Đọc

- [Hệ thiết kế](../thiet-ke/van-ban/He-thiet-ke.md), [L3 · Quy tắc bố cục](../thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md) phần chủ đề và kiểu trình bày
- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §5

## Phạm vi sửa

`app/src/lib/ui/token/`, `app/src/lib/ui/catalog/`, route catalog trong `app/src/app/`.

## Hợp đồng

Không đổi. Quy ước để P-B06 và P-B07 làm song song không đụng tệp:

- Token là biến CSS dưới `:root[data-chu-de][data-kieu]`; thành phần chỉ dùng biến, không mã màu cứng.
- Catalog gom mọi `app/src/lib/ui/**/*.catalog.svelte` bằng `import.meta.glob`; không có tệp danh sách chung, không barrel `index.ts` chung.

## Dữ liệu

—

## Tiến độ

- [ ] Token và 3 chủ đề
- [ ] 3 kiểu trình bày
- [ ] Trang catalog tự gom, có bộ đổi chủ đề và kiểu
- [ ] Bộ thử tương phản

## Nghiệm thu

- [ ] Bộ thử tính tương phản: chữ chính và chữ phụ ≥ 4,5:1 trên nền tương ứng ở cả 3 chủ đề
- [ ] Đổi chủ đề, kiểu trình bày trên catalog áp ngay, không tải lại
- [ ] Thêm một tệp `*.catalog.svelte` mẫu thì catalog hiện mà không sửa tệp khác
- [ ] **Người kiểm:** ảnh chụp catalog ở 3 chủ đề × 3 kiểu đính vào PR
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm thành phần (P-B06, P-B07), không làm màn hình.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
