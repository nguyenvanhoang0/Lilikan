# Đối chiếu giao diện · Bộ công cụ (lượt ba) · 02/01/2027 22:12 (UTC+07:00)

- **Main** 5c05bedb8857864978034f7b8ae13d0778e9b2bb
- **Chuẩn dùng** theo bản sao: A22 mục 1, 2, 4, 5 (HTML và bản chữ), A10, A26 (phần tắt ghi của Hành trình viết). T2 không đọc lại: là bảng về thanh soạn thảo. Canvas gốc (bản `1798853037-479c`) không đọc được nội dung: máy chủ đòi công cụ `read_shared_artifact`, phiên không có.
- **Vì sao soát lại** từ lượt 01/01 17:08, P-F51 thêm vào hộp xem trước một câu về nhật ký và một liên kết. Ngoài chỗ đó, mã của `toolset/` không đổi.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Màn thật `#/p/toolset?story=…` ở Truyện, Quyển, «Mặc định cho Truyện mới», `&focus=m04_tl`; màn mẫu `toolset-sample` ở Quyển.
  - Ở 1440 × 900 và 1100 × 900: Sáng, Tối. Chỉ ở 1100: hộp xem trước với Ngà, Đồng cỏ, Giấy ấm; Tương phản cao giả lập (`forced-colors`).
  - Hộp xem trước: bật, tắt Hành trình viết ở cả ba phạm vi; tắt Wiki, Timeline; đổi cách viết; thêm và bỏ gói Đăng kỳ. Danh sách Gói. Ô Phạm vi khi Truyện có ba Quyển, một tên dài, một chưa đặt tên.
  - Lối mở từ trang Truyện, từ Thư viện chức năng, từ Hành trình viết khi tính năng tắt (lượt trước chưa xem); liên kết sang Cài đặt rồi quay lại.
  - Kho chỉ đọc; lượt đọc bị giữ khi đổi phạm vi. Bàn phím: Tab trong hộp, Space, Esc, chỗ focus về.
- **Cách dựng tình huống** lượt đọc bị giữ và ba Quyển dùng móc của bộ lệnh mẫu, không phải lõi thật.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; kho thật; Telex ở ô lọc gói; danh sách công cụ của Quyển 2, 3 (chỉ xem ô Phạm vi). Không thử lại lúc đọc lỗi và lúc áp lỗi; nút về từ Bảng lệnh.
- **Tóm tắt** Lệch đáng sửa nhất: đã tắt ghi nhật ký mà hộp «Tắt Hành trình viết» vẫn nói «Nhật ký vẫn được ghi». 🔴 0 · 🟠 2 · 🟡 1. Mười mục cũ: một đã sửa từ lượt trước, chín còn chờ P-F62, P-F33, P-F42.
- **PR đang mở** #2024 (P-F62) sửa đúng màn này. Chỉ đọc diff, không chạy. Mỗi mục dưới đây ghi PR đó đã gồm phần nào.

## Sai lệch

Mục nào cũng thấy ở ít nhất hai lần mở app riêng. Tệp app nằm ở `app/src/lib/features/`.

### HD-593 · 🟠 · Đã tắt ghi nhật ký mà hộp xem trước vẫn nói «Nhật ký vẫn được ghi»

