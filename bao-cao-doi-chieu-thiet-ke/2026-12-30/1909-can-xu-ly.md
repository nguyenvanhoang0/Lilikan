# Đối chiếu giao diện · Cần xử lý · 30/12/2026 19:09 (UTC+07:00)

- **Main** abf3a6c89d45282f0cec11d0d84ac82eb700bfc0
- **Chuẩn dùng** theo bản sao: A26 mục 1, 3, 4, 6, 7; A20 mục 3; A1.1 mục 6. Canvas gốc không đọc được ở phiên này: công cụ đòi hỏi người dùng trước, mà lượt này không có người ngồi máy. Canvas ở bản `1798632243-36ae`, mới hơn bản sao (`1798614438-7b78`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Màn thật `#/p/review-queue?story=…`: 11 việc đủ loại ở 1.440 px Sáng và Tối, 1.100 px và 840 px Sáng; 24 và 60 việc; tên dài; hết việc; lọc không khớp; một phần và toàn bộ công cụ tắt; kho chỉ đọc; đang tải; lỗi đọc; năm mã lỗi ghi; Truyện ở Lưu trữ; việc «Nguồn đã đổi».
  - Màn mẫu `#/p/review-queue-sample`: tám tình huống, phần hướng dẫn dưới hàng, hộp Gắn lại ở 1.440 px Sáng và 1.100 px Tối, `?case=para_changed`. Màn mẫu `#/p/review-source`.
  - Menu ⋯, hai ô lọc, Bỏ qua, Đánh dấu xong, Mở lại, Hoàn tác; Mở Quyển rồi Lùi.
  - Phím: Enter, ↓, Tab, Esc, chỗ focus về. Tương phản chữ ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Danh sách việc, công cụ tắt và lỗi ở màn thật là dữ liệu tôi đặt vào bộ lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; Tương phản cao; số việc ở thanh trạng thái Soạn thảo; hộp và lỗi ở chủ đề Tối (trừ hộp Gắn lại và một lỗi ghi).
- **Tóm tắt** Lệch đáng sửa nhất: ghi lỗi khi đã cuộn xuống thì câu báo nằm ngoài khung nhìn, còn focus đã sang việc khác. 🔴 0 · 🟠 2 · 🟡 4.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/review-queue/`. «HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`; «A26», «A1.1» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`. Phiếu đã dựng: P-B81 (màn mẫu), P-E10 (kho thật). Phiếu tiếp theo: P-F18 (#1387), P-G37 (#1476), P-F67.

### HD-241 · 🟠 · Ghi lỗi: câu báo ngoài khung nhìn, focus đã sang việc khác

- **Thiết kế** A1.1 dòng 171: kho bận thì báo và cho thử lại **tại chỗ**. A26 chưa vẽ riêng ca ghi lỗi.
- **App**
  - Câu «Không thể cập nhật việc này. Hãy thử lại.» là một dải ở đầu trang (`QueuePanel.svelte:98`), không có nút thử lại, không nêu tên việc. Danh sách 24 việc, bỏ qua việc thứ 19 hoặc 21: dải nằm ở y = −506, tức hơn 500 px phía trên khung nhìn. Tác giả chỉ thấy hàng biến mất rồi hiện lại.
  - Focus chuyển sang việc kế ngay lúc gửi (`LiveQueue.svelte:140`) và không quay lại khi lỗi. Bỏ qua «Bản dịch cần rà soát» gặp `db.busy`: focus ở nút «Mở Quyển» của việc dưới, bấm Enter tiếp thì rời màn sang trang Quyển.
  - Truyện đã vào Lưu trữ: cả danh sách biến mất, focus về `body`, không về nút «Về Thư viện».
- **Cách thấy lại** Đặt lỗi `db.busy` cho `libReviewResolve` với 24 việc, cuộn xuống, ⋯ › Bỏ qua.
- **Đề xuất** Báo lỗi ghi ở thông báo nổi như lúc thành công, kèm tên việc và «Thử lại»; focus về hàng vừa lỗi. `conflict.stale` đang làm đúng phần focus. Nên thêm một ca vào P-F67.

### HD-242 · 🟠 · A26 bản 30/12 vẽ ba phần mà chưa phiếu nào nói lấy dữ liệu từ đâu

- **Thiết kế** HTML dòng 601, 602 và 819 đến 827: ô «Tìm việc»; ở trang đọc có hai điều đang lệch đặt cạnh nhau («Timeline ghi · Rời bến lúc 17 giờ», «Chương 12 viết · Rời bến khi trời tối hẳn») và «Câu liên quan» trích từ bản văn. A26 dòng 407 coi hai điều đang lệch là phần chính của trang đọc.
- **App** Chưa có cả ba. P-F67 nhận «hình theo A26 bản 30/12» nhưng ghi Phần 1 không sửa Rust. P-G37 chỉ thêm Chương, Quyển, tên bản ghi và mã lý do. `lib_review_list` không có ô chữ để tìm, và trả từng lô tối đa 200 việc theo ngày: tìm hoặc nhóm theo Chương ở phía màn thì sai khi Truyện có hơn 200 việc, trừ khi đọc hết.
- **Hại** Người nhận P-F67 sẽ phải dừng lại hỏi, hoặc dựng trang đọc trống hai phần chính.
- **Đề xuất** TL chọn: thêm vào P-G37 (đang làm, bản nháp), hoặc ghi rõ ở P-F67 là để ngoài. Nên sửa thiết kế một chỗ: A26 vẽ «Đoạn gần giống nhất» ở việc Gắn lại (HTML dòng 823, 827), trong khi P-F67 để «tự đoán chỗ» ngoài miền.

### HD-243 · 🟡 · Công cụ tắt: không nói công cụ nào, không chỉ chỗ bật lại

- **Thiết kế** A26 dòng 339: «dải ghi rõ chỗ bật lại». A1.1 dòng 173: «một dòng chỉ chỗ bật lại ở Công cụ và kiểm tra».
- **App** Dải chỉ có hai câu và số việc bị ẩn, không tên công cụ, không nút (`QueuePanel.svelte:116`). Khi mọi việc đều bị ẩn, ngay dưới câu «3 việc đang ẩn…» là «Không còn việc nào cần xử lý.»
- **Cách thấy lại** Tắt `wiki.time`, để Truyện chỉ có việc của Wiki × Timeline.
- **Đề xuất** Ghi tên công cụ đang tắt và thêm nút mở Bộ công cụ. Khi chỉ còn việc bị ẩn thì đổi câu trống, ví dụ «Không có việc nào đang hiện.» Chữ dải trong bản thử A26 cũng thiếu chỗ bật lại, nên sửa cùng lúc.

### HD-244 · 🟡 · Đang tải và đọc lỗi thì mất bộ lọc, số việc còn là số cũ

- **Thiết kế** A1.1 dòng 167: đang tải giữ thanh công cụ, có 3 đến 5 hàng chờ và `aria-busy`. HTML dòng 601: khi lỗi, ô tìm và ô lọc vẫn đứng; câu thứ hai là «Danh sách chưa đọc xong; chưa có gì bị đổi.»
- **App**
  - Tải lần đầu: không ô lọc, chỉ «Đang tải…», không `aria-busy`.
  - Đổi bộ lọc: ô lọc còn, nhưng số vẫn là «11 việc» của lần trước trong lúc chờ (`QueuePanel.svelte:146`), không `aria-busy`.
  - Đọc lỗi: mất cả hai ô lọc, nên không đổi lại bộ lọc vừa chọn được, chỉ còn «Thử lại». Câu thứ hai chỉ có khi kho bận (`QueuePanel.svelte:101`), lỗi khác thì không.
- **Đề xuất** Như HD-235: giữ ô lọc, thêm `aria-busy`, câu thứ hai cho mọi lỗi đọc; ẩn số khi đang tải. P-E79 đã nhận việc này cho Timeline, Hành trình viết và Tiến độ, chưa kể `review-queue/`.

### HD-245 · 🟡 · Hết việc thì nút đưa ra khỏi Truyện

- **Thiết kế** HTML dòng 601: «Không còn việc nào cần xử lý.» kèm nút «Xem Quyển và Chương», mở tab đầu của chính Truyện này.
- **App** Nút là «Về Thư viện», sang `#/library` (`QueuePanel.svelte:192`). #1387 đưa màn vào tab của Truyện nhưng vẫn giữ nút này.
- **Đề xuất** Đổi thành «Xem Quyển và Chương». Nút «Về Thư viện» ở dải «Truyện đang ở Lưu trữ» thì đúng, giữ.

### HD-246 · 🟡 · Một thao tác có ba tên, thông báo không nói việc nào

- **Thiết kế** A26 dòng 408 và HTML dòng 834: lệnh «Đóng việc», thông báo «Đã đóng việc.» Bỏ qua một mâu thuẫn thì ghi «Đã bỏ qua: chủ ý của tác giả. Chỉ báo lại khi nguồn đổi.»
- **App** P-E10 đổi lệnh thành «Đánh dấu xong» nhưng thông báo vẫn là «Đã đóng việc.» (`resolve.ts:65`), còn tình trạng là «Đã xong». Việc «Nguồn đã đổi» lại ghi lệnh là «Đóng việc». Bỏ qua thì mọi loại đều chỉ có «Đã bỏ qua việc.»
- **Hại** Ba việc về «Hạnh» giống nhau: bấm xong, thông báo không cho biết vừa đóng việc nào để Hoàn tác.
- **Đề xuất** «Đã xong: <tên việc>.» (câu này đã có ở màn mẫu), «Đã bỏ qua: <tên việc>.» kèm câu khi nào nhắc lại; dùng một tên lệnh. P-F67 ca 7 đã nhận dòng phụ trong menu, chưa kể thông báo.

## Đã khớp

- **Câu chữ tình huống** Chỉ đọc, kho bận, công cụ tắt (hai câu đầu), hết việc, không khớp lọc, «Bỏ lọc»: đúng chữ A26.
- **Tình trạng và lệnh** Đang mở có hai lệnh, Đã xong và Đã bỏ qua có Mở lại, Nguồn đã đổi chỉ có Đóng việc.
- **Ghi và Hoàn tác** Hàng rời danh sách, focus sang việc kế; Hoàn tác thì hàng và focus về đúng chỗ; hết việc thì focus về tiêu đề.
- **Phím** Enter mở ⋯ và chọn lệnh; Esc đóng menu, ô lọc, hộp Gắn lại đều về nút đã mở; «Thử lại» và «Bỏ lọc» không làm mất focus.
- **Hộp Gắn lại (mẫu)** Rộng 760 px ở cả hai cỡ, hai khung cuộn riêng, không chọn sẵn đoạn nào, «Lưu lần gắn» mờ tới khi chọn, câu «Đoạn đã thay đổi, chọn lại vị trí.» và bỏ chọn.
- **Vào Cần xử lý (mẫu)** Phát hiện đã có việc thì nút là «Mở việc».
- **Cỡ cửa sổ** Không cuộn ngang ở 1.440, 1.100 và 840 px; không nút nào dưới 24 px.
- **Tương phản** Từ 4,53 : 1 trở lên ở năm chủ đề, trừ nhãn tình trạng ở Giấy ấm (xem dưới).
- **Nợ hình P-E10 đã xem trên Chromium** Liên kết ở trang Truyện, danh sách thường, hết việc, chỉ đọc, Truyện ở Lưu trữ, 840 px, chủ đề Tối: hiện đúng như phiếu tả. Lỗi và nguồn ẩn: lệch ở HD-241, HD-243, HD-244. Chưa xem trên WebView2.

## Không ghi là lệch

- Danh sách và trang đọc, nhóm gập được, bỏ phân trang, bỏ cột Nguồn và Tình trạng, nút ở trang đọc: P-F67, và TL dặn chưa ghi phần danh sách tới khi P-T25 xong.
- Tiêu đề lớn, đường dẫn, nút «Về …» (tên Truyện dài làm nút rộng 726 px): P-F18, #1387.
- Tiêu đề việc chung chung, ba dòng «Hạnh» giống nhau, cảnh chưa đặt tên hiện tên Truyện, việc không mở được đích, quay lại đúng hàng, lọc theo Quyển, lý do ở lệnh mờ, «Bỏ qua, đây là chủ ý»: P-F67 và P-G37.
- Hồ sơ trùng ghi nguồn «Kiểm tra» trong khi A26 ghi «Wiki» và A1.2 #118 nói không vào Kiểm tra: bảng nguồn của P-E10 đã chốt. TL xem lại khi làm nhóm theo nguồn.
- A1.1 dòng 166 nói trống lần đầu thì không hiện bộ lọc; app và bản thử A26 đều hiện. App hợp lý hơn, vì còn phải xem được việc Đã xong: nên sửa A1.1.
- Nhãn «Chờ rà soát» ở Giấy ấm đạt 4,45 : 1: cùng nền màu ấm với HD-240, và cột này sẽ bỏ theo A26.
- Dải chỉ đọc nền hồng: HD-127, P-F42.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
