# Đối chiếu giao diện · Trang Quyển (lượt bốn) · 02/01/2027 17:10 (UTC+07:00)

- **Main** 8be0d7ecb01afae72cd402c88c6a8aae0550637c
- **Chuẩn dùng** theo bản sao: B3; A21 mục 1, 3, 5, 7, 8; A26 mục 1; đặc tả 16 dòng 91. Phiên này không đọc được nội dung canvas gốc (không có công cụ đọc); canvas đang ở bản `1798853037-479c`, mới hơn bản sao, nên bảng có thể đã khác.
- **Vì sao soát lại** từ lượt 01/01 12:10, trang có thêm P-E79 (hiện ngay bản lần trước rồi đọc lại ngầm, nhãn đổi ngay), P-G74 (Quyển trống đứng theo thứ tự Quyển) và P-G69 (số của Chương đầu tiên).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu, dữ liệu do phiên tự đặt (Quyển 1 có 6 Chương, Quyển 2 có 25; 3 Chương ngoài Quyển; 2 bản thảo):
  - Cỡ: 1440 × 900, 1100 × 900.
  - Chủ đề: Sáng, Tối; Tương phản cao giả lập; Ngà, Đồng cỏ, Giấy ấm chỉ chụp và đo, không soi ảnh.
  - Tình huống: đủ dữ liệu, Quyển trống, Quyển chưa đặt tên, 24 Quyển, số đầu 41, đang tải, kho bận, kho bị khóa, chỉ đọc, đọc lại lỗi, ghi nhãn lỗi.
  - Đã mở: ⋯ của Quyển và của Chương, Shift+F10, menu nhãn, hộp Dời (Quyển có sẵn, Quyển trống; Hoàn tác), «Tạo Chương từ bản thảo…» tới bước 2, «Chương mới», kéo thả tới hộp thứ tự kể, hộp Lưu trữ Quyển, lưu trữ một Chương.
  - Bàn phím: 32 lần Tab đầu, F2 đổi tên Chương, mũi tên và Enter ở menu nhãn, Esc ở menu và hộp, Enter ở «Thử lại».
- **Chưa xem** Windows/WebView2, lõi thật, bộ gõ thật, bìa có ảnh thật (phần «bìa đứng yên» của P-E79), hộp bìa, «Hiện thêm» của bản thảo.
- **Tóm tắt** Lệch đáng sửa nhất, mới có từ P-E79: cuộn trang Truyện xuống rồi bấm Quyển 2 thì trang Quyển mở ở giữa danh sách, không thấy tên Quyển. 🔴 0 · 🟠 1 · 🟡 1. Mười tám mục cũ vẫn còn, HD-308 không đo lại.

## Sai lệch

### HD-575 · 🟠 · Mở Quyển từ trang Truyện đã cuộn: trang Quyển hiện từ giữa danh sách

- **Thiết kế** Trang Quyển bắt đầu bằng «← Mùa gió chướng», tên Quyển, số liệu, rồi hàng nút (B3, bản chữ dòng 5 đến 24; A21 mục 1). Đặc tả 16 dòng 91 chỉ giữ vị trí cuộn khi **quay lại**, không phải khi mở một trang mới.
- **App** Trang mới dùng luôn vị trí cuộn của trang cũ:

| Trang Truyện | Cuộn lúc bấm «Quyển 2» | Trang Quyển mở ở | Tên Quyển ở y |
|---|---|---|---|
| 6 + 25 Chương, 1440 và 1100 px | 690 | 690 | −578, ngoài khung nhìn |
| 20 + 25 Chương, 1440 và 1100 px | 1.166 | 1.114 (cuối trang) | −1.002, ngoài khung nhìn |
| 6 + 25 Chương, **bản 01/01** (c1c6b2faf) | 690 | 0 | 112 |

  Dòng trên cùng là Chương 11; «Chương mới», «+ Bản thảo», ⋯ và lối về đều khuất. Quyển 2 thường nằm dưới màn đầu của trang Truyện, nên gần như lần nào cũng gặp. Lần mở đầu tiên trong phiên cũng vậy, vì hai trang dùng chung bản đọc.
- **Nguyên nhân** `page-scroll.ts:55–57` chỉ ghi nhận vị trí đang có khi vào một mục lịch sử mới, không đưa về đầu. Trước P-E79, trang rút ngắn lúc «Đang tải…» nên vị trí cuộn tự về 0. Nay trang hiện ngay từ bộ nhớ (`story-reader.svelte.ts:110`), không còn lúc rút ngắn đó.
- **Cách thấy lại** Truyện có Quyển 1 (6 Chương) và Quyển 2 (25 Chương). Ở trang Truyện, cuộn tới «Quyển 2», bấm vào tên. Đã thử bằng chuột và bằng Enter, nhiều lần, ở Sáng và Tối, kết quả như nhau. Lùi, Tiến và tải lại trang thì vẫn đúng chỗ.
- **Đề xuất** Mở sang một trang khác thì cuộn về 0; Lùi, Tiến, tải lại giữ như nay. Chỉ đặt lại khi đổi trang (`pageKey` ở `App.svelte`), không đặt khi chỉ đổi bộ lọc hay tham số trong cùng trang. Thêm một ca vào `page-scroll.spec.js`: bộ thử nay chỉ có Lùi, Tiến, tải lại (E18-5). Các trang khác cũng hiện từ bộ nhớ nên có thể gặp cùng lỗi, lượt này chưa thử. Nên vào P-F94: phiếu đó nhận được ngay và đang dọn các phần sau P-E79; P-C53, P-E82, P-E91 còn chờ phiếu khác.
- **Phiếu đã dựng** P-E18 (nhớ vị trí cuộn), P-E79 (hiện từ bộ nhớ).