- **Thiết kế** A22 không vẽ câu này; P-F51 Phần 2 ca 4 thêm vào. A26 bản chữ dòng 198: đang tắt ghi thì nói «Ghi hoạt động đang tắt…». A22 dòng 144 cho tác giả tắt ghi ở «Ghi hoạt động trên máy».
- **App** Tắt «Ghi hoạt động trên máy» ở Cài đặt, về Bộ công cụ, tắt Hành trình viết. Hộp vẫn ghi «Nhật ký vẫn được ghi. Tắt ghi ở Cài đặt › Dữ liệu.» Chỉ tắt «Ghi hoạt động ở đây» của riêng Truyện cũng vậy. Cùng lúc đó tab Hành trình viết ghi đúng: «Đang tắt ghi hoạt động cho cả Thư viện.»
- **Hại** Người vừa tắt ghi vì riêng tư đọc thấy máy vẫn ghi.
- **Vì sao** (đọc mã) `toolset/ToolsetPage.svelte:326`: câu hiện mỗi khi có dòng «Tắt Hành trình viết», không hỏi `journal.enabled`.
- **Cách thấy lại** Bật Hành trình viết cho Truyện. Cài đặt › Dữ liệu › Hoạt động trên máy này, tắt công tắc đầu. «Trở lại trang trước», bấm công tắc Hành trình viết.
- **Đề xuất** Đang tắt ghi thì bỏ câu này. PR #2024 bỏ câu ở hộp, nhưng đưa ý đó vào dòng «Hành trình viết» của Cài đặt › Công cụ: «Tắt thì nhật ký vẫn được ghi; tắt ghi ở nhóm Dữ liệu.», cũng là câu cố định. Nên vào P-F62: câu đó chỉ hiện khi đang ghi, hoặc viết sao cho đúng cả hai trường hợp, ví dụ «Công tắc này không đổi việc ghi nhật ký; bật, tắt ghi ở nhóm Dữ liệu.»
- **Phiếu đã dựng** P-F51.

### HD-594 · 🟠 · Liên kết tới chỗ tắt, bật ghi mở nhầm tab «Kho và sao lưu»

- **Thiết kế** A26 bản chữ dòng 193, 199: lối tên «Cài đặt › Dữ liệu › Ghi hoạt động», «Cài đặt › Ghi hoạt động», tức là tới đúng mục đó. A22 dòng 143, 144: mục nằm ở khối «Hoạt động trên máy này».
- **App** Hai chỗ cùng lỗi:
  - Hộp xem trước của Bộ công cụ, «Mở Cài đặt › Dữ liệu».
  - Dải báo ở Hành trình viết, «Bật lại ở Cài đặt › Dữ liệu».
  - Cả hai tới `#/settings/data`, tab đang chọn là «Kho và sao lưu»: thư mục kho, bảng sao lưu, không có chữ nào về nhật ký. Công tắc ở tab thứ hai, «Hoạt động trên máy này».
- **Vì sao** (đọc mã) địa chỉ của Cài đặt chỉ có tên nhóm (`app/src/app/router.ts:170`), không có tab. Nơi gọi: `toolset/PreviewDialog.svelte:95`, `journey/Journal.svelte:389`.
- **Cách thấy lại** Tắt ghi như ở HD-593, mở Hành trình viết của Truyện, bấm nút ở dải báo.
- **Đề xuất** Mở đúng tab và đưa focus vào công tắc. PR #2024 đã thêm cách mở Cài đặt tới đúng một dòng (`setting: "journey"`) nhưng chưa dùng cho nhóm Dữ liệu; PR đó bỏ liên kết ở hộp, còn nút ở Hành trình viết vẫn mở nhầm tab. Chưa có phiếu cho phần này; nên vào P-F62 hoặc P-G93.
- **Phiếu đã dựng** P-F51.

### HD-595 · 🟡 · Liên kết trong hộp xem trước mang màu xanh mặc định của trình duyệt

- **Thiết kế** A22 HTML dòng 18: viền focus 2 px màu `--focus`. Bản sao không vẽ liên kết này; các liên kết khác của app dùng màu nhấn, ví dụ `library/StoryPage.svelte:946`.
- **App** «Mở Cài đặt › Dữ liệu» màu `rgb(0, 0, 238)` ở Sáng, Ngà, Đồng cỏ, Giấy ấm; `rgb(158, 158, 255)` ở Tối. Focus là viền `auto` 1 px của trình duyệt, khác hai nút ngay dưới. Câu đứng trước đã có «ở Cài đặt › Dữ liệu» nên tên đó lặp hai lần trên một dòng.
- **Cách thấy lại** Bật rồi tắt Hành trình viết, xem dòng cuối của hộp; Tab một lần để thấy viền.
- **Đề xuất** Dùng màu nhấn và viền focus chung; gộp thành một câu có liên kết ở trong. PR #2024 bỏ hẳn dòng này: PR đó gộp thì mục này hết.
- **Phiếu đã dựng** P-F51.

