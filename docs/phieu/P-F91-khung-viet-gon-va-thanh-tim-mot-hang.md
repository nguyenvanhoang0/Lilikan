# P-F91 · Khung viết gọn: đầu khung và thanh Tìm một hàng, thanh nổi đi theo chữ, tab nói đúng đang mở gì

- **Tạo lúc** 2026-12-31 18:15 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Gộp P-F81, P-F83 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án yêu cầu 31/12 17:59, kèm ảnh ba khung và thanh Tìm bị xuống hàng; 18:01 thêm việc bỏ viền focus của vùng viết. TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md). TL sửa 1/1 theo [kiểm định mã nguồn 1/1 3:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0348.md). Hàng 7c và ca 5c, 10 của Phần 2 từ [đối chiếu giao diện 1/1 13:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1313-soan-thao.md). Ca 6b, 6c của Phần 3 từ [đối chiếu giao diện 1/1 14:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1412-soan-thao-tab.md). Ca 11 của Phần 2 từ [đối chiếu giao diện 1/1 15:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1511-cot-cong-cu.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md). TL sửa 1/1 theo [đối chiếu giao diện 1/1 18:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1813-khung-app.md). [đối chiếu giao diện 2/1 5:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0513-phien-ban.md), HD-529, HD-531. TL sửa 2/1 theo [đối chiếu giao diện 2/1 18:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1812-soan-thao.md), HD-577, 578.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**18 mục · khoảng 5.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F91`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 35–192 | 35–192 | 467 |
| 2 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 194–378 | 194–378 | 451 |
| 3 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 280–340 | 280–340 | 141 |
| 4 | `app/src/lib/editor/FindBar.svelte` | dòng 36–75 | 36–75 | 104 |
| 5 | `app/src/lib/editor/FindBar.svelte` | dòng 238–335 | 238–335 | 191 |
| 6 | `app/src/lib/editor/FindBar.svelte` | dòng 378–451 | 378–451 | 133 |
| 7 | `app/src/lib/ui/basic/LineGlyph.svelte` | dòng 1–81 | 1–81 | 363 |
| 8 | `app/src/lib/editor/DocEditor.svelte` | dòng 145–175 | 145–175 | 70 |
| 9 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 50–72 | 50–72 | 517 |
| 10 | `app/src/lib/editor/SelectionBar.svelte` | dòng 1–104 | 1–104 | 392 |
| 11 | `app/src/lib/editor/SelectionLayer.svelte` | dòng 120–220 | 120–220 | 378 |
| 12 | `app/src/lib/ui/overlay/placement.ts` | dòng 1–84 | 1–84 | 489 |
| 13 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 30–60 | 30–60 | 881 |
| 14 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 150–215 | 150–215 | 244 |
| 15 | `app/src/lib/features/studio-tabs/TabStrip.svelte` | dòng 280–330 | 280–330 | 105 |
| 16 | `app/src/app/StudioPage.svelte` | dòng 435–480 | 435–480 | 279 |
| 17 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 70–110 | 70–110 | 102 |
| 18 | `app/src/lib/features/resume/status.ts` | dòng 60–110 | 60–110 | 317 |

## Mục tiêu

Mở ba khung ở cửa sổ 1.440 px: đầu mỗi khung là **một** hàng, có nút hình ngôi sao để đưa vào khung Chính và nút hình bút để nhận quyền sửa. Bấm đúp vào đầu khung Chương 2 thì Chương 2 thành khung Chính. Bấm Ctrl+F: ô tìm, ‹ ›, ⋯, «Thay…», × nằm gọn một hàng. Nay hai nút bằng chữ đẩy đầu khung thành hai hàng, và câu «Nhập chữ cần tìm» đẩy «Thay…» xuống hàng dưới.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | «Đưa vào khung Chính» và «Sửa ở đây» là chữ gạch chân | nút hình ngôi sao rỗng và nút hình bút, cùng cỡ với ⇆ và ×. Tên và phím tắt ở nhãn khi rê chuột, khi nhận focus, và ở `aria-label` («Đưa vào khung Chính», «Sửa ở đây») |
| 1b | Khung Phụ rộng 320 px, tên Chương dài | vẫn một hàng: tên co lại trước, có «…» và chú giải đủ; vẫn thiếu thì «Chỉ đọc» rồi ⇆ nhường chỗ (⇆ còn trong ⋯). Sao, bút, ⋯, × luôn thấy |
| 1d | Khung không có ⋯: khung Chính, khung hồ sơ, khung bản cũ rộng 320 px (còn thêm lệnh khôi phục) | ⇆ và lệnh khôi phục luôn hiện; tên và «Chỉ đọc» co trước |
| 1c | «✎ Đang sửa» dùng ký tự trong chữ | cùng hình bút với nút, vẽ bằng nét |
| 2 | Kho chỉ đọc; khung Tài liệu, khung xem bản cũ | hai nút mờ kèm lý do; không có hai nút, như nay |
| 3 | Không có cách nhanh bằng chuột để đổi khung Chính | bấm đúp vào đầu khung Phụ (tên, nhãn «Phụ», chỗ trống) làm đúng việc của nút sao, kể cả hộp hỏi khi khung Chính đang ở tab khác. Sau đó con trỏ ở bài vừa thành Chính |
| 3b | Bấm đúp vào một nút của đầu khung; vào khung Chính; vào khung Tài liệu hay bản cũ; vào chữ trong bài | không đổi khung; trong bài thì chọn từ như thường |
| 3c | Bấm đúp khi khung Chính còn chữ chưa lưu, hoặc lưu lỗi | lưu xong mới chuyển; lỗi thì giữ nguyên hai khung và báo ở khung cũ, như nút |
| 4 | Thanh Tìm: ô rộng cố định 300 px, cạnh nó có câu «Nhập chữ cần tìm», hay «3 / 12 kết quả trong Chương 1»; thiếu chỗ thì xuống hàng | một hàng: ô tìm co giãn, tối thiểu 120 px; số đếm nằm **trong** ô, sát phải: «3 / 12», «0» khi không có. Chưa gõ thì không ghi gì. Câu đầy đủ vẫn có cho trình đọc màn hình |
| 5 | Bấm «Thay…» | chỉ lúc này có hàng thứ hai: ô «Thay bằng» thẳng dưới ô tìm, rồi «Thay», «Thay tất cả…» |
| 5b | Khung Phụ rộng 320 px đang sửa | vẫn một hàng: «Thay…» dời vào ⋯ |
| 6 | Tìm chỗ khớp nằm sát mép trên | không bị thanh che, cả khi có một hàng và hai hàng |
| 7 | Con trỏ ở vùng viết thì có viền quanh cả bài | bỏ. Ở Soạn thảo do [P-F01](P-F01-bam-giay-trong-la-viet-duoc.md) (#1606) làm; phiếu này làm nốt bài của hồ sơ Wiki và Đối chiếu bản dịch. Tương phản cao và vùng **không** sửa được (không có con trỏ nháy) vẫn giữ viền |
| 8 | Hồ sơ Wiki mở **một mình** trong Soạn thảo cũng nằm trong tờ giấy 827 px (câu của #1606) | không có tờ giấy, dùng hết bề ngang khung (chủ dự án 31/12 22:03); ô bài viết của hồ sơ vẫn giữ bề rộng dễ đọc. Khung có Chương thì giữ tờ giấy |
| 8c | So sánh ở tab riêng rộng 1.176 px nhưng đầu khung và tờ giấy chỉ 827 px ở giữa, đáy còn dải trắng 16 px (HD-531) | khung có So sánh không dựng tờ giấy, đầu khung rộng bằng thân |
| 8d | Tab «v1 · tên dài ↔ đang viết»: chữ tràn qua × và ＋ (HD-529) | tên khung So sánh dùng số phiên bản («v1 ↔ v2») như nút «So sánh» ở hàng; mốc thì giữ giờ. Ô nhãn của mọi tab có `overflow: hidden` |
| 8b | Cài đặt chọn cỡ chữ «Lớn», «Rất lớn», hay phông khác | bề rộng tờ giấy tính theo **cỡ và phông đang chọn** (`--editor-font`, `--editor-font-size`), lề hai bên giữ như cỡ Vừa. Nay tờ giấy luôn 827 px: cỡ «Rất lớn» chữ tràn ra ngoài mép. Ca đo ở bốn cỡ, ba phông |
| 7b | Bài của hồ sơ Wiki còn trống, nhận focus | thấy con trỏ nháy và dòng gợi ý |
| 7c | Tương phản cao: viền focus chạy ra nền bàn, cắt ngang tờ giấy (HD-468) | viền ở **tờ giấy** (`[data-sheet]`) khi bài bên trong có focus |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/lib/editor/FindBar.svelte`, `app/src/lib/editor/DocEditor.svelte` (viền focus), `app/src/lib/ui/basic/LineGlyph.svelte` (hai hình mới), `app/src/lib/features/versions/vi.json` (một câu nhắc «Sửa ở đây»), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Đây là đổi cách gọi lệnh, không đổi luật chuyển khung: mọi lối đi qua cùng `onmain`, `onedit` như nay. Ctrl+Shift+M, Ctrl+Shift+E giữ nguyên; ⋯ của khung Phụ giữ «Đưa vào khung Chính», thêm «Sửa ở đây».
- Dấu ★ ở tab chỉ tab đang giữ khung Chính; nút sao ở đầu khung là sao **rỗng**, cùng dáng.
- Tên truy cập của hai nút giữ đúng chữ cũ, nên bộ thử tìm theo tên không phải đổi. Câu ở cột Phiên bản thành «Bấm nút bút (Sửa ở đây) ở khung của bài…».
- Nhãn nổi dùng lại của [P-F22](P-F22-thanh-dieu-huong-ro-dang-o-dau.md).
- L2, L3, A0 vẽ hai nút bằng chữ và thanh Tìm có câu cạnh ô: ghi Chỗ lệch.
- #1606 (P-F01), #1435 ([P-E87](P-E87-che-do-tap-trung.md)) cũng sửa `DocFrame`, `FindBar`, `DocEditor`; [P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md) thêm lựa chọn vào ⋯ của thanh Tìm: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; hai và ba khung; Có khe, Liền khung.
- **Ngoài miền:** kéo thả để đổi khung; bấm đúp ở hàng tab (đang là đổi tên tab).

