# Đối chiếu giao diện · Cài đặt › Dữ liệu (lượt hai) · 31/12/2026 14:11 (UTC+07:00)

- **Main** 57eca735826495ee5d62c2dd7aed94ff129c8d9b
- **Chuẩn dùng** theo bản sao: B4 mục 1, 2, 3, 7, 8 và khung chạy thử; P10b cho nguyên tắc chung. Không đọc được canvas gốc từ phiên này.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, bộ dữ liệu mẫu có 25 Truyện. Trọng tâm là phần mới từ lượt trước (P-E75, P-E90, P-E94):
  - 1440 × 900 ở Sáng, 1100 × 900 ở Tối. Hàng báo mất thư mục đo ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối. Tương phản cao cho thẻ sao lưu, bảng, thẻ việc nền, hộp phục hồi.
  - Đủ dữ liệu, kho không có Truyện, chưa có gói Toàn Thư viện, đang đọc, đọc lỗi, kho chỉ đọc, kho ở nơi đồng bộ, nơi lưu cùng ổ.
  - Mất thư mục kho, với nơi lưu theo kho và nơi lưu riêng. «Chỉ chỗ mới…» được và bị từ chối vì kho khác. «Dựng lại bộ tệp…» từ mở tới xong, và khi việc chạy lâu. Rời trang lúc đang nối.
  - «Đổi nơi lưu…», «Dùng thư mục kho», «Chọn nơi khác ổ…»; chỗ con trỏ về sau mỗi hộp.
- **Chưa xem** Windows/WebView2 và lõi thật (mọi tình huống do cầu mẫu dựng); hộp lỗi «thư mục có tệp» mở từ trang này; Xuất Markdown bên trong; Nhập gói (P-E28). Lượt này không đi hết trang bằng Tab, chỉ thử bàn phím ở các hộp và nút mới.
- **Tóm tắt** Lệch đáng sửa nhất: rút ổ chứa thư mục kho thì trang ghi mọi Truyện «Chưa có» gói, như thể chưa từng sao lưu. 🔴 0 · 🟠 2 · 🟡 4. Mười mục cũ còn nguyên, chờ P-F42.

## Sai lệch

«B4» là `docs/thiet-ke/van-ban/B4-Cai-dat.md`. `SettingsPage`, `VaultFolderRecovery`, `RestoreDialog` nằm ở `app/src/lib/features/settings/`. Mọi mục đều thấy ở hai lần mở màn.

### HD-353 · 🟠 · Mất thư mục kho: trang nói chưa từng có gói nào

- **Thiết kế** B4 mục 1: cột gói gần nhất ghi «Chưa có» khi **chưa có gói nào**. B4 mục 2: hộp «Chưa có gói Toàn Thư viện» cũng dành cho trường hợp đó. B4 không vẽ trang này lúc mất thư mục kho: **nên vẽ thêm**.
- **App** Nơi lưu theo thư mục kho, thư mục vắng. Trước đó Toàn Thư viện và «Mùa gió chướng» có gói lúc 04:44, 12/12/2026.
  - Cả 26 dòng ghi «Chưa có». Thẻ ghi «Chưa có gói hoàn chỉnh cho phạm vi này.» (`SettingsPage.svelte:520`, `:680`). Nối lại thư mục xong thì hai giờ kia hiện lại.
  - «Phục hồi toàn Thư viện…» vẫn bấm được, mở hộp «Chưa có gói Toàn Thư viện» với nút «Sao lưu toàn Thư viện» mờ, không nêu lý do (`RestoreDialog.svelte:97`, `:151`).
  - 26 nút «Sao lưu ngay» mờ, không có lý do ở chú giải. Câu mở đầu vẫn ghi «tự sao lưu theo Truyện khi bạn rời trang viết».
  - Thanh dưới ghi «Chờ sao lưu», trong khi Soạn thảo cùng lúc ghi «Sao lưu tạm dừng · không thấy thư mục kho».
  - Đọc mã: lõi thật cũng trả danh sách trống khi mất thư mục (`src-tauri/src/backup/manual.rs:293`).
- **Hại** Tác giả quên cắm USB, mở Cài đặt thì tưởng các bản sao lưu đã mất hoặc chưa từng có. Câu «sao lưu tạm dừng tới khi nối lại thư mục» ở trên bảng có giảm bớt, nên để mức 🟠.
- **Cách thấy lại** `?backup-missing=workspace`, «Để sau, vẫn viết», vào Cài đặt › Dữ liệu.
- **Đề xuất** Khi mất thư mục: cột ghi «Chưa đọc được», thẻ ghi «Các gói nằm trong thư mục kho, chưa đọc được». Hộp phục hồi nói cần nối lại thư mục và có «Chỉ chỗ mới…». Thanh dưới dùng câu của Soạn thảo.
- **Phiếu đã dựng** P-E75 (ca 5), P-E90. Trạng thái «Chờ sao lưu» là TL chốt (P-E75, P-F71 hàng 1), không kể là lỗi; phần «Chưa có» thì chưa phiếu nào nói. Nên vào P-F71 hàng 1.

