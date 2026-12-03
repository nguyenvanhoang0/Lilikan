# P-D01 · Bộ dữ liệu mẫu cho vỏ và gallery

- **Làn** D · **Bước** 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — · **Mở khóa** [P-B03](P-B03-vo-app-thu-vien.md)

## Mục tiêu

`app/src/lib/mau/`: dữ liệu mẫu JSON theo kiểu thật và adapter mẫu cho Thư viện, Studio.

## Đọc

- 15 §5 Bộ dữ liệu mẫu
- `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` (cùng tên, cùng ID khi có thể)

## Phạm vi sửa

`app/src/lib/mau/`

## Hợp đồng

Không đổi.

## Dữ liệu

Đủ: bản thảo độc lập, Chương ngoài và trong Quyển, tên dài, Việt–Anh, Unicode tổ hợp, ảnh, mục Dùng chung, thiếu dữ liệu.

## Nghiệm thu

- [ ] Mỗi trường hợp trong 15 §5 có ít nhất một mục
- [ ] ID dạng UUID, trùng với dữ liệu mẫu SQLite khi cùng đối tượng
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết màn hình.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
