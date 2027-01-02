# Đối chiếu giao diện · Wiki: tạo và soạn hồ sơ (lượt ba) · 02/01/2027 04:11 (UTC+07:00)

- **Main** ee4e0461a8b6f998887288604a5d6a637adbd7e2
- **Chuẩn dùng** theo bản sao: A15 mục 1 đến 3, A23 mục 3, 5, A11 mục 3. Lượt này không đọc canvas gốc.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Từ 31/12 19:11, mã của màn chỉ đổi một dòng (`BodyEditor.svelte`); nhãn nổi, hộp, «Đang tải» dùng chung thì có đổi. Vì vậy trọng tâm là phần lượt trước chưa xem.
  - `#/p/wiki-edit?id=…`: hồ sơ 18 mục, 40 trường; 41 đến 43 dòng ở «+ Trường»; 300 hồ sơ ở hộp chọn; Dùng chung; Lưu trữ; trang trống; đang mở, đọc lỗi, không có hồ sơ.
  - `#/p/wiki-new`: đủ dữ liệu, trùng tên, tạo lỗi, chỉ đọc.
  - 1440 × 900 và 1100 × 900; Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối; Tương phản cao giả lập.
  - Đã mở: «Mục Wiki», «+ Trường», ⋯ của mục và mục nhỏ, hộp Thêm hoặc bỏ mục, Nhãn, Chọn hồ sơ. Bàn phím: Tab, mũi tên, End, Enter, Esc, gõ chữ trong menu, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; Telex thật; lõi thật; mục đã có bài (P-E53); ảnh chụp hai hộp Nhãn và Mục ở chủ đề Tối; hai màn mẫu.
- **Tóm tắt** Lệch đáng sửa nhất: gõ tên trường trong «+ Trường» thì chữ có thể bị lưu vào một trường khác (HD-526). 🔴 0 · 🟠 2 · 🟡 2. Tám mục của lượt trước chưa sửa vì P-F54, P-E53 chưa ai nhận.

## Sai lệch

Số dòng của A11, A23 là bản chữ ở `docs/thiet-ke/van-ban/`. Tệp app ở `app/src/lib/features/wiki-edit/` nếu không ghi khác. Mỗi mục thấy ở ít nhất hai lần mở màn.

### HD-525 · 🟠 · Bỏ một mục thì trang nhảy xuống tận cuối

- **Thiết kế** A23 dòng 76 đến 79: «1 mục đã bỏ · … · Hiện lại» nằm ngay chỗ cũ của mục, tác giả vẫn ở nguyên chỗ đang làm.
- **App** Hồ sơ 18 mục, bỏ «Quan hệ» (mục thứ hai): vị trí cuộn từ 0 thành 3.196 px, khung nhìn chỉ còn ba mục cuối. Con trỏ ở «Hiện lại Quan hệ». Bỏ thêm một mục nữa thì lại nhảy, từ 500 thành 2.930 px. Chuột và bàn phím như nhau, ở Sáng 1440 và Tối 1100.
- **Nguyên nhân** `ProfileEditor.svelte:305` đưa con trỏ tới dòng «mục đã bỏ» ở cuối trang, trình duyệt cuộn theo.
- **Hại** Hồ sơ mới thường bỏ vài mục liền nhau để gọn trang; mỗi lần bỏ là phải cuộn về. Chỉ «Hoàn tác» mới đưa về chỗ cũ.
- **Cách thấy lại** Hồ sơ dài hơn một màn, ⋯ của một mục ở đầu trang › Bỏ mục.
- **Đề xuất** Con trỏ sang tiêu đề mục kế tiếp, không cuộn; thông báo đã có Hoàn tác. Dòng gộp ở cuối trang giữ nguyên, vì P-E31 đã ghi là chỗ lệch. Chưa có phiếu; nên vào P-F54 Phần 2, cạnh hàng 20.
- **Phiếu đã dựng** P-E31.

### HD-526 · 🟠 · «+ Trường» dài không có ô lọc; gõ tên thì chọn nhầm và lưu nhầm trường

- **Thiết kế** A11 dòng 82: menu trên 7 lựa chọn có ô lọc ở đầu.
- **App** Truyện có 40 trường tự đặt: 43 dòng, thấy 12. «Tạo trường mới…» ở y 1.784 trong cửa sổ cao 900, phải cuộn hết danh sách mới tới.
  - Gõ chữ thì nhảy theo từng chữ cái, còn **dấu cách chọn luôn** dòng đang đứng (`ui/overlay/MenuList.svelte:78`).
  - Gõ «nhom 12»: thêm trường «Nhom 1», ô của nó nhận chữ «12».
  - Gõ «ten cung com» để tìm «Tên cúng cơm» rồi Tab: kho có «Nghề phụ = cung com».
- **Hại** Chữ nằm ở một trường không định thêm, lưu luôn, không báo.
- **Cách thấy lại** «+ Trường» khi Truyện có từ hai trường tự đặt tên nhiều chữ, gõ tên có dấu cách. Gõ bằng phím thường; chưa thử bộ gõ Telex.
- **Đề xuất** Dùng menu có ô lọc mà P-K42 hàng 7 sẽ dựng cho «Thêm tag…» (HD-518); gõ tên chưa có thì dòng cuối là «Tạo trường «…»». Nên thêm «+ Trường» vào hàng đó. Nếu sửa ở `MenuList`: vừa gõ chữ xong thì dấu cách là chữ, không phải lệnh chọn.
- **Phiếu đã dựng** P-E31.

