# Đối chiếu giao diện · Soạn thảo: vùng viết, thanh công cụ, menu (lượt hai) · 31/12/2026 06:13 (UTC+07:00)

- **Main** 1305bd2104f81b15d25b7474ab87ccc4724ad302
- **Chuẩn dùng** theo bản sao: A0 (vùng viết), T2, Hệ thiết kế, A1.2. Canvas gốc nay ở phiên bản `1798646454-75b0`, mới hơn bản sao `1798614438-7b78`; phiên chạy tự động không đọc được nội dung canvas vì cần chủ dự án bấm đồng ý. Chưa biết A0, T2 có đổi không.
- **Vì sao soát lại** từ lượt 29/12 20:10, màn có thêm thanh nổi và menu chuột phải (P-F03), lưu lỗi tự thử lại (P-E93), chữ được tô từ cột Kiểm tra (P-E27).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Sáng ở 1440 × 900; Tối ở 1100 × 900; giả lập Tương phản cao ở 1440 và 1100; thanh định dạng ở 760 và 620 px. Ngà, Đồng cỏ, Giấy ấm chỉ đo màu thanh nổi.
  - Tình huống: Chương 4 đoạn, Chương 24 và 30 đoạn, bản thảo, hai khung, kho chỉ đọc, lỗi mở, đang tải, lưu lỗi vì ổ đầy.
  - Đã mở: thanh nổi và menu Ngoặc; menu chuột phải, Shift+F10; «Kiểu đoạn», «Chèn», ⋯ khi hẹp; ⋯ của tài liệu; thanh Tìm, hàng Thay, hộp «Thay tất cả?»; chữ tô từ cột Kiểm tra.
  - Bàn phím: F6, Tab và Shift+Tab từ vùng viết, mũi tên và Esc ở menu, Ctrl+B, U, F, H, Z, A.
- **Chưa xem** Windows/WebView2 (Dán bằng menu, phím Menu); Tương phản cao thật; Telex, VNI; lối «← Về Chương đang viết» khi mở từ Tìm kiếm (Tìm kiếm mẫu không có Chương vừa tạo); nút mờ khi quyền sửa ở khung khác.
- **Tóm tắt** Lệch đáng sửa nhất: bôi chữ rồi cuộn thì thanh nổi không đi theo chữ mà nằm đè lên dải tên cửa sổ hoặc thanh trạng thái, và Esc không tắt được nó. 🔴 0 · 🟠 2 · 🟡 3.

## Sai lệch

T2 là bản chữ `van-ban/T2-Quy-tac-bo-cong-cu.md`; số dòng HTML là của `bang/A0-Trang-tong.dc.html`. Mục nào cũng đã thấy ở hai lần mở màn khác nhau.

### HD-311 · 🟠 · Thanh nổi ra ngoài khung viết, đè dải tên cửa sổ và thanh trạng thái

- **Thiết kế** T2 §3 (dòng 54): thanh ở trên vùng chọn, sát mép thì lật xuống dưới. A0 (HTML dòng 349) đặt `.selbar` bằng `position:absolute` trong bài, nên thanh cuộn theo chữ.
- **App** Thanh chỉ kẹp theo mép cửa sổ (`placement.ts`), không theo khung viết, và không ẩn khi vùng chọn đã ra ngoài tầm nhìn (`SelectionBar.svelte:35–70`).
  - Cuộn xuống quá vùng chọn: thanh đứng yên ở y 8–58, đè dải tên cửa sổ (cao 36 px) và khoảng trên đầu trang. Chỗ đó không kéo được cửa sổ. Trên đường đi nó đè cả hàng tab và thanh định dạng.
  - Ctrl+A ở Chương dài: thanh ở y 842–892 (1100 px) hoặc 833–883 (1440 px), trong khi khung viết hết ở 813. Ở 1100 px nó che gần hết «Đã lưu trên máy», số tiếng và số đoạn.
  - Bôi một vùng cao hơn khung rồi cuộn giữa vùng: vẫn nằm trên thanh trạng thái.
- **Cách thấy lại** Chương hơn một màn: bôi vài chữ ở đoạn 2, lăn chuột xuống. Rồi bấm Ctrl+A.
- **Đề xuất** Kẹp thanh trong `[data-frame-body]`. Vùng chọn ra hẳn ngoài khung thì ẩn, cuộn về thì hiện lại. Vùng chọn cao hơn khung thì đặt thanh ở mép trong của khung.
- **Phiếu đã dựng** P-F03 (Phần 2, ca 3 chỉ kể mép trên). Chưa thấy phiếu mở nào nhận.

### HD-312 · 🟠 · Bôi chữ rồi bấm Esc: thanh nổi không tắt

