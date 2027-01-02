# Đối chiếu giao diện · Cài đặt chung · 01/01/2027 21:11 (UTC+07:00)

- **Main** 342640750113227330ff74c3c0bd586d5166ad58
- **Chuẩn dùng** theo bản sao: A22 mục 2, 6, 7; khối Cài đặt của A0; F9 mục 1; P10b cho nguyên tắc chung. Canvas gốc nay là `1798811808-2416`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, bộ dữ liệu mẫu. Lượt ba của màn này. Trọng tâm là phần mới từ lượt 31/12: nhóm Soạn thảo (P-E57, P-E68), Trợ giúp và trang Thư viện chức năng (P-F70).
  - 1440 × 900 và 1100 × 900, Sáng và Tối, cho bốn nhóm Giao diện, Soạn thảo, Phím tắt, Trợ giúp; thêm 1100 × 700, 1100 × 600. Tương phản cao mô phỏng bằng `forced-colors`.
  - Soạn thảo: ba phông, cỡ Vừa và Rất lớn, tải lại trang, ô độ dài với bảy giá trị, ghi thiết lập lỗi, kho chỉ đọc, Tab hết nhóm.
  - Trợ giúp: sáu nút mở trang, hai nút sao chép, hộp «Bắt đầu với Lilikan», danh sách giấy phép; ô tìm của Cài đặt với 23 câu.
  - Thư viện chức năng: 16 câu tìm, đổi Truyện, mở bốn mục rồi quay lại, «Bật…»; kho rỗng, đang đọc, đọc lỗi.
- **Cách dựng tình huống** `?vault=read-only`, `?sample=empty`, `?sample=error` và móc `lilikanSample` của bộ mẫu, không phải lõi thật.
- **Chưa xem** Windows/WebView2; ba chủ đề Giấy ấm, Ngà, Đồng cỏ cho phần mới; vùng viết ở bốn cỡ chữ; Trợ giúp khi kho chưa mở được; bên trong nhóm Dữ liệu (mục soát riêng).
- **Tóm tắt** Lệch đáng sửa nhất: ra khỏi Trợ giúp hay Thư viện chức năng rồi quay lại thì mất chỗ đang đứng, mất cả chữ đang tìm và Truyện đang chọn. 🔴 0 · 🟠 2 · 🟡 5.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/settings-general/` nếu không ghi khác. «HTML» là `docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-498 · 🟠 · Quay lại từ Thư viện chức năng, hay từ mục đã mở ở đó, thì mất chỗ

- **Thiết kế** A22 mục 7, dòng «Xem tất cả chức năng»: «Quay lại về nút». Mục 4, ô Focus: «Quay lại hoặc Esc trả về chỗ mở».
- **App** `App.svelte:2177` đặt focus vào cả khung trang sau mỗi lần đổi trang.
  - Trợ giúp, 1100 × 700, đang cuộn ở 523 px, bấm «Xem công cụ» rồi «Quay lại»: trang về 0 px, focus ở khung, phải Tab 15 lần mới tới lại nút đó. Esc ở Thư viện chức năng không làm gì.
  - Thư viện chức năng (dài 2.653 px), đang ở 1.789 px, mở «Tiến độ và lần đăng» rồi lùi: về 0 px. «Nhập gói» (bấm «Hủy»), «Lưu trữ», «Bật…» cũng vậy.
  - Gõ «tiến độ», chọn Truyện «Bến Gió lúc triều lên», mở mục rồi lùi: ô tìm trống, Truyện về «Mùa gió chướng».
- **Tác giả gặp** đang dò xem app có gì, mở thử từng mục: lần nào cũng phải tìm lại từ đầu, và có thể không nhận ra Truyện đã đổi, nên «Đang tắt» là của Truyện khác.
- **Đề xuất** Trở lại thì về đúng nút đã bấm và đúng chỗ cuộn. Giữ chữ tìm và Truyện trong địa chỉ của trang; màn đã đọc `?story=` nhưng chưa ghi lại khi đổi. Esc như «Quay lại» khi ô tìm trống. Nên vào P-F33, cạnh hàng 6 và 10.
- **Phiếu đã dựng** P-F70. P-F33 hàng 10 mới kể Xuất Markdown, Nhập gói; P-F62 hàng 13 mới kể Bộ công cụ.

### HD-499 · 🟠 · Thư viện chức năng: đang đọc hay đọc lỗi thì nói «Cần có một Truyện»

- **Thiết kế** A1.1 mục 6: đang tải và lỗi có cách hiện riêng, không dùng câu của trạng thái rỗng. F9 chưa vẽ hai trạng thái này.
- **App** `FeatureLibrary.svelte:56` coi «chưa biết Truyện nào» là «không có Truyện».
  - Thư viện mẫu có 25 Truyện. Giữ lượt đọc danh sách, hoặc cho đọc lỗi: năm mục ghi «Cần có một Truyện», nút mờ. Lúc đang đọc không có dấu chờ, không `aria-busy`.
  - Đọc lỗi: hộp «Kho đang bận. Thử lại sau giây lát.» có mép dưới ở 209 px, đúng mép trên của nút «Quay lại», tức cách 0 px.
  - Bấm «Thử lại» mà vẫn lỗi: focus về `body`.