### HD-576 · 🟡 · Vào lại trang Quyển mà đọc lại lỗi: thẻ lỗi đẩy trang xuống 116 px, có khi không thấy thẻ

- **Thiết kế** A26 mục 1 (bản chữ dòng 37 đến 39): đầu trang đứng yên, lỗi nằm trong vùng danh sách.
- **App** Cùng loại HD-574, ở trang Quyển (`VolumePage.svelte:331–333`): tên Quyển từ y 112 xuống 228, tiêu đề «Chương» từ 460 xuống 576. Câu báo không nói đang xem bản lần trước. «Thử lại» xong focus về `body`. Vào từ trang Truyện đã cuộn (HD-575) thì nút «Thử lại» ở y −531: tác giả không biết là vừa có lỗi.
- **Cách thấy lại** Mở trang Quyển, về Thư viện, cho `libStoryGet` trả `db.busy` một lần (móc `lilikanSample.faults`), mở lại Quyển.
- **Đề xuất** Làm như hàng 21 của P-E82. Hàng đó chỉ kể trang Truyện, còn P-E91 hàng 10 chỉ dẫn ca 16, 17, 18: nên thêm ca 21 vào hàng 10.
- **Phiếu đã dựng** P-E79.

## Đã khớp

- **Đọc ngầm (P-E79):** giữ chậm lượt đọc rồi thả ra: ô đang gõ tên, menu ⋯ và hộp Dời đang mở đều còn nguyên chữ và focus. «Chương mới» bấm trong lúc đó vẫn chạy đúng.
- **Nhãn Chương:** đổi ngay khi chọn, focus ở lại nhãn, có Hoàn tác. Ghi lỗi thì nhãn cũ trở lại kèm «Chưa đổi được nhãn Chương 9. Chọn lại nhãn để thử lại.»
- **Đang tải:** chừng 200 ms đầu không hiện chữ, sau đó là «Đang tải…»; xong thì trang về đúng chỗ.
- **Quyển trống (P-G74):** hộp Dời có «Theo thứ tự Quyển» đứng đầu và chọn sẵn, rồi «Giữ chỗ kể, chỉ đổi Quyển»; bước 2 ghi «Chương 5 → 4»; Hoàn tác đưa focus về ⋯ của Chương. «Chương mới» ra Chương 4, báo «3 Chương sau đổi số».
- **Số đầu 41 (P-G69):** câu dẫn «Chương 47–71 trong Truyện», xem trước lượt dời và thông báo tạo Chương đều theo số mới.
- **Kéo thả:** đường chèn «Sau Chương 9 · Mũi ghe 9», thả ra hộp thứ tự kể, Esc về ⋯.
- **Lưu trữ một Chương** ở cuối danh sách: focus sang ⋯ của dòng kế, trang đứng gần chỗ cũ (1.114 → 1.061, vì trang ngắn đi một dòng).
- Không cuộn ngang ở 1100 và 1440 px. Tab theo đúng thứ tự nhìn.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-G74: ô «Vị trí» và câu nơi đến khi Quyển nhận còn trống, Sáng 1440 và Tối 1100 px: khớp kiểu có sẵn.
- P-E79: nhãn Chương và nhịp hiện của trang Quyển: đúng, trừ HD-575, HD-576. Chưa xem phần ảnh bìa.

**Thấy nhưng không ghi thành mục:**

- Cùng một chỗ ở Quyển trống, hộp Dời ghi «Theo thứ tự Quyển», hộp «Tạo Chương từ bản thảo» ghi «Cuối Quyển 2». Số Chương ở bước xem trước vẫn đúng.
- Kho chỉ đọc: «Lưu trữ cả Quyển…» mờ mà không có dòng «Kho chỉ đọc» như ⋯ của Chương; P-E91 ca 5 sẽ làm dải ở đầu trang.

## Mục cũ của màn này

| Mã | Nay | Ghi chú |
|---|---|---|
| HD-24, HD-26, HD-28, HD-29, HD-30, HD-31, HD-32 | còn | P-E91, P-E82; đang chờ P-T25. Tên Chương 16 px gạch chân, dòng cao 53 px, bìa 216 × 324 px như cũ |
| HD-25 | còn | Quyển chưa đặt tên: trang và dải khung đều chỉ ghi «Chưa đặt tên» |
| HD-27 | còn | chỉ đọc: vẫn câu nhỏ cạnh «+ Bản thảo» |
| HD-33 | còn | «Thử lại» đọc được rồi mà focus ở `body` |
| HD-307 | còn | Lưu trữ Quyển, «Xem trong Lưu trữ», Lùi: «Có thể nó đã bị xóa.»; P-A95 |
| HD-308 | không đo lại | P-A95 |
| HD-309 | còn | ⋯ của Chương: Mở, Dời…, Lên, Xuống, Lưu trữ |
| HD-310 | còn | ô bìa không viền ở Tương phản cao; P-F42 |
| HD-459 | còn ở trang này | mở Chương 28 rồi bấm «←»: cuộn 1.114 → 0 |
| HD-460 | còn ở trang này | gặp cả khi **đổi nhãn** một Chương, không chỉ khi dời: đọc lại lỗi thì cả trang chỉ còn «Quyển» và thẻ lỗi, focus về `body`. P-E82 ca 17 nên kể thêm lối này |
| HD-462 | còn ở trang này | kho bị khóa: chưa có «Mở lại kho» |
| HD-463 | còn | dời Chương 30 sang Quyển 1: cuộn 1.114 → 3; P-E91 ca 6b |
| HD-464 | còn | 24 Quyển: danh sách 426 × 467 px, từ y 8; chưa phiếu nào nhận |
