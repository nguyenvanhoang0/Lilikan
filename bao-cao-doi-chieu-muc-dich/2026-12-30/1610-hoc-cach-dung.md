# Đối chiếu mục đích · Tự hiểu app: màn trống, trợ giúp, tên gọi, chỗ tìm chức năng · 2026-12-30 16:10

- **Tạo lúc** 2026-12-30 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 7b86565b227b6c1a2a24416523809ef872a112b0 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: app chưa có nơi nào giúp tác giả tìm một chức năng khi không biết tên hay phím của nó, và Trợ giúp thì tắt đúng lúc kho không mở được. 0 🔴, 5 🟠, 2 🟡, 1 câu hỏi.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900, cầu mẫu, cả kho rỗng (`?sample=empty`). Màn chưa mở kho chạy với cầu Tauri giả của `app/tests/vault-gate.spec.js`: lần đầu dùng và kho bị khóa.

**Chưa kiểm:** app trên Windows; chú giải có hiện khi đi bằng bàn phím không (app dùng `title` của trình duyệt, ảnh chụp không cho biết); người mới thật có hiểu các tên hay không, vì chưa có buổi thử nào. Các phát hiện về tên gọi vì vậy chỉ dựa trên chữ trong app.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước, tìm công cụ trước khi có Chương.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Kho rỗng → viết câu đầu | 1 lần bấm «Tạo nháp» | Không |
| Kho rỗng → xem Wiki, Ý tưởng, Timeline, Lưu trữ | Ba nơi có câu nói dùng để làm gì; Timeline thì không | Có (MD-178) |
| Thư viện → đọc hướng dẫn | 3 lần bấm, ra bốn câu | Có (MD-176) |
| Kho bị khóa → bấm «Trợ giúp» | Không có gì xảy ra | Có (MD-172) |
| Đang viết → tìm lối tới danh sách lệnh bằng chuột | Không có | Có (MD-173) |
| Đang viết → Ctrl+Shift+P → gõ «trợ giúp», «cài đặt», «sao lưu» | «Không có kết quả khớp» | Có (MD-174) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «04», «05», «09», «13», «15», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «02/12» là Đặc tả luồng dữ liệu và thống kê.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới, kho còn rỗng, cần một việc bắt đầu được ngay để viết mà không phải học trước | 16 `:53`; 05 `:70` | **Đạt** | «Tạo nháp» là nút chính. Lối «Nhập»: **Chưa tới**, P-F66 |
| 2 | Tác giả gặp nút lạ cần thấy tên và chú giải để đoán được nó làm gì | 15 `:171` | **Đạt một phần** | Soạn thảo: 14 trong 15 nút không chữ có chú giải. Trang Truyện: năm nút không có, gồm bốn nút ✎ đổi tên. Khi focus: chưa kiểm |
| 3 | Tác giả biết việc cần làm mà không biết chỗ cần tìm ra lệnh, để khỏi mò từng menu | 05 `:127`; 16 `:192`, `:198`; LD `06:56` | **Thiếu** | MD-173, MD-174, MD-175 |
| 4 | Tác giả gặp trục trặc cần hướng dẫn đọc được ngoại tuyến về sao lưu, khôi phục, chuyển máy, báo lỗi | 16 `:191`; 13 `:224` | **Đạt một phần** | Có nhóm Trợ giúp; MD-172, MD-176. Số phiên bản: **Chưa tới**, P-E67 |
| 5 | Tác giả đọc tên nút, tên mục cần hiểu đúng ngay | 04 `:91`; 05 `:126` | **Đạt một phần** | MD-177. Đã có nơi nhận: «chữ» và «tiếng» (HD-23), «bản chính» (MD-103) |
| 6 | Tác giả ở màn trống cần biết là chưa có, không khớp hay lỗi, và làm gì tiếp | 16 `:228`; 15 `:169` | **Đạt một phần** | MD-178. Trang Truyện, Quyển trống: HD-20, HD-28 |
| 7 | Tác giả không dùng một công cụ thì không bị mời, không bị nhắc | 02/12 `:194` | **Đạt** | Không huy hiệu, không câu «bạn chưa thử» ở mọi màn đã đi |

## Phát hiện

### MD-172 · 🟠 · Trợ giúp tắt đúng lúc kho không mở được

