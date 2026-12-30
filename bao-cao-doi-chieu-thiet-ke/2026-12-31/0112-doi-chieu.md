# Đối chiếu giao diện · Đối chiếu bản dịch (mẫu) · 31/12/2026 01:12 (UTC+07:00)

- **Main** bf3ae70980814529562dde931315f9cd5040910f
- **Chuẩn dùng** theo bản sao: A26 mục 2 và mục 4, M07, A3 F10, L3 mục 7, A1.1 mục 6. Canvas gốc không đọc được ở phiên này: phiên không có công cụ đọc trang của artifact thuộc tổ chức khác. Canvas ở bản `1798646454-75b0`, mới hơn bản sao (`1798614438-7b78`).
- **Đã xem** `#/p/translation`, chạy bằng `pnpm run dev` trên Chromium.
  - Cỡ và chủ đề: 1.440 và 1.100 px ở Sáng và Tối; 1.440 px ở Ngà, Đồng cỏ, Giấy ấm; 1.000 px (hai tab con); 1.100 × 560. Tương phản cao giả lập của Chromium.
  - Tình huống: bình thường, lần đầu, đang tải, chỉ đọc, kho bận, mô-đun tắt.
  - Hộp chọn bản dịch, Tạo bản dịch, Đánh dấu là bản dịch (cả bản thảo cùng ngôn ngữ), Đánh dấu đã rà (cả bản mất nguồn), Hoàn tác; các danh sách Ngôn ngữ, Bản nguồn, Mốc của bản gốc.
  - Phím: Tab, ↑ ↓, Enter, Esc, F6, Shift+F6, chỗ focus về.
- **Thử thêm dữ liệu** Tên bản dịch dài và 30 bản thảo: tôi thay dữ liệu mẫu ngay trong trình duyệt lúc chạy, không sửa repo.
- **Chưa xem** Windows/WebView2; gõ Telex thật; bản nối lệnh thật, vì P-F58 và P-F59 chưa làm; màn Thuật ngữ (A28), vì là màn khác và đã có P-F76.
- **Tóm tắt** Lệch đáng sửa nhất: danh sách ngôn ngữ ghi tên bản ngữ nên gõ «Nhật» hay «Tiếng Anh» không ra gì. 🔴 0 · 🟠 3 · 🟡 3.

