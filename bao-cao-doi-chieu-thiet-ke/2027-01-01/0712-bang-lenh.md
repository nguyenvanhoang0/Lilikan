# Đối chiếu giao diện · Bảng lệnh và Mở nhanh · 01/01/2027 07:12 (UTC+07:00)

- **Main** f30f206c06380cb6b79f1dfbda173feb853062bc
- **Chuẩn dùng** theo bản sao: A24 mục 1, 6 đến 10 (bản chữ; HTML dòng 249–264, 500–512, 634–664), A1.2 #31, #105. Canvas ở bản `1798709977-b9b2`, mới hơn bản sao; lượt này không đọc được nội dung canvas nên chưa biết A24 có đổi không.
- **Đã xem** lượt hai, chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Soạn thảo thật, Truyện 14 Chương và 5 hồ sơ: khoảng 70 từ tìm ở Bảng lệnh, 9 ở Mở nhanh; chạy gần 30 lệnh tới tận nơi; 500 Chương; hồ sơ có tag; Wiki tắt; kho chỉ đọc; đọc Chương lỗi, đọc hồ sơ lỗi; trong Tập trung; hồ sơ mở ở khung bên.
  - Menu Thêm, Chèn, ⋯, ＋ của Soạn thảo, để so với menu nguồn ghi trong dòng.
  - Cỡ 1.440, 1.100, 840 px ở chủ đề Sáng; Tối, Ngà, Đồng cỏ, Giấy ấm ở 1.440 px; Tương phản cao giả lập. Phím: mũi tên, Enter, Ctrl+Enter, Tab, Esc, F2, F11, chỗ focus về; chuột đứng yên và chuột di chuyển.
  - Màn mẫu `#/p/command-palette`: cả chín tình huống, hai lối mở.
- **Chưa xem** Windows/WebView2; kho thật; Telex, VNI; nút «Thử lại» (lượt này chỉ xem lỗi hiện ra); tên có trong nhiều Quyển, bản thảo.
- **Tóm tắt** Lệch đáng sửa nhất: bốn lệnh của menu «Thêm» mới (Gạch chân, Gạch ngang, Liên kết, Xóa định dạng) gõ ở Bảng lệnh đều không ra. 🔴 0 · 🟠 4 · 🟡 1. Năm trong sáu mục cũ đã sửa, riêng HD-274 còn vế menu ⋯.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/command-palette/`, trừ khi ghi khác. «A24» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`. Mọi mục đã thấy hai lần trên màn.

### HD-440 · 🟠 · Bốn lệnh của menu «Thêm» không có trong Bảng lệnh

- **Thiết kế** A24 dòng 150: «Thêm › Định dạng: Gạch ngang, Xóa định dạng · Sang Bảng lệnh». Dòng 188: «Một chỗ tìm mọi lệnh và tài liệu». Liên kết (Ctrl+K) có trong danh mục của bản thử, HTML dòng 634.
- **App** Thanh định dạng nay có menu «Thêm ▾» với Gạch chân (Ctrl+U), Gạch ngang, Liên kết… (Ctrl+K), Xóa định dạng; đã thử Gạch ngang ở menu, chạy đúng. Ở Bảng lệnh, gõ «gạch chân», «gạch ngang», «liên kết», «xóa định dạng»: «Không có kết quả khớp. Thử sửa chữ tìm.» Gõ «gạch» chỉ ra «Gạch dài —».
- **Nguyên nhân** `commands.ts` đã có mã `toolbar.link`, `format.strike`, `format.clear` nhưng `studio-commands.ts` chưa nối; Gạch chân chưa có mã. P-F07 ghi việc này ở «Còn mở»; tìm trong `docs/phieu/` không thấy phiếu nào nhận.
- **Cách thấy lại** Trong Soạn thảo: Ctrl+Shift+P, gõ «gạch ngang».
- **Đề xuất** Thêm vào P-F94 (hàng 10 đang sửa đúng tệp này): nối bốn lệnh vào đúng hàm của menu, menu nguồn «Thêm › Định dạng». Ca thử ở `palette.test.js:295` đang đòi `toolbar.link` vắng mặt, phải đổi theo.
- **Phiếu đã dựng** P-B96, P-F07.

### HD-441 · 🟠 · «Mở Wiki», «Mở Ý tưởng», «Mở Timeline» tới trang riêng, không phải tab của Thư viện