### HD-354 · 🟠 · Dựng lại khóa cả app; nối lại rồi rời trang thì mất luôn báo lỗi

- **Thiết kế** B4 mục 7: việc lâu dùng thẻ việc nền, viết tiếp được, có Hủy, thu gọn được. Bảng kể sao lưu, phục hồi, nhập, xuất, chưa kể nối lại và dựng lại: **nên bổ sung vào B4**.
- **App**
  - **Dựng lại:** hộp đứng yên tới khi xong. ×, «Chọn…», «Hủy», «Dựng lại» đều khóa, Esc không có tác dụng, không ghi tiến độ. Giữ việc 5 giây vẫn vậy, bấm «Thư viện» bị hộp chặn (`VaultFolderRecovery.svelte:240`, `:267`).
  - **Nối lại:** chỉ có vòng xoay trong nút. Rời sang Thư viện rồi việc báo lỗi «thuộc kho khác» thì không nơi nào báo; quay lại Cài đặt vẫn chỉ thấy «Không thấy thư mục kho».
- **Hại** Dựng lại tạo cả gói Toàn Thư viện rồi kiểm (`n1_vault/rebuild/folder.rs`), nên kho lớn hoặc USB chậm có thể lâu, và trong lúc đó không viết được. Chưa đo thời gian trên lõi thật.
- **Cách thấy lại** Dựng lại: giữ `vaultJobStatus` lượt 2 bằng móc `lilikanSample.faults`. Nối lại: `?backup-missing=workspace&backup-picker=other-vault`, bấm «Chỉ chỗ mới…» rồi sang Thư viện ngay.
- **Đề xuất** Dùng thẻ việc nền sẵn có cho cả hai việc. Nếu chưa làm, ít nhất cho đóng hộp khi đang chạy, và báo kết quả ở ô góc dưới. Ô đó P-F42 Phần 2 hàng 2 đang làm cho sao lưu và xuất.
- **Phiếu đã dựng** P-E90. P-F42 chưa kể hai việc này.

### HD-355 · 🟡 · Hộp «Dựng lại bộ tệp» không điền sẵn nơi tạo

- **Thiết kế** B4 mục 3, dòng 149–151: «Nơi tạo» có sẵn `D:\Viết\Kho Lilikan`, «Dựng lại» bấm được ngay.
- **App** Ghi «Chưa chọn thư mục», «Dựng lại» mờ, phải qua hộp chọn (`VaultFolderRecovery.svelte:249`). Hộp mở với con trỏ ở ×.
- **Ghi chú** Lõi nay nhận dựng lại vào đúng đường dẫn cũ (P-E90, sửa vòng 1), nên điền sẵn dùng được khi ổ còn.
- **Đề xuất** Điền sẵn đường dẫn cũ, con trỏ ở «Dựng lại». Ổ không còn thì để trống như nay.
- **Phiếu đã dựng** P-E90. Hộp dùng chung với màn 4c và Soạn thảo. P-F42 hàng 6f chưa kể con trỏ của hộp này.

### HD-356 · 🟡 · Dựng lại xong, đóng hộp thì con trỏ về `body`

- **Thiết kế** A11 dòng 98: đóng thì trả focus về nút đã mở. Nút đó đã mất nên mã định đưa về tiêu đề «Dữ liệu».
- **App** Sau «Dựng lại», đóng hộp «Đã dựng lại bộ tệp kho» bằng «Xong» hay Esc đều về `body` (ba lần thử). Sau «Chỉ chỗ mới…» thì về đúng tiêu đề. Cả hai cùng gọi `focusLost` (`SettingsPage.svelte:508`, `:883`); chưa truy ra vì sao khác nhau.
- **Đề xuất** Nên vào P-F42 Phần 2 hàng 9.
- **Phiếu đã dựng** P-E90.

### HD-357 · 🟡 · «Không thấy thư mục kho» trông như một dòng chú thích