## Phần 2 · Thanh nổi khi bôi chữ: đi theo chữ, Esc tắt được, nói đúng lý do (từ P-F81 cũ)

### Mục tiêu

Bôi một câu ở đoạn 2 rồi lăn chuột xuống: thanh nổi đi theo câu đó và ẩn khi câu ra khỏi khung, cuộn về thì hiện lại. Bấm Esc: thanh tắt, chữ vẫn đang bôi. Nay thanh đứng yên, đè lên dải tên cửa sổ hoặc thanh trạng thái, và Esc không tắt được.

### Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Cuộn quá vùng chọn: thanh nằm trên dải tên cửa sổ, chỗ đó không kéo được cửa sổ | thanh chỉ nằm trong vùng khung viết (`[data-frame-body]`); vùng chọn ra hẳn ngoài thì ẩn, về thì hiện |
| 1b | Focus đang ở nút của thanh, lăn chuột cho thanh ẩn | focus về bài, không cuộn; gõ tiếp không mất chữ |
| 1c | Menu Ngoặc, hoặc hộp «Tạo cảnh từ vùng chọn» mở **từ nút của thanh**, rồi cuộn | menu đóng theo thanh; hộp đó đang mở thì thanh không ẩn |
| 2 | Ctrl+A ở Chương dài: thanh che «Đã lưu trên máy», số tiếng | vùng chọn cao hơn khung thì thanh ở mép trong của khung |
| 3 | Hai cột, bôi ở khung phụ | thanh ở trong khung phụ, không lấn sang khung kia |
| 4 | Esc khi con trỏ ở bài: thanh còn nguyên | tắt thanh, giữ vùng chọn, focus ở bài; bôi lại thì hiện lại. Esc lần hai theo luật sẵn có của trình soạn |
| 5 | Esc khi đang ghép Telex, khi thanh Tìm hay menu đang mở | việc đó nhận Esc trước |
| 5b | Đang Tập trung, thanh ẩn vì cuộn, bấm Esc | thanh ẩn không tính là đang mở: Esc đi thẳng tới việc kế |
| 5c | Bôi chữ, Ctrl+K: phải Esc hai lần mới đóng hộp Liên kết (HD-466) | thanh nổi ẩn khi hộp mở mà **không** mở từ nút của thanh; một Esc đóng hộp, vùng chọn còn |
| 6 | Kho chỉ đọc: nút «Tìm» mờ, ghi «Kho chỉ đọc» dù Ctrl+F vẫn tìm được | nút «Tìm» chạy như Ctrl+F; «Thay» vẫn mờ kèm lý do |
| 7 | «Kiểu đoạn: Kiểu đoạn» khi chưa có tên kiểu | chỉ ghi «Kiểu đoạn» |
| 8 | Khung chỉ đọc có một nút «Chép» trong ô rộng 216 px | thanh ôm sát nút: dùng `autoWidth` của [P-F75](P-F75-phim-ngoac-va-tu-dong-dong-ngoac.md), ở đây chỉ thêm ca thử |
| 9 | Menu Bố cục mở lần đầu sau khi đổi bố cục: mép phải vượt nút 110 px, che cột công cụ; lần hai thì đúng (HD-319) | `Floating` đặt lại `left` về 0 trước khi đo bề rộng |
| 10 | Tập trung ở đầu Chương: dải lỗi lưu và thanh Tìm cách thanh định dạng 104 px (HD-467) | hai dải đứng ngay dưới thanh định dạng, khoảng giữ chỗ (`--focus-lead`) nằm dưới chúng; dòng đang viết không nhảy quá chiều cao dải |
| 10b | Tập trung, đưa chuột lên mép trên: dải khung trượt xuống không có bóng, ở chủ đề Tối và Tương phản cao lẫn vào thanh định dạng (HD-484) | dải có bóng của lớp nổi; Tương phản cao: `--color-rail-line` là `CanvasText`, cả lúc thường |
| 12 | Mở v1 khi đang viết v2: khung không sửa được mà không nói; nút định dạng mờ, chú giải vẫn «Đậm (Ctrl+B)» (HD-577) | `formatLock` có thêm lý do thứ tư từ `isBehind()`: «Đậm (Ctrl+B) · Đang viết ở v2». Dải ghi «Bạn đang viết v2. Khung này mở v1, chỉ để đọc.»; mở xong thì focus ở «Mở v2» |
| 13 | Cửa sổ 1.100 px, mở cột nào cũng mất «Định dạng khác» và «Tìm» vào ⋯ (HD-578) | thiếu chỗ thì bỏ nhãn chữ của «Chèn», «Định dạng khác», «Tìm» trước, còn thiếu mới dồn nút; giữ tên mới. Nút ⋯ đậm như nút dùng được. Ca đo ở 1.100 px có cột |
| 11 | Đang Tập trung, Bảng lệnh › «Thêm cảnh dự kiến», «Phiên bản…», hoặc Ctrl+Shift+L (HD-472): cột đang cất nên không thấy gì, tên cảnh gõ tiếp rơi vào **bản văn** | cả ba thoát Tập trung trước rồi mới chạy, qua `outsideFocus` như «Gắn cảnh» |