- **Thiết kế** A1.2 #31: Wiki, Timeline, Ý tưởng là hàng tab ngang trong Thư viện, dưới danh sách Truyện.
- **App** Ba lệnh mở `#/p/wiki`, `#/p/ideas`, `#/p/timelines`: không hàng tab, không nút về trong trang (chỉ còn «Trở lại vùng viết» ở thanh bên). Trang Wiki không có tiêu đề nào, trang Ý tưởng chỉ có tiêu đề của ô trống «Chưa có ý tưởng nào.»; Timeline thì có tiêu đề «Timeline». Thanh tiêu đề cửa sổ chỉ ghi «Lilikan». Cùng nội dung đó ở Thư viện › Wiki thì có tiêu đề «Thư viện» và năm tab. Thanh «Danh mục màn» thấy ở bản dev không có trong bản phát hành (theo chú thích ở `app/src/lib/shell/registry.ts:74`), nên ở đó chữ «Wiki» làm tên trang cũng mất.
- **Cách thấy lại** Trong Soạn thảo: Ctrl+Shift+P, «>mở wiki», Enter. Đo ở 1.440 px Sáng và 1.100 px Tối.
- **Đề xuất** Cùng lỗi với HD-432. P-F97 ca 7 mới chuyển Lưu trữ sang tab: mở rộng ca đó cho cả ba màn này, vì cùng một chỗ sửa ở `app/src/app/`.
- **Phiếu đã dựng** P-B96, P-F70.

### HD-442 · 🟠 · Hồ sơ đã có tag, nhưng gõ «#» ở Bảng lệnh luôn không ra

- **Thiết kế** A24 dòng 27: «#» tìm thẻ; dòng 26 có «# thẻ» ở dòng chân; dòng 207: ba tiền tố.
- **App** P-F17 đã cho gắn tag, và màn Wiki có bộ lọc «Tag». Với hai hồ sơ mang tag «Bến sông», gõ «#bến» hay chỉ «#»: nhãn phạm vi đổi thành «Chỉ thẻ», kết quả là «Không có kết quả khớp. Thử sửa chữ tìm.» Nguồn thẻ đang ghi cứng là rỗng (`StudioPalette.svelte`, `tags: []`).
- **Hại** Câu báo làm tác giả tưởng gõ sai tên tag.
- **Vì sao chưa ai nhận** P-F15 bỏ «# thẻ» ở dòng chân «vì thẻ chưa làm». P-F17 làm thẻ sau đó, chỉ kể màn Tìm kiếm là ngoài miền, không nhắc Bảng lệnh.
- **Đề xuất** Cần một phiếu nhỏ: lấy tag từ danh sách hồ sơ đã đọc sẵn, chọn tag thì mở Wiki đã lọc theo tag đó, thêm lại «# tag» ở dòng chân. App gọi là «tag», A24 gọi là «thẻ»: nên sửa thiết kế và khóa chữ `command_palette.scope.tag` theo một tên. Chưa làm kịp thì bỏ nhận «#» để không hiện phạm vi chết.
- **Phiếu đã dựng** P-B96, P-F15, P-F17.

### HD-443 · 🟠 · «Hiển thị trang» và «kiểm tra» không ra gì

- **Thiết kế** A24 dòng 151: «Hiển thị trang… · Sang Bảng lệnh; mở Cài đặt › Soạn thảo». Dòng 188: một chỗ tìm mọi lệnh. Danh mục A24 không kể cột Kiểm tra: **nên thêm vào thiết kế**.
- **App**
  - Cài đặt › Soạn thảo nay có thật (phông, cỡ chữ, gạch chân lỗi chính tả, ngoặc). Gõ «hiển thị trang», «phông», «chính tả» đều không ra; «soạn thảo» chỉ ra «Tab soạn thảo mới». Ba nhóm Phím tắt, Kho và sao lưu, Trợ giúp thì có lệnh.
  - Trên ray có bốn cột: Timeline, Kiểm tra, Ý tưởng, Phiên bản. Gõ tên thì ba cột kia ra ít nhất một lệnh, riêng «kiểm tra» không ra gì.
- **Cách thấy lại** Trong Soạn thảo: Ctrl+Shift+P, gõ «hiển thị trang», rồi «kiểm tra».
- **Đề xuất** Thêm vào P-F94 cùng HD-440: «Hiển thị trang…» mở Cài đặt › Soạn thảo, tìm được bằng «phông», «chính tả»; «Kiểm tra» mở cột Kiểm tra như lệnh «Phiên bản…», ẩn khi cột đang tắt hoặc đã ẩn khỏi ray.
- **Phiếu đã dựng** P-B96, P-F70.

### HD-444 · 🟡 · Kho chỉ đọc: «Tạo hồ sơ Wiki» vẫn sáng

- **Thiết kế** A24 dòng 194: danh mục lệnh theo ngữ cảnh và quyền. P-F70 ca 4: lệnh của việc chưa mở được theo luật sẵn có, tức là mờ kèm «Kho chỉ đọc».
- **App** «Thêm cảnh dự kiến», «Đổi tên», «Đậm» mờ và ghi «Kho chỉ đọc»; «Tạo hồ sơ Wiki» thì không. Enter rời Soạn thảo, tới trang Hồ sơ mới với ô tên đã khóa. Nút «+ Tạo hồ sơ» ở màn Wiki thì mờ đúng. Lệnh này nay sinh từ danh sách màn nên `viewCommands` ghi cứng `writes: false` (`commands.ts`).
- **Cách thấy lại** `?vault=read-only`, vào Soạn thảo, Ctrl+Shift+P, «>tạo hồ sơ».
- **Đề xuất** Cho `VIEW_OVERRIDES["wiki-new"]` đặt `writes: true`, `writeScope: "vault"`. Menu nguồn đang là «Các màn», A24 dòng 158 là «Cột Wiki»: app chưa có cột này, giữ như app.
- **Phiếu đã dựng** P-F70.