### HD-527 · 🟡 · Đang mở, đọc lỗi, không có hồ sơ: không có nút về, chữ dính góc trang

- **Thiết kế** Không bảng nào vẽ ca này cho trang soạn. Trang đọc hồ sơ là chuẩn gần nhất.

| | Trang đọc | Trang soạn |
|---|---|---|
| Nút về | «Quay lại» ở cả ba tình huống | không có |
| Thẻ lỗi | x 192, y 141 | x 160, y 85: chạm mép thanh điều hướng và mép trên |
| Không có hồ sơ | có câu «Hồ sơ có thể đã bị xóa hoặc địa chỉ không đúng.» | chỉ «Không tìm thấy hồ sơ này.» |

- **Hại** Kho bận hay hồ sơ vừa bị xóa thì phải đi vòng qua «Thư viện».
- **Cách thấy lại** `?id=` không có thật; hoặc lệnh đọc hồ sơ trả `db.busy`.
- **Đề xuất** Giữ hàng nút về và lề của trang ở cả ba tình huống (`WikiEditView.svelte:80`). Nên vào P-F54 hàng 22, hàng đó đã sửa màn đọc lỗi.
- **Phiếu đã dựng** P-E31.

### HD-528 · 🟡 · Bỏ mục bằng bàn phím: nhãn nổi kẹt ở góc cửa sổ

- **Thiết kế** P-F88 hàng 18: nhãn nổi chỉ hiện khi nút đang được rê hoặc nhận focus.
- **App** ⋯ › «Bỏ mục» bằng phím: nút ⋯ mất, còn nhãn «Lệnh của mục Tổng quan» nhảy lên x 8, y 8, đè thanh tiêu đề. Sau 6 giây vẫn còn; bấm phím, bấm chuột hay cuộn mới mất. Trình duyệt ghi lỗi `state_unsafe_mutation`. Lỗi có ở cả ba mục lớn và một mục nhỏ đã thử; nhãn kẹt lại ở hồ sơ ngắn («Tổng quan», «Tình trạng»), còn hồ sơ 18 mục thì cú cuộn của HD-525 đã cất nhãn.
- **Nguyên nhân** Gỡ nút đang có focus thì sự kiện `blur` tới giữa lượt vẽ, `hide` (`ui/overlay/icon-tip.svelte.ts:24`) đổi trạng thái lúc đó và bị Svelte chặn.
- **Hại** Chữ lạ đứng một mình ở góc; nút nào dùng `iconTip` mà tự biến mất sau khi bấm cũng có thể gặp (chưa thử nơi khác).
- **Cách thấy lại** Hồ sơ ngắn, Tab tới ⋯ của «Tổng quan», Enter, End, Enter.
- **Đề xuất** Dời việc cất nhãn ra sau lượt vẽ, và cất nhãn khi nút không còn trong trang. Chưa có phiếu.
- **Phiếu đã dựng** P-F88.

## Đã khớp

- **18 mục, 40 trường:** không cuộn ngang; thanh dính giữ tên, cách soạn, «Mục Wiki». «Đi tới: …» cuộn đúng mục, con trỏ vào tiêu đề. Hộp Thêm hoặc bỏ mục gọn trong 480 × 489 px, đóng thì về «Mục Wiki».
- **300 hồ sơ ở hộp chọn:** mở trong 117 ms, ô tìm đứng yên trên danh sách cuộn, gõ «299» ra đúng một, Enter chọn rồi về «+ Hồ sơ», đúng A23 dòng «300 hồ sơ».
- **Trang tạo:** con trỏ ở ô tên; Tab đi qua bảy nhãn; trùng tên có dải báo với hai nút; tạo lỗi thì giữ chữ, có Thử lại; tạo xong con trỏ ở tên hồ sơ. Chỉ đọc có dải báo.
- **Màu chữ:** tiêu đề mục, nhãn trường, loại, «+ Loại», «+ thêm» từ 5,02 : 1 ở năm chủ đề. Viền ô nhập 1,29 đến 1,60 : 1 đã có ở P-F42.
- **Tương phản cao:** thẻ, ô, cách soạn đang chọn và nút ⋯ đều có đường bao.
- **Nợ hình P-E31** xem thêm trên Chromium: 18 mục, hộp chọn 300 hồ sơ, năm chủ đề. Lệch ở bốn mục trên; chưa xem WebView2.
- **Đã có phiếu, không ghi:** hồ sơ Dùng chung không có dải «Đang dùng ở…» (P-F54 hàng 14); tạo xong đứng ở trang đọc trống (hàng 16); thiếu «Thêm bộ gợi ý» (hàng 25); không có «Thêm làm bí danh» (P-B66 đã chốt bỏ).

## Mục cũ của màn này

- **Đo lại, còn:** HD-383 (ô 329 px, chữ cần 755 px), HD-384 (con trỏ về `body`), HD-385 (hộp chọn không hiện loại), HD-387 (con trỏ ở tiêu đề), HD-388 (màn đọc lỗi), HD-389, HD-390. Chờ P-F54; HD-387 chờ P-E53.
- **HD-386** còn, chờ đợt 6.
- **Không đo lại:** HD-157, HD-158, phần bài của HD-163 (P-E53); HD-159, HD-160, phần trường ẩn của HD-162 (đợt 6).
- **Danh mục soát vẫn cần sửa:** `ra_soat.toml` còn ghi màn này là mẫu; `#/p/wiki-edit` nay phải có `?id=`.