- **Tài liệu muốn:** Trợ giúp «Đọc được khi không có mạng và khi kho đang khóa» (A22 `:164`). Màn chưa mở kho «chỉ còn Cài đặt và Trợ giúp» trên thanh (A19 `:149`).
- **Hiện đang:** lúc chưa mở kho, nút «Trợ giúp» luôn tắt, không có đích (`Navbar.svelte:122`–`:135`). Chạy thử kho bị khóa và lần đầu dùng: bấm không ra gì. Trang Trợ giúp vẫn ghi câu hứa ở trên (`settings-general/vi.json:63`).
  - Hai phiếu đang trái nhau: P-F22 `:35` giữ nút mờ, thêm lý do «Mở kho trước» (theo HD-80). P-E67 `:45` nghiệm thu «kho chưa mở vẫn hiện» số phiên bản ở Trợ giúp, tức cần mở được trang này.
- **Tác giả gặp gì:** mở máy lên thấy «Kho đang bị một chương trình khác giữ», lo mất truyện. Nút Trợ giúp nằm ngay đó nhưng mờ, và sau P-F22 sẽ bảo hãy mở kho trước, đúng việc đang không làm được. Người thử beta cũng không lấy được số phiên bản để báo.
- **Đề xuất nhỏ nhất:** chỉ mở riêng nút Trợ giúp: bấm thì hiện nhóm Trợ giúp hiện có. Chữ đi cùng bản dựng nên không cần kho (`HelpGroup.svelte:1`). Cài đặt vẫn mờ kèm lý do như P-F22.
- **Phiếu hoặc bảng phải đổi:** P-F22 hàng 3 (tách Trợ giúp khỏi Cài đặt), nên sửa trước khi có người nhận; P-E67 ghi thêm lối vào này.
- **Ai quyết:** TL.

### MD-173 · 🟠 · Bảng lệnh không có lối mở nào nhìn thấy được, Mở nhanh thì gần như không

- **Tài liệu muốn:** mở Bảng lệnh bằng «Ctrl+Shift+P, hoặc nút ở đầu vùng viết»; Mở nhanh bằng «Ctrl+P, hoặc ⋯ tài liệu › Mở nhanh» (A24 `:220`, `:221`). «Chuột và bàn phím đều đi được» (15 `:172`).
- **Hiện đang:** chỉ mở bằng phím (`StudioPage.svelte:1256`). Đã mở các menu ⋯ tài liệu, ⋯ tab, ＋ tab và Chèn: không mục nào nhắc «Bảng lệnh», «Mở nhanh» hay phím của chúng. Chữ «Bảng lệnh» chỉ có ở Cài đặt › Phím tắt. P-B96 `:85` để nút này ở «Không làm»; P-F05 viết lại menu ⋯ mà không có Mở nhanh. Chưa phiếu nào nhận. Lối bằng chuột duy nhất tới Mở nhanh là «Chọn Chương khác…» ở ô trống khi chia khung (`StudioPage.svelte:420`).
- **Tác giả gặp gì:** viết 60 Chương, mỗi lần sang Chương khác đều vòng qua trang Truyện, vì không biết có ô gõ «12» là tới.
- **Đề xuất nhỏ nhất:** menu ⋯ tài liệu thêm hai dòng cuối: «Mở nhanh… Ctrl+P» và «Tất cả lệnh… Ctrl+Shift+P» (A24 `:208` đã gọi tên dòng này). Chưa cần thêm nút.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F05 (đang chờ).
- **Ai quyết:** TL.

### MD-174 · 🟠 · Bảng lệnh không tìm ra Cài đặt, Trợ giúp, Sao lưu, Thư viện, Tìm kiếm

- **Tài liệu muốn:** Bảng lệnh để «tìm mọi thứ: lệnh, hồ sơ, Chương, cài đặt» (A11 `:19`).
- **Hiện đang:** đã gõ từng từ ở Chương mẫu. Không có kết quả: «cài đặt», «trợ giúp», «phím tắt», «sao lưu», «thư viện», «tìm kiếm», «phiên bản», «bộ công cụ». Danh mục lệnh không có các đích này (`commands.ts:59`–`:151`), dù trang của chúng đang chạy.
  - Gõ «>» để xem hết lệnh thì chỉ thấy 8 trong 41, toàn định dạng và bố cục, rồi «Còn 33 kết quả, gõ thêm để lọc.» (`palette.ts:85`, `:201`). Không cuộn xem tiếp được.
