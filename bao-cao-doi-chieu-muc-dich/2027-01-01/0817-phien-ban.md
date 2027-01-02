# Đối chiếu mục đích · Viết lại mà không sợ mất bản cũ, bản gửi đi và bản đang sửa · 2027-01-01 08:17

- **Tạo lúc** 2027-01-01 08:17 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 7:12](../2026-12-31/0712-phien-ban.md).
- **Main** 2d5e3243e856afa1fedaceaa714cb9dd946bd2fe · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Hộp Khôi phục hứa giữ chữ đang có thành một mốc, nhưng luật dọn lịch sử bỏ mốc đó sau một ngày nếu tác giả còn viết tiếp hôm ấy. Hôm nay chưa ai mất chữ, vì app chưa chạy lượt dọn; P-G70 gộp là bắt đầu mất. 1 🔴, 3 🟠, 0 🟡, 1 câu hỏi mới, 2 câu nhắc lại.

**Cách kiểm.** App chạy trên Chromium, 1440x900 và 1900x900, với bộ lệnh mẫu: `main`, và mã của PR [#1678](https://github.com/nguyenvanhoang0/Lilikan/pull/1678) (P-F46, `0324bd58`, đang sửa theo duyệt vòng 1) để không báo điều PR đó đã sửa. MD-342 thử thêm trên lõi thật (Linux) bằng một ca tạm trong bản sao ngoài repo, gọi đúng hàm `ver_restore` và `prune_history`.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; Word thật; nhánh truyện; phiên bản của bản dịch và của bài viết ở Wiki; lượt dọn chạy nền (P-G70 chưa có mã).

**Hai kiểu tác giả đã đi thử**, theo `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md` (viết tắt «HS»): người viết xong rồi mới sửa (`:97`), và người gửi bạn đọc, biên tập góp ý (`:100`). Người thứ hai có ghi cảnh ở Timeline.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| 20:25 viết xong cảnh, 20:31 lỡ xóa, 21:00 mới thấy; mở «Các mốc» › «24 giờ qua» › «20:25» › «Khôi phục…» | lấy lại đủ cảnh; bản 21:00 thành một mốc (P-E95 đã xong) | Không |
| Khôi phục, viết tiếp chiều đó, hôm sau muốn xem lại bản trước lúc khôi phục (lõi, có chạy lượt dọn) | mốc đã bị xóa | Có (MD-342) |
| Thấy một mốc hay, muốn giữ hẳn | hàng mốc và khung mốc không có lệnh nào để giữ | Có (MD-343) |
| #1678: bản chính v1, viết v2, tạo cảnh từ đoạn mới, sang Timeline bấm cảnh đó | mở ra v1, chỉ đọc, không có cảnh | Có (MD-344) |
| #1678: đang viết v2, đặt v1 làm bản chính rồi gõ tiếp | chữ vào v2, thông báo nói rõ | Không (MD-244 sửa đúng) |

## Mong muốn và hiện trạng

Tám mong muốn của lượt trước đọc lại nguồn vẫn đúng; mong muốn 2 thêm vế giữ lâu. «LD» là Lilikan-doc `nghien-cuu/`; «09», «10», «16» ở `docs/hien-hanh/`; «17» là `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết lại một nháp thô cần một bản mới có tên, bản cũ còn nguyên | LD `01:50`; 09 `:451`, `:1251` | **Đạt một phần** | Chữ đúng. Tên đúng bản, đổi tên: #1678 |
| 2 | Tác giả sửa hỏng cần quay lại bản trước, hay chỉ một đoạn, và tự quyết giữ bản nào lâu | LD `01:103`, `01:107`; 09 `:405`; 17 `:272` | **Đạt một phần** | Trong ngày: P-E95 đạt. Giữ lâu: MD-342, MD-343. Mốc cuối phiên: P-F44 |
| 3 | Tác giả sửa xong cần thấy hai bản khác nhau chỗ nào | 09 `:453`; LD `06:46` | **Đạt một phần** | Đủ rộng để đọc: P-F69 đã xong. Tô đúng chữ khác, so một mốc: #1678 |
| 4 | Tác giả đã đăng một bản và đang sửa bản mới cần đọc lại đúng bản đã đăng | 09 `:270`, `:1202`; LD `01:107` | **Chưa tới** | #1678 |
| 5 | Tác giả gửi bài cho người đọc thử hay biên tập cần biết đã gửi bản nào cho ai | 10 `:87`, `:100`; LD `01:135`, `01:137` | **Chưa tới**, và còn hở | P-F48 chỉ ghi từng Chương: MD-345 |
| 6 | Tác giả nhận lại bản đã biên tập cần thấy đã sửa gì | LD `01:103`; 03 `:91` | **Đạt** ở lõi | P-G18; không chạy lại ở lượt này |
| 7 | Tác giả có nhiều bản cần giữ một bản để đọc, xuất, đăng trong khi viết bản khác | 10 `:124`; 16 `:89`, `:257`; 09 `:263-271` | **Đạt một phần** | #1678 cho viết v2 khi v1 là bản chính. Mở từ Timeline: MD-344. Xuất: P-G52 |
| 8 | Tác giả chia Chương lúc biên tập cần phiên bản và lịch sử còn dùng được | HS `:141` | **Chưa tới** | P-A99; câu ở hộp Khôi phục đang rơi giữa hai phiếu, xem MD-246 ở cuối |

## Phát hiện

### MD-342 · 🔴 · Hộp Khôi phục hứa giữ chữ đang có, lượt dọn lại bỏ sau một ngày

- **Tài liệu muốn:** «Quay lại bản trước biên tập» là một trong ba bài thử phải đạt (LD `01:103`). «Khôi phục một mốc tạo thay đổi mới», lịch sử sửa giữ được (10 `:87`). P-E95 Bất biến 4 (`:32`): «bản ngay trước lúc khôi phục còn nguyên».
- **Hiện đang:** hộp ghi «Chữ đang có được giữ thành một mốc trong «Các mốc».» (`app/src/lib/features/versions/vi.json:73`). Mốc đó là mốc cuối phiên thường. Lượt dọn bảo vệ bản **khôi phục ra** nhưng không bảo vệ bản **bị thay** (`n4_versions/retention/storage.rs:21`), và quá 24 giờ thì mỗi ngày chỉ giữ phiên sau cùng (`retention.rs:267`; 17 `:272`). Ca tạm trên lõi: viết lại xong, khôi phục mốc hôm trước, viết tiếp một giờ. Dọn sau 1 giờ: còn. Dọn sau 25 giờ: **đã bị xóa**. Không viết tiếp trong ngày đó thì còn tới 40 ngày, tới 200 ngày cũng mất.
- **Chưa xảy ra hôm nay:** app chưa gọi lượt dọn. P-G70 (`san_sang`) nối lượt dọn, và Bất biến 1 của phiếu ghi «Chỉ bỏ thứ luật giữ của P-E95 cho bỏ», nên gộp đúng phiếu vẫn mất.
- **Tác giả gặp gì:** chiều thứ hai viết lại xong Chương 12 mà không ưng, khôi phục bản cũ rồi sửa tiếp tới tối. Thứ tư nghĩ lại, thấy cảnh mở đầu của bản viết lại hay hơn. Hộp đã nói chữ được giữ trong «Các mốc», mở ra thì không còn. Cả buổi viết mất hẳn: nút Hoàn tác đã hết từ lâu, trong kho không còn bản nào.
- **Đề xuất nhỏ nhất:** lúc khôi phục, lõi ghim luôn bản bị thay (`doc_pins`, như đang ghim nguồn), giữ tới khi tác giả tự bỏ. Khôi phục là việc hiếm nên kho không to thêm đáng kể. Ca thử: khôi phục, viết tiếp, dọn sau 25 giờ và 200 ngày, mốc đó còn. Hàng mốc nên ghi «trước khi khôi phục» để dễ nhận ra.
- **Phiếu hoặc bảng phải đổi:** P-G70 thêm một ca và sửa Bất biến 1, hoặc một phiếu lõi cỡ S **gộp trước P-G70**. 17 `:272` thêm một câu.
- **Ai quyết:** TL.

### MD-343 · 🟠 · Mốc cũ sẽ tự thưa dần mà màn không nói, và không có cách giữ một mốc

- **Tài liệu muốn:** «Tác giả có thể ghim mốc cần giữ lâu hơn» (17 `:272`). «Quyền giữ, xóa… các bản này vẫn thuộc tác giả» (LD `01:107`).
- **Hiện đang:** thiết kế có lệnh «Ghim» trên mốc (`docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md:120`). Trong app, hàng mốc chỉ mở được, khung mốc chỉ có «Khôi phục…» (đã mở xem). Bảng dữ liệu có mã `author_pin`, chưa lệnh và chưa phiếu nào dùng. Từ P-G70: 30 ngày đầu mỗi ngày một mốc, tới 180 ngày mỗi tuần một mốc, sau đó không còn; không câu nào ở «Các mốc» nói vậy. Lối vòng sau #1678 là «Viết bản mới từ đây…»: bản nguồn được ghim, nhưng sinh thêm một phiên bản và dời chỗ viết sang đó.
- **Tác giả gặp gì:** người viết theo mạch không bao giờ bấm «Tạo phiên bản…», vì thấy «Các mốc» đã có đủ hai tháng. Tháng bảy muốn đọc lại kết cũ viết hồi tháng ba: cả tuần đó chỉ còn một mốc, của hôm khác. Sang tháng mười thì không còn mốc nào của tháng ba.
- **Đề xuất nhỏ nhất:** (1) «Các mốc» có một dòng: «Mốc cũ thưa dần: sau 30 ngày mỗi tuần một mốc, sau 180 ngày thì bỏ. Muốn giữ hẳn, bấm «Giữ mốc này».» (2) Lệnh «Giữ mốc này» ở hàng và ở khung mốc, bỏ được; dùng chung hai hàm ghim, bỏ ghim mà P-F48 mở ở N4, với mã `author_pin`.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S, tốt nhất gộp cùng lúc với P-G70. Câu chữ theo tham số, không viết cứng số.
- **Ai quyết:** TL. Hết 180 ngày có bỏ hẳn không là câu hỏi 1.

### MD-344 · 🟠 · Bấm một cảnh đang viết ở v2 thì app mở v1, nơi không có cảnh đó

- **Tài liệu muốn:** «Mở kết quả hoặc nguồn neo: dùng ID, **phiên bản** và vị trí thuộc kết quả» (16 `:89`), khác với «Mở thông thường» là mở bản chính (16 `:87`).
- **Hiện đang:** chỗ của cảnh thuộc bản đang viết, nhưng Timeline chỉ gửi Chương và mã cảnh (`app/src/lib/features/timeline/LiveTimeline.svelte:681-690`), nên Soạn thảo mở như từ mục lục, tức bản chính. Đã thử trên #1678: ghim v1, viết thêm một đoạn ở v2, tạo cảnh từ đoạn đó, sang Timeline bấm cảnh. Ra v1, chỉ đọc, không tô chỗ nào; chỉ có dòng «Bạn đang viết v2. Khung này đang mở v1.» Bấm «Mở v2» thì mới tới đúng cảnh và tô đúng đoạn, cả ở Chương dài. Nơi dùng của ý cũng mở bằng địa chỉ Chương trần (`app/src/lib/features/ideas/VaultUses.svelte:163`), chỉ đọc mã, chưa thử.
- **Tác giả gặp gì:** v1 đã gửi biên tập nên ghim làm bản chính, tuần này viết lại ở v2. Từ Timeline mở từng cảnh vừa viết để rà mạch: lần nào cũng ra v1 và phải bấm thêm. Cảnh có ở cả hai bản thì dễ đọc nhầm chữ cũ mà tưởng là bản mới.
- **Đề xuất nhỏ nhất:** mở từ một chỗ gắn vào chữ (cảnh, tên đã nối, nơi dùng của ý, Cần xử lý) thì mở **bản đang viết**, tới đúng đoạn. Mở cả Chương từ mục lục, trang Truyện, Mở nhanh giữ như ca 12c TL đã chốt. Một ca thử cho mỗi lối.
- **Phiếu hoặc bảng phải đổi:** thêm một hàng ở phiếu dọn sau đợt, hoặc P-F46 nếu kịp. Không nên giữ #1678 lại vì mục này.
- **Ai quyết:** TL. Ca 12c ghi «từ mục lục, trang Truyện hay Mở nhanh», chưa nói tới mở từ cảnh.

### MD-345 · 🟠 · Gửi cả Quyển cho người đọc thử thì phải ghi «đã gửi» từng Chương

- **Tài liệu muốn:** góp ý có thể gắn vào «đoạn cụ thể…, một nhóm cảnh hoặc **toàn tác phẩm**» (LD `01:137`). Bản ghi gửi có «người nhận hoặc nhóm nhận», «Doc/phiên bản/mốc», «phạm vi» (10 `:100`).
- **Hiện đang:** P-F48 chỉ có «Ghi là đã gửi…» ở phiên bản, ở mốc, ở bản đang viết của **một** Chương, và sau lượt xuất ở Soạn thảo (`docs/phieu/P-F48-ghi-da-gui-ban-nao-cho-ai.md:35-43`, ca 1, 2, 3, 9). Xuất một Quyển hay cả Truyện thì không có lối ghi. Lõi xuất đã biết đúng bản của từng Chương trong tệp (`n1_vault/export/snapshot.rs`, `capture_main`). Lần đăng thì đã có ghi nhiều Chương một lượt (P-F57 ca 4).
- **Tác giả gặp gì:** xuất Quyển 1, 30 Chương, gửi chị Lam đọc thử. Muốn sau này đối chiếu thì phải mở 30 Chương, gõ tên chị 30 lần. Thực tế là không ghi. Tháng sau chị góp ý Chương 7, tác giả không biết chị đã đọc bản nào: đúng việc P-F48 làm ra để tránh.
- **Đề xuất nhỏ nhất:** thẻ báo xong của lượt xuất Quyển, Truyện có «Ghi là đã gửi…»: một tên, một ngày, ghi một dòng cho mỗi Chương, ghim đúng bản nằm trong tệp, Hoàn tác cả lượt.
- **Phiếu hoặc bảng phải đổi:** P-F48 thêm một ca và cho lệnh thêm nhận danh sách Chương kèm bản; hoặc một phiếu S sau P-F48. Nên chốt trước khi P-F48 có người nhận, vì đổi hình của lệnh. P-G52 trả bản đã dùng ở biên nhận cho một Chương, cần cho cả nhóm.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Mốc cũ hơn 180 ngày có bỏ hết không?** Luật đang thử: 30 ngày đầu mỗi ngày một mốc, tới 180 ngày mỗi tuần một mốc, sau đó không giữ (17 `:272`). Truyện dài viết nhiều năm; người không tạo phiên bản sẽ không còn chữ nào của nháp năm trước. **Đề xuất:** sau 180 ngày giữ thêm một mốc mỗi tháng, vẫn trong trần 512 MiB. Chốt trước khi P-G70 chạy thật, vì đã dọn thì không lấy lại được.
2. **Nhắc lại, chưa trả lời (30/12 6:15, Kế hoạch câu 7):** đang viết dở v2 thì xuất, tìm, đếm chữ theo bản nào. **Đề xuất:** giữ như nay, hộp «Tạo phiên bản» có ô đánh dấu sẵn «Giữ v1 làm bản chính tới khi tôi đổi». Nếu đồng ý thì MD-344 thành chuyện gặp hằng ngày, nên làm cùng.
3. **Nhắc lại, chưa trả lời (30/12 6:15, Kế hoạch câu 8):** lưu một phiên bản có tên cho cả Truyện, ví dụ «Nháp 1». **Đề xuất:** có, sau bản đầu.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-99 | Đã sửa 30/12 (P-G18) |
| MD-100, MD-102, MD-105, MD-106 | Còn trên `main`. Đã làm ở #1678, đang sửa theo duyệt vòng 1. Lượt này không thử lại các ca đó |
| MD-101 | Còn. P-F48, chờ P-F46 và P-G52; đọc thêm MD-345 |
| MD-103 | **Đã sửa 31/12**: P-F69 (#1558). Thanh trạng thái nay ghi «v1 · bản chính». Trường hợp bản chính tự động đổi sang v2 (HD-411) ở #1678 |
| MD-104 | Lõi xong (P-G19). Màn ở #1678 |
| MD-243 | Còn trên `main`. Đã xem ở #1678: hộp ghi «v1 giữ nguyên như bây giờ. Bạn viết tiếp ở v2.», có hai ô tên |
| MD-244 | Còn trên `main`. Đã thử ở #1678: chữ gõ tiếp vào v2, có «Viết bản này» |
| MD-245 | Còn. P-G52 (`san_sang`) |
| MD-246 | Còn, và câu ở hộp Khôi phục **sắp không ai nhận**: #1678 để lại ca 14 cho «bên gộp sau». Bên gộp sau là P-A99, nhưng Phạm vi sửa của P-A99 không có `features/versions/`, và P-F84 (màn chia) không nhắc. TL nên đưa câu này vào P-F84 |

Đã có nơi nhận nên không ghi lại: mở Chương từ Tìm kiếm rồi «Mở v2» không chạy (duyệt vòng 1 của #1678); phiên nào cũng có mốc (P-F44); tìm trong bản cũ (MD-241); đổi tên hồ sơ không đụng v1 (P-F21 ca 7b); Markdown ở nơi sao lưu khi đang viết v2 (P-A94).
