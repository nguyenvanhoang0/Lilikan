# P-B17 · Mở Lilikan lần hai đưa cửa sổ đang mở lên trước

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N13) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md); chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B17`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | Mở tài liệu và Viết tiếp | 260–281 | 701 |
| 2 | `docs/phieu/P-A09-mo-kho-va-viet-tiep.md` | Hợp đồng | 22–25 | 66 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Bàn giao › khối B05-R3. | 68–68 | 77 |
| 4 | `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` | 2. Lệnh Tauri | 27–57 | 990 |
| 5 | `src-tauri/src/main.rs` | toàn tệp | 1–117 | 316 |

## Mục tiêu

Tác giả mở Lilikan khi một tiến trình Lilikan đang chạy thì thấy cửa sổ đang có được đưa lên trước, không có cửa sổ thứ hai chỉ để báo "Kho đang mở ở một cửa sổ Lilikan khác". Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12 (lần chạy thứ hai chỉ có mốc `first_window`, màn Chưa mở kho với `vault.locked`).

## Bất biến

(TL điền trước `san_sang`, sau khi chốt dòng Cần chốt.)

## Bảng ca

(TL điền trước `san_sang`: lần mở thứ hai × trạng thái cửa sổ cũ (bình thường, thu nhỏ, đang lưu, đang kẹt).)

Ca bắt buộc (09/12, sau duyệt vòng 1 #113): tiến trình thứ hai thoát trước khi khởi động bộ ghi chẩn đoán; `diagnostics.sqlite3` không có dòng `diag_runs` của nó và dòng của tiến trình đầu vẫn `outcome` trống. Khi P-B17 gộp, bỏ dòng ngoài miền "hai tiến trình Lilikan chạy chồng lấn" ở P-C10.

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