- **Tác giả gặp gì:** muốn sao lưu trước khi tắt máy, gõ «sao lưu», app đáp «Không có kết quả khớp. Thử sửa chữ tìm.» Tác giả tin là app không có việc đó.
- **Đề xuất nhỏ nhất:** thêm sáu lệnh dẫn tới trang có sẵn: Thư viện, Tìm kiếm, Cài đặt, Phím tắt, Sao lưu, Trợ giúp. Ở phạm vi «Chỉ lệnh» khi chưa gõ chữ nào thì hiện hết và cho cuộn.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S, hoặc ghép vào P-F33 (đã làm phần tìm trong Cài đặt). Đã có nơi nhận, không cần làm lại: Bộ công cụ (P-E99), Chương trước, sau, mới (P-E85), Tập trung (P-E87).
- **Ai quyết:** TL.

### MD-175 · 🟠 · Thư viện chức năng đã chốt mà không phiếu, không đợt nào nhận

- **Tài liệu muốn:** Cài đặt › Trợ giúp › Thư viện chức năng: mọi chức năng, lối mở, chỗ bật (16 `:192`; 09 `:570` KHUNG-06; 02/12 `:195`).
- **Hiện đang:** Trợ giúp chỉ có hướng dẫn, danh sách phím và giấy phép. P-B77 `:90` và P-F33 `:73` để việc này ở «Không làm»; P-B84 `:117` bỏ luôn liên kết «Xem tất cả chức năng» vì trang chưa có. Kế hoạch đợt 5 và 6 không nhắc. PR #521 từng gộp việc này vào BS-19, nhưng mục đó nay không còn trong danh sách mở.
- **Tác giả gặp gì:** muốn biết app có so sánh hai bản, xuất cả Quyển hay ghi ý nhanh không. Bộ công cụ chỉ liệt kê mô-đun bật tắt được, không có ba việc này; tác giả phải mở từng menu mà dò.
- **Đề xuất nhỏ nhất:** bản đầu chỉ có danh mục: tên, một câu, nơi mở, «Bật…» nếu đang tắt. Không đếm số lần dùng. F9 `:23` đã cho phép kiểu này: tắt ghi thì «trang chỉ còn danh mục».
- **Phiếu hoặc bảng phải đổi:** một dòng ở Kế hoạch đợt 5 và 6, mục 3; phiếu mới nếu Câu hỏi 1 chọn có.
- **Ai quyết:** chủ dự án chọn đợt (Câu hỏi 1).

### MD-176 · 🟠 · Hướng dẫn chỉ có bốn câu, một câu chỉ tới chỗ không có, và không nói gì về lúc gặp sự cố

- **Tài liệu muốn:** «Duy trì hướng dẫn cài, chuyển dữ liệu, sao lưu, khôi phục, xuất và báo lỗi» (13 `:224`).
- **Hiện đang:** «Bắt đầu với Lilikan» (`settings-general/vi.json:58`):
  - nói Thư viện giữ cả «Ảnh», nhưng Thư viện không có mục Ảnh; P-A50 và P-B58 đều để trang này ra ngoài;
  - nói «sao lưu là bản chụp hoàn chỉnh theo Truyện», không nói phải chọn nơi lưu thì mới có. Cùng lúc Thư viện ghi «Chưa có bản sao lưu.»;
  - không có chữ nào về phục hồi, Lưu trữ, phiên bản, đổi máy, Bộ công cụ, báo lỗi.
  - P-W10 viết hướng dẫn trên web, chỉ gồm cài đặt và bắt đầu viết. A22 `:422` ghi gói trợ giúp còn chờ chốt. Gõ «hướng dẫn» trong ô tìm của Cài đặt cũng không ra.
- **Tác giả gặp gì:** lỡ xóa một Chương, vào Trợ giúp tìm cách lấy lại, đọc hết bốn câu mà không thấy chữ «Lưu trữ». Chương vẫn còn đó nhưng tác giả nghĩ là mất. Người khác đọc câu về sao lưu rồi yên tâm, trong khi chưa có bản nào (P-E75 sẽ đặt sẵn nơi lưu, chưa làm).
- **Đề xuất nhỏ nhất:** sửa hai câu trên. Thêm năm mục, mỗi mục hai ba câu và một nút mở đúng trang: Sao lưu ở đâu, Lấy lại chữ đã xóa, Đổi sang máy khác, Bật thêm công cụ, Báo lỗi. Chữ dùng chung với trang web của P-W10.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S trước bản beta; hai câu trên có thể vào P-E75, phiếu đang sửa chữ về kho và nơi lưu. P-F33 thêm từ «hướng dẫn» vào ca tìm.
- **Ai quyết:** TL. Nơi nhận báo lỗi là gì thì tài liệu chưa chốt (14 `:174`, NP-09: phải có trước khi gửi beta).

