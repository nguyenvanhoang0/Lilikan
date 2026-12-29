# Đối chiếu giao diện · Ý tưởng · 30/12/2026 06:10 (UTC+07:00)

- **Main** 82a2879c9c1bb15bce5c054a43cdda5645da567d
- **Chuẩn dùng** theo bản sao: A26 mục 1 (tab Ý tưởng), 4, 6, 7; A1.1 mục 6 (Tình huống chung); M03 chỉ dùng cho chỗ A26 không vẽ. Canvas gốc đang ở `1798562687-fc68`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu: `#/p/ideas`, tab Ý tưởng ở Thư viện, và bản mẫu `#/p/ideas-sample` để so.
  - 1440 × 900 và 1100 × 900; ảnh ở Sáng, Ngà, Tối; đo viền ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Tình huống: 5 ý, 65 ý, rỗng, không khớp, đang đọc, kho bận lúc đọc và lúc ghi, kho chỉ đọc, xem Lưu trữ, Ý tưởng tắt, vòng đời bật và tắt.
  - Hộp Ghi ý, Gắn nơi dùng, Quản lý tag, Bỏ tag; menu ⋯; cột chi tiết với 0, 2, 7 tag và 0, 2 nơi dùng. Tab, Enter, Esc, chỗ con trỏ về sau khi đóng, lưu trữ, gỡ, thử lại.
- **Chưa xem** Windows/WebView2; gõ Telex thật; lõi thật (lỗi được giả ở cầu mẫu); hộp đổi tên tag; nơi dùng ở Lưu trữ hay đã mất (chỉ biết có ca thử).
- **Tóm tắt** Lệch đáng sửa nhất: đổi vòng đời mà lưu lỗi thì cột vẫn hiện giá trị chưa lưu, mọi nút mờ, câu báo nằm ngoài khung nhìn. 🔴 1 · 🟠 4 · 🟡 5.

## Sai lệch

