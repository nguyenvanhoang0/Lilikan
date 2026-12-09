# P-B17 · Mở Lilikan lần hai đưa cửa sổ đang mở lên trước

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N13) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md); chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B17`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | Mở tài liệu và Viết tiếp | 260–281 | 701 |
| 2 | `docs/phieu/P-A09-mo-kho-va-viet-tiep.md` | Hợp đồng | 22–25 | 66 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Bàn giao › khối B05-R3. | 68–68 | 77 |
| 4 | `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` | 2. Lệnh Tauri | 27–57 | 990 |
| 5 | `src-tauri/src/main.rs` | toàn tệp | 1–117 | 316 |
| 6 | `docs/thiet-ke/README.md` | 09/12 (2) · Khung cửa sổ riêng và các trạng thái sự cố (A19, A0) | 20–30 | 429 |
| 7 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 35–47 | 681 |

## Mục tiêu

Tác giả mở Lilikan khi một tiến trình Lilikan đang chạy thì thấy cửa sổ đang có được đưa lên trước, không có cửa sổ thứ hai chỉ để báo "Kho đang mở ở một cửa sổ Lilikan khác". Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12 (lần chạy thứ hai chỉ có mốc `first_window`, màn Chưa mở kho với `vault.locked`).

## Thiết kế

Canvas A19 §3 (09/12): bảng ca năm trạng thái cửa sổ cũ và cửa sổ sự cố "Lilikan đang mở nhưng không phản hồi". Ca thường không có màn mới. Phần hiển thị (trang cửa sổ sự cố, chữ mới của `vault.locked` ở màn Chưa mở kho) là [P-B22](P-B22-man-su-co-va-chua-mo-kho.md). Bất biến dưới viết theo đề xuất ở dòng Cần chốt.

## Bất biến

1. **Một tiến trình Lilikan cho mỗi người dùng Windows.** Lần mở thứ hai báo cho tiến trình đang chạy rồi thoát, trước khi tạo cửa sổ và trước khi mở `diagnostics.sqlite3`. Ví dụ: mở Lilikan rồi bấm lối tắt thêm hai lần → `diag_runs` chỉ có một dòng, không dòng nào chỉ có mốc `first_window`.
2. **Đưa cửa sổ cũ lên trước.** Tiến trình cũ nhận tín hiệu thì: đang ẩn → khôi phục đúng trạng thái trước khi ẩn (phóng to vẫn phóng to, cửa sổ thường giữ vị trí, kích thước); rồi đưa lên trước và đặt focus. Không đổi tuyến, không đổi chế độ viết. Windows không cho đưa lên trước thì nháy nút trên thanh tác vụ; đó là kết quả đúng. Ví dụ: cửa sổ ẩn khi đang phóng to, ở Tập trung 1 → hiện lại phóng to, vẫn Tập trung 1.
3. **Cửa sổ đang đóng.** Cửa sổ ở trạng thái đang đóng (17 §5.2 bất biến 7) thì chỉ đưa lên trước; không hủy, không hoãn việc đóng, không mở lại sau khi đóng xong. Hộp xác nhận đóng đang mở thì focus về hộp như P-B13.
4. **Cửa sổ kẹt.** *Kẹt* là khi giao diện không trả lời câu hỏi còn sống của adapter trong `[cua_so] hoi_giao_dien_toi_da` (đề xuất 3000 ms). Câu hỏi còn sống là sự kiện Tauri trong adapter, cùng loại với xác nhận đóng của P-B16 bất biến 1, không phải lệnh. Khi kẹt, tiến trình cũ mở cửa sổ sự cố loại "không phản hồi" như P-B16 bất biến 7: Đợi thêm (nút mặc định) → đóng cửa sổ sự cố, không làm gì thêm; Mở lại giao diện → tải lại trang như P-B16 bất biến 6 và tính vào giới hạn tải lại. Giao diện trả lời trong lúc cửa sổ sự cố đang mở → cửa sổ sự cố tự đóng, cửa sổ chính lên trước. Ví dụ: giao diện trả lời sau 4000 ms → cửa sổ sự cố hiện lúc 3000 ms và tự đóng lúc 4000 ms.
5. **Không chồng.** Tín hiệu lần mở mới đến khi đang chờ câu hỏi còn sống hoặc khi cửa sổ sự cố đang mở thì không tạo lượt chờ hay cửa sổ sự cố thứ hai.
6. **`vault.locked` chỉ còn cho chương trình khác.** Không có tiến trình Lilikan nào của người dùng đang chạy mà kho vẫn bị giữ → `vault.locked` như cũ (Hợp đồng). Chữ hiển thị đổi theo A19 §4b ở P-B22.

## Bảng ca

| Ca | Cửa sổ cũ đang | Thứ tự | Kết quả |
|---|---|---|---|
| B17-1 | Bình thường, có focus ở app khác | mở lần hai | Cửa sổ cũ lên trước, có focus; không có cửa sổ thứ hai; `diag_runs` không thêm dòng |
| B17-2 | Ẩn, trước đó phóng to | mở lần hai | Hiện lại phóng to, lên trước |
| B17-3 | Ẩn, trước đó cửa sổ thường 1200 × 800 ở (100, 80) | mở lần hai | Hiện lại 1200 × 800 ở (100, 80) |
| B17-4 | Đang đóng, lượt lưu đang chờ | mở lần hai | Lên trước; đóng tiếp khi lưu xong; không mở lại |
| B17-5 | Hộp xác nhận đóng đang mở | mở lần hai | Lên trước, focus về hộp |
| B17-6 | Kẹt | mở lần hai | Lúc 3000 ms mở cửa sổ sự cố "không phản hồi"; Đợi thêm → đóng cửa sổ sự cố |
| B17-7 | Kẹt | mở lần hai → Mở lại giao diện | Tải lại trang; số đếm tải lại tăng 1 |
| B17-8 | Kẹt, rồi giao diện trả lời lúc 4000 ms | mở lần hai | Cửa sổ sự cố tự đóng lúc 4000 ms, cửa sổ chính lên trước |
| B17-9 | Kẹt | mở lần hai, rồi lần ba lúc 1000 ms | Một lượt chờ, một cửa sổ sự cố |
| B17-10 | Màn Chưa mở kho | mở lần hai | Lên trước như B17-1 |
| B17-11 | Không có Lilikan chạy, kho bị chương trình khác giữ | mở | `vault.locked`, màn Chưa mở kho trạng thái "Kho đang bị giữ" |

## Phạm vi sửa

`src-tauri/`, `app/src/app/`, `app/src/lib/bridge/` (trả lời câu hỏi còn sống, bất biến 4), `app/tests/`

## Hợp đồng

Không thêm lệnh. Giữ `vault.locked` cho trường hợp kho bị tiến trình khác (không phải Lilikan cùng người dùng) giữ.

## Dữ liệu

Không ghi bảng.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; một người dùng Windows, một bản cài.
- Ngoài miền: nhiều người dùng Windows cùng mở một thư mục kho; kho trên ổ mạng.
- **Cần chốt trước `san_sang`:** dùng plugin single-instance của Tauri (thêm phụ thuộc) hay tự làm qua khóa tệp có sẵn; trường hợp cửa sổ cũ đang kẹt (trước P-B16) thì làm gì. **Đề xuất (A19 §5):** plugin single-instance (có sẵn đường đưa cửa sổ lên trước và chuyển tham số; khóa tệp kho chỉ biết "bị giữ"); kẹt thì cửa sổ sự cố "không phản hồi" như bất biến 4, `[cua_so] hoi_giao_dien_toi_da = 3000 ms`.
- Ngoài miền (ghi ở A19 §3 để làm sau): tiến trình chính treo hẳn, không nhận tín hiệu; tham số dòng lệnh của lần mở thứ hai (gói `.lilikan`, đường dẫn kho khác) bị bỏ qua ở v0.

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
