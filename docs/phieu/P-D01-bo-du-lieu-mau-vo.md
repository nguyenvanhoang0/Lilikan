# P-D01 · Bộ dữ liệu mẫu cho vỏ và gallery

- **Làn** D · **Bước** 2 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-B01](P-B01-dung-vo-tauri-svelte.md) (cần `tsconfig`, `svelte-check` để kiểm kiểu adapter mẫu) · **Mở khóa** [P-B03](P-B03-vo-app-thu-vien.md)

## Mục tiêu

`app/src/lib/samples/`: dữ liệu mẫu JSON theo kiểu thật và adapter mẫu cho Thư viện, Studio.

## Đọc

- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §5 Bộ dữ liệu mẫu
- `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` (cùng tên, cùng ID khi có thể)

## Phạm vi sửa

`app/src/lib/samples/`

## Hợp đồng

Không đổi.

## Dữ liệu

Đủ: bản thảo độc lập, Chương ngoài và trong Quyển, tên dài, Việt–Anh, Unicode tổ hợp, ảnh, mục Dùng chung, thiếu dữ liệu.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [ ] Dữ liệu mẫu JSON theo kiểu thật
- [ ] Adapter mẫu cho Thư viện và Studio
- [ ] Đối chiếu ID với `du_lieu_mau/workspace.sql`

## Nghiệm thu

- [ ] Mỗi trường hợp trong 15 §5 có ít nhất một mục
- [ ] ID dạng UUID, trùng với dữ liệu mẫu SQLite khi cùng đối tượng
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết màn hình.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
