# Đối chiếu giao diện · Nhập gói, Xuất Markdown · 01/01/2027 06:16 (UTC+07:00)

- **Main** 96943619190a0d9912ca7f444577145050c64cca
- **Chuẩn dùng** theo bản sao: B4 mục 4 đến 10, A1.1 dòng 170, A21 dòng 191. B4, A11 không đổi từ lượt trước. Lượt này không mở canvas gốc.
- **Đã xem** lượt hai, chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Nhập gói thật `#/p/import-package` (mới từ lượt trước, P-E28): chọn gói, hủy hộp chọn, đang kiểm, xem trước, mục trùng, đang chạy, thu gọn, xong, còn mục chưa xử lý, dừng, hỏng, không có gì mới, tạo bản sao cả Truyện, trường khác kiểu, gói cả Thư viện của kho khác, mục bị khóa, phần chưa hiểu, tám mã lỗi khi kiểm gói và tám khi nhập, chỉ đọc, 500 mục, gói năm trước.
  - Lối vào: Cài đặt › Dữ liệu, ⋯ của Thư viện (đủ dữ liệu, trống, chỉ đọc). Rời màn khi đang nhập.
  - Xuất Markdown `#/p/export-markdown`: biểu mẫu, Truyện không có Chương, kho trống, chỉ đọc, đang tải, đọc lỗi, mất nơi lưu, kết quả có tệp thừa và tệp từ Lưu trữ, rời màn khi đang xuất.
  - 1.440, 1.100, 840 px; Sáng, Tối, Đồng cỏ, Tương phản cao: không phải mọi tình huống ở mọi cỡ. Phím: Tab, Enter, mũi tên, Esc, chỗ focus về.
  - Gói, lỗi, tiến độ là dữ liệu tôi đặt vào bộ lệnh mẫu trong trình duyệt, không sửa repo. HD-435 chạy thêm trên lõi thật ở Linux, bằng một ca tạm trong bản sao ngoài repo.
- **Chưa xem** Windows/WebView2; hộp chọn tệp thật; Telex thật; gói thật đi trọn từ màn tới lõi; Ngà, Giấy ấm; màn mẫu `import-package-sample`, `export-markdown-sample`; hộp «Thay tệp cũ?» (đã xem lượt trước).
- **Tóm tắt** Lệch đáng sửa nhất: màn nhập hứa «bản đang có vẫn còn trong lịch sử» cho mọi mục, nhưng nhận hồ sơ Wiki từ gói thì tóm tắt và trường cũ mất hẳn khỏi kho. 🔴 1 · 🟠 1 · 🟡 3.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/transfer/`, trừ khi ghi khác. «B4», «A1.1» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`. Phiếu đã dựng: P-E28 (nhập thật), P-B85, P-B97, P-G29 (xuất).

### HD-435 · 🔴 · «Bản đang có vẫn còn trong lịch sử» không đúng với hồ sơ Wiki · nên sửa thiết kế

- **Thiết kế** B4 dòng 198, dưới bảng mục trùng: «“Nhận bản trong gói” tạo phiên bản mới, bản đang có vẫn còn trong lịch sử.» Trong bảng đó có hồ sơ «Ông Sáu».
- **App** Đúng chữ thiết kế, cho mọi loại mục: `vi.json`, khóa `transfer.import.note` và `note_same`, vẽ ở `ImportPackage.svelte`. Gói chỉ khác một hồ sơ vẫn hiện câu này, cả ở bước «Tạo bản sao cả Truyện».
- **Lõi làm khác** Lấy hồ sơ là sửa tại chỗ: đổi hàng gốc, xóa trường, bí danh, mục con mà gói không có (`crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs`, hàm `prepare`; P-M88 Bất biến 2). Chạy lõi thật: đặt tóm tắt và một trường riêng ở máy, chọn Lấy, rồi tìm hai chuỗi đó trong mọi bảng của kho. Trước khi nhập: có. Sau khi nhập: không còn ở bảng nào.
- **Phạm vi** Ý tưởng cũng sửa tại chỗ tên, vòng đời, thẻ (`m01_idea/package/storage.rs`), mới đọc mã, chưa chạy. Chữ của Chương và bài viết của hồ sơ nằm ở Doc, tôi không thử lại ở lượt này. Cảnh, quan hệ, mệnh đề chưa kiểm.
- **Hại** Tác giả tin câu này, bấm «Nhận bản trong gói» cho tất cả, rồi không tìm lại được tóm tắt đã viết ở máy. Màn không có hoàn tác; chỉ còn trông vào bản sao lưu cũ, nếu có.
- **Cách thấy lại** Mở Nhập gói với gói có một hồ sơ khác nhau, tới bước mục trùng. Đã thấy hai lần: 1.440 px Sáng và 1.100 px Tối. Phần lõi: thêm một ca vào `m02_wiki/package_tests/incoming.rs`, dùng `machines(rich)` và `take()`.
- **Đề xuất** Nhỏ nhất: câu chỉ nói về chữ của Chương; có hồ sơ hay ý trong bảng thì thêm «Hồ sơ và ý tưởng nhận từ gói sẽ thay hẳn bản trong kho. Muốn giữ cả hai thì chọn Tạo bản sao.» Sửa B4 cùng lúc. Lõi có nên giữ bản cũ của hồ sơ trước khi thay hay không là câu cho TL. P-G46, P-G28 đang `san_sang` và chạm cùng màn.

