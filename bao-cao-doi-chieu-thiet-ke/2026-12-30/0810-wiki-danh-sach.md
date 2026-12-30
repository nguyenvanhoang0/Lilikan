# Đối chiếu giao diện · Wiki: danh sách và trang hồ sơ · 30/12/2026 08:10 (UTC+07:00)

- **Main** 8206a3730144d897b456a3f6a005ffa70d581cf3
- **Chuẩn dùng** theo bản sao: A9 mục 1, 3, 5; A23 mục 3, 5; A0 (danh sách Wiki có lọc, trang Chi tiết Wiki); B1 (khuôn hàng); A1.1 mục 6. A9 và A23 không vẽ danh sách, nên danh sách so với A0 và B1. Canvas gốc đang ở `1798562687-fc68`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu: tab Wiki ở `#/library`, `#/p/wiki`, `#/p/wiki-profile`.
  - 1440 × 900, 1100 × 900, thêm 840 × 700 cho danh sách. Ảnh ở Sáng, Tối, Tương phản cao; đo màu chữ ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Tình huống: 2, 9, 60, 100, 300, 700 hồ sơ; rỗng; không khớp; đang tải; kho bận ở lượt đọc đầu, ở lô thứ hai, ở lượt đọc lại; kho chỉ đọc; hồ sơ đủ tám nhóm, đã gộp, ở Lưu trữ, địa chỉ lạ.
  - Ô chọn Loại, Nguồn, phân trang, liên kết sang hồ sơ khác. Tab, Enter, Esc, ↓, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; gõ Telex thật; lõi thật (lỗi được giả ở cầu mẫu); khối trích dẫn và «+ Thêm» của bản mẫu. Máy này không có phông Segoe UI, nên bề rộng chữ trên Windows có thể khác (xem HD-156).
- **Tóm tắt** Lệch đáng sửa nhất: từ hồ sơ Hạnh bấm sang Bến Gió rồi «Quay lại» thì về thẳng Thư viện, không về Hạnh. 🔴 0 · 🟠 5 · 🟡 5.

## Sai lệch

«A0», «A1.1», «A9», «B1» kèm số dòng HTML là tệp ở `docs/thiet-ke/bang/`; còn lại là bản chữ ở `docs/thiet-ke/van-ban/`. Tệp app nằm ở `app/src/lib/features/wiki-browse/` nếu không ghi khác. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

PR #1249 (P-E05) đang mở và sửa cùng thư mục. Đã đọc nhánh đó: `WikiBrowse.svelte` không đổi, nên các mục về danh sách vẫn còn sau khi gộp.

### HD-147 · 🟠 · «Quay lại» bỏ qua hồ sơ vừa đọc

- **Thiết kế** Đặc tả 16 dòng 91: quay lại là «Trở về nguồn mở». P-B62 dòng 64: `onback` về tuyến đã mở màn.
- **App** Thư viện › Hạnh › bấm «Bến Gió» ở trường Người thân › «Quay lại»: về `#/library`. Với «Ông Sáu» cũng vậy. Phím Lùi của trình duyệt thì về đúng Hạnh.
  - Nguyên nhân: `samePlace` ở `app/src/app/App.svelte:787–791` chỉ so mã màn, không so `id` của hồ sơ. `trailTo` thấy «đã có» `wiki-profile` trên đường nên cắt bỏ nó.
- **Hại** Tra một người qua liên kết rồi muốn về hồ sơ đang đọc thì phải tìm lại từ danh sách.
- **Đề xuất** Với `wiki-profile`, so cả `id`. Cần giữ ý định của hàm: đi vòng qua nhiều màn vẫn ra được nơi mở đầu tiên. Nên xem luôn các màn khác dùng `id` hoặc `story` trong địa chỉ.
- **Phiếu đã dựng** P-B47 (liên kết trong hồ sơ), P-B62 (đường quay lại).

### HD-148 · 🟠 · Không sắp xếp được danh sách

