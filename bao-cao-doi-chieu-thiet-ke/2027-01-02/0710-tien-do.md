# Đối chiếu giao diện · Tiến độ và Ghi lần đăng · 02/01/2027 07:10 (UTC+07:00) · lượt ba

- **Main** 972758871bd311b91a0dd5af95a8fd46ae3dd8cc
- **Chuẩn dùng** theo bản sao `1798614438-7b78`: A26 mục 1, 4, 6, 7. Canvas gốc không đọc được nội dung ở phiên này (công cụ đòi người dùng cho phép); canvas nay ở bản `1798811808-2416`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu, ở tab Tiến độ của trang Truyện. Từ lượt hai, mã của màn đổi ở P-F46 (mở lại bản đã đăng), P-F78 (giữ khung khi tải, khi lỗi), P-F25 (hỏi trước khi rời), nên lượt này soi kỹ ba phần đó.
  - Theo Chương ở 1.440 px Sáng và 1.100 px Tối; Lần đăng cùng hai cỡ đó; Kho sẵn sàng ở 1.440 px Tương phản cao (giả lập `forced-colors`); Lần đăng ở 840 px, có ba nơi đăng.
  - «Mở bản v1» và «Mở bản đã lưu» đi từ viết chữ, ghi lần đăng, viết tiếp, tới khung chỉ đọc, rồi ← và Lùi: 1.440 và 1.100 px đủ đường, 1.920 px phần mở khung. Mở từ cả ba mục, và từ cột Phiên bản để so.
  - Lần đăng của Chương ở Lưu trữ, của ngôn ngữ khác, của bản không còn, chưa gắn bản, đã gỡ, đăng lại; phần «Xem lần đăng».
  - Đang tải, đọc lỗi hai lần liền, ghi lỗi, rời màn lúc còn lần ghi lỗi, chỉ đọc, Đăng kỳ tắt, chưa có Chương, chưa có nơi đăng; hộp Ghi lần đăng, Thêm nơi đăng, «Rời màn khi chưa lưu?»; menu ⋯, ô lọc.
  - 30 Chương và các lần đăng, lỗi là dữ liệu thay vào lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; Ngà, Đồng cỏ; hộp Bổ sung bản (mã không đổi từ lượt đầu); màn mẫu ngoài «Bình thường».
- **Tóm tắt** Lệch đáng sửa nhất: bấm «Mở bản v1» thì con trỏ nằm ở bản đang viết, gõ phím là sửa bản thảo. 🔴 0 · 🟠 1 · 🟡 1 mục mới; bốn mục cũ chưa phiếu nào nhận.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/progress/` nếu không ghi khác. «A26» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`.

### HD-539 · 🟠 · «Mở bản v1»: con trỏ nằm ở bản đang viết, không ở bản vừa mở

- **Thiết kế** HTML dòng 878: nút này «Mở đúng bản đã đăng ở Trang Truyện». A26 dòng 368: bản đã ghi mở ở khung Phụ, chỉ đọc. Thiết kế không ghi con trỏ về đâu; mục này so với chính app ở hai đường khác.
- **App** Chương 60 đoạn, đã đăng v1. Ở Lần đăng, focus nút «Mở bản v1», Enter:

| Đường mở | Cỡ | Con trỏ sau khi mở |
|---|---|---|
| Tiến độ: Lần đăng; Kho «Mở bản đã lưu»; Theo Chương › ⋯ | 1.440 px | «Vùng viết», bản đang viết |
| Tiến độ: Lần đăng | 1.920 px | «Vùng viết», bản đang viết |
| Tiến độ: Lần đăng | 1.100 px, mở thành tab | khung «v1 · đã đăng 02/01» |
| Cột Phiên bản › «Đã đăng 02/01» | 1.920 px | khung «v1 · đã đăng 02/01» |

  Ở 1.440 và 1.920 px, PageDown cuộn bản đang viết (1.840 → 2.066 px), khung v1 đứng yên. Gõ «x» thì chữ vào cuối bản đang viết.
- **Hại** Tác giả mở để đọc lại chữ đã đăng. Phím đầu tiên bấm để cuộn hay tìm lại rơi vào bản thảo. Người dùng trình đọc màn hình nghe «Vùng viết», không biết khung v1 đã mở.
- **Liên quan** `app/src/app/StudioPage.svelte:1473` gọi `openSaved` khi Chương vừa hiện xong. Tôi chưa lần ra lượt nào đưa con trỏ về vùng viết.
- **Cách thấy lại** Ghi lần đăng cho một Chương, mở Tiến độ › Lần đăng, bấm «Mở bản v1» ở cửa sổ 1.440 px, rồi bấm PageDown.
- **Đề xuất** Mở xong thì con trỏ vào nội dung khung v1, như ba đường kia. Nên vào P-F57 ca 3 (trang đọc cũng có «Mở bản v1»), và A26 mục 7 ghi thêm một câu.
- **Phiếu đã dựng** P-F46.

### HD-540 · 🟡 · Lần đăng của Chương ở Lưu trữ mất khỏi danh sách khi lọc Quyển, hoặc khi Truyện không còn Chương nào

