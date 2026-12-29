# P-T25 · Thiết kế trên canvas: áp kiểu danh sách mới vào các bảng

- **Tạo lúc** 2026-12-29 21:40 (UTC+07:00)
- **Ảnh hưởng đến** canvas; `docs/thiet-ke/`.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 21:23 bốn điểm của bảng nháp «Danh sách kiểu mới» trên canvas (`P-danh-sach-moi`, bản `1798549321-a71b`) và giao vẽ nốt hai chỗ còn thiếu.

- **Làn** TL · **Bước** Đợt 3 (sửa hình) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas; chỉ Claude 1 nhận) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E82](P-E82-sap-lai-trang-truyen.md), [P-E91](P-E91-sap-lai-trang-quyen.md), [P-E61](P-E61-duyet-nhanh-that.md), [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md)

## Mục lục đọc

**5 mục · khoảng 5.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T25`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.970 |
| 2 | `docs/thiet-ke/README.md` | dòng 37–50 | 37–50 | 381 |
| 3 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 129–130 | 129–130 | 210 |
| 4 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 1–60 | 1–60 | 429 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 1–60 | 1–60 | 455 |

## Mục tiêu

Mọi danh sách trong Truyện dùng chung một khung: cột hẹp bên trái như mục lục, trang đọc bên phải; nút thao tác chỉ có ở trang đọc. Bảng nháp được áp vào các bảng nguồn, người dựng màn chỉ cần đọc bảng nguồn.

## Đã chốt

1. **Bấm một lần để xem, bấm đúp hoặc Enter mới mở Chương.** Chương đang viết chọn sẵn, nên «Viết tiếp» vẫn một lần bấm.
2. **Trạng thái Chương là chấm trong danh sách, chữ ở trang đọc.** Mỗi trạng thái một **hình** khác nhau, không chỉ khác màu; có chữ cho trình đọc màn hình và khi rê chuột.
3. **Chọn nhiều mục** bằng Ctrl, Shift; trang đọc thành bảng lệnh cho nhóm (Gom, Dời…, Lưu trữ).
4. **Không phân trang,** cuộn liền; tìm và nhóm thay cho các ô lọc. Quyển đang viết mở sẵn, Quyển khác thu gọn.

## Phạm vi sửa

Canvas gốc: `P-danh-sach-moi`, A20, A21, A24, A25, A26, A28, và A0, B2, B3 ở phần có danh sách; A1.2 thêm một hàng quyết định, A1.1 thêm khung «Danh sách và trang đọc». Bản sao ở `docs/thiet-ke/`. Không mã.

## Hợp đồng

**Hai chỗ bảng nháp chưa vẽ, phải có:**

- **Đầu trang Truyện:** bìa, mô tả sửa được, «Viết tiếp», menu ⋯ nằm đâu khi khung danh sách chiếm hết phần dưới; cửa sổ cao 620 px vẫn thấy ít nhất sáu dòng danh sách. Trang Quyển tương tự với bìa Quyển.
- **Đổi thứ tự và dời:** kéo dòng, Lên, Xuống, «Dời…» trong khung mới; Chương ngoài Quyển nằm xen đúng chỗ (đặc tả 02/12 §3.3); một Chương và nhiều Chương; xem trước số đổi, Hoàn tác. Đi được chỉ bằng bàn phím mà không vướng ↑ ↓ dùng để chuyển mục.

**Phải vẽ hoặc ghi rõ cho người dựng:**

- Bản thảo: thứ tự tự xếp và «Sửa gần nhất», chọn nhiều để đưa vào Truyện.
- Truyện 3.000 Chương, 60 Quyển; Chương chưa đặt tên; trang đọc của Chương rất dài chỉ hiện đoạn nào.
- Đang đọc, lỗi đọc riêng ở trang đọc, trống, tìm không ra, kho chỉ đọc, công cụ đang tắt.
- Trang đọc chỉ để đọc: không có con trỏ, không đổi điểm Viết tiếp. Chuyển mục nhanh bằng ↓ không nháy.
- Cửa sổ hẹp dưới 1.100 px: chỉ một nửa hiện, có nút về; nhớ mục đang chọn.
- Màn giữ nguyên: Vai trò, Lịch sử cấu trúc, Kho ảnh, Mục tiêu, Kệ.
- Thuật ngữ là tab trong Soạn thảo (A1.2 #119), không vào dải tab của trang Truyện như bản thử.

Mỗi bảng nguồn ghi khác gì so với màn đã dựng, để TL viết phiếu sửa hình cho Thuật ngữ, Cần xử lý, Tiến độ, Lưu trữ.

## Miền hỗ trợ

- Trong miền: 1.920, 1.440, 1.100, 900 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** Kệ Truyện; Wiki.

## Sửa kèm: bảng A10

Duyệt nhanh và vòng đời của Ý tưởng bật sẵn ở cả ba cách viết (chủ dự án chốt 29/12 22:00). Sửa cột tương ứng ở bảng A10; mức Nâng cao đổi thành Cơ bản cho khớp đặc tả 09.

## Sửa kèm: cột Timeline ở A0

Bảng Timeline ở A0 (dòng 2183–2196) vẽ khối cao theo số đoạn; A25 mục 2 và app là danh sách gọn. TL chọn danh sách gọn, thêm dòng «Chưa gắn cảnh»: sửa A0 theo.

## Tiến độ

- [ ] Hai chỗ còn thiếu vẽ ở bảng nháp
- [ ] Áp vào các bảng nguồn
- [ ] Chép bản sao, tra cứu, Bàn giao

## Nghiệm thu

- [ ] Bốn điểm đã chốt và hai chỗ còn thiếu có trên bảng nguồn, bấm thử được.
- [ ] Đo lại hàng dài nhất ở 1.440 và 1.920 px: tên và số cách nhau dưới 400 px.
- [ ] Bản sao trong repo khớp canvas từng byte; tra cứu §A, §C cập nhật.
- [ ] **Người kiểm:** chủ dự án duyệt hình.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã giao diện.

## Bàn giao

Điền trước khi mở PR.
