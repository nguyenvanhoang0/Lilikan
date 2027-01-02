# Đối chiếu giao diện · Trang Truyện (lượt bốn) · 02/01/2027 16:11 (UTC+07:00)

- **Main** 7f88a85589725b41f311cf10fec112dae3dbcf01
- **Chuẩn dùng** theo bản sao: A22 mục 3, 4; A0 hộp «Cài đặt của Truyện»; A26 mục 1; A21 mục 2, 5; B2. Phiên này không đọc được nội dung canvas gốc (cần chủ dự án bấm đồng ý); canvas đang ở bản `1798853037-479c`, đã đổi từ lượt 01/01 11:11, nên bảng có thể đã khác.
- **Vì sao soát lại** từ lượt trước, màn có thêm P-G69 (⋯ của Truyện, hộp «Cài đặt của Truyện») và P-E79 (giữ bản lần trước trong lúc đọc lại).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu do phiên tự đặt (2 Quyển gồm 6 và 25 Chương, trong đó có 1 ngoại truyện; 3 Chương ngoài Quyển):
  - Cỡ: 1440 × 900, 1100 × 900; thêm hộp ở 1440 × 520.
  - Chủ đề: Sáng, Tối; hộp mới thêm ở Ngà, Đồng cỏ, Giấy ấm, Tương phản cao (giả lập).
  - Tình huống: đủ dữ liệu, Truyện trống, một Chương, tên và mô tả dài, đang tải, lỗi đọc, lỗi đọc lại, kho bị khóa, chỉ đọc.
  - Đã mở: ⋯ của Truyện; hộp «Cài đặt của Truyện» ở lúc đang đọc, đọc lỗi, số sai, ghi lỗi, đổi số, Hoàn tác; ba tab; hộp Gom tới bước 2; ⋯ của Chương.
  - Bàn phím: đi hết hộp mới bằng Tab, mũi tên, Enter, Esc; chỗ focus sau khi đóng, sau Hoàn tác, sau «Thử lại».
- **Chưa xem** Windows/WebView2, lõi thật, bìa có ảnh thật, kéo thả, bộ gõ thật; kiểu Lưới chỉ chụp, chưa đo. Tab Cần xử lý chỉ thử lúc không có việc.
- **Tóm tắt** Lệch đáng sửa nhất: đang ở tab Tiến độ mà đổi số của Chương đầu tiên thì tab vẫn ghi số cũ. 🔴 0 · 🟠 2 · 🟡 2.

## Sai lệch

### HD-571 · 🟠 · Đổi số Chương đầu tiên khi đang ở tab Tiến độ: tab vẫn ghi số cũ

- **Thiết kế** A22 mục 4 (bản chữ dòng 291): «Mọi lối vào đọc cùng một cấu hình hiệu lực và cập nhật cùng lúc khi cấu hình đã lưu.» Mục tiêu của P-G69 kể rõ Tiến độ trong các nơi phải ghi Chương 41.
- **App** Đổi 1 thành 41: thông báo ghi «Truyện nay bắt đầu từ Chương 41.», còn bảng ngay phía trên vẫn là «Chương 1 · Tên 1», «Chương 2 · Tên 2». Chờ thêm 4,3 giây vẫn vậy; đổi tiếp sang 51 rồi Hoàn tác cũng không đổi. Sang tab khác rồi quay lại thì đúng. `StoryPage.svelte:213–217` chỉ dựng lại tab khi `hasPendingSaves()` là sai, mà `StoryProgress.svelte:281` đăng ký hàm chờ suốt lúc màn đang mở, nên điều kiện đó không bao giờ đạt ở tab này, dù không có chữ nào chưa lưu.
- **Cách thấy lại** Trang Truyện, tab «Tiến độ», ⋯, «Cài đặt của Truyện…», gõ 41, Enter. Thử năm lần, cả bằng chuột, kết quả như nhau.
- **Đề xuất** Để tab Tiến độ đọc lại danh sách khi số đổi, không dựng lại cả màn. Hoặc chỉ giữ màn cũ khi thật sự còn chữ chưa lưu, và đọc lại ngay khi lưu xong. Thêm một ca đổi số khi đang ở từng tab; `story-settings.spec.js` chưa có. Nên vào P-C50 hàng 12.
- **Phiếu đã dựng** P-G69.