«A26», «A1.1» là bản chữ ở `docs/thiet-ke/van-ban/`; «A26 HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`. Tệp app nằm ở `app/src/lib/features/ideas/` nếu không ghi khác. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

P-T25 sẽ vẽ lại danh sách ở A26. HD-130, HD-131, HD-133, HD-135 không phụ thuộc hình danh sách, nên không cần chờ.

### HD-130 · 🔴 · Đổi vòng đời mà lưu lỗi: cột vẫn hiện giá trị chưa lưu, mọi nút khóa

- **Thiết kế** A1.1 mục 6, hàng «Kho đang bận»: câu báo «và Thử lại tại chỗ. Chưa có gì bị đổi».
- **App** Ý đang «Giữ», chọn «Để sau», lệnh ghi trả `db.busy`:
  - Cột chi tiết hiện «Vòng đời: Để sau». Hàng trong danh sách và kho vẫn là «Giữ».
  - Ô Vòng đời, «Gắn nơi dùng…», «Lưu trữ» mờ; nút bỏ và thêm tag biến mất. Trong cột không có câu nào nói vì sao. Mở ý khác rồi quay lại thì ô về «Giữ», nhưng các nút vẫn khóa.
  - Nguyên nhân: `Dropdown` tự đổi giá trị của mình khi chọn (`app/src/lib/ui/overlay/Dropdown.svelte:89`), còn `VaultIdeas.svelte:691–697` không trả lại khi lỗi. `locked` (`:83`) khóa cả cột tới khi bấm «Thử lại».
- **Hại** Tác giả tin là đã đổi, trong khi chưa. Ở Thư viện, câu báo và nút «Thử lại» nằm phía trên khung nhìn (HD-131), nên cột trông như hỏng.
- **Cách thấy lại** `lilikanSample.faults.push({command:"ideaLifecycleSet",code:"db.busy"})` rồi đổi vòng đời; cần `idea.review` bật.
- **Đề xuất** Lỗi thì trả ô về giá trị đã lưu; câu báo và «Thử lại» đặt ngay trong cột. `VaultUses.svelte` đã làm đúng cả hai việc này cho nơi dùng, dùng lại cách đó.
- **Phiếu đã dựng** P-B46. P-F11 bật sẵn vòng đời cho Truyện mới, nên lỗi này sẽ gặp nhiều hơn.

### HD-131 · 🟠 · Câu báo lỗi nằm ở đầu trang, ngoài khung nhìn

- **Thiết kế** A1.1 mục 6: «Thử lại tại chỗ».
- **App** Mọi lỗi mở ý, lưu trữ, tag, vòng đời đều vẽ ở đầu vùng danh sách (`VaultIdeas.svelte:478–495`). Đo ở tab Ý tưởng của Thư viện:

| Thao tác | Cửa sổ | Câu báo cách mép trên |
|---|---|---|
| «Mở ý» ở hàng 41, lỗi | 1.440 | −1.819 px |
| «Mở ý» ở hàng 17, lỗi | 1.100 | −571 px |
| «Lưu trữ» ở hàng 21, lỗi | 1.100 | −641 px |

- **Hại** Bấm «Mở ý», màn không đổi gì; cột bên phải vẫn là ý cũ. Tác giả không biết có lỗi.
- **Đề xuất** Lỗi của ý đang mở báo trong cột. Lỗi mở ý báo ở cột, hoặc bằng thông báo nổi có «Thử lại». Đầu danh sách chỉ dành cho lỗi đọc danh sách.
- **Phiếu đã dựng** P-B46, P-E06.

### HD-132 · 🟠 · Đổi bộ lọc hay gõ tìm: danh sách nhảy 66 px, hàng cũ nằm dưới bộ lọc mới

- **Thiết kế** A1.1 mục 6, «Đang tải»: 3–5 hàng chờ, giữ tiêu đề cột và thanh công cụ, có `aria-busy`.
- **App** `VaultIdeas.svelte:577` chèn dòng «Đang đọc ý tưởng…» vào giữa thanh công cụ và bảng. Hàng đầu tụt từ y 210 xuống 276 (1.440 px), từ 250 xuống 316 (1.100 px), đọc xong lại nhảy lên. Trong lúc đó bộ lọc đã ghi «Để sau» mà năm hàng cũ, đủ mọi vòng đời, vẫn rõ và bấm được; không có `aria-busy`.
- **Đề xuất** Giữ hàng cũ nhưng mờ đi, có `aria-busy`, không chèn dòng; lần đầu thì vẽ hàng chờ. Thêm vào Phần 2 của P-E79, vì phiếu đó đã sửa phần đọc ở `ideas/`. Phần 1 của P-E79 chỉ sửa `LoadingState`, mà màn này không dùng.
- **Phiếu đã dựng** P-B46. Bản mẫu P-B68 có hàng chờ đúng thiết kế.

### HD-133 · 🟠 · Mỗi tag là một dòng có nút dài «Bỏ tag Nhân vật khỏi ý»

- **Thiết kế** M03: thẻ nhỏ «Nhân vật ✕». P-B68 chốt «tag có × và «Thêm tag…»», bản mẫu làm đúng: thẻ bo tròn cao 24 px, nằm ngang hàng.
- **App** `VaultIdeas.svelte:699–708` lấy nhãn dành cho trình đọc màn hình làm chữ của nút. Mỗi tag chiếm 44 px, nút rộng 159 đến 195 px. Ý có 7 tag thì «Nơi dùng» tụt xuống y 804 ở cửa sổ cao 900 px, «Lưu trữ» ra ngoài khung nhìn.
- **Đề xuất** Dùng lại khối tag của `IdeaDetail.svelte:200–216`: chữ «×», nhãn đầy đủ để ở `aria-label` và `title`.
- **Phiếu đã dựng** P-B46. P-F17 lấy `IdeaDetail.svelte` làm mẫu cho tag của Wiki, nên hai nơi sẽ khác nhau nếu không sửa.

### HD-134 · 🟠 · Ý ghi bằng «Ghi ý» hiện cùng một câu hai lần

- **Thiết kế** A26 HTML dòng 531: dòng đậm là tên, dòng nhỏ là nội dung khác tên. M03 chỉ in nội dung một lần.
- **App** Hộp «Ghi ý» không hỏi tên, cột chi tiết cũng không có chỗ đặt tên. `display_title` khi đó là dòng đầu của nội dung, còn dòng nhỏ lại in nội dung từ đầu (`VaultIdeas.svelte:594`). Ghi «Hạnh giấu lá thư trong mái chèo» thì hàng có đúng câu đó hai lần; ý một dòng nào cũng vậy.
- **Đề xuất** Không có tên thì dòng nhỏ in phần sau dòng đầu; hết chữ thì bỏ dòng nhỏ. Không cần thêm ô tên, vì đặc tả 09 chỉ đòi nội dung.
- **Phiếu đã dựng** P-B46. Bảng Ý tưởng cạnh bản văn của P-E29 cũng dùng `display_title`, nên xem cùng lúc.

### HD-135 · 🟡 · Bốn chỗ bấm xong thì con trỏ về `body`

- **Thiết kế** A26 mục 6, hàng Ý tưởng: «Đóng chi tiết giữ lọc, focus hàng».
- **App** Con trỏ về `body` sau: «Lưu trữ» (thành công hay lỗi); Hoàn tác lưu trữ; «Đóng chi tiết» khi ý không còn trong danh sách đang lọc (`:275–285`); «Thử lại» khi đọc danh sách lỗi. Đổi vòng đời hay bỏ tag thì con trỏ nhảy lên tiêu đề cột.
- **Đề xuất** Hàng không còn thì về ô tìm, như `closeDetail` của bản mẫu. Lưu trữ xong thì về hàng kế. Bỏ tag thì về tiêu đề «Tag», như P-B68.
- **Phiếu đã dựng** P-B46.

### HD-136 · 🟡 · Trống, lỗi, tắt chưa theo Tình huống chung

| Tình huống | A1.1 mục 6, A26 | App |
|---|---|---|
| Trống lần đầu | «Không hiện bộ lọc»; một nút | Ô tìm và bốn bộ lọc vẫn hiện, có hai nút «Ghi ý» |
| Đọc danh sách lỗi | Khung có câu phụ «Danh sách chưa đọc xong; chưa có gì bị đổi.» | Chữ trần 14 px, không khung, không nền, không biểu tượng, nằm trên thanh công cụ |
| Ý tưởng tắt | «một dòng chỉ chỗ bật lại» | «Tính năng này đang tắt ở đây.», không nói bật ở đâu |

- **Đề xuất** Sửa cùng lượt với HD-131. P-B68 đã chốt dải `ViewStateNotice` thay khung, nhưng màn thật không dùng dải đó. Vẫn cho đọc danh sách khi tắt là đúng P-B46.
- **Phiếu đã dựng** P-B46, P-B68. MD-29 mới nói tới câu của ô Vòng đời.

### HD-137 · 🟡 · Ô «Nội dung» gần như không có viền; trong hộp «Ghi ý» trông như ô bị khóa

- **Thiết kế** A1.1 dòng 8: viền điều khiển từ 3 : 1. A26 HTML dòng 217: ô nhập nền `--surface`, viền 1,5 px `--ctl`.
- **App** `VaultIdeas.svelte:953–964` tự vẽ `textarea` bằng `--color-line`: 1,35 (Sáng), 1,28 (Ngà), 1,32 (Đồng cỏ), 1,33 (Giấy ấm), 1,61 (Tối). Trong hộp «Ghi ý», nền ô là xám `rgb(243, 245, 242)` trên hộp trắng, giống nút «Ghi ý» đang mờ ngay dưới. Ô «Nơi chứa» dính sát mép dưới ô nội dung, cách 0 px; A26 HTML dòng 216 cách 14 px.
- **Đề xuất** Nền `--color-paper`, viền `--color-control-line`, cách `--space-3`. P-F42 hàng 4 chỉ sửa `TextField`, nên thêm hai `textarea` này vào đó hoặc vào P-F11 (đang sửa cùng hộp).
- **Phiếu đã dựng** P-B46.

### HD-138 · 🟡 · Số đo và cỡ chữ của cột chi tiết, thanh công cụ

| Chỗ | A26 HTML | App |
|---|---|---|
| Nút đóng cột | «×», 32 px (dòng 554, 290) | «Đóng chi tiết», 118 px; tên ý còn 209 px nên xuống hai dòng |
| Dòng dưới tên ý | 12 px, màu mờ, có tag và vòng đời (dòng 332, 821) | 11,67 px, màu chữ chính, chỉ có nơi chứa |
| Tiêu đề «Tag» và «Nơi dùng» | cùng 13 px (dòng 337) | «Tag» 14 px đậm 700; «Nơi dùng» 12,5 px đậm 600 |
| Tên ý | 15 px (dòng 331) | 15 px, đậm 700; bản mẫu và các tên khác là 600 |
| Ô «Vòng đời» trong cột | A26 không vẽ; mũi tên dropdown ở mép phải | rộng 335 px, mũi tên ở giữa, cách mép phải 227 px |
| «Lưu trữ» | A26 không vẽ | rộng 335 px, to hơn nút chính «Gắn nơi dùng…» (137 px) |
| Số ý và «Hiện thêm» | 13 px, màu mờ, cách 12 px (dòng 199) | 14 px, màu chữ chính, dính liền nút |
| Xem Lưu trữ | một hàng | câu dưới ô tìm đẩy ô tìm lên 23 px so với bốn bộ lọc |

- **Đề xuất** Các dòng trong cột: dùng kiểu đã có ở `IdeaDetail.svelte`. «Lưu trữ» đưa vào ⋯ của cột hoặc rộng theo chữ. Các dòng của danh sách chờ P-T25.
- **Phiếu đã dựng** P-B46, P-E06.

### HD-139 · 🟡 · Bốn phần của A26 chưa có phiếu nào nhận

- **Thiết kế** A26 dòng 302 và menu ⋯: «Lưu bộ lọc này…», «Chọn nhiều ý…», Ưu tiên. A26 mục 5, 8: dòng gợi ý «Bà Năm» chưa có hồ sơ, kèm Tạo hồ sơ…, Bỏ qua, Để sau.
- **App** Không có, đúng như P-B46 và P-E06 ghi. Đã tìm trong `docs/phieu/` và Kế hoạch (tài liệu 15): P-G04 chỉ gợi ý tên trong Chương; P-E46 chỉ đưa ý vào hồ sơ; ba lệnh kia không phiếu nào nhắc ngoài P-B68.
- **Đề xuất** Ba lệnh kia là IDEA-09, mức Nâng cao (tài liệu 09 dòng 596): ghi một dòng «sau bản đầu» ở Kế hoạch. Gợi ý tên: TL chọn làm cùng P-E46 hay để sau.
- **Phiếu đã dựng** P-B68 (bản mẫu có gợi ý tên).

## Đã khớp

- **Danh sách:** đúng ba cột và nút «Mở ý»; hàng 52 px; tỉ lệ cột 1,7 : 1 : 1; hàng đang mở có nền chọn. Bốn bộ lọc đúng thứ tự; «Ghi ý» là nút chính; ⋯ có «Quản lý tag…».
- **Cột chi tiết:** 360 px, bên phải, đứng yên khi cuộn; ở 1.100 px danh sách còn 523 px, không cuộn ngang trang.
- **Nơi dùng:** ba trạng thái, ⋯ có «Gỡ nơi dùng này», «2 nơi»; gắn ra «Tham khảo», có Hoàn tác; gỡ xong con trỏ về tiêu đề «Nơi dùng». Tên cảnh là chữ thường, chờ P-E59.
- **Hộp:** Gắn nơi dùng 480 px, nút chính luôn trong hộp; Quản lý tag theo phạm vi; Bỏ tag nêu đúng 2 ý và nói không hoàn tác được.
- **Chữ:** không khớp, trống lần đầu, tên cột, tên bộ lọc đúng A26. «Bỏ lọc» xong con trỏ về ô tìm.
- **Kho chỉ đọc:** nút ghi mờ, vẫn đọc và mở được.
- **Nợ hình** P-B46, P-E06: đã xem danh sách, cột, hộp ghi ý, hộp gắn, hộp tag, menu ⋯, rỗng, lỗi trên Chromium; lệch ở các mục trên, còn lại khớp. P-B68: phần dùng chung đã xem; chín tình huống của bản mẫu chưa xem lại. Cả ba chưa xem ở 840 px, 1.280 px và WebView2.
- **Đã chốt khác thiết kế, không ghi:** «Hiện thêm» thay số trang, bộ lọc Phạm vi theo từng Truyện, đọc được khi Ý tưởng tắt (P-B46); 360 px, ô nội dung, nhãn bộ lọc, không kính lúp, hộp gắn không có Quyển (P-B68).
- **Đã có phiếu, không ghi:** con trỏ và Esc ở hộp «Ghi ý», vòng đời bật sẵn (P-F11); «Sao chép để dùng riêng…» (P-F12); Duyệt nhanh, ẩn ô Vòng đời khi tắt (P-E61); dải báo chỉ đọc, tab dính đầu trang (P-E73); viền ô tìm (HD-126, P-F42); tìm bằng vài từ (P-G02).

## Mục cũ của màn này

Không có, đây là lần soát đầu.