- **Thiết kế** B4 mục 3 vẽ tình trạng này với dấu «!» và tiêu đề. Trang Cài đặt chưa có mẫu: **nên vẽ thêm**.
- **App** Chữ 12,5 px, nét 400, màu chữ mờ (`rgb(88, 101, 94)` ở Sáng), giống hệt câu mô tả ngay trên nó; năm chủ đề đều vậy (`SettingsPage.svelte:1172`). Đường dẫn cũ vẫn in đậm bên phải như đang dùng được.
- **Đề xuất** Dùng `--color-warning` và dấu «!», chữ 14 px đậm như tên dòng.
- **Phiếu đã dựng** P-E90. Nợ hình P-E90 ghi hàng này là chưa đối chiếu.

### HD-358 · 🟡 · Tương phản cao: «Đang sao lưu» cùng dấu với «Chờ sao lưu», thẻ việc nền mất thanh chạy

- **Thiết kế** B4 mục 1: trạng thái luôn có chữ và hình dạng, không chỉ màu; bảng dùng ↻ và ….
- **App** Bật `forced-colors: active`: hai trạng thái cùng một vòng tròn rỗng, vì chỉ khác màu nền (`SettingsPage.svelte:1256`, `:1273`). Thanh chạy ở thẻ việc nền biến mất, chỉ còn khoảng trống. Chữ vẫn đủ nên để 🟡. «Sao lưu lỗi» là ô vuông, «Đã sao lưu» là chấm đặc, vẫn phân biệt được.
- **Đề xuất** Đang chạy dùng dấu khác hình, thanh chạy dùng `Highlight`. Nên vào P-F42, cạnh các hàng 2 đến 2k.
- **Phiếu đã dựng** P-E16, P-E17.

## Đã khớp

- **Hộp nối lại:** chữ của «Thư mục này thuộc một kho khác», «Đã nối lại thư mục kho», «Dựng lại bộ tệp» đúng B4 mục 3. Bị từ chối thì «Chọn thư mục khác…» là nút chính, «Hủy» trả con trỏ về «Chỉ chỗ mới…».
- **Rời trang khi nối lại thành công:** đường dẫn mới hiện đúng ở Thư viện và Cài đặt.
- **Mất thư mục kho, có nơi lưu riêng:** gói vẫn hiện đủ giờ, vẫn phục hồi được, không ghi tạm dừng.
- **Nơi lưu:** theo thư mục kho thì ghi «Thư mục kho»; chọn nơi riêng thì hiện đường dẫn, có «Dùng thư mục kho» và ô «1 mục khác mặc định». Ở nơi đồng bộ, «Sao lưu ngay» hỏi nơi lưu rồi nhớ nơi vừa chọn.
- **Nợ hình:** P-E75 đã xem trên Chromium câu dưới mục Kho, nơi lưu, dòng cùng ổ: đúng Hợp đồng của phiếu, bảng chưa vẽ. P-E90 đã xem hàng ở Cài đặt: lệch ở HD-357. P-E16 đã xem hộp Dựng lại (HD-355) và Tương phản cao (HD-358). Còn Windows.
- **Đã có phiếu, không ghi:** «Dùng thư mục kho» xong con trỏ về `body`, kho đồng bộ không nói lý do (P-F71 hàng 2, 3); con trỏ ở × khi mở hộp báo (P-F42 hàng 6f); công tắc mất nút tròn và nhóm đang mở không rõ ở Tương phản cao (P-F42 hàng 2, 2k); câu nhắc mở Nhập gói ở hộp «Đã nối lại» (chờ P-E28); chữ gợi ý ô tìm bị cụt (HD-110, P-F33).

## Mục cũ của màn này

Không mục nào đã sửa. P-F35 đã gộp vào P-F42 Phần 2, trạng thái sẵn sàng, chưa ai nhận.

- **Còn, đã chạy lại:**
  - HD-112: thu gọn thẻ của lượt sẽ lỗi, sáu giây sau vẫn ghi «Đang sao lưu».
  - HD-113: thẻ vẫn ghi «phạm vi này».
  - HD-114: kho chỉ đọc không có dải, 0 trên 32 nút mờ.
  - HD-115: đóng hộp lỗi thì 0 thẻ, 0 dòng, thanh dưới ghi «Mọi thay đổi đã lưu».
  - HD-116: đang đọc thì «Nơi lưu gói» ở y 388, đọc xong ở y 1661. Câu mở đầu nay có `aria-busy`, khối Sao lưu thì chưa.
  - HD-117: 26 dòng, «Phục hồi» ở y 1882.
  - HD-118: 1.100 px, cột lệch 45 và 83 px như cũ.
  - HD-119: «Sao lưu ngay» xong con trỏ ở `body`. Ba chỗ còn lại chưa thử lại.
  - HD-120, phần TL nhận: cột trái vẫn ghi «Sao lưu, nhập, xuất, hoạt động».
  - HD-121, phần chữ: thanh dưới chưa ghi giờ, công tắc chưa có «Bật», «Tắt».