- **Thiết kế** T2 §3 (dòng 54): «Esc đóng thanh, không bỏ chọn.» P-F03 Phần 2, ca 4 ghi cùng điều đó.
- **App** Bôi bằng kéo chuột hay bấm đúp rồi bấm Esc, một hay hai lần: thanh còn nguyên. Esc chỉ tắt được khi focus đang ở nút của thanh, hoặc ở khung chỉ đọc. `SelectionLayer.svelte:163` bỏ qua phím đã có `defaultPrevented`, mà trình soạn đánh dấu mọi phím Esc.
- **Vì sao bộ thử vẫn xanh** Ca «2.4 Esc closes the bar…» bấm Esc khi focus ở nút Ngoặc, chưa thử lúc con trỏ ở bài.
- **Cách thấy lại** Bấm đúp một chữ trong bài, bấm Esc.
- **Đề xuất** Nghe Esc trước trình soạn, thêm ca thử với focus ở vùng viết. Bàn giao của P-F14 (câu 1) đã hỏi TL đúng lỗi này; chưa thấy phiếu nào nhận. PR #1435 (P-E87) đang sửa cùng hàm nhưng chỉ xử lý khi Tập trung, chế độ thường vẫn bỏ qua phím này.
- **Phiếu đã dựng** P-F03.

### HD-313 · 🟡 · Kho chỉ đọc: nút «Tìm» nêu lý do không đúng

