# Đối chiếu giao diện · Ghi ý nhanh, Duyệt nhanh (lượt ba) · 02/01/2027 01:12 (UTC+07:00)

- **Main** 0d05fdbab0b4fa0e0519f1435f33b52e7bc3acd8
- **Chuẩn dùng** theo bản sao: A26 mục 2, 4, 6, 7 (bản `1798614438-7b78`), A1.1 mục 6. Phiên này không mở được canvas gốc. M03b là bảng nguồn cũ; A26 đã bỏ màn Duyệt nhanh.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Trọng tâm là phần mới từ lượt trước: dòng «ở cảnh «…»» và ý theo bài khi thành Chương (P-G75), câu chỉ đọc không lặp ở cột (P-F79), cùng những chỗ lượt trước ghi chưa xem.
  - 1440 × 900 Sáng và 1100 × 900 Tối. Thẻ có ý của cảnh xem thêm ở Ngà, Đồng cỏ, Giấy ấm; hai khung xem thêm ở 1920 × 900.
  - Tình huống: có ý, trống, Truyện chưa có ý, đọc lỗi, đang ghi, chỉ đọc, Ý tưởng tắt, nháp rời, bản thảo trong Truyện, Truyện có sẵn nhiều Chương và cảnh, ý dài 452 ký tự, tên cảnh dài 102 ký tự, cảnh chưa đặt tên.
  - Đã mở: ô ở con trỏ từ phím, ⋯ tài liệu và Bảng lệnh; ô ở đầu cột; ⋯ của ý; dropdown Phạm vi; hộp Gắn nơi dùng với một và nhiều Truyện; cửa sổ lớn; hộp Tạo Chương; hộp «Ghi ý» ở Tìm kiếm; chế độ Tập trung; hai khung cạnh nhau; lúc đang mở Tìm trong tài liệu.
  - Bàn phím: Tab, Shift+Tab, Enter, Esc, Ctrl+Shift+I, Ctrl+Shift+P, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; Telex thật; lõi thật; Tương phản cao; trạng thái «đang đọc» của cột; kéo cột rộng hẹp; Timeline tắt khi ý gắn vào cảnh. Màn mẫu Duyệt nhanh chỉ mở ở tình huống Bình thường.
- **Tóm tắt** Đáng sửa nhất: vừa «Tạo Chương» trong Soạn thảo thì ô ghi ý, tiêu đề cửa sổ, đầu trang và chân trang đều thiếu số Chương tới khi mở lại bài (HD-513). 🔴 0 · 🟠 1 · 🟡 2. Các mục cũ còn nguyên vì P-F45 `san_sang`, chưa ai nhận.

## Sai lệch

Mỗi mục đều thấy ở ít nhất hai lần mở màn.

### HD-513 · 🟠 · Vừa «Tạo Chương» trong Soạn thảo: ô ghi ý và cả trang thiếu số Chương tới khi mở lại

- **Thiết kế** A26 mục 2: đầu vùng viết «Mùa gió chướng › Quyển 2 › Chương 12», bộ lọc ghi «Chương 12 · Cầu Bến Gió» (HTML dòng 637, 950).
- **App** Thông báo ghi «Đã tạo Chương 1 từ «Chưa đặt tên».», nhưng cùng lúc đó:
  - ô ghi ý và đầu cột ghi «Gắn vào Chương chưa đặt tên», lưu xong báo «Đã ghi ý, gắn vào Chương chưa đặt tên.»; dropdown Phạm vi cũng vậy;
  - tiêu đề cửa sổ là «Truyện chưa đặt tên · Chương chưa đặt tên»; dòng nhỏ ở đầu trang chỉ còn tên Truyện; chân trang mất «Chương 1» và «1 / 1 chương».
  - Về trang Truyện rồi quay lại, hoặc tải lại, thì đủ số ở mọi chỗ. Ý vẫn gắn đúng đích.