### HD-572 · 🟠 · Kho chỉ đọc: không mở được «Cài đặt của Truyện» để xem, không nêu lý do

- **Thiết kế** A22 mục 4 (bản chữ dòng 312), hàng «Kho chỉ đọc, kho khóa»: có dải cảnh báo, công tắc và nút sửa mờ đi; nội dung vẫn xem được.
- **App** ⋯ mở được, nhưng mục duy nhất trong đó mờ (`StoryPage.svelte:598`). Bấm hay Enter không có gì xảy ra, không có chú giải hay mô tả cho trình đọc màn hình.
- **Cách thấy lại** `?vault=read-only`, trang Truyện, ⋯.
- **Đề xuất** Cho mở hộp; trong hộp có dải báo, hai nút kiểu ngoặc, ô số và «Đổi số» khóa lại. P-E82 nay chỉ ghi «mục ghi mờ kèm lý do»: nên sửa câu đó cho riêng mục này. Nên vào P-C50 hàng 12.
- **Phiếu đã dựng** P-G69.

### HD-573 · 🟡 · Ghi kiểu ngoặc lỗi: nút vẫn sáng ở kiểu chưa lưu, bấm «Thử lại» xong focus về `body`

- **Thiết kế** A22, mục Focus (bản chữ dòng 331): «sau khi áp, focus về điều khiển gốc».
- **App** Chọn «Thẳng» mà ghi lỗi: «Thẳng» vẫn sáng như đã chọn, thẻ lỗi nằm dưới. Đóng hộp rồi mở lại thì là «Cong». Bấm «Thử lại», ghi được: thẻ lỗi biến mất cùng nút đang có focus, focus về `body`; Tab kế tiếp vào ô số, bỏ qua nhóm kiểu ngoặc (`StorySettingsDialog.svelte:99–110`, `184–185`). Đọc lỗi rồi «Thử lại» thì đúng: focus vào «Cong».
- **Cách thấy lại** Cho `cfgScopeSet` trả `db.busy` một lần (móc `lilikanSample.faults`), chọn «Thẳng», rồi «Thử lại» bằng bàn phím. Thử ở Sáng 1440 px và Tối 1100 px.
- **Đề xuất** Thử lại xong thì focus về nút kiểu ngoặc đang chọn. Khi còn lỗi, câu báo nên nói rõ kiểu nào đang dùng, ví dụ «Chưa lưu. Truyện vẫn dùng ngoặc cong.» Cùng chỗ với P-C50 hàng 12, hàng đó nay chỉ nói lúc hộp đã đóng.
- **Phiếu đã dựng** P-G69.

### HD-574 · 🟡 · Vào lại trang Truyện mà đọc lại lỗi: thẻ lỗi đẩy cả trang xuống 116 px

- **Thiết kế** A26 mục 1 (bản chữ dòng 37 đến 39; HTML dòng 601): đầu trang và hàng tab đứng yên, lỗi nằm trong vùng danh sách.
- **App** Trang giữ được bản lần trước (P-E79), nhưng thẻ lỗi chen lên trên cùng (`StoryPage.svelte:528–529`): tên Truyện từ y 109 xuống 225, hàng tab từ 457 xuống 573; thử lại được thì cả trang nhảy ngược lên. Câu báo không nói đang xem bản lần trước. «Thử lại» xong focus về `body`, cùng loại HD-33.
- **Cách thấy lại** Mở trang Truyện, sang Thư viện, cho `libStoryGet` trả `db.busy` một lần, mở lại Truyện.
- **Đề xuất** Dùng chung cách của P-E82 hàng 17: thông báo nổi có «Thử lại», trang đứng yên. Hàng 17 nay chỉ kể lúc vừa gom Chương. Cùng loại HD-570.
- **Phiếu đã dựng** P-E79.