- **Thiết kế** T2 §2 (dòng 36): khung khóa thì «Tìm được, Thay mờ».
- **App** «Tìm» mờ, chú giải «Tìm trong tài liệu (Ctrl+F) · Kho chỉ đọc», bấm không có gì. Nhưng Ctrl+F vẫn mở thanh Tìm và tìm được. TL chốt 28/12 (#834) cho nút này mờ; khi đó chưa có lý do kèm theo. Từ P-F03, lý do nói với tác giả rằng kho chỉ đọc thì không tìm được, điều này sai.
- **Kèm theo** Nút kiểu đoạn cùng lúc có tên «Kiểu đoạn: Kiểu đoạn», chú giải «Kiểu đoạn: Kiểu đoạn · Kho chỉ đọc» (`FormatBar.svelte`, `labelOf`; `format-items.ts:92`).
- **Cách thấy lại** `?vault=read-only` trước `#/studio/…`; rê vào «Tìm», bấm, rồi bấm Ctrl+F.
- **Đề xuất** Cho «Tìm» chạy ở khung đang xem, như Ctrl+F. Nếu giữ chốt cũ thì bỏ lý do ở riêng nút này. Không có tên kiểu thì chỉ ghi «Kiểu đoạn».
- **Phiếu đã dựng** P-B95, P-F03.

### HD-314 · 🟡 · Tương phản cao: không biết Đậm, Nghiêng đang bật hay tắt

- **Thiết kế** T2 §7 (dòng 87): Đậm, Nghiêng có trạng thái bật, tắt. Bảng không vẽ riêng Tương phản cao; P-F42 đang gom các chỗ mất hình loại này.
- **App** Nút bật chỉ khác ở màu nền và màu chữ (`FormatBar.svelte:342`, `SelectionLayer.svelte:495`), nên khi `forced-colors` ảnh chụp lúc bật và tắt giống hệt từng điểm ảnh, ở cả thanh định dạng lẫn thanh nổi. Menu chuột phải vẫn có ✓.
- **Cách thấy lại** Playwright `forcedColors: "active"`, bôi chữ, Ctrl+B.
- **Đề xuất** Thêm một hàng vào P-F42: nút có `aria-pressed="true"` dùng nền `Highlight`, chữ `HighlightText`.
- **Phiếu đã dựng** P-B75, P-F03.

### HD-315 · 🟡 · Thanh nổi ít nút vẫn rộng 216 px

- **Thiết kế** `.selbar` (HTML dòng 349–351) ôm sát nút: đệm 4 px, nút cao 30 px, nền đậm `#1F2E27`.
- **App** Lớp nổi chung đặt `min-width` 216 px cho menu (`Floating.svelte:199`). Khung chỉ đọc có một nút «Chép» rộng 47,5 px trong ô 216 px, trống hơn ba phần tư. Bản thảo có ba nút, khoảng 130 px, cũng trong ô 216 px.
- **Phần nợ hình của P-F03** Nền thanh trùng nền giấy ở cả năm chủ đề đã đo (1,00 : 1), viền 1,28 đến 1,62 : 1. Nhìn trên ảnh, bóng của lớp nổi đủ tách thanh khỏi bài. Cao 50 px so với khoảng 38 px, do nút 40 px đã chốt. Nên giữ nền chung và **sửa thiết kế**, không đổi app.
- **Cách thấy lại** Kho chỉ đọc, kéo chuột bôi vài chữ; hoặc bôi chữ trong một bản thảo ở Thư viện.
- **Đề xuất** Bỏ bề rộng tối thiểu khi lớp nổi là thanh công cụ.
- **Phiếu đã dựng** P-F03.

## Đã khớp

- **Thanh nổi:** Đậm, Nghiêng, Ngoặc, vạch, «Tạo cảnh từ vùng chọn…»; bản thảo không có lệnh Cảnh. Bấm bằng chuột thì vùng chọn và con trỏ còn nguyên. Tab từ bài vào thanh, mũi tên đi giữa nút.
- **Ngoặc:** năm loại; bọc «Bà ngoại» thành «Bà ngoại» có ngoặc góc, vùng chọn vẫn là chữ cũ, Ctrl+Z một lần là trả lại.
- **Menu chuột phải:** Cắt, Chép, Dán, Đậm, Nghiêng, Ngoặc, Tạo cảnh; có phím và ✓. Bấm ngoài vùng chọn thì lệnh cần vùng chọn mờ. Shift+F10 mở được; Esc về bài, vùng chọn còn. Chép rồi Dán ra đúng chữ.
- **Tìm và thay:** Ctrl+H vào ô tìm, có sẵn hàng thay; chỗ đang đứng đậm hơn chỗ khác. Hộp «Thay tất cả?» nêu số chỗ và số chỗ khác hoa thường; thay xong về bài, Ctrl+Z một lần trả đủ 7 chỗ.
- **Lưu lỗi:** dải nêu nguyên nhân ghim ở đầu khung kể cả cuối Chương dài, thanh Tìm xếp ngay dưới, không đè. Thanh trạng thái ghi «Chưa lưu được từ 23:08. Lilikan đang thử lại.» Gõ tiếp được, sao chép được phần chưa lưu, «Thử lại» xong focus về bài.
- **Kho chỉ đọc:** dải «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.» dưới đầu trang.
- **Thanh định dạng hẹp:** 760 px còn đủ nút; 620 px dồn «Chèn», «Tìm» vào ⋯.
- **Chữ tô từ cột Kiểm tra:** tô đủ năm chỗ «bỗng», focus ở lại dòng trong cột.
- Lỗi mở: «Thử lại» xong focus vào vùng viết. 1100 px không cuộn ngang.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-F03: menu chuột phải, dải chỉ đọc, viền «Kiểu đoạn» và ô Tìm khớp. Thanh nổi lệch: HD-311, HD-312, HD-315. Chưa xem menu ở Ngà, Đồng cỏ, Giấy ấm.
- P-E93: dải nguyên nhân ở Sáng 1440 px và Tối 1100 px khớp. Hộp đóng cửa sổ chưa xem.
- P-E27: chỉ xem chữ được tô, ở Sáng 1440 px. Cột thuộc màn Kiểm tra.
- P-B74 (sổ cũ): hộp «Thay tất cả?» ở Sáng khớp phiếu.

**Thấy nhưng không ghi thành mục:**

- Focus đầu ở hộp «Thay tất cả?» là nút ×, không phải «Hủy»: hành vi của `Dialog` dùng chung, cùng loại HD-289.
- Ở phần giấy trống và đầu giấy, chuột phải vẫn ra menu của trình duyệt: P-F01 kéo vùng viết ra hết giấy sẽ sửa phần lớn.
- Khung chỉ đọc không có «Tìm», «Mở khóa» ở thanh nổi: P-F03 đã ghi Chỗ lệch.
- Chấm trạng thái lưu mất ở Tương phản cao: HD-73, P-F20. «Đang tải…»: P-E79.

## Mục cũ của màn này

| Mã | Nay |
|---|---|
| HD-34 | còn: bấm giấy trống rồi gõ «XYZ» vẫn mất chữ; P-F01 đang `san_sang`, chưa ai nhận |
| HD-35 | còn, P-F01 |
| HD-36 | còn, P-F01: đáy con trỏ trùng mép khung ở 813 px |
| HD-37 | còn, P-F01: khung rộng 1.152 px, không viền |
| HD-38 | đã sửa (P-F03); phần nút «Tìm» xem HD-313 |
| HD-39 | còn, P-F07 |
| HD-40 | đã sửa (P-F03) |
| HD-41 | tên nút đã sửa (P-F03); lệnh quản lý còn thiếu, P-F05 |
| HD-42 | đã sửa: F6 đi đủ sáu vùng, đúng thứ tự T2 §7 |
| HD-43 | đã sửa: mở Tìm thì thanh nổi ẩn |
| HD-44 | còn, P-F01: tiêu đề đậm 500, dòng nhỏ 10,5 px |
| HD-45 | đã sửa: cả hai viền dùng màu viền điều khiển |
| HD-46 | đã sửa: liên kết quay lại 14 px, tên Chương 15 px |