- **Đề xuất** Đang đọc thì nút mờ, không kèm câu «Cần có một Truyện»; đọc lỗi thì ghi «Chưa đọc được danh sách Truyện». Đặt hộp lỗi dưới tiêu đề, cách 16 px; thử lại xong focus ở «Thử lại» hoặc ở tiêu đề.
- **Phiếu đã dựng** P-F70. Chưa thấy phiếu nào nhận; P-F94 hàng 28, 30 mới lo phần tìm của trang này.

### HD-500 · 🟡 · Bộ công cụ thiếu liên kết «Xem tất cả chức năng»

- **Thiết kế** HTML dòng 443, cuối danh sách công cụ: «Mỗi chức năng ở đâu, mức nào: Xem tất cả chức năng». F9 mục 1 cũng kể đây là một trong ba lối vào.
- **App** Bộ công cụ của «Mùa gió chướng» không có liên kết này, cũng không chỗ nào nhắc Thư viện chức năng. P-B84 bỏ nó vì lúc đó «F9 chưa có»; nay trang đã chạy.
- **Đề xuất** Thêm dòng đó ở cuối danh sách, mở Thư viện chức năng với đúng Truyện đang xem; quay lại thì về liên kết. Nên vào P-F62.
- **Phiếu đã dựng** P-B84, P-F70.

### HD-501 · 🟡 · Khối «Tab và khung soạn thảo» có ở hai nhóm, mỗi nơi một dòng

- **Thiết kế** `A0-Trang-tong.dc.html` dòng 4601 đến 4606: một khối duy nhất, trong nhóm Giao diện, có cả «Khoảng cách giữa các khung» và «Khôi phục tab khi mở lại».
- **App** Giao diện có khối này với dòng Khoảng cách (`AppearanceGroup.svelte:158`); Soạn thảo có khối cùng tên với dòng Khôi phục tab (`WriteGroup.svelte:19`). P-E68 ghi đặt ở Soạn thảo «theo A0», nhưng A0 không đặt ở đó.
- **Tác giả gặp** thấy khối ở một nhóm thì tưởng đã xem hết; tìm «khung» cũng chỉ ra dòng Khoảng cách.
- **Đề xuất** Gộp về một nơi. Để cả hai ở Soạn thảo cũng hợp lý vì đều là chuyện của trang viết; khi đó nên sửa A0. TL chọn. Nên vào P-F33.
- **Phiếu đã dựng** P-F10, P-E68.

### HD-502 · 🟡 · Câu hướng dẫn ở Trợ giúp dài quá một dòng đọc

- **Thiết kế** HTML dòng 143: mô tả của dòng rộng tối đa 540 px, chữ 12,5 px.
- **App** `SettingRow.svelte:62`, `:81` không giới hạn bề rộng. Ở 1440 px, sáu câu hỏi thường gặp rộng 766 đến 825 px; dòng đầu của «Sao lưu ở đâu» có 128 ký tự, chữ 12,5 px màu mờ. Các dòng khác ít thấy vì mô tả chỉ một câu ngắn.
- **Đề xuất** Mô tả rộng tối đa 540 px như A22. Sáu câu hỏi dài hai, ba câu: dùng chữ 14 px và khoảng 620 px; A22 chưa vẽ khối này, nên vẽ thêm. Nên vào P-F33 hàng 8.
- **Phiếu đã dựng** P-F70 (cờ `prose`).

### HD-503 · 🟡 · «Đã sao chép.» hiện xa nút và đẩy cả trang xuống

- **Thiết kế** A22 chưa vẽ dòng phiên bản. Ngay trong trang, nút «Sao chép phiên bản» ở mục «Báo lỗi» hiện kết quả ngay dưới nút.
- **App** `VersionLine.svelte:60`: câu báo nằm dưới đường kẻ của dòng, ở x 476, trong khi nút ở x 1.327. Nó đẩy mọi khối bên dưới xuống 22 px (277 thành 299) và còn nguyên sau 6 giây.
- **Đề xuất** Đặt câu báo cạnh hoặc dưới nút, chừa sẵn chỗ, như mục «Báo lỗi». Nên vào P-F33.
- **Phiếu đã dựng** P-F70 Phần 2.

### HD-504 · 🟡 · Nhóm Soạn thảo: ô độ dài viết số một kiểu, báo lỗi một kiểu

- **Thiết kế** A0 dòng 4654: giá trị hiện «2.000 tiếng», nằm trên một hàng với tên. Chỗ dùng ô nhập thay nút bước là P-E57 đã chốt, không bàn lại.
- **App** `app/src/lib/features/settings-writing/LiveWritingSettings.svelte:160`:
  - Ô ghi «2000»; gõ «3.000» thì thành «3000»; câu lỗi lại ghi «từ 100 đến 50.000».
  - Nhãn «Số tiếng» nằm trên ô nên dòng cao 77 px, các dòng khác 63 px. Trình đọc màn hình chỉ nghe «Số tiếng», không nghe «Độ dài Chương dự kiến».
  - Câu dẫn dưới tiêu đề cách 4 px (`:177`), ba nhóm kia 8 px.