- **Thiết kế** A0 HTML dòng 4877: «Tên A–Z», «Sửa gần nhất», «Số nơi dùng». Đặc tả 16 dòng 112: «Mỗi danh sách có tìm kiếm, sắp xếp…».
- **App** Chỉ xếp theo tên (`browse.ts:46`), không có ô sắp xếp. Hàng có in ngày sửa nhưng không xếp theo ngày được.
- **Hại** Kho 300 hồ sơ có 13 trang: muốn mở lại hồ sơ sửa hôm qua thì phải nhớ tên.
- **Đề xuất** Thêm ô «Sắp xếp» với «Tên A–Z» (mặc định, đúng P-B65) và «Sửa gần nhất»; dữ liệu đã có trên hàng. «Số nơi dùng» để sau, vì lõi chưa trả số này. P-T14 dòng 55 có nhắc việc này ở thiết kế; chưa phiếu dựng nào nhận.
- **Phiếu đã dựng** P-B65, P-B47.

### HD-149 · 🟠 · Đổi «Số mục mỗi trang» không có tác dụng ở Wiki

- **Thiết kế** A0 HTML dòng 4893 và 4629: danh sách Wiki lấy số mục từ Cài đặt, và nhớ lựa chọn riêng của mình. A1.1 dòng 168: 12, 24, 48.
- **App** Chọn «12 mục» ở Thư viện, ngay trên tab Wiki: Cài đặt đổi theo, danh sách Wiki vẫn 24 hàng, rời đi rồi quay lại cũng vậy. Số 24 ghi cứng ở `browse.ts:11`.
- **Đề xuất** Truyền giá trị `lib.page_size` đang dùng vào danh sách. P-B65 viết trước khi thiết lập chạy thật; P-E03 chỉ nối phần Kệ. Lưu trữ, Tiến độ, Cần xử lý cũng ghi cứng 24 trong mã (chưa thử trên màn). Nếu TL muốn thiết lập chỉ dành cho Kệ thì nên đổi tên dòng ở Cài đặt.
- **Phiếu đã dựng** P-B65, P-E03.

### HD-150 · 🟠 · Không khớp thì không có nút nào để đi tiếp

- **Thiết kế** A1.1 dòng 167: câu báo «và nút Bỏ lọc».
- **App** Gõ «zzz», chọn Nguồn «Dùng chung»: chỉ có «0 hồ sơ» và «Không có hồ sơ khớp.», không có nút (`WikiBrowse.svelte:184–188`). Esc trong ô tìm cũng không xóa chữ. P-E05 sẽ thêm «+ Tạo hồ sơ», vẫn không có «Bỏ lọc».
- **Hại** Bộ lọc được nhớ khi quay lại, nên dễ tưởng hồ sơ đã mất. Phải tự gỡ từng ô.
- **Đề xuất** Thêm «Bỏ lọc»: xóa chữ và hai bộ lọc, con trỏ về ô tìm. Ý tưởng, Lưu trữ, Tiến độ, Cần xử lý đều đã có nút này. Để «+ Tạo hồ sơ» đứng sau.
- **Phiếu đã dựng** P-B65 (Hợp đồng chỉ ghi «+ Tạo hồ sơ»), P-B47.

### HD-151 · 🟠 · Sang trang mới vẫn đứng ở cuối danh sách; tới trang cuối thì mất con trỏ

- **Thiết kế** Không bảng nào ghi chỗ cuộn sau khi sang trang. Trang Lưu trữ của app đã cuộn về đầu danh sách (`archive/VaultArchive.svelte:190`).
- **App** Bấm › ở cuối danh sách:

| Cửa sổ | Chỗ cuộn trước và sau | Hàng đầu của trang mới |
|---|---|---|
| 1.440 | 1.296 px, không đổi | y −477, ngoài khung nhìn |
| 1.100 | 1.282 px, không đổi | y −477, ngoài khung nhìn; chỉ thấy 14 trong 24 hàng |

  Bằng bàn phím, Enter ở › tới trang cuối thì nút mờ đi và con trỏ về `body`; Tab kế không vào lại danh sách.
