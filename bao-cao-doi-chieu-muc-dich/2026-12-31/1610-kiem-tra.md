# Đối chiếu mục đích · Kiểm tra trong lúc viết: giúp mà không chê văn, không ngắt mạch · 2026-12-31 16:10

- **Tạo lúc** 2026-12-31 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 15:12](../2026-12-30/1512-kiem-tra.md).
- **Main** aa2b45b9271fa4777ba7bf26264be2695e4aa507 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: người kể gọi nhân vật là «nàng», «gã», «lão» thì chính các chữ đó đứng đầu danh sách từ lặp. 0 🔴, 3 🟠, 2 🟡, không có câu hỏi mới. Sáu trong bảy mục của lượt trước đã sửa ở P-E27 (#1497). Nên thêm các mục dưới vào P-F79 trước khi có người nhận, vì phiếu đó đang ghi «Không làm: Đổi luật tìm từ lặp».

**Cách kiểm.** Lần này cột đã nằm trong Soạn thảo thật, nên đi thử ở đó: hai Truyện, năm Chương, gõ bài, mở Kiểm tra, bỏ qua, sang Chương khác (Chromium 1440x900, bộ lệnh mẫu). Chạy thêm bộ tính thật (`checks.ts`, ngưỡng tiếng Việt) trên hơn ba mươi đoạn ngắn. Bộ thử có sẵn: 24 ca của `checks.test.js` và 4 ca chọn ở `writing-checks.spec.js` đều đạt.

**Chưa kiểm:** cửa sổ Tauri, Windows, Telex; chủ đề và bề rộng khác (việc của prompt A). Chưa có Chương truyện thật dài nên không biết một Chương 3.000 tiếng ra bao nhiêu dòng. Các đoạn thử do người soát viết để gặp đúng tình huống, trừ đoạn mở đầu «Chí Phèo» (Nam Cao, 1941) chép theo trí nhớ.

**Kiểu tác giả đã đi thử:** người viết theo mạch, chưa có hồ sơ nào; người viết truyện cổ trang; người đã lập hồ sơ nhân vật, đang đọc lại.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Viết, không mở Kiểm tra | Không gạch chữ, không hộp, không con số nào trên cột công cụ | Không |
| Đoạn cổ trang 135 tiếng, mở Kiểm tra | 9 dòng từ lặp; hai dòng đầu là «nàng» × 7, «gã» × 5 | Có (MD-279) |
| Lời ru 48 tiếng, một câu hát lặp ba lần có chủ ý | 8 dòng; bỏ qua cả câu hát rồi vẫn còn 7 | Có (MD-280) |
| Có hồ sơ Hạnh, gõ nhầm thành «Hạn», «Hanh», «Hạnhh» | «Hạnh · 2 chỗ khớp tên», không nói gì về ba chỗ kia | Có (MD-281) |
| Câu 57 tiếng có chủ ý, bấm Bỏ qua | «Câu dài nhất 57 tiếng», ngay dưới là «Không có câu quá 40…» | Có (MD-282) |
| Bài thơ tám câu trong một đoạn | «Câu 56 tiếng» | Có (MD-283) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem lại thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «04», «09» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Tổng hợp» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo mạch cần app im lúc soạn và gom lỗi khi mình hỏi, để không đứt mạch | Hồ sơ `:90`, `:340`; 04 `:94` | **Đạt** | Cột đóng thì không báo gì. Tắt được từng loại, mở lại app vẫn tắt |
| 2 | Tác giả đang sửa cần thấy câu, đoạn dài và bấm tới, để tự quyết có tách không | 09 `:359` | **Đạt một phần** | Dấu lửng, «TP.», «PGS.» nay đếm đúng. Còn thơ: MD-283; câu báo sau khi bỏ qua: MD-282 |
| 3 | Tác giả đọc lại cần thấy từ, cụm lặp gần nhau mà không lẫn từ riêng của truyện, để sửa cho gọn | 09 `:360`; 04 `:94` | **Đạt một phần** | Có chữ bên cạnh từng chỗ, sửa một chữ các chữ khác còn tô. MD-279 |
| 4 | Tác giả cố ý lặp cần bỏ qua một lần và không bị nhắc lại khi bản văn không đổi | Hồ sơ `:314`; LD `01:34` | **Đạt một phần** | Đúng với từ đơn, còn sau khi mở lại app. Với cụm từ: MD-280 |
| 5 | Tác giả sợ mất giọng riêng cần app chỉ ra chỗ, không khuyên viết lại | LD `06:56` | **Đạt** | Mọi dòng chỉ nêu số và chỗ |
| 6 | Tác giả rà câu chữ cần app chỉ các lỗi dễ xác định, gồm lặp từ và tên riêng | LD `06:48` | **Thiếu** phần tên riêng | MD-281 |
| 7 | Tác giả gán nhãn đoạn cần xem tỷ lệ thoại, suy nghĩ, thông tin và phần chưa gán | 09 `:362`, `:364`; Tổng hợp `:276` | **Chưa tới** | MD-170: Kế hoạch đợt 5 và 6, mục 4 câu 6, chờ chủ dự án |

## Phát hiện

### MD-279 · 🟠 · «Nàng», «chàng», «gã», «lão» bị báo là từ lặp; «cô», «anh», «hắn» thì không

- **Tài liệu muốn:** báo từ lặp để tác giả sửa, và không lẫn từ riêng của truyện (09 `:360`; 04 `:94`). Thiết kế ghi hư từ không tính (A0 `:4541`).
- **Hiện đang:** danh sách hư từ có «ông, bà, cô, anh, hắn, nó, họ, tôi…» nhưng thiếu các chữ gọi người khác (`function-words.ts:4`). Đã thử từng chữ, ba lần trong 15 tiếng: «nàng, chàng, gã, lão, thị, y, mụ, ả, ngài, ngươi, thầy, dì, cụ, mợ, thím, tao, mày» đều bị báo.

  | Cùng một đoạn, chỉ đổi cách gọi | Số dòng từ lặp |
  |---|---|
  | nàng, chàng, gã, lão | 9; có «nàng» × 7, «gã» × 5, «lão» × 3, «chàng» × 3 |
  | cô, anh, hắn, ông | 6; không dòng nào là chữ gọi người |

- **Tác giả gặp gì:** người viết cổ trang, tiên hiệp, hay truyện làng quê kiểu Nam Cao mở Kiểm tra ở Chương nào cũng thấy hai, ba dòng đầu là chữ gọi nhân vật, thứ không thể không lặp. Cột chỉ hiện năm dòng, nên chữ lặp thật như «bàn» bị đẩy vào «Xem thêm». Bỏ qua «Cả Truyện» được, nhưng phải làm cho từng chữ và làm lại ở mỗi Truyện.
- **Đề xuất nhỏ nhất:** thêm 17 chữ trên vào danh sách. Vài chữ còn nghĩa khác («thị trấn», «dụng cụ»), nhưng danh sách nay cũng đã có «chú», «con» theo cách đó.
- **Phiếu hoặc bảng phải đổi:** một ca ở P-F79, và nới dòng «Không làm» của phiếu.
- **Ai quyết:** TL.

### MD-280 · 🟠 · Một câu cố ý lặp ba lần ra một dòng cho cả câu và một dòng cho từng tiếng

- **Tài liệu muốn:** tác giả đánh dấu dụng ý thì «không cảnh báo lặp lại vô ích» (Hồ sơ `:314`).
- **Hiện đang:** cụm ngắn nằm trong cụm dài thì không báo riêng (P-B98 `:58`, Bàn giao), nhưng từng tiếng trong cụm vẫn được đếm như từ lặp (`checks.ts:199`, `:200`), kể cả khi cụm đã bỏ qua. Đã thử trên Soạn thảo:

  | Bài | App báo |
  |---|---|
  | Lời ru, «Ầu ơ, gió đưa cây cải về trời» ba lần | 8 dòng: cả cụm, rồi «ầu», «ơ», «gió», «đưa», «cây», «cải», «trời» |
  | «Trời đất quỷ thần ơi» ba lần trong 46 tiếng | 5 dòng |
  | «chiếc hộp gỗ mun» ba lần trong 32 tiếng | 4 dòng |

- **Tác giả gặp gì:** câu hát, câu cửa miệng, lời thề nhắc lại đều là chủ ý. Bấm Bỏ qua cả câu, chọn «Chương này», số từ 8 còn 7. Muốn sạch phải làm thêm bảy lượt, mỗi lượt hai lần bấm, và danh sách «Đã bỏ qua» dài thêm bảy dòng.
- **Đề xuất nhỏ nhất:** tiếng nào mà mọi lần trong khoảng đều nằm trong một cụm đang báo hay đã bỏ qua thì không báo riêng. Còn đủ ba lần ở ngoài cụm thì vẫn báo. Loại «Cụm từ lặp lại» đang tắt thì giữ như nay.
- **Phiếu hoặc bảng phải đổi:** một ca ở P-F79 (ba bài trên), và nới dòng «Không làm».
- **Ai quyết:** TL.

### MD-281 · 🟠 · Gõ nhầm tên nhân vật thì không nơi nào chỉ ra; chưa phiếu nào nhận

- **Tài liệu muốn:** «Rà các lỗi dễ xác định như lặp từ và tên riêng» (LD `06:48`).
- **Hiện đang:** mục Từ khóa Wiki chỉ đếm chỗ khớp đúng tên. Có hồ sơ «Hạnh», bài có «mặt Hạn», «cho Hanh», «còn Hạnhh»: app ghi «Hạnh · 2 chỗ khớp tên» và thôi. Các phiếu sau cũng không nói tới: P-K05 `:36` đòi khớp đúng dấu, P-E48 ca 6 chỉ gợi ý cụm gặp từ ba lần, còn chữ gõ nhầm thường chỉ gặp một lần. 09 `:361` để «tìm gần đúng» ở phần mở rộng, nhưng Kế hoạch đợt 6 không có dòng nào nhận.
- **Tác giả gặp gì:** đọc lại Chương 40 trước khi đăng, lướt qua «Hanh» mà không thấy vì mắt tự đọc thành «Hạnh». Người đọc thấy trước, dù app đã có sẵn danh sách tên để so.
- **Đề xuất nhỏ nhất:** ở mục Từ khóa Wiki thêm dòng «“Hanh” gần giống Hạnh · đoạn 1», bấm để tới, có Bỏ qua. Chỉ xét tiếng viết hoa giữa câu, chưa có trong Wiki, gặp dưới ba lần, và khác tên có sẵn một chữ hay một dấu. Tên người Việt ngắn nên «Lan» và «Loan» sẽ bị hỏi nhầm một lần; Bỏ qua «Cả Truyện» là xong. Không tự sửa.
- **Phiếu hoặc bảng phải đổi:** phiếu nhỏ sau P-E48, hoặc một dòng ở Kế hoạch đợt 6; A0 thêm một kiểu dòng ở Từ khóa Wiki.
- **Ai quyết:** TL xếp đợt.

### MD-282 · 🟡 · Bỏ qua hay tắt báo xong thì cột nói «Không có…», hoặc để trống

- **Tài liệu muốn:** không để «thiếu dữ liệu» trông như một kết luận (Hồ sơ `:341`).
- **Hiện đang:** câu «không có» chỉ xét số dòng còn hiện (`WritingChecks.svelte:413`, `:428`). Đã thấy ba chỗ:
  1. Bỏ qua câu 57 tiếng: «Câu dài nhất 57 tiếng», ngay dưới là «Không có câu quá 40 hay đoạn quá 200 tiếng.»
  2. Bỏ qua hết từ lặp: «Không có từ nào lặp từ 3 lần trong 100 tiếng.», trong khi cuối cột ghi «Đã bỏ qua · 9».
  3. Tắt cả bốn loại báo: mục Từ lặp chỉ còn tiêu đề, không nói là đang tắt; cuối cột vẫn ghi «Báo khi một từ lặp từ 3 lần…».
- **Tác giả gặp gì:** ba tuần sau mở Chương cũ, quên mình đã bỏ qua hay đã tắt, đọc câu đó và tin là bài đã sạch.
- **Đề xuất nhỏ nhất:** «Không còn chỗ nào ngoài 1 chỗ đã bỏ qua», và «Đang tắt báo từ lặp · Bật lại». Dòng ngưỡng cuối cột bỏ phần đang tắt.
- **Phiếu hoặc bảng phải đổi:** một ca ở P-F79.
- **Ai quyết:** TL.

### MD-283 · 🟡 · Thơ xuống dòng trong một đoạn bị tính là một câu dài

- **Tài liệu muốn:** phân biệt «đoạn mới, xuống dòng chủ ý trong đoạn» và giữ cấu trúc thơ, thư (03 `:27`; 04 `:68`).
- **Hiện đang:** chỉ dấu câu mới kết câu (`sentences.ts:9`). Tám câu thơ bảy chữ, xuống dòng bằng Shift+Enter, không dấu chấm: «Câu 56 tiếng», «Câu ≈ 1».
- **Tác giả gặp gì:** Chương có bài thơ hay lá thư thì luôn có một dòng câu dài sai, và «Câu dài nhất» là bài thơ chứ không phải câu văn dài nhất.
- **Đề xuất nhỏ nhất:** xuống dòng trong đoạn mà dòng sau mở đầu bằng chữ hoa thì hết câu. Dòng sau viết thường thì vẫn là một câu, như nay.
- **Phiếu hoặc bảng phải đổi:** một ca ở P-F79.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Câu còn chờ của việc này: thành phần văn bản có vào bản đầu không (MD-170, Kế hoạch đợt 5 và 6, mục 4 câu 6).

## Mục cũ của việc này

| Mã | Nay | Căn cứ |
|---|---|---|
| MD-165 | **đã sửa** | Chạy lại: «Tôi… tôi… tôi không biết» là một câu, không báo; «Cô H… Bà T… TP… PGS.» ra đúng ba câu |
| MD-166 | **đã sửa** theo cách P-E27 chọn | Mỗi dòng có chữ bên cạnh từng chỗ. Vẫn đếm từng tiếng |
| MD-167 | **đã sửa**, còn một góc | Tên có ít nhất một lần ở giữa câu thì không báo. Tên chỉ đứng đầu câu («Hạnh đẩy… Hạnh chống… Hạnh thắp…», 44 tiếng) vẫn báo; P-E27 đã chọn vậy vì không phân biệt được với «Gió lên. Gió…» |
| MD-168 | **đã sửa** | Ca thử có sẵn đạt |
| MD-169 | **đã sửa** phần công tắc | Bốn công tắc ở «Sắp xếp và ẩn», mở lại app vẫn nhớ. Ngưỡng riêng: Kế hoạch đợt 6 |
| MD-170 | còn | Kế hoạch đợt 5 và 6, mục 4 câu 6 |
| MD-171 | **đã sửa** | «đoạn 9 · dài hơn 200 tiếng» |
| MD-39 | **đã sửa** ở cột Kiểm tra | Chạy lại: «Sáng mai», «ngày mai» không còn tính là Mai |
| MD-253 | còn | P-F79 ca 13 |
| Câu hỏi 30/12: số trên nút Kiểm tra | **đã sửa** | Cột công cụ thật không có số |

**Đã xem mà không ghi:** đi lần lượt từng chỗ lặp, hồ sơ ghi kèm đoạn, độ dài dự kiến, lối sang Cần xử lý đều đã ở P-F79. Điều bỏ qua cho «Cả Truyện» ở Chương 1, xem ở Chương 2 ghi «Cả Truyện · đoạn 1–2», mà đó là đoạn của Chương 1; nên bỏ số đoạn khi phạm vi là cả Truyện, làm kèm MD-282.

Cập nhật ở sổ: MD-276 ghi `TL nhận: P-F90, P-E82`; MD-277 ghi `TL nhận: P-F90`; MD-278 ghi `TL nhận: P-F67`, theo các phiếu đã gộp ở #1615.