- **Nguyên nhân** Đọc mã: `app/src/app/StudioPage.svelte:2365` chỉ đọc lại chỗ của Doc (`loadPlace`), không đọc lại danh sách Chương, mà số Chương lấy từ danh sách đó. Lượt đọc danh sách chỉ chạy lại khi tập Truyện đổi hoặc `chapterReads` tăng, còn bản thảo vốn đã thuộc Truyện.
- **Cách thấy lại** Tạo Truyện, «+ Bản thảo», gõ vài chữ, ⋯ tài liệu › «Tạo Chương từ bản thảo…», rồi Ctrl+Shift+I. Đã thấy ở Sáng 1440, Tối 1100, Giấy ấm 1100.
- **Đề xuất** Tăng `chapterReads` trong cùng hàm đó. Chưa có phiếu: P-G75 ghi phần của ô ghi ý ở «Còn mở», chưa kể tiêu đề, đầu trang, chân trang. Nên vào P-F89, vì hàng 2 và 3 của phiếu sửa đúng lệnh này.
- **Phiếu đã dựng** P-B60, P-G75.

### HD-514 · 🟡 · Thẻ ý của cảnh: dòng «ở cảnh…» dính vào dòng trạng thái

- **Thiết kế** A26, `.cdt` (HTML dòng 341): các dòng trong thẻ xếp dọc, cách 6 px. Dòng «ở cảnh» chưa vẽ; bàn giao P-G75 ghi đặt nó «giữa tên ý và dòng trạng thái».
- **App** Cảnh chưa đặt tên: thẻ in «ở cảnh chưa đặt tên Mới · Tham khảo · 1» liền một mạch, hai phần cùng ở y 35 px trong thẻ, cùng cỡ 12 px, cùng màu, chỉ cách một dấu cách. Tên cảnh vừa («Hạnh tìm thấy lá thư») thì xuống dòng đúng, nhưng chỉ vì hết chỗ; mở cửa sổ lớn, rộng hơn, thì dễ dính hơn (chưa chạy). Tên cảnh 102 ký tự chiếm bốn dòng, thẻ cao 150 px thay vì 84.
- **Nguyên nhân** Hai thẻ `small` để `display: inline` (`app/src/lib/features/idea-capture/LiveIdeaPanel.svelte:376–392`, kiểu ở dòng 548).
- **Cách thấy lại** Gắn một ý vào cảnh chưa đặt tên có đoạn ở Chương 1, mở Chương 1, mở cột Ý tưởng (cách dựng dữ liệu: ca G75-12 ở `app/tests/idea-draft-move.spec.js`, đổi tên cảnh thành rỗng). Đã thấy ở cả năm chủ đề.
- **Đề xuất** Mỗi phần một dòng riêng; tên cảnh cắt một dòng bằng «…», đủ chữ ở chú giải, như hàng 9h của P-F45. Nên vào P-F45 hàng 17, hàng đó đang đổi chính thẻ này.
- **Phiếu đã dựng** P-G75.

### HD-515 · 🟡 · Đang ở bản thảo mà cột báo «Chưa có ý gắn với Chương này.»

- **Thiết kế** A26 chỉ vẽ cột ở Chương 12. Ngay trên câu đó, bộ lọc của app ghi «Gắn với bản thảo này».
- **App** Câu này dùng chung cho mọi loại bài, nên ở nháp rời và ở bản thảo trong Truyện đều gọi bài là Chương. (`app/src/lib/features/idea-capture/vi.json:30`)
- **Cách thấy lại** Ctrl+N, gõ vài chữ, mở cột Ý tưởng; hoặc «+ Bản thảo» trong Truyện. Đã thấy ở Sáng 1440 và Tối 1100.
- **Đề xuất** Ở bản thảo thì ghi «Chưa có ý gắn với bản thảo này.». Nên vào P-F45 hàng 22.
- **Phiếu đã dựng** P-B69, P-E29.

## Đã khớp

