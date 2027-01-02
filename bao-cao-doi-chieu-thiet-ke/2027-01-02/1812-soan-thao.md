# Đối chiếu giao diện · Soạn thảo: vùng viết, thanh công cụ, menu (lượt bốn) · 02/01/2027 18:12 (UTC+07:00)

- **Main** 71d40b1c83ddd38ba78561cdfd8f0bd524d04b05
- **Chuẩn dùng** theo bản sao: T2, A0 (thanh định dạng, ⋯ của tài liệu), A26 (bảng lối vào), Hệ thiết kế. Phiên này không đọc được canvas gốc.
- **Vì sao soát lại** từ lượt 01/01 13:13, màn có thêm khung chỉ đọc khi bản chính không phải bản đang viết (P-F46), nhãn nổi của nút và câu báo bài của bản mới hơn (P-F88), «Mục tiêu viết…» ở ⋯ (P-F51), kiểu ngoặc theo Truyện (P-G69), «Viết từ ý này» (P-F38), lối phục hồi khi Chương hỏng (P-G11), nhịp hiện đầu (P-E79), và lượt sửa chữ 01/01 20:44.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Cỡ: 1440 × 900, 1100 × 900; thêm 1920 cho câu báo; 1120 đến 1366 px cho thanh định dạng.
  - Chủ đề: Sáng, Tối; Tương phản cao giả lập; Ngà, Đồng cỏ, Giấy ấm chỉ đo màu giấy, nhãn nổi, thanh nổi.
  - Tình huống: Chương 2 đến 30 đoạn, kho chỉ đọc, đang tải (lúc mở app và lúc mở Chương), kho bận, lỗi ngoài danh mục, Chương hỏng, bài của bản mới hơn, mở v1 khi đang viết v2.
  - Đã mở: «Chèn», «Định dạng khác», ⋯ khi hẹp, ⋯ của tài liệu, menu chuột phải, thanh nổi, hộp Liên kết, hộp Mục tiêu viết, hộp phục hồi, thanh Tìm, cột Ý tưởng, Phiên bản, Kiểm tra, Timeline, Tập trung.
  - Bàn phím: F6, Tab, mũi tên trên thanh và trong menu, Enter, Esc, Ctrl+K, F, A, W, F11.
- **Chưa xem** Windows/WebView2, Tương phản cao thật, Telex, VNI; hai khung; cỡ chữ và phông đổi từ Cài đặt; câu lỗi khi chép Markdown. Kiểu rỗng của kho không có ở màn này.
- **Tóm tắt** Lệch đáng sửa nhất: mở Chương có bản chính là v1 khi đang viết v2 thì gõ không ra chữ, mà không chỗ nào nói khung này chỉ đọc. 🔴 0 · 🟠 3 · 🟡 1. Một mục cũ đã sửa (HD-465), các mục còn lại đang chờ phiếu.

## Sai lệch

Mục nào cũng thấy ở ít nhất hai lần mở màn khác nhau.

### HD-577 · 🟠 · Mở v1 khi đang viết v2: khung không sửa được mà không nói

- **Thiết kế** T2 §4 (bản chữ dòng 62): khung khóa thì nút «hiện, mờ, giữ focus được, nêu lý do». Bản sao chưa vẽ dải «Bạn đang viết v2…».
- **App** Dải ghi «Bạn đang viết v2. Khung này đang mở v1.» Nó không nói khung chỉ để đọc. Cả tám nút của thanh định dạng mờ, chú giải vẫn như lúc dùng được: «Đậm (Ctrl+B)», «Chèn dấu phân cảnh, ký hiệu». Không có chữ «chỉ đọc» nào thấy được trên màn, vì đầu khung ẩn khi chỉ có một khung. Bấm vào giấy rồi gõ «abc», Ctrl+B: không ra chữ, không câu báo nào, focus về `body`.
- **Nguyên nhân** `formatLock` (`StudioPage.svelte:440`) biết ba lý do: kho chỉ đọc, khung khác, bản mới hơn. Chưa có lý do thứ tư, dù `isBehind()` đã có sẵn.
- **Kèm theo** Mở Chương bằng bàn phím thì focus ở «Trở lại vùng viết», phải Tab 8 lần mới tới «Mở v2».
- **Cách thấy lại** Tạo v2, gõ vài chữ, đặt v1 làm bản chính, về trang Truyện, mở lại Chương. Đã thử ở Sáng, Tối, Tương phản cao, 1440 và 1100 px.
- **Đề xuất** Thêm lý do vào chú giải, ví dụ «Đậm (Ctrl+B) · Đang viết ở v2». Câu ở dải thêm «chỉ để đọc». Mở xong thì focus ở «Mở v2». Nên vào P-F91 Phần 2, cạnh ca 6. P-F95 ca 4d chỉ sửa lúc Tập trung.
- **Phiếu đã dựng** P-F46 (ca 12c), P-F88 (ca 14).