- **Đề xuất** Cuộn đầu danh sách vào khung nhìn như Lưu trữ. Phần con trỏ sửa ở `ui/basic/Pagination.svelte`: nút vừa bấm bị khóa thì sang nút còn lại, như P-E73 đã chốt cho Kệ (HD-09).
- **Phiếu đã dựng** P-B65.

### HD-152 · 🟡 · Kho bận: câu báo nằm ngoài khung nhìn; «Thử lại» xong con trỏ về `body`

- **Thiết kế** A1.1 mục 6: «Thử lại tại chỗ».
- **App** Quay lại từ hồ sơ ở giữa danh sách mà lượt đọc lại lỗi: hàng và con trỏ về đúng chỗ, nhưng nút «Thử lại» ở y −499 (1.440) và −622 (1.100). Tác giả không biết đang xem bản cũ. Bấm «Thử lại» xong, con trỏ về `body` ở cả danh sách và trang hồ sơ.
- **Đề xuất** Lỗi khi đã có dữ liệu thì báo bằng thông báo nổi có «Thử lại». Đọc xong đưa con trỏ về ô tìm. Trang hồ sơ: #1249 đặt con trỏ vào tiêu đề khi mở; kiểm lại ca «Thử lại» sau khi gộp.
- **Phiếu đã dựng** P-B47 (`WikiBrowseView.svelte:60`).

### HD-153 · 🟡 · Đang tải: mất cả ô tìm và bộ lọc, không có `aria-busy`

- **Thiết kế** A1.1 dòng 166: «3–5 hàng chờ; giữ tiêu đề cột và thanh công cụ; có aria-busy».
- **App** Tab chỉ còn dòng «Đang đọc hồ sơ…», cao 64 px; đọc xong thành 1.461 px với 100 hồ sơ. Trong tab không có `aria-busy` (`WikiBrowse.svelte:136`).
- **Đề xuất** Thêm vào Phần 2 của P-E79, vì phiếu đó đã sửa phần đọc ở `wiki-browse/` nhưng bảng ca chưa nói tới thanh công cụ. Nặng nhất với kho 5.000 hồ sơ, phải đọc mười lô.
- **Phiếu đã dựng** P-B65.

### HD-154 · 🟡 · Mọi hồ sơ cùng một biểu tượng quyển sách

- **Thiết kế** A1.2 #34: hồ sơ Wiki mang biểu tượng và màu theo loại, để lướt được. A0 HTML dòng 3254 và 5270: người, nơi chốn, đồ vật… mỗi loại một hình, một màu. Trang hồ sơ cũng có biểu tượng cạnh tên (A23 mục 3).
- **App** Tám hàng thuộc đủ bảy loại chỉ có một hình, một màu (`WikiBrowse.svelte:208–212`); trang hồ sơ không có biểu tượng.
- **Đề xuất** Bản đầu: bảy hình theo loại, lấy ở A4, dùng màu chữ chung; màu thẻ chờ token của P-F42. Biểu tượng theo tên và «Đổi biểu tượng…» để sau. P-E24 ghi «chưa có bộ biểu tượng dùng chung»; chưa phiếu nào nhận việc dựng bộ đó.
- **Phiếu đã dựng** P-B65 (không ghi ở Chỗ lệch).

### HD-155 · 🟡 · Trang hồ sơ dùng chữ «Nguồn» cho hai nghĩa

- **Thiết kế** A9 mục 3: Tổng quan có «phạm vi (truyện hoặc dùng chung)»; «Nguồn và ghi chú» là căn cứ, ý tưởng nguồn.
- **App** Thẻ Tổng quan ghi «Nguồn: Mùa gió chướng» (`WikiProfile.svelte:84`), trong khi cùng trang có nhóm «Nguồn và ghi chú». P-K20 sắp thêm dòng «Nguồn: Chương 12, đoạn 8» ở đầu hồ sơ, nên sẽ có hai dòng cùng tên, khác nghĩa.
- **Đề xuất** Đổi thành «Thuộc về» ở trang hồ sơ, đúng chữ P-E05 dùng khi tạo. Bộ lọc «Nguồn: Riêng, Dùng chung» giữ nguyên theo A0.
- **Phiếu đã dựng** P-B65.