Màn này mới là màn mẫu. P-F58 và P-F59 sẽ dùng lại các hộp của nó cho kho thật, nên các mục dưới đây nên vào hai phiếu đó trước khi có người nhận.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/translation/`. «HTML» là tệp `.dc.html` trong `docs/thiet-ke/bang/`. Phiếu đã dựng: P-B86 (#945).

### HD-286 · 🟠 · Danh sách ngôn ngữ ghi tên bản ngữ, gõ tên tiếng Việt không ra

- **Thiết kế** A3 F10 (bản chữ dòng 319 đến 335): «Dịch Mùa gió chướng sang · Tiếng Nhật», có ô tìm ngôn ngữ. A26 và M07 chỉ có một ví dụ, viết «English».
- **App** Hộp «Tạo bản dịch» liệt kê «English (en)», «日本語 (ja)», «한국어 (ko)», «中文 (zh)», «ไทย (th)»… Ô «Gõ để lọc…» gõ «Nhật», «Hàn», «Anh», «Tiếng Anh» đều ra «Không có lựa chọn khớp». Tên lấy từ `languageName` (`model.ts:64`).
- **Các màn khác** Thuật ngữ bản dịch hiện «Tiếng Việt → Tiếng Anh» bằng `vietnameseLanguageName` (`app/src/lib/text/languages.ts:19`), dùng chung danh sách ngôn ngữ với màn này. Tiến độ và Viết tiếp trong mã cũng lấy tên tiếng Việt. Mục tiêu của P-F58 viết «chọn Tiếng Anh».
- **Hại** Tác giả không đọc được chữ Nhật, Hàn, Thái thì phải đoán theo mã trong ngoặc. Cùng một ngôn ngữ mang hai tên ở hai màn cạnh nhau.
- **Cách thấy lại** «Đối chiếu bản dịch…» › «Tạo bản dịch…» › Ngôn ngữ › gõ «Nhật».
- **Đề xuất** P-F58 dùng `vietnameseLanguageName` ở cả ba hộp. Muốn giữ tên bản ngữ thì để ở dòng phụ và cho ô lọc khớp cả hai.

### HD-287 · 🟠 · Hộp chọn: tên phiên bản bị cắt, rồi mất hẳn khi tên bản dịch dài

- **Thiết kế** A26 (HTML dòng 440 đến 443, 694, 956): mỗi bản một ô có viền, dòng trên «English · EN v1», dòng dưới «Dịch thô · nguồn VI v2».
- **App** Một dòng ba cột: cột đầu trống 32 px, tên phiên bản, rồi tên bản dịch kèm trạng thái ở bên phải. Cột phải không co lại nên lấn hết chỗ của tên (`SelectableList.svelte`, `grid-template-columns … auto`; `CompareDialog.svelte:52`). Đo ở hộp 480 px, trạng thái «Cần rà · nguồn đã có v2»:

| Tên bản dịch | Chỗ còn cho tên phiên bản («EN v2» cần 40 px) |
|---|---|
| 17 ký tự, «Wind Wharf Bridge» | 102 px |
| 22 ký tự | 71 px |
| 32 ký tự | 23 px, bị cắt |
| 37 ký tự | 0 px, mất hẳn |

- Phiên bản có nhãn thì bị cắt sớm hơn: «EN v2 · Rà giọng thoại lần hai» cần khoảng 195 px.
- **Cũng ở danh sách này** Tạo hai bản dịch cùng ngôn ngữ thì có hai hàng giống hệt nhau, «EN v1 · Cầu Bến Gió · Khớp với VI v2». P-F58 ca B và P-G25 ca 6 đều cho phép có hai bản như vậy.
- **Nợ hình** P-B86 đã ghi «danh sách chưa là các ô có viền», nhưng chưa ghi là tên bị mất.
- **Đề xuất** P-F58 dựng ô hai dòng như A26: dòng trên ngôn ngữ và phiên bản kèm nhãn, dòng dưới tên bản dịch và trạng thái, tên dài cắt bằng «…». Hai bản trùng cả ngôn ngữ, số và tên thì thêm một điều phân biệt: `tr_translation_list` đã trả `first_line`.

### HD-288 · 🟠 · Hộp chọn bày mọi bản thảo chưa liên kết, trái với P-F58

- **Thiết kế** A26 (HTML dòng 694 đến 696): hộp chỉ có danh sách bản dịch và hai nút. «Đánh dấu là bản dịch…» là một lệnh riêng (bản chữ dòng 329; HTML đặt ở «Phiên bản & bản dịch»).
- **App** Mỗi bản thảo chưa liên kết là một thẻ cao 76 px kèm nút riêng (`CompareDialog.svelte:143`). Có 30 bản thảo thì hộp cao 868 px, nội dung cuộn 2.850 px, và phải Tab qua 30 nút mới tới «Mở cạnh bản gốc». P-B50 nhận tới 1.000 bản thảo mỗi Truyện.
- **Trái nhau trong phiếu** P-B86 ghi phần này ở «Chỗ lệch bản sao» vì cần chỗ đánh dấu bản thảo. P-F58 dòng 45 lại ghi `tr_draft_list` chỉ gọi khi mở hộp đánh dấu, tức hộp chọn không có danh sách này để bày. P-F58 chưa nói hộp chọn đổi thế nào.
- **Đề xuất** P-F58 ghi rõ: hộp chọn chỉ còn **một** nút «Đánh dấu là bản dịch…»; chọn bản thảo ở bước sau, trong ô «Bản thảo» (danh sách dài đã có ô lọc).

### HD-289 · 🟡 · Hộp mở với focus ở nút ×; Hoàn tác, Thử lại xong mất focus

- **Thiết kế** A26 mục 4 và 6: đóng thì về nút mở, về điều khiển mở. A28: hộp mở thì focus vào ô đầu.
- **App**
  - Hộp chọn bản dịch và hộp xác nhận «Đánh dấu đã rà» mở với focus ở ×. Ở hộp xác nhận, nhấn Enter ngay là đóng hộp, bản dịch vẫn «Cần rà» và không có câu báo nào.
  - «Hoàn tác» lượt rà và «Thử lại» lúc kho bận: focus về `body`.
- **Phiếu** P-F42 hàng 6b chỉ lo các hộp đổi tên.
- **Đề xuất** Hộp chọn: focus vào bản đang chọn (P-F58). Hộp xác nhận: focus vào nút chính, vì lượt rà hoàn tác được (P-F59). Hoàn tác xong: về nút «Đánh dấu đã rà» (P-F59).

### HD-290 · 🟡 · Dòng trạng thái: «Cần rà» nhạt, nút rà và × khác thiết kế

| Chỗ | Thiết kế | App |
|---|---|---|
| Nhãn «Cần rà» | Nền vàng `#F7EBD6`, chữ nâu `#6B4210`, cao 22 px (M07) | Nền hồng nhạt chỉ 1,21 : 1 so với giấy (1,33 : 1 ở Tối), chữ màu thường, cao 18 px |
| «Đánh dấu đã rà» | Nút chính, có dấu tích (M07) | Nút phụ, không biểu tượng |
| × của khung Phụ | Không viền (A26, HTML dòng 53, 648) | Có viền, 32 × 32 px |