### HD-578 · 🟠 · Cửa sổ 1100 px, mở cột nào cũng mất nút «Định dạng khác» và «Tìm»

- **Thiết kế** T2 §1 (dòng 11) và §5 (dòng 74, 75): «Thêm» không bao giờ thu; từ 720 đến 899 px thì Chèn, Thêm **bỏ nhãn chữ** trước. Bảng lệnh ở §2 xếp «Tìm» vào mức Cơ bản, hiện luôn.
- **App** Cả hai nút dồn vào ⋯:

| Cửa sổ, có cột Ý tưởng | Thanh rộng | Sau «Chèn» còn |
|---|---|---|
| 1140 | 636 | «Định dạng khác», «Tìm» |
| 1120 | 616 | ⋯ |
| 1100 | 596 | ⋯ |

  Cột Phiên bản, Kiểm tra, Timeline cũng vậy. Không mở cột thì thanh rộng 876 px và đủ nút.
- **Nguyên nhân** Lượt 01/01 13:13, cùng cỡ này, thanh còn đủ nút. Tối 01/01 nhãn «Thêm» đổi thành «Định dạng khác» (997270db6), dài hơn, nên không còn vừa 596 px. `fit()` ở `FormatBar.svelte` chỉ biết dồn cả nút, chưa biết bỏ nhãn.
- **Kèm theo** Nút ⋯ là ba chấm nét 1,7 px, trông nhạt như nút mờ dù bấm được.
- **Cách thấy lại** Cửa sổ 1100 px, bấm «Kiểm tra» ở cột công cụ.
- **Đề xuất** Thiếu chỗ thì bỏ nhãn chữ của «Chèn», «Định dạng khác», «Tìm» trước khi dồn nút. Giữ tên mới, vì chủ dự án đã nhận đổi chữ. Thêm ca đo ở 1100 px có cột. Nên vào P-F91 Phần 2, phiếu này đã được sửa `FormatBar`.
- **Phiếu đã dựng** P-F07; lượt sửa chữ 01/01.

### HD-579 · 🟠 · «Mục tiêu viết…» ở ⋯: Hủy hay Lưu xong thì không về bài đang viết

- **Thiết kế** A26, bảng lối vào (bản chữ dòng 386): «⋯ tài liệu › Mục tiêu viết…», đóng thì «Về điều khiển mở».
- **App** Lệnh mở thêm tab Hành trình viết rồi mới mở hộp (`openGoal`, `StudioPage.svelte:1690`). Bấm Hủy, Esc hay Lưu thì tác giả ở lại tab đó, focus ở khung của tab. Số tab từ 1 thành 2. Gõ tiếp thì chữ không vào bài. Gọi từ Bảng lệnh cũng vậy. Ctrl+W thì về đúng vùng viết.
- **Cách thấy lại** Đang viết, ⋯ › «Mục tiêu viết…», Esc.
- **Đề xuất** Mở hộp ngay trên bài, không mở tab. Nếu vẫn cần tab để đọc mục tiêu thì đóng hộp xong đóng tab vừa mở và trả con trỏ về bài; tab đã mở từ trước thì giữ. Nên vào P-U13, phiếu này đang sửa đúng lối mở đó.
- **Phiếu đã dựng** P-F51.

### HD-580 · 🟡 · Hộp Liên kết: câu gợi ý nói ngược với điều hộp nhận

- **Thiết kế** Bản sao không vẽ hộp này. P-F88 hàng 15 đòi nhận `lilikan.vn` và tự thêm `https://`.
- **App** Gõ `lilikan.vn`, `www.lilikan.vn/ben-gio` nay dùng được, rời ô thì thấy `https://` đã thêm. Nhưng dưới ô vẫn ghi «Bắt đầu bằng http://, https:// hoặc mailto:» (`vi.json:497`). Gõ `lam@gmail.com` thì báo «Địa chỉ này chưa dùng được.», tác giả phải tự thêm `mailto:`.
- **Cách thấy lại** Ctrl+K, gõ từng địa chỉ trên, Enter.
- **Đề xuất** Đổi gợi ý thành «Ví dụ: lilikan.vn», và tự thêm `mailto:` cho địa chỉ thư. Nên vào P-F94, cạnh hàng 13b.
- **Phiếu đã dựng** P-F07, P-F88.