- **Đề xuất** Ô hiện «2.000», chữ «tiếng» đứng sau ô; tên cho trình đọc màn hình là «Độ dài Chương dự kiến, số tiếng»; câu dẫn cách 8 px. Nên vào P-F94 cùng hàng 1, 1c.
- **Phiếu đã dựng** P-E57.

## Đã khớp

- **Phông, cỡ chữ:** đổi thì hai dòng chữ mẫu đổi ngay; Vừa 18,5/32 px, Rất lớn 26/45 px, dấu chồng không bị cắt; tải lại trang vẫn giữ; con trỏ ở lại ô chọn.
- **Ô độ dài:** 99, 50.001, để trống, chữ thì báo tại ô và không lưu; 100, «3.000», 1.500 thì nhận.
- **Ghi thiết lập lỗi:** cỡ chữ về «Vừa», có câu báo và «Thử lại».
- **Kho chỉ đọc:** mọi điều khiển của nhóm Soạn thảo không nhận Tab; Trợ giúp vẫn dùng được.
- **Trợ giúp:** sáu nút mở đúng trang; hai nút sao chép chép đúng dòng phiên bản; hộp «Bắt đầu với Lilikan» đóng bằng Esc thì về nút; danh sách giấy phép nay 373 mục.
- **Thư viện chức năng:** 24 mục, tìm không dấu được, đổi Truyện được, «Bật…» mở đúng dòng ở Bộ công cụ; không cuộn ngang ở 1100 px.
- **Tìm trong Cài đặt:** «phông», «cỡ», «chính tả», «ngoặc», «độ dài», «khôi phục» ra đúng dòng và đưa con trỏ vào điều khiển.
- **Nợ hình:** P-E57, P-E68 đã xem nhóm Soạn thảo ở Sáng, Tối, 1.100 và 1.440 px: khớp Hợp đồng của phiếu, trừ HD-501, HD-504; còn ba chủ đề và vùng viết. P-F70 đã xem Trợ giúp và Thư viện chức năng: lệch ở HD-498, 499, 502, 503; còn Bảng lệnh, kho chưa mở, trang gỡ cài.
- **Đã có phiếu, không ghi:** tiêu đề cửa sổ «Lilikan» ở Thư viện chức năng (P-F33 hàng 11); công tắc khóa trông như thường, công tắc mất nút tròn ở Tương phản cao, ô nhập viền mờ, danh sách Truyện rộng 736 px (P-F42); thứ tự hai dòng ngoặc, «phông» và «cỡ chữ» không có trong Thư viện chức năng (P-F94); thiếu «Tập trung» (P-F88 hàng 19).
- **Đã chốt khác thiết kế, không ghi:** không có số lần dùng, bộ lọc, kỳ đếm ở Thư viện chức năng; thêm khối Phiên bản, Câu hỏi thường gặp (P-F70); có chữ mẫu, cỡ chữ là danh sách bốn nấc, chưa hiện Bộ danh sách và vai trò (P-E57).

## Mục cũ của màn này

- **Còn, P-F33 chưa làm** (nay `san_sang`):
  - HD-102: «sao lưu» chỉ ra «Sao lưu ở đâu» của Trợ giúp, chưa ra việc nào của nhóm Dữ liệu; «tối», «số tiếng», «segoe» không ra gì.
  - HD-103: sau Ctrl+, gõ chữ thì ô tìm vẫn trống; Enter và ↓ trong ô tìm không làm gì.
  - HD-104: danh sách vẫn 11 lệnh. HD-107: đổi sang Ngà không có dấu, ↺ hay thông báo. HD-108: Esc vẫn ở Cài đặt.
  - HD-105: kiểu của nút đoạn chưa đổi từ lượt trước, nên không đo lại.
  - HD-109: 1100 × 600, nhóm Trợ giúp: «Trở lại» ở y 1.372; cuộn hết trang thì tiêu đề «Cài đặt» ở y −756. Nặng hơn trước vì Trợ giúp nay dài 1.380 px.
  - HD-110: tên dòng, câu dẫn, ô tìm vẫn 16 px; lề phải 16 px; chữ gợi ý vẫn cụt «Tìm cài đặt, ví dụ “phím».
  - HD-352: còn cả hai câu. Nhóm Soạn thảo mới cũng ghi «Đổi có hiệu lực ngay» khi kho chỉ đọc; P-F33 hàng 13 mới kể nhóm Giao diện, nên thêm nhóm này.
- **Còn, chờ P-F42** (đã có nhánh `lam/`): HD-350, cột trái ở Tương phản cao vẫn không cho biết đang ở nhóm nào.
- **Còn, chờ P-F88** (đã có nhánh `lam/`): HD-351, hộp giấy phép vẫn không có ô lọc, cột trống 48 px vẫn còn.
- **Đã sửa từ trước** HD-106. **Bỏ** HD-111.