- «Cần rà» và «Đã rà» chỉ khác nhau ở màu nền. Ở Tương phản cao, nền mất hẳn, còn chữ trơn thụt vào 8 px.
- **Nợ hình** P-B86 đã ghi hai hàng sau; nay đo lại vẫn lệch. Hàng đầu chưa ghi ở đâu.
- **Đề xuất** Làm khi P-F59 dựng dòng trạng thái ở khung thật. Nhãn dùng token cảnh báo mà P-F42 hàng 5 sắp thêm, có viền mảnh. Nút chính chỉ khi «Cần rà»; đang khớp thì để nút phụ. Mẫu × đi theo đầu khung thật (`DocFrame`), không cần sửa ở màn mẫu.

### HD-291 · 🟡 · Tương phản cao: hộp nào cũng mất dấu ×

- **Thiết kế** Mọi hộp có nút đóng thấy được.
- **App** Dấu × vẽ bằng hai vạch có màu nền (`app/src/lib/ui/overlay/Dialog.svelte:195` đến 215). Ở Tương phản cao giả lập, hai vạch thành trắng trên nền trắng: nút vẫn bấm được nhưng không thấy. Đây là `Dialog` dùng chung nên mọi hộp đều bị.
- **Phiếu** P-F42 sửa `Dialog` và Tương phản cao của công tắc, ô màu, nhưng chưa kể nút này.
- **Đề xuất** Thêm vào P-F42: khi `forced-colors`, hai vạch dùng `ButtonText`.

## Đã khớp

- **Hai khung** 740 và 494 px ở cửa sổ 1.440, 560 và 334 px ở 1.100 px: đúng 60 : 40 và mức tối thiểu của L3. Thiếu chỗ thì thành hai tab con, vị trí cuộn của cả hai khung còn nguyên. Không cuộn ngang.
- **Đầu khung** Tên bản, ngôn ngữ, mốc nguồn, «Đang sửa» và «Chỉ đọc» kèm biểu tượng đúng như M07, chữ 12,5 px.
- **Câu chữ** «Cần rà · nguồn đã có v2», «Chưa có bản dịch cho bản gốc này.», «Chọn bản dịch để mở ở khung Phụ cạnh…», «Mở cạnh bản gốc», câu kho chỉ đọc và kho bận: đúng thiết kế.
- **Chỉ đọc** Các lệnh ghi mờ đi; vẫn chọn, mở và đọc được bản dịch.
- **Phím** ↑ ↓ trong danh sách; F6, Shift+F6 đổi khung; Esc ở mọi bước của hộp về đúng nút đã mở; mở bản dịch thì focus vào khung Phụ.
- **Tương phản chữ** Từ 5,20 : 1 ở cả năm chủ đề.
- **Nợ hình P-B86 đã xem trên Chromium** Hai khung, tab con, ba bước của hộp, hộp xác nhận, năm tình huống, năm chủ đề và Tương phản cao: khớp, trừ các mục trên. Chưa xem trên WebView2.

## Không ghi là lệch

- **Cho TL: hai tên cho một trạng thái.** Khung ghi «Khớp với VI v2» khi bản dịch chưa rà lần nào, kể cả bản trống vừa tạo. Cột ở trang Truyện (P-F60, P-G25) gọi trạng thái đó là «Chưa rà». Câu ở khung đã được chủ dự án giữ ngày 28/12, nên chỉ nêu để P-F60 dùng cùng tên hoặc hỏi lại.
- Khung Phụ rộng theo tỷ lệ thay vì 420 px; lệnh ở đầu khung thay vì menu; mốc ghi bằng giờ lưu; không có «Lượt rà ghi mốc của cả hai bên»: P-B86 đã chốt.
- «Chuyển quyền sửa»: P-F58. «Xem thay đổi nguồn» và bỏ câu «Chưa có cảnh tương ứng…»: P-F59. «Chuẩn bị chương»: P-E35.
- «Cảnh tương ứng»: Lilikan-15 dòng 149 đã để sau đợt 4.
- Hộp đánh dấu đã rà nói «Đổi nguồn…» cả khi mốc không đổi: P-B50 đã có bốn câu thay, P-F59 làm.
- Ở 1.100 px, giờ và ngày của mốc nguồn bị ngắt sang hai dòng («00:00» rồi «01/12»): đầu khung mẫu sẽ thay bằng `DocFrame`.
- Mô-đun tắt chỉ có một câu: ở app thật lệnh sẽ không hiện (P-B50 ca 16).
- Dải chỉ đọc nền hồng: HD-127, P-F42.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