## Đã khớp

- **Câu báo bài của bản mới hơn:** thẳng cột chữ ở 1100, 1440, 1920 px (x 255,5; 425,5; 665,5), cả khi mở cột. Tám nút mờ nêu «Viết bằng bản Lilikan mới hơn». Ctrl+F vẫn mở thanh Tìm.
- **Nhãn nổi của nút:** hiện khi rê chuột và khi đi bằng mũi tên, có phím tắt; đọc được ở năm chủ đề; có viền ở Tương phản cao.
- **«Mở v2», «Viết bản này»:** chạy bằng chuột và Enter, xong thì con trỏ ở bài; «Mở v2» hiện đúng chữ của v2.
- **Hộp Mục tiêu viết:** số có sẵn được bôi, gõ là thay.
- **«Viết từ ý này»:** bản thảo có sẵn chữ của ý, con trỏ sau chữ cuối, gõ được ngay.
- **Ngoặc theo Truyện:** đổi sang «Thẳng» ở Cài đặt của Truyện rồi về Chương, gõ dấu kép ra hai dấu thẳng.
- **Enter ở đầu đoạn:** con trỏ ở lại đoạn có chữ.
- **Đang tải:** mở Chương chậm thì khung, tab và thanh giữ chỗ, «Đang tải…» nằm trên giấy; đọc xong con trỏ vào bài. Kho bận: «Thử lại» xong con trỏ vào bài.
- **Giấy và lề:** 827 px ở giữa, chữ 685 px, không đổi ở năm chủ đề. Không cuộn ngang ở 1100 px.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-F46: dải «Bạn đang viết v2…» hai nút ngang nhau, cách giấy 16 px, khớp kiểu có sẵn; thiếu câu chỉ đọc (HD-577).
- P-F88: câu báo thẳng cột chữ và nhãn nổi khớp; hộp Liên kết lệch (HD-580).
- P-F51: hộp Mục tiêu mở từ ⋯ lệch ở chỗ quay về (HD-579).

**Thấy nhưng không ghi thành mục:**

- Câu báo bài của bản mới hơn dùng phông của bài (Source Serif 4, 12,5 px) nên trông như dòng đầu của bản văn. Hệ thiết kế dòng 15 dành phông đó cho vùng viết. Nên đổi sang phông giao diện khi có dịp chạm `DocEditor.svelte`.
- Chương hỏng: đóng hộp lỗi thì focus ở «←», Tab 7 lần mới tới «Phục hồi từ bản sao lưu…». Mở hộp phục hồi rồi Esc thì focus về khung cuộn, không về nút. Thuộc màn sự cố; P-G97 chưa kể lối này.
- Kho chỉ đọc hay bài không sửa được: F6 vào bài thì viền focus bao cả vùng cuộn, rộng hơn giấy. Viền ở vùng cuộn là đúng luật; P-F91 ca 7 và 7c nên xem cùng lúc.
- Mở Chương mà lỗi thì focus ở «Trở lại vùng viết», Tab 9 lần mới tới «Thử lại».

## Mục cũ của màn này

| Mã | Nay | Ghi chú |
|---|---|---|
| HD-465 | đã sửa (P-F88) | câu báo thẳng cột chữ, nút nêu lý do; nút «Tìm» còn mờ, theo HD-313 |
| HD-466 | còn | Esc lần một hộp còn, lần hai mới đóng; P-F91 |
| HD-467 | còn | thanh định dạng hết ở y 49, thanh Tìm bắt đầu ở y 153; P-F91 |
| HD-468 | còn | viền 160 đến 1.368 px, giấy 354,5 đến 1.181,5 px; P-F91 |
| HD-469 | còn | chữ bắt đầu ở x 644 và 620; khi dồn vào ⋯ cũng vậy; P-F94 |
| HD-311 | còn | cuộn 600 px: thanh nổi ở y 8; Ctrl+A: y 842; P-F91 |
| HD-312 | còn | Esc ở bài, thanh nổi còn nguyên; P-F91 |
| HD-313 | còn | nút «Tìm» mờ, tên «Kiểu đoạn: Kiểu đoạn»; P-F91 |
| HD-314 | còn | Tương phản cao: Đậm đang bật và Nghiêng đang tắt cùng nền trắng, không viền; P-F42 |
| HD-41 | còn | ⋯ có thêm «Mục tiêu viết…»; P-F05 |
| HD-39 | còn phần danh sách, đánh số, trích dẫn | chưa có phiếu, chỉ issue #383 |
| HD-371 | còn | kho chỉ đọc: ⋯ vẫn mất «Ghi ý nhanh»; P-F45 |
