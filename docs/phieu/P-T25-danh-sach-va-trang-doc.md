# P-T25 · Thiết kế trên canvas: áp kiểu danh sách mới vào các bảng

- **Tạo lúc** 2026-12-29 21:40 (UTC+07:00)
- **Ảnh hưởng đến** canvas; `docs/thiet-ke/`.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 21:23 bốn điểm của bảng nháp «Danh sách kiểu mới» trên canvas (`P-danh-sach-moi`, bản `1798549321-a71b`) và giao vẽ nốt hai chỗ còn thiếu. TL sửa 30/12 theo [đối chiếu giao diện 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1710-hanh-trinh.md). TL sửa 30/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md). TL sửa 30/12 theo [đối chiếu giao diện 19:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1909-can-xu-ly.md). TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md). TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md).

- **Làn** TL · **Bước** Đợt 3 (sửa hình) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas; chỉ Claude 1 nhận) · **Trạng thái** dang_lam · **Nhận** Claude 1
- **Cần có trước** —; **Mở khóa** [P-E82](P-E82-sap-lai-trang-truyen.md), [P-E91](P-E91-sap-lai-trang-quyen.md), [P-E61](P-E61-duyet-nhanh-that.md), [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md)

## Mục lục đọc

**5 mục · khoảng 5.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T25`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.970 |
| 2 | `docs/thiet-ke/README.md` | dòng 49–59 | 49–59 | 343 |
| 3 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 129–131 | 129–131 | 360 |
| 4 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 1–61 | 1–61 | 439 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 1–64 | 1–64 | 443 |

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
- **Trang đọc của Ý tưởng** có nút «Sửa»: bấm thì tên, chữ và thẻ sửa được tại chỗ, Esc hoặc «Xong» về đọc. Cột chi tiết nay là chỗ duy nhất sửa ý ở trang này. ⋯ của ý ở đầu trang đọc.
- Trang đọc ở các màn khác chỉ để đọc: không có con trỏ, không đổi điểm Viết tiếp. Chuyển mục nhanh bằng ↓ không nháy.
- Cửa sổ hẹp dưới 1.100 px: chỉ một nửa hiện, có nút về; nhớ mục đang chọn.
- Màn giữ nguyên: Vai trò, Lịch sử cấu trúc, Kho ảnh, Mục tiêu, Kệ.
- Thuật ngữ là tab trong Soạn thảo (A1.2 #119), không vào dải tab của trang Truyện như bản thử.

Mỗi bảng nguồn ghi khác gì so với màn đã dựng, để TL viết phiếu sửa hình cho Thuật ngữ, Cần xử lý, Tiến độ, Lưu trữ.
- Vẽ chỗ đặt nút đổi kiểu xem (Danh sách, Lưới) ở mục Quyển của trang Truyện, vì thiết lập ở [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md) áp cho mục này.

## Miền hỗ trợ

- Trong miền: 1.920, 1.440, 1.100, 900 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** Kệ Truyện; Wiki.

## Chủ dự án chốt 30/12 17:09: duyệt ý ngay trên danh sách

Dùng bản mới của A26: G, S, A trên danh sách, không còn màn Duyệt nhanh (09, IDEA-08). Bản thử A26 còn hai chỗ phải sửa ở lượt 2:

- Chấm ý cuối của «Mới ghi» xong thì **dừng**, báo «Đã duyệt hết ý mới»; không chọn sang ý đã quyết. Ý kế tính theo thứ tự đang hiện.
- Nhóm theo tag hay nơi dùng thì ý kế là ý **Mới** kế tiếp theo thứ tự đang hiện, qua cả ranh giới nhóm; hết phía sau thì lấy phía trước. Tự chọn một ý đã quyết rồi chấm thì ở lại ý đó. `idea.review` tắt: không chia vòng đời, G và S không nhận, A vẫn chạy.
- Bỏ phím →, bỏ «Bỏ qua» khỏi bảng phím và bảng tương tác, ↓ đã thay. Đầu nhóm ghi «Mới ghi · còn N»; Ctrl+Z hoàn tác và chọn lại đúng ý.

**A26:** bỏ «Đoạn gần giống nhất» ở việc Gắn lại (P-F67 không tự đoán chỗ); dải công cụ tắt có tên công cụ và lối bật lại; Tiến độ vẽ «Ghi nhiều Chương…», «Nơi đăng…».

**A28:** Enter và bấm đúp cùng mở «Sửa…», như mọi danh sách khác; duyệt bằng nút ở trang đọc. **A26, Cần xử lý:** thêm «Quyển» vào «Nhóm theo». **A1.1:** «danh sách có trang đọc thì cuộn liền; Kệ Truyện và Wiki giữ 24 mục mỗi trang». **Tiến độ:** vẽ ca chưa có hoặc chỉ có một nơi đăng, hộp «Thêm nơi đăng» (HD-237, HD-238).

Cùng lượt: bỏ mục Tiến độ khỏi Hành trình viết ở A26, A27, vì Tiến độ đã là tab của trang Truyện (HD-229); vẽ lỗi lúc ghi cột mốc, phiên qua nửa đêm, Truyện tên dài (HD-227, HD-233).

## Sửa kèm: bảng A10

Duyệt nhanh và vòng đời của Ý tưởng bật sẵn ở cả ba cách viết (chủ dự án chốt 29/12 22:00). Sửa cột tương ứng ở bảng A10; mức Nâng cao đổi thành Cơ bản cho khớp đặc tả 09.

## Sửa kèm: cột Timeline ở A0

Bảng Timeline ở A0 (dòng 2183–2196) vẽ khối cao theo số đoạn; A25 mục 2 và app là danh sách gọn. TL chọn danh sách gọn, thêm dòng «Chưa gắn cảnh»: sửa A0 theo.

## Tiến độ

- [ ] Hai chỗ còn thiếu vẽ ở bảng nháp
- [ ] Áp vào các bảng nguồn: A20, A21, A24, A25, A26, A28, A1.1, A1.2 xong 30/12 (phần khung và thao tác một mục); còn A0, B2, B3
- [ ] Chép bản sao, tra cứu, Bàn giao: xong cho lượt 30/12

## Nghiệm thu

- [ ] Bốn điểm đã chốt và hai chỗ còn thiếu có trên bảng nguồn, bấm thử được.
- [ ] Đo lại hàng dài nhất ở 1.440 và 1.920 px: tên và số cách nhau dưới 400 px.
- [ ] Bản sao trong repo khớp canvas từng byte; tra cứu §A, §C cập nhật.
- [ ] **Người kiểm:** chủ dự án duyệt hình.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã giao diện.

## Bàn giao

**Lượt 1 · 30/12** (bản `1798614438-7b78`, theo yêu cầu trực tiếp của chủ dự án; phiếu còn mở)

- **Đã đọc** Bảng nháp, A20, A21, A24, A25, A26, A28, A1.1, A1.2. Lượt vẽ làm trước khi mở phiếu này, nên chưa đối chiếu từng dòng Hợp đồng khi vẽ.
- **Đã xong** Khung «Danh sách và trang đọc» ở trang Quyển, trang Truyện, Lưu trữ, Viết tiếp, danh sách Timeline, Cần xử lý, Ý tưởng, Tiến độ, Thuật ngữ. Điểm chốt 1 và 4 có đủ. A1.2 #121, A1.1 hàng «Danh sách».
- **Chưa đạt so với phiếu:**
  - Điểm chốt 2: chấm trạng thái mới khác màu là chính (hai trạng thái cùng là chấm đặc), chưa mỗi trạng thái một hình.
  - Điểm chốt 3: chọn nhiều mục bằng Ctrl, Shift mới có ở bảng nháp.
  - Đầu trang Truyện chưa có bìa, mô tả sửa được; chưa đo cửa sổ cao 620 px.
  - Đổi thứ tự có Lên, Xuống, «Dời…» trong ⋯; chưa có kéo dòng, chưa có dời nhiều Chương.
  - Chưa ghi cách làm ở 3.000 Chương, 60 Quyển (mới thử dữ liệu 500 Chương ở Tiến độ), Chương chưa đặt tên, Chương rất dài.
  - Chuyển sang một cột khi khung danh sách còn 860 px, không phải khi cửa sổ dưới 1.100 px.
  - Hai phần Sửa kèm (A10, cột Timeline ở A0) chưa làm.
- **Khác màn đã dựng:** Thuật ngữ, Cần xử lý, Tiến độ, Lưu trữ đều đổi từ bảng hay thẻ có nút ở mỗi dòng sang danh sách và trang đọc; Lưu trữ bỏ phân trang; bộ lọc thành ô tìm và «Nhóm theo».
- **Cần chốt:** A26 đã bỏ màn Duyệt nhanh, thay bằng phím G, S, A trên danh sách. 09 IDEA-08, P-E61 và bảng A10 (chốt 29/12 22:00) vẫn coi Duyệt nhanh là một màn có «Dừng và lưu vị trí».
- **Kiểm** Bấm thử tự động các thao tác chính; xem bản dựng tĩnh ở máy (1.920, 1.440, 900 px; Sáng, Tối, Giấy ấm); chưa xem trên canvas thật.
