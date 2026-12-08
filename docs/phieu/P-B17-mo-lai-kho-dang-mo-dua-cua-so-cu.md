# P-B17 · Mở Lilikan lần hai đưa cửa sổ đang mở lên trước

- **Làn** B · **Bước** 4 · **Cỡ** S · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md); chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục tiêu

Tác giả mở Lilikan khi một tiến trình Lilikan đang chạy thì thấy cửa sổ đang có được đưa lên trước, không có cửa sổ thứ hai chỉ để báo "Kho đang mở ở một cửa sổ Lilikan khác". Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12 (lần chạy thứ hai chỉ có mốc `first_window`, màn Chưa mở kho với `vault.locked`).

## Đọc

- [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) "Mở tài liệu và Viết tiếp"
- P-A09 mục Hợp đồng (`vault.locked`) và P-B10 mục Bàn giao (B05-R3, màn Chưa mở kho)
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`src-tauri/`, `app/src/app/`, `app/tests/`

## Hợp đồng

Không thêm lệnh. Giữ `vault.locked` cho trường hợp kho bị tiến trình khác (không phải Lilikan cùng người dùng) giữ.

## Dữ liệu

Không ghi bảng.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; một người dùng Windows, một bản cài.
- Ngoài miền: nhiều người dùng Windows cùng mở một thư mục kho; kho trên ổ mạng.
- **Cần chốt trước `san_sang`:** dùng plugin single-instance của Tauri (thêm phụ thuộc) hay tự làm qua khóa tệp có sẵn; trường hợp cửa sổ cũ đang kẹt (trước P-B16) thì làm gì.

## Tiến độ

- [ ] Viết ca: lần mở thứ hai khi đã có tiến trình chạy
- [ ] Đưa cửa sổ cũ lên trước, lần mở thứ hai thoát không mở cửa sổ
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] **Người kiểm:** trên Windows mở Lilikan, rồi mở lần nữa từ lối tắt: cửa sổ cũ lên trước, không có cửa sổ thứ hai, `diagnostics.sqlite3` không có lần chạy mới chỉ có `first_window`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không mở nhiều cửa sổ cho cùng một kho (bước 10, khung phụ).

## Bàn giao

(Người làm điền khi xong)