### HD-156 · 🟡 · Ba chỗ nhỏ ở hàng và ở dấu Lưu trữ

| Chỗ | Thiết kế | App |
|---|---|---|
| Ngày sửa | một dòng, không xuống hàng (B1 HTML dòng 88) | cột 96 px, «Sửa 23/11/2026» cần 100 px nên thành hai dòng, ở mọi ngày và tháng đều hai chữ số. Đo bằng phông thay thế; trên Windows cần xem lại |
| Hàng khớp nhiều tên khác | hàng một cỡ, chữ dài cắt bằng «…» (A0 HTML dòng 268) | «Tên khớp» in hết: 12 tên thì hàng cao 142 px, hàng thường 52 px |
| «Đang ở Lưu trữ» | A9, A23 không vẽ | chữ thường 14 px dưới tên, giống nội dung hồ sơ; cạnh liên kết cũng cùng cỡ và màu với giá trị |

- **Đề xuất** Ngày: không xuống dòng, nới cột. Tên khớp: hai tên đầu rồi «+10». Lưu trữ: chữ mờ hoặc nhãn nhỏ; dòng dưới tên dùng dải báo như dải chỉ đọc.
- **Phiếu đã dựng** P-B65, P-B47.

## Đã khớp

- **Danh sách:** khuôn hàng của B1 (biểu tượng, tên trên tóm tắt, ngày canh phải), kẻ ngang, đủ tên, loại, nguồn, tóm tắt. Tóm tắt dài cắt bằng «…». Không cuộn ngang ở 1.100 và 840 px.
- **Lọc:** Loại, Nguồn là dropdown đúng chữ và thứ tự; ô chọn tám mục có ô lọc, Esc trả con trỏ về nút. Tìm «sau» ra «Sáu», ghi tên khớp.
- **Quay lại từ hồ sơ:** đúng tab, đúng hàng, con trỏ ở hàng vừa mở, lệch 0 px (đo ở hàng 16).
- **Trang hồ sơ:** đúng thứ tự tám nhóm của A23, nhóm trống không hiện; thẻ cách nhau 8 px; tiêu đề nhóm 12 px đậm 600, chữ hoa; thanh tên dính đầu khi cuộn.
- **Tình huống:** đã gộp có câu và nút «Mở Ông Sáu»; địa chỉ lạ có câu riêng; tham chiếu đã xóa không thành liên kết; kho chỉ đọc có dải báo, vẫn xem được; lô thứ hai lỗi thì giữ 500 hồ sơ đã đọc.
- **Màu:** chữ phụ từ 5,02 : 1 ở năm chủ đề đã đo. Tương phản cao thấy rõ hàng, vòng focus và viền thẻ.
- **Nợ hình** P-B47, P-B65: đã xem danh sách, trang hồ sơ, trống, lỗi, chỉ đọc, đã gộp, Lưu trữ trên Chromium; lệch ở các mục trên, còn lại khớp. Chưa xem trên WebView2; trích dẫn và «+ Thêm» chưa xem lại.
- **Đã chốt khác thiết kế, không ghi:** một cột thẻ, không có cột «Mục lớn», thanh mốc, Góc nhìn, Gõ nhanh, Tùy chọn (P-B65); nhãn trường 216 px, đệm và bo góc của thẻ, Wiki tắt vẫn đọc được, kho rỗng không mời tạo (P-B47); biểu tượng và số đếm ở tab (P-B62).
- **Đã có phiếu, không ghi:** tạo, đổi tên, Lưu trữ, con trỏ khi mở hồ sơ (P-E05); tên nhóm «Tình trạng tại mốc» (P-F15); giá trị theo Chương (P-F36); tag (P-F17); nhắc tới ở Chương nào (P-F29); mục chỉ có bài viết (P-E53); tab Wiki của Truyện (P-F41); viền ô tìm (HD-126, P-F42); thanh điều hướng không báo đang ở Wiki (HD-79, P-F22); dải tab không dính (HD-07, P-E73).

## Mục cũ của màn này

Không có, đây là lần soát đầu.