## Đã khớp

- **Khung:** rộng 620 px ở cả 1.440, 1.100 và 840 px, bo 14 px, cách đỉnh vùng app 72 px, nền mờ 18 %, dòng 40 px, vùng kết quả cao nhất 416 px kể cả lề; không cuộn ngang.
- **Phần tử, thứ tự:** ô tìm, phạm vi, nhóm kèm số đếm, tên kèm nguồn, phím bên phải, dòng chân; đúng ở năm chủ đề. Tương phản cao có viền 2 px ở dòng đang chọn.
- **Gõ «>» chưa có chữ:** hiện hết 54 lệnh, cuộn được.
- **Mở nhanh:** sau khi gõ ở Chương 12 thì dòng đầu là «Viết tiếp · Chương 12 · Cầu Bến Gió»; sang Chương 3 mà chưa gõ thì dòng đó vẫn là Chương 12. Gõ «12» ra đúng Chương 12.
- **Nhiều dữ liệu:** 500 Chương, gõ «chương»: 8 dòng và «Còn 492 kết quả, gõ thêm để lọc.»
- **Hồ sơ:** «@sáu» ra «Ông Sáu» trước «Con gái Ông Sáu»; Ctrl+Enter mở khung bên chỉ đọc, focus ở lại bài. Wiki tắt thì gõ «@» có câu nói rõ.
- **Chạy lệnh:** Phiên bản…, Thêm cảnh dự kiến, Gắn cảnh, Đổi tên, Đổi tên tab, Tìm và thay, Ghi ý nhanh, Xuất Markdown…, Sao chép Markdown, Hành trình viết, Bộ công cụ và các trang Cài đặt đều tới đúng nơi. Lùi từ Tìm kiếm về đúng vùng viết.
- **Tập trung:** chỉ hiện lệnh đổi sang chế độ kia.
- **Nợ hình đã xem:**
  - P-F70: Bảng lệnh khi gõ «>» chưa có chữ, ở năm chủ đề và Tương phản cao: khớp. Trợ giúp, Thư viện chức năng thuộc màn Cài đặt, lượt này chỉ xem lệnh có mở tới.
  - P-F15: hàng hồ sơ có nơi chứa, dòng «Wiki đang tắt…», dòng chân dài ở 840 px vẫn một hàng: khớp, trừ HD-442. Hồ sơ ở khung bên mới xem ở 1.440 px Sáng.
  - Cả hai còn Windows/WebView2.

**Thấy nhưng không ghi thành mục:**

- Đã có phiếu nhận: đọc hồ sơ lỗi vẫn kèm «Không có kết quả khớp» (P-F77 hàng 1); «tiến độ», «cần xử lý» (P-F94); «mục lục» (P-E85); «chia chương» (P-F84); không có lối mở bằng chuột (P-F05). «Mục tiêu viết» là HD-418.
- Wiki tắt: ô tìm bỏ chữ «tên hồ sơ» nhưng dòng chân vẫn ghi «@ Wiki». Gõ «@» có câu giải thích nên không hại.
- Gõ «tìm» ra cả «Mở Timeline», «Gắn cảnh» ở cuối, vì «tim» khớp đầu chữ «Timeline». Dòng đầu vẫn đúng.

## Mục cũ của màn này

- **HD-273** đã sửa (P-F70): «ghi» chọn Ghi ý nhanh, «tên» chọn Đổi tên, «>mở» chọn Mở nhanh.
- **HD-274** vế Bảng lệnh đã sửa (P-F70): «phiên bản», «so sánh» mở cột Phiên bản; «cảnh dự kiến» thêm cảnh và mở ô tên; «gắn cảnh» mở hộp tạo cảnh. Vế menu ⋯ còn, chờ P-F05.
- **HD-275** đã sửa (P-F63): con trỏ trong bản văn, bấm F2 thì mở ô tên ngay trên giấy.
- **HD-276** còn, chờ P-F05, và nay dễ nhầm hơn. Soạn thảo đã có menu «Thêm» nhưng trong đó không có «Tìm và thay». «Đổi tên · ⋯ tài liệu» dẫn tới menu ⋯, ở đó mục «Đổi tên» duy nhất nằm dưới nhóm «Tab», tức là đổi tên tab.
- **HD-277** đã sửa (P-F70): chuột đứng yên chỉ còn một dòng sáng; chuột di chuyển thì dời dòng đang chọn.
- **HD-278** đã sửa (P-F70): «tạo hồ sơ», «wiki mới» ra «Tạo hồ sơ Wiki»; «xuất» ra «Xuất Markdown…» và «Xuất cả Truyện ra Markdown…».