### MD-177 · 🟡 · «Bản thảo» khi thì là cả truyện, khi thì chỉ là bài chưa thành Chương

- **Tài liệu muốn:** Bản thảo của Truyện là bài «chưa cấu thành Chapter» (16 `:31`); tên nút cần được thử vì chữ lạ làm chậm người dùng (04 `:91`).
- **Hiện đang:** trang Truyện có 2 Chương ghi «Bản thảo · 0 · Chưa có bản thảo nào.» (`i18n/vi.json:188`). Tìm kiếm lại dùng nghĩa rộng: «Tìm trong bản thảo», «Bản thảo · 5 đoạn trong 2 Chương» (`:703`, `:705`). Bài chưa thành Chương thì ở đó gọi là «Nháp» (`:627`). Nút tạo cùng một thứ là «+ Tạo nháp» ở Thư viện, «+ Bản thảo» ở Truyện (`:185`, `:187`).
- **Tác giả gặp gì:** đã viết 40 Chương, mở trang Truyện thấy «Chưa có bản thảo nào.» Theo nghĩa thường ngày, bản thảo chính là 40 Chương đó, nên phải dừng lại kiểm xem có mất gì không.
- **Đề xuất nhỏ nhất:** giữ tên mục. Câu trống đổi thành «Chưa có bài nào để ngoài Chương.»; Tìm kiếm ghi «Tìm trong Chương và bản thảo», đầu nhóm kết quả ghi «Chương và bản thảo».
- **Phiếu hoặc bảng phải đổi:** P-E82 (trang Truyện), P-F32 (Tìm kiếm).
- **Ai quyết:** TL.

### MD-178 · 🟡 · Timeline trống không nói Timeline dùng để làm gì

- **Tài liệu muốn:** «Đặt hướng dẫn ngắn cạnh chỗ cần» (15 `:169`).
- **Hiện đang:** tab Timeline ở Thư viện rỗng chỉ có «Chưa có Timeline nào.» và «+ Timeline» (`TimelineList.svelte:98`). Wiki và Ý tưởng ở cạnh đều có một câu nói dùng để làm gì.
- **Tác giả gặp gì:** người viết theo mạch chưa từng dùng Timeline bấm vào xem, không biết đây là nơi xếp cảnh hay ghi lịch sử thế giới. Bấm «+ Timeline» thì bị hỏi «Thuộc Truyện» hay «Độc lập» mà chưa hiểu mình đang tạo gì.
- **Đề xuất nhỏ nhất:** thêm một câu: «Xếp cảnh theo thứ tự kể, hoặc ghi lịch sử của thế giới trước khi có Chương.»
- **Phiếu hoặc bảng phải đổi:** một chuỗi, vào P-F27.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Bản đầu có trang «Thư viện chức năng» không?** Chốt 02/12 có trang này, kèm số lần dùng từng chức năng, nhưng chưa phiếu hay đợt nào nhận. *Đề xuất:* có, chỉ gồm danh mục: tên, một câu, nơi mở, chỗ bật. Phần đếm số lần dùng để đợt 6.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: «Trở lại vùng viết» tắt (MD-06, P-E81); tìm trong Cài đặt không ra «sao lưu» (P-F33); công cụ bật được mà app chưa có (MD-133, P-F62); câu nói Truyện nằm ở thư mục kho (MD-01, P-E75); Bảng lệnh mở Hành trình viết ra trang trống (P-E99).

Cập nhật ở sổ: MD-165 đến MD-171 ghi `TL nhận` theo bình luận của TL ở PR #1200 (30/12, 15:38). Câu hỏi lượt 1416 ghi theo chốt 30/12 15:41 ở Kế hoạch đợt 5 và 6, mục 4 câu 18; câu hỏi lượt 1512 ghi theo trả lời của TL.