### HD-436 · 🟠 · Rời màn khi đang nhập: không nơi nào báo xong hay hỏng

- **Thiết kế** B4 dòng 230–252: một kiểu thẻ cho sao lưu, phục hồi, nhập và xuất, ở góc dưới phải vùng làm việc, thu gọn được thành ô trên thanh trạng thái. Dòng 236: «Bạn vẫn viết được trong lúc chạy.»
- **App** Bấm Nhập rồi sang Thư viện hoặc Cài đặt: thẻ mất, không có ô nào. Lượt nhập hỏng vì ổ đầy, hoặc xong, trong lúc đó: không thông báo. Tự mở lại Nhập gói mới thấy «Lỗi · Ổ đĩa không còn đủ chỗ để nhập gói.» Thẻ chỉ được vẽ trong màn (`ImportPackage.svelte`, `JobCard`).
- **Phiếu** Cùng loại HD-258 (xuất) nhưng chưa phiếu nào nhận: P-F42 Phần 2 ca 2b chỉ kể xuất Markdown, và ghi «P-E28 dùng lại cho nhập gói»; P-E28 đã đóng mà chưa làm phần này, vì ô đó chưa có.
- **Cách thấy lại** Đã thấy hai lần: hỏng khi ở Thư viện, 1.440 px; xong khi ở Cài đặt, 1.100 px Tối.
- **Đề xuất** P-F42 Phần 2 ca 2b thêm nhập gói: đang chạy thì ô đi theo, xong hay hỏng thì báo và có nút mở lại màn. Còn mục chưa xử lý thì cũng coi là cần báo.

### HD-437 · 🟡 · Kho chỉ đọc: bước chọn gói không báo gì

- **Thiết kế** A1.1 dòng 170: kho chỉ đọc có dải «Kho đang mở chỉ đọc…», nút ghi mờ đi.
- **App** Bước đầu của Nhập gói không có dải, hai nút chọn gói sáng như thường. Chọn gói và chờ kiểm xong mới thấy dải, và nút Nhập mờ. Dải chỉ có ở `ImportPackage.svelte`, không có ở `ImportStart.svelte`. Xem trước khi chỉ đọc là chủ ý (bộ thử có ca), nên chỉ thiếu lời báo.
- **Cách thấy lại** `?vault=read-only#/p/import-package`, đã xem ở 1.440 và 1.100 px.
- **Đề xuất** Vẽ dải ngay ở bước chọn gói, vẫn cho chọn để xem trước.
- **Phiếu đã dựng** P-E28.

### HD-438 · 🟡 · «Chọn tệp khác…» không mở hộp chọn tệp

- **Thiết kế** B4 dòng 267: nút làm tiếp của gói không đọc được là «Chọn tệp khác…».
- **App** Nút đưa về bước đầu với ba nút, phải bấm «Chọn tệp gói…» lần nữa; đếm lệnh thì không có lượt chọn nào được gọi. Gặp ở thẻ lỗi khi nhập và ở gói cả Thư viện của kho khác. Mã: `onpick` gọi `session.reset()` (`ImportPackageView.svelte`).
- **Đề xuất** Mở lại đúng loại hộp vừa dùng (tệp hoặc thư mục); hủy hộp thì về bước đầu. Hoặc giữ cách này và đổi chữ nút thành «Chọn gói khác», không có dấu «…».
- **Phiếu đã dựng** P-E28.

### HD-439 · 🟡 · «12 Wiki», «Wiki: 110 trong gói»: loại hồ sơ được gọi bằng tên công cụ