- **Thiết kế** A26 chưa vẽ ca này. `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` dòng 1210: Chương vào Lưu trữ thì «bản ghi lần đăng giữ, số đã đăng giữ».
- **App** Bộ dữ liệu có một lần đăng của «Chương 31 · Người lái đò», đang ở Lưu trữ:
  - Lọc «Mọi Quyển»: có hàng. Chọn bất kỳ Quyển nào: hàng mất. Ô Quyển không có lựa chọn nào chứa nó.
  - Mọi Chương đều ở Lưu trữ: mục Lần đăng chỉ ghi «Chưa có Chương trong phạm vi này.», không thấy lần đăng nào.
- **Vì sao** `ProgressPage.svelte:435` đặt Quyển của Chương này là trống; `:725` thay cả ba mục bằng màn trống khi không có Chương.
- **Phiếu** P-F57 Phần 2 ca 7 đòi hàng đó vẫn có, kèm «Đang ở Lưu trữ», nhưng không nói tới bộ lọc và ca không còn Chương.
- **Cách thấy lại** Đăng một Chương, đưa vào Lưu trữ, mở Lần đăng, lọc theo Quyển cũ của nó.
- **Đề xuất** Thêm vào P-F57 ca 7: ô Quyển có dòng «Ở Lưu trữ» khi có hàng như vậy; màn trống chỉ dùng cho Theo Chương và Kho.
- **Phiếu đã dựng** P-F46, P-G22.

## Đã khớp

- **Giữ khung khi tải và khi lỗi (P-F78)** Hàng mục ở y 558, ô lọc ở y 608 trước và sau khi đọc xong, ở cả hai cỡ. Có `aria-busy`; đổi mục trong lúc tải được. Lỗi thì có «Chưa có gì bị đổi.» và «Thử lại»: lỗi lần nữa focus ở lại nút, đọc được thì về tiêu đề.
- **Mở bản (P-F46)** Ra đúng chữ đã đăng, khung ghi «v1 · đã đăng 02/01»; 1.100 px mở thành tab riêng. Lần đăng của Lưu trữ, của ngôn ngữ khác, của bản không còn đều nói rõ vì sao không mở được. Đăng kỳ tắt vẫn có «Mở bản v1» ở ⋯. Kho chỉ đọc vẫn mở được, lệnh ghi mờ.
- **Hỏi trước khi rời (P-F25)** Hộp Ghi lần đăng có chữ ở ô Liên kết thì đổi màn hiện «Rời màn khi chưa lưu?».
- **Menu ⋯ ở Tương phản cao** Lệnh mờ có lý do «Chỉ ghi lần đăng ở «Trang tác giả».», đủ viền.
- **Bề hẹp** 840 và 1.100 px không cuộn ngang.
- **Nợ hình đã xem** P-F78: phần Tiến độ lúc tải và lúc lỗi, khớp. P-F46: «Mở bản v1», «Ghi lần đăng…» trong ⋯ ở Sáng, Tối, Tương phản cao; lệch ở HD-539, còn lại khớp.

## Đã có phiếu, không ghi

- Danh sách và trang đọc, số đếm ở đầu trang, dấu «Đang ở Lưu trữ», «Sửa…», «Bỏ lần ghi nhầm…»: P-F57.
- «Xem lần đăng» nằm trong ⋯, Esc không đóng phần chi tiết, «Quay lại» trả focus về «Mở bản v1» thay vì ⋯: phần chi tiết này bỏ khi P-F57 đổi sang trang đọc.
- Truyện chưa có nơi đăng: nút «Ghi lần đăng…» có lúc tải, đọc xong thì mất; TL chấp nhận ở P-F78.
- Đầu trang có bìa lớn: P-E82. Mọi tab gạch chân ở Tương phản cao: P-F42.

## Mục cũ của màn này

- **Đã sửa:** HD-235 (P-F78).
- **Còn, chờ P-F57:** HD-234; HD-236 (thêm nơi đăng, «Bỏ lọc», «Tiếp tục» về `body`; riêng «Thử lại» đã đúng nhờ P-F78); HD-237 (Enter không thêm, chữ lỗi màu thường, không `aria-invalid`); HD-238; HD-240 (4,45 : 1).
- **Còn, chờ P-F42 hàng 6c:** HD-239, tên Chương 98 ký tự làm danh sách rộng 806 px trong hộp 560 px.
- **Còn, chờ P-F94 ca 10:** HD-427 (không chạy lại, phiếu chưa làm).
- **Còn, chưa phiếu nào nhận:**
  - **HD-424** Dải lỗi ở trên khung nhìn 606 px khi danh sách đã cuộn xa; hàng về «Xong nháp», thông báo đã tắt. Thêm một hậu quả: còn lần ghi lỗi thì bấm «Mở bản v1» không đi đâu, cũng không có câu nào cạnh nút.
  - **HD-425** Nay nặng hơn: từ P-F46, «Mở bản v1» đưa sang Soạn thảo; nút ← và Lùi đều về Theo Chương, không về Lần đăng. Đọc lại ba Chương liền thì phải chọn lại mục và bộ lọc ba lần.
  - **HD-426** Nút ở y 518, hàng mục ở y 558, như lượt trước.
  - **HD-428** Vẫn ghi «Tất cả».
- **Sổ:** HD-536 đến HD-538 TL đã nhận vào P-C53.