## Đã khớp

- **Danh sách:** mười công cụ đúng thứ tự, biểu tượng, tên, câu mô tả; số đang bật đúng ở từng phạm vi đã xem.
- **Ba Quyển trở lên** (lần đầu xem): Phạm vi thành ô chọn có nhãn, đúng quy tắc trên ba mục. Tên 69 ký tự hiện đủ ở 1100 px, Quyển chưa đặt tên ghi «Quyển 2 · chưa đặt tên», không cuộn ngang.
- **Hộp xem trước:** dòng Bật, Tắt, Giữ đúng ở Truyện, Quyển, Truyện mới; Tab đi vòng trong hộp; Esc về đúng công tắc.
- **Rời hộp bằng liên kết:** hộp đóng, chưa áp gì, quay lại thì công tắc vẫn bật.
- **Hành trình viết đang tắt:** nút «Mở Bộ công cụ» mở đúng «Mặc định cho Truyện mới», quay lại về đúng Hành trình viết.
- **Chỉ đọc:** có dải báo dưới đầu trang.
- **Bố cục:** không cuộn ngang ở 1440, 1100 px; tiêu đề 30 px, nút về cao 28 px, ô biểu tượng 30 px như A22.
- **Nợ hình đã xem:** P-F51, phần «câu về nhật ký ở hộp xem trước của Bộ công cụ»: **lệch** (HD-593, 594, 595). Các phần khác của P-F51 không thuộc màn này.

**Thấy nhưng không ghi thành mục:**

- Mở từ Thư viện chức năng bằng «Bật…» của Timeline: nút về ghi «Cột Timeline» dù đưa về Thư viện chức năng; sang Quyển thì hiện dải «Gắn cảnh cần Timeline ở mức Nâng cao…». Từ Hành trình viết thì ghi «Thư viện». Cùng loại HD-480 và P-F62 hàng 10, 12e; PR #2024 đã sửa cả nhãn lẫn dải.
- Tương phản cao: công tắc bật, tắt giống nhau (HD-125), hộp mất dấu × (HD-291). P-F42 nhận cả hai.

## Mục cũ của màn này

| Mục | Nay | Ghi chú |
|---|---|---|
| HD-266 | còn, chờ P-F62 hàng 14 | không thử lại lúc đọc lỗi; mã chưa đổi |
| HD-267 | còn, chờ P-F62 hàng 13 | thấy lại: quay lại thì focus ở khung trang; Esc đứng yên |
| HD-268 | còn, chờ P-F33 | thấy lại: tiêu đề cửa sổ «Lilikan» |
| HD-269 | còn, chờ P-F62 hàng 15 | thấy lại: «1 mục đổi riêng», hai nhãn «Khác Truyện» |
| HD-270 | còn, chờ P-F42 | thấy lại: ô Gói khóa vẫn viền đậm hơn ô Cách viết khóa |
| HD-271 | đã sửa từ lượt trước | |
| HD-272 | còn, chờ P-F62 hàng 16 | thấy lại: một Quyển thì không có chữ «Phạm vi» |
| HD-479 | còn, chờ P-F62 hàng 14 | thấy lại: giữ lượt đọc thì vẫn mười hàng cũ, không `aria-busy` |
| HD-480 | còn, chờ P-F62 hàng 10 | thêm hai lối mở sai nhãn, xem ở trên; không thử lại từ Bảng lệnh |
| HD-481 | còn, chờ P-F62 hàng 16b | không thử lại; mã chưa đổi |