### Phạm vi sửa

`app/src/lib/editor/` (`SelectionBar`, `SelectionLayer`, `FormatBar`, `format-items.ts`), `app/src/lib/features/studio-tabs/DocFrame.svelte` (ca 10), `app/src/lib/ui/overlay/` (`placement.ts`, `Floating.svelte`), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Ca 4: trình soạn đánh dấu mọi phím Esc là đã xử lý, nên phải nghe trước nó. Ca thử bấm Esc với focus **ở vùng viết**; ca cũ chỉ thử khi focus ở nút của thanh.
- Ca 6 đổi chốt 28/12 (#834) cho riêng nút «Tìm».
- #1435 (P-E87) sửa cùng hàm Esc khi Tập trung: bên gộp sau lấy `main`.
- Nền thanh trùng nền giấy là chủ ý, giữ như nay; thiết kế vẽ nền đậm: ghi Chỗ lệch.
- Chỉ thanh bị giữ trong khung viết; menu mở từ thanh vẫn được ra ngoài khung.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi các nút trên thanh.

## Phần 3 · Tab của Soạn thảo: nói đúng đang mở gì, của Truyện nào; cột công cụ không lẫn Chương khác (từ P-F83 cũ)

### Mục tiêu

Mở Thuật ngữ bản dịch ở một tab: cột công cụ của Chương ẩn đi, không còn bấm «Phiên bản» mà ra bảng của Chương ở tab khác. Mở «Cầu Bến Gió» của Truyện khác bên cạnh: nhãn tab ghi «Cầu Bến Gió · Mùa gió chướng».

### Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Tab Hành trình viết, Thuật ngữ vẫn mang cột công cụ của Chương ở tab khác, có cả «Đặt làm bản chính…» (HD-316) | tab đang mở là một màn thì cột ẩn hẳn; về tab viết thì cột và bảng đang mở như trước |
| 2 | Tab có Chương của Truyện khác chỉ ghi tên Chương (HD-317) | «Cầu Bến Gió · Mùa gió chướng» ở nhãn, chú giải, danh sách tab thừa; tab tác giả đã đặt tên thì chỉ thêm ở chú giải |
| 3 | Danh sách tab thừa ra «Tab mới 10, 11, 2, 3»; nút ghi «Chưa chọn» (HD-318) | đúng thứ tự tab; bỏ «Chưa chọn». `Picker` nhận hai cờ, chỗ dùng khác giữ như nay |
| 4 | Tiêu đề menu Bố cục in hoa dài 480 px khi thiếu chỗ (HD-319) | tiêu đề ngắn; «Đang hiện 1 khung vì cửa sổ chưa đủ rộng» ở một dòng phụ |
| 5 | Ctrl+W rồi Enter mở hộp Chọn Chương, dù nút «Viết tiếp» đứng trước (HD-320) | đọc xong điểm Viết tiếp thì focus ở «Viết tiếp», là nút chính, chỉ có ở ô đầu; tác giả đã bấm phím hay chuột thì không dời focus |
| 6 | Kho chỉ đọc: thanh trạng thái ghi «✎ Quyền sửa», đóng tab có «Lưu và đóng tab» (HD-321) | ẩn mục Quyền sửa; hộp không có câu lưu, nút là «Đóng tab» |
| 6b | Viết ở «Mười ba», mở «Cầu Bến Gió» đọc lại rồi đóng tab: hộp hứa «Viết tiếp vẫn mở lại đúng bản và vị trí này» mà Viết tiếp mở «Mười ba» (HD-470) | giữ câu hứa chỉ khi điểm Viết tiếp đang ở đúng bài này; khác thì «Viết tiếp sẽ mở «Mười ba», bài sửa gần nhất.» A0 ghi câu cũ: ghi Chỗ lệch |
| 6c | Mở lại app vào tab trống, tab Hành trình viết, hoặc kho chỉ đọc: con trỏ ở `body` (HD-471) | dựng xong mà focus còn ở `body` thì gọi `focusContent`, như khi đổi tab lúc app đang chạy |
| 7 | Ở tab Hành trình viết, thanh trạng thái vẫn ghi số tiếng, đoạn, phiên bản của Chương ở tab khác; bấm «3 tiếng» thì mở cột của Chương đó (HD-331) | tab đang mở là một màn thì thanh chỉ còn trạng thái lưu, tên màn và phần sao lưu |

### Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/app/StudioPage.svelte`, `app/src/app/StudioStatus.svelte`, `app/src/lib/ui/overlay/Picker.svelte`, `app/src/lib/features/resume/status.ts`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Ca 1 khi [P-F19](P-F19-trang-ung-dung-thanh-tab.md) đưa Tìm kiếm, Cài đặt thành tab: cùng luật, xét theo loại tab, không liệt kê từng màn.
- Ca 2: Truyện «khác» là khác Truyện của bản chính; tab hai Chương của hai Truyện thì ghi cả hai.
- Chỗ lệch bề rộng ở lần mở đầu của menu làm ở Phần 2.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; 14 tab.
- **Ngoài miền:** nhớ tab khi mở lại app ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1b, 4, 5b đo bằng chiều cao đầu khung và thanh Tìm.
- [ ] Đi hết Mục tiêu chỉ bằng bàn phím, trừ bấm đúp.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1, 2, 4, 6 đỏ trước khi sửa.
- [ ] Phần 2: Bộ thử của P-F03, P-F75 đạt, trừ ca nêu ở Hợp đồng, kể tên ở Bàn giao.
- [ ] Phần 2: **Người kiểm:** thử trên Windows với kho thật.
- [ ] Phần 3: Mọi ca của Bảng ca, đỏ trước khi sửa.
- [ ] Phần 3: **Người kiểm:** thử trên Windows với kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi vai trò của các khung; đổi cách tìm.

## Bàn giao

Điền trước khi mở PR.