- **Thiết kế** B4 chưa vẽ dòng «Theo loại» và khung kết quả (P-E28 đã ghi Chỗ lệch); chỗ B4 đếm thì ghi «hồ sơ Wiki» (dòng 170).
- **App** Xem trước ghi «Wiki: 110 trong gói, 12 mới», nhập xong ghi «2 Chương · 12 Wiki», mục không tên là «Wiki chưa đặt tên». Cùng màn lại có «liên kết tới hồ sơ Wiki» và «Hồ sơ Dùng chung vẫn cần bạn chọn».
- **Đề xuất** `transfer.kind.wiki_profile` là «Hồ sơ»; ở câu đếm thì viết thường: «2 Chương · 12 hồ sơ». Bổ sung hai phần này vào B4.
- **Phiếu đã dựng** P-E28.

## Đã khớp

- **Xem trước** Thứ tự hàng, bốn số đếm, «Đích còn thiếu», nút chính đổi theo có mục khác nhau hay không, «Không có gì mới», câu phần chưa hiểu.
- **Mục trùng** Ba cột, ba lựa chọn một hàng ở 1.440, 1.100, 840 px, mặc định Giữ và Bỏ, «Áp cho tất cả» chưa chọn sẵn và bỏ qua mục bị khóa, lý do nằm dưới nút, xung đột định danh chỉ có Bỏ hoặc Tạo bản sao. Quay lại vẫn giữ lựa chọn; quyết định gửi đi khớp màn, mục «Bỏ» không được gửi.
- **Thẻ việc nền** Chữ khi chạy, xong, dừng, lỗi; thu gọn; câu và nút của ổ đầy, `conflict.state`, `io.unreadable`, hết hạn chờ.
- **Số đo** Khung 640 px, bo 14 px, viền 1 px, không bóng; cột nhãn 168 px (B4 170); thẻ 340 px. 500 mục: bảng cuộn riêng 450 px, nút luôn thấy. Không cuộn ngang trang ở 840, 1.100 px, kể cả tên dài.
- **Bàn phím** Đi hết từ chọn gói tới Nhập bằng Tab, Enter, mũi tên; mỗi lần khung đổi thì focus vào tiêu đề, bấm Nhập thì vào thẻ, thu gọn thì vào ô thu gọn.
- **Tối, Đồng cỏ, Tương phản cao** Lựa chọn đang chọn và viền khung phân biệt được.
- **Lối vào** ⋯ của Thư viện và Cài đặt › Dữ liệu đều mở đúng màn; Hủy từ Thư viện thì về Thư viện.
- **Nợ hình P-E28 đã xem trên Chromium** bước chọn gói, «Theo loại», trường khác kiểu, «Tạo bản sao cả Truyện», khung kết quả, câu gói cả Thư viện: đúng phiếu, trừ HD-437 đến HD-439. Chưa xem trên WebView2 và hai chủ đề Ngà, Giấy ấm.

## Không ghi là lệch

- Mục bị khóa chưa kể tên khi «Áp cho tất cả», dấu vị trí và ngôn ngữ: P-G28. Mục bị kéo theo: P-A89. Tên của mục chưa xử lý: P-G46.
- Người có gói một Truyện ở máy mới, «Đã có truyện ở máy khác?»: P-F88 hàng 21. Chỉ vào thư mục nơi lưu: P-A90 ca 14. Xuất khi kho chỉ đọc: P-A90 ca 13.
- Cỡ tiêu đề 15 px, cỡ số đếm 18,5 px: «Chỗ lệch bản sao» của P-B85.

## Mục cũ của màn này

- **Đã sửa** (thấy trên app): HD-256 (Truyện không có Chương: «Truyện này chưa có Chương.», nút mờ), HD-257 (câu mất nơi lưu và nút «Chọn thư mục khác…», với lỗi có lý do; phần lõi gắn lý do theo Bàn giao P-G29, không chạy lại), HD-259 («05/12/2025» ở cả hai chỗ), HD-263 (chú giải khi rê chuột), HD-264 (khung thành «Đã nhập 14 mục»), HD-265 (không còn bóng).
- **Còn** HD-258 (rời màn khi đang xuất, thẻ mất): P-F42. HD-260 (chưa có «Mở thư mục»): P-A90. HD-261 (Hủy về đầu trang Dữ liệu, nút ở y = 2.192; tiêu đề «Lilikan»; Esc không làm gì): P-F33, nay gồm cả Nhập gói. HD-262 (đang tải chỉ có «Đang tải…», đọc lỗi mất tiêu đề): sổ ghi P-E79, nay ca này nằm ở P-F78 hàng 5.
- **Bỏ** không có.