- **Ô ghi ý:** rộng 322 px (thiết kế 320), ngay dưới dòng có con trỏ. Mở được từ phím, ⋯ tài liệu, Bảng lệnh (gõ «ghi y» không dấu cũng ra, có ghi phím tắt), trong chế độ Tập trung, và lúc ô Tìm trong tài liệu đang giữ con trỏ. Esc ở chế độ Tập trung chỉ đóng ô.
- **Trả con trỏ, vùng chọn (A26 dòng 378):** đang chọn chữ mà ghi ý thì lưu hay Esc xong vùng chọn còn nguyên.
- **Hai khung:** cột theo khung đang bấm, kể cả khung chỉ đọc; ô ghi ý theo khung đang sửa và ghi đúng tên Chương; đóng ô thì cột về theo khung đang sửa. Ở 1100 px ô vẫn nằm trong khung.
- **Ý theo bài (P-G75):** ghi ở bản thảo, «Tạo Chương» xong ý vẫn ở cột, ý ghi sau cũng vào cùng chỗ.
- **Hộp Gắn nơi dùng với nhiều Truyện:** chọn sẵn đúng Truyện và Chương đang mở; cảnh đã gắn ghi «Đã gắn»; tên cảnh dài xuống dòng, không tràn; Esc về ⋯ của ý.
- **Cửa sổ lớn:** ghi xong báo ngay trong cửa sổ; Esc đóng từng lớp, con trỏ về đúng nút.
- **Chỉ đọc (HD-328, P-F79):** câu báo nay chỉ còn một dải ở đầu trang; cột và cửa sổ lớn không lặp, như phiếu chốt.
- **Ý tưởng tắt:** «Bật lại ở Bộ công cụ.», thẻ vẫn xem được.
- **Nợ hình P-G75:** dòng «ở cảnh» đã xem ở năm chủ đề, cột 280 px, tên cảnh dài; lệch ở HD-514. Còn Tương phản cao và Windows.

**Không ghi là lệch:** ý không tên dài 452 ký tự làm thẻ cao 436 px, chữ đậm cả đoạn; P-F45 hàng 17 đã nhận (hai, ba dòng). «Ghi ý nhanh» nằm ở ⋯ tài liệu thay vì «Thêm công cụ» (P-E29 đã ghi).

**Cho người giữ công cụ, nhắc lại:** `docs/quy-trinh/cong-cu/ra_soat.toml` mục `ghi-duyet-y` còn ghi địa chỉ cũ. `#/p/idea-triage` ra «Không có trang này»; màn mẫu có đuôi `-sample`. Bảng M03b và chữ «(mẫu)» nên bỏ.

## Mục cũ của màn này

- **Còn, đã chạy lại ở Sáng 1440 và Tối 1100:**
  - HD-368: ở Tìm kiếm, Esc đóng hộp «Ghi ý» thì rời trang, gõ tiếp vào bản thảo («Chữ đầu.lá thư»). P-F45 ghi đây là hàng làm trước.
  - HD-369: hộp Gắn nơi dùng mở ra với con trỏ ở ×, Enter là đóng. Khi có nhiều Truyện thì con trỏ ở ô «Truyện», không ở ×.
  - HD-370: Tab hai lần sang nút số tiếng, Shift+Tab sang «Sắp xếp và ẩn».
  - HD-371: chỉ đọc thì Ctrl+Shift+I im lặng, ⋯ không có «Ghi ý nhanh».
  - HD-372: đang ghi thì không có `aria-busy`, chữ gõ thêm bị bỏ.
  - HD-373: tab ghi «Nháp rời.», ô ghi «Bản thảo chưa đặt tên».
  - HD-374: «Không có mục khớp bộ lọc.», không nút nào.
  - HD-142: ý đã gắn mở ra hộp có nút «Gắn» mờ.
  - HD-143: khung trống ở cột vẫn dùng màu đường kẻ.
  - HD-144: «Thử lại» xong con trỏ về `body`.
  - HD-146: ghi ở con trỏ thì báo «Đã ghi ý, gắn vào Chương 1.», chưa có «Xem ý vừa ghi».
- **Chỉ còn ở màn mẫu Duyệt nhanh, hết khi P-E61 bỏ màn:** HD-145 đã mở lại, đường dẫn vẫn không nêu Truyện. HD-141 và phần nút chấm của HD-143 chưa chạy lại; mã màn mẫu không đổi từ lượt trước.