## Đã khớp

- **Lối vào và hộp:** ⋯ của Truyện mở «Cài đặt của Truyện…», trang Truyện ở nguyên phía sau; đóng bằng × hoặc Esc, focus về ⋯, như A1.2 #119.
- **Đổi số:** xem trước «Chương 1–33 thành 41–73»; Truyện trống «Chương đầu tiên sẽ là Chương 41.»; ghi xong hộp đóng, có Hoàn tác, ngoại truyện vẫn là 1. Tab đầu và trang Quyển theo số mới; Tiến độ cũng vậy nếu mở sau khi đổi.
- **Số sai:** −1, chữ, 100.000 thì báo ngay ở ô, «Đổi số» khóa, Enter không ghi.
- **Ghi số lỗi:** chữ còn trong ô, có «Thử lại»; ghi được thì hộp đóng, focus về ⋯.
- **Cỡ và chủ đề:** 480 × 307 px, không cuộn ở cửa sổ cao 520 px; Sáng, Tối, Ngà, Đồng cỏ, Giấy ấm đọc rõ.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-G69: nút ⋯ cao 32 px, cùng hàng với «+ Bản thảo», khớp kiểu có sẵn. Hộp rộng 480 px và các phần còn thiếu đúng như nợ hình đã ghi. A0 đặt tên Truyện trên tiêu đề, app đặt dưới, như các hộp khác của app; A0 dùng tiêu đề 18 px và nhãn 13,5 px, app 15 px và 12 px theo thành phần chung.

**Thấy nhưng không ghi thành mục:**

- Tương phản cao: dấu × của hộp mới cũng mất, đã có ở HD-291 (P-F42 hàng 2d).
- Lỗi `state_unsafe_mutation` khi nút ⋯ đang có focus bị gỡ khỏi trang: cùng lỗi HD-528 (P-F54 hàng 20c); ở màn này không thấy nhãn nổi bị kẹt.
- Xem trước ghi «1000–1032», còn câu báo giới hạn ghi «99.999» có dấu chấm.

## Mục cũ của màn này

| Mã | Nay | Ghi chú |
|---|---|---|
| HD-13, HD-16, HD-17, HD-18, HD-19, HD-20 | còn | P-E82, đang chờ P-T25 |
| HD-14 | còn một phần | như lượt trước; P-F41 |
| HD-15 | sửa một phần | đã có ⋯ nhưng mới một mục; phần còn lại ở P-E82 |
| HD-21 | còn | P-E79 đã đóng mà không làm phần này: vẫn một dòng «Đang tải…», vùng trang không có `aria-busy`; nên chuyển sang P-E82 |
| HD-22 | còn | bìa 216 × 324 px |
| HD-23 | đã sửa | nay ghi «24 tiếng», «Chưa có số tiếng» |
| HD-33 | còn | «Thử lại» xong focus ở `body`; P-E91 ca 6 |
| HD-303 | còn | nội dung tab Cần xử lý, Tiến độ bắt đầu ở y 502 |
| HD-304 | không đo lại | P-E82 hàng 12 |
| HD-305 | còn | 1100 px, tên và mô tả dài: bìa 216 × 414 px |
| HD-306, HD-309 | còn | ⋯ của Chương: Mở, Dời…, Lên, Xuống, Lưu trữ |
| HD-459 | còn | cuộn 1.065, bấm «←» về 0; Chương 20 ở y 1.524 |
| HD-460 | còn | cả khi tạo Quyển lẫn khi đổi số Chương đầu tiên; ở tab khác thì theo mã trang nay ở lại, chưa thử |
| HD-461 | còn | xem trước vẫn chỉ ghi «Không Chương nào khác đổi số.» |
| HD-462 | còn | vẫn chỉ có «Đóng», rồi «Thử lại» |
