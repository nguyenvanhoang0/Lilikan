# Đối chiếu mục đích · Viết lại mà không sợ mất bản cũ, bản gửi đi và bản đang sửa · 2026-12-31 07:12

- **Tạo lúc** 2026-12-31 07:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 6:15](../2026-12-30/0615-phien-ban.md).
- **Main** bf1455159a932d686d02505a3af42b1df65dd9e3 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chữ của bản cũ vẫn được giữ tốt. Chỗ lệch nặng nhất: đặt v1 làm bản chính khi đang viết v2 thì chữ gõ tiếp vào luôn v1, app không nói trước, và không có cách bấm thẳng nào để viết tiếp v2 mà v1 vẫn là bản chính. 0 🔴, 4 🟠, 0 🟡, 1 câu hỏi mới, 2 câu nhắc lại.

**Cách kiểm.** Cột Phiên bản nay đã có trên `main`. App chạy trên Chromium, 1920x900 và 1440x900, với bộ lệnh mẫu của app (kho giả theo luật của lõi). Phần xuất tệp ở bộ mẫu không ghi tệp thật nên đọc mã lõi. Luật so sánh bản dán về đọc ca thử của lõi (`n4_versions/tests/compare_pasted.rs`), không chạy lại. Đã xem PR [#1558](https://github.com/nguyenvanhoang0/Lilikan/pull/1558) (P-F69, đang chờ duyệt) để không báo lại chỗ sắp sửa.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; Word thật; nhánh truyện; phiên bản của bản dịch và của bài viết ở Wiki.

**Hai kiểu tác giả đã đi thử**, theo `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md` (viết tắt «HS»): người viết xong rồi mới sửa (`:97`), và người gửi bạn đọc, biên tập góp ý (`:100`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Tạo v2 rồi viết lại, v1 còn nguyên | 2 lần bấm, đúng | Không |
| Gửi Chương đi, bấm «Tạo phiên bản…», đặt tên «Bản gửi chị Lam», viết tiếp | tên nằm ở v2, v2 có thêm chữ viết sau khi gửi; bản đã gửi là «v1», không tên | Có (MD-243) |
| Đang viết v2, muốn Thư viện và bản xuất vẫn đọc v1 | bấm «Đặt làm bản chính…» ở v1 thì vùng viết đổi sang v1 | Có (MD-244) |
| Từ đó viết tiếp v2 | không có nút; chỉ có đọc, so sánh, hoặc đặt v2 làm bản chính | Có (MD-244) |
| Bản chính v1, đang viết v2: Sao chép, rồi Xuất từ cùng menu ⋯ | chép ra chữ v2, xuất ra chữ v1 | Có (MD-245) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng; thêm mong muốn 8. «LD» là Lilikan-doc `nghien-cuu/`; «09», «10», «16» ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết lại một nháp thô cần một bản mới có tên, bản cũ còn nguyên | LD `01:50`; 09 `:451`, `:1251` | **Đạt một phần** | Chữ đúng. Tên dính nhầm bản: MD-243. Đổi tên: lõi xong (P-G19), màn ở P-F46 |
| 2 | Tác giả sửa hỏng cần quay lại bản trước, hay chỉ một đoạn | LD `01:103`; 09 `:405`, `:453` | **Đạt một phần** | Khôi phục cả bản, chép một đoạn được. Mốc cuối phiên: P-F44; trong ngày: P-E95; cả hai chưa xong |
| 3 | Tác giả sửa xong cần thấy hai bản khác nhau chỗ nào | 09 `:453`; LD `06:46` | **Đạt một phần** | Đủ rộng để đọc: P-F69 (#1558). Tô đúng chữ khác, so một mốc: P-F46 |
| 4 | Tác giả đã đăng một bản và đang sửa bản mới cần đọc lại đúng bản đã đăng | 09 `:270`, `:1202`; LD `01:107` | **Chưa tới** | P-F46 |
| 5 | Tác giả gửi Chương cho người đọc thử hay biên tập cần biết đã gửi bản nào cho ai | 10 `:87`, `:100`; LD `01:135` | **Chưa tới**, và còn hở | P-F48; phiếu chưa tính tới bản xuất khác bản đang viết: MD-245 |
| 6 | Tác giả nhận lại bản đã biên tập cần thấy đã sửa gì | LD `01:103`; 03 `:91` | **Đạt** ở lõi | P-G18 đã gộp: có ca 90 đoạn dán về chỉ báo đúng các câu đã sửa |
| 7 | Tác giả có nhiều bản cần giữ một bản để đọc, xuất, đăng trong khi viết bản khác | 10 `:123`; 16 `:257`; 09 `:263-271` | **Đạt một phần** | Được nếu đặt v1 làm bản chính **trước** khi tạo v2. Đặt sau thì không: MD-244 |
| 8 | Tác giả chia Chương lúc biên tập cần phiên bản và lịch sử còn dùng được | HS `:141`; 09 `:851` | **Chưa tới** | P-A99, P-G45; phiếu chưa tính lượt khôi phục về sau: MD-246 |

## Phát hiện

### MD-243 · 🟠 · Tên đặt cho bản vừa gửi lại nằm ở bản đang sửa tiếp

- **Tài liệu muốn:** «Tên phiên bản dùng để đọc và đổi được», ví dụ «VI v1 · Bản đầu», «VI v2 · Sửa đoạn kết» (09 `:1248`, `:1251`): tên nói đúng bản mang nó. Khi thử, tác giả phải «phân biệt nguồn và phiên bản» (LD `01:162`).
- **Hiện đang:** cột nói «Lưu một phiên bản để giữ lại bản đang viết.»; hộp tên là «Lưu phiên bản», ô «Tên phiên bản», nút «Lưu phiên bản» (`app/src/lib/features/versions/vi.json:18-21`, `:41`). Đọc vậy thì tên là của bản được giữ lại. Thật ra tên gắn vào bản **chép mới**, tức bản sẽ viết tiếp. Đã thử: đặt tên «Bản gửi chị Lam», gõ thêm một câu; cột hiện «v2 · Bản gửi chị Lam · Đang viết», v2 có câu mới, còn «v1» không tên mới là bản đã gửi. #1558 không đổi các câu này. P-F46 ca 9 cho đổi tên, nhưng chỉ giúp người đã nhận ra là nhầm.
- **Tác giả gặp gì:** gửi Chương 12 cho chị Lam, bấm lưu và đặt tên để nhớ, rồi sửa tiếp hai tuần. Chị góp ý, tác giả mở «Bản gửi chị Lam» để đối chiếu: thấy bản đã sửa, đoạn chị nhắc không còn. Tin tên thì sẽ đối chiếu sai bản.
- **Đề xuất nhỏ nhất:** hộp nói rõ hai đầu: tiêu đề và nút «Tạo phiên bản», dòng «v1 giữ nguyên như bây giờ. Bạn viết tiếp ở v2.», ô «Tên cho v2 (bản sẽ viết)». Thêm một ô không bắt buộc «Tên cho v1 (bản giữ lại)», gửi bằng `ver_rename` đã có; tối thiểu là sửa chữ. Câu trống của cột đổi thành «Tạo phiên bản mới để giữ nguyên bản này rồi viết tiếp ở bản chép.»
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F46 (đã sửa đúng hộp này và đã dùng `ver_rename`). A24 mục 2 và A3 F12 ghi Chỗ lệch.
- **Ai quyết:** TL.

### MD-244 · 🟠 · Đặt v1 làm bản chính thì chữ gõ tiếp vào v1, và không có lối viết tiếp v2

- **Tài liệu muốn:** «Với v3 làm bản chính, v5 đang viết» là một ca phải giữ được (10 `:123`, 16 `:257`). Nhãn phiên bản có cả «Viết bản này» và «Đặt làm bản chính» (`docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md:111`, `:140`; A0 cũng có «Viết bản này»).
- **Hiện đang:** đang viết v2, bấm «Đặt làm bản chính…» ở v1. Hộp chỉ nói «Thư viện, tìm kiếm mặc định và số chữ đọc theo v1.» (`vi.json:26`). Bấm xong, vùng viết đổi sang chữ v1, thông báo chỉ ghi «Đã đặt v1 làm bản chính.» (`:27`). Gõ tiếp ngay thì chữ vào v1 (đã thử: v1 thành «BẢN MỘT. GÕ TIẾP.»). Dời chỗ viết là luật ở 09 `:282`, nhưng không câu nào báo. Sau khi bấm, hàng v2 chỉ còn «Mở ở khung Phụ», «So sánh», «Đặt làm bản chính…»: không nút nào cho viết tiếp v2 mà v1 vẫn là bản chính. Dòng «Bạn đang viết v2 · Mở v2» không hiện, vì bản đang viết nay là v1. Chưa phiếu nào nhận «Viết bản này». #1558 giữ nguyên hai câu trên.
- **Tác giả gặp gì:** đã viết v2 được nửa chừng thì nhớ ra bản xuất phải là v1, liền đặt v1 làm bản chính. Gõ tiếp cảnh đang dở: chữ chui vào đúng bản muốn giữ sạch. Nhận ra rồi thì cũng không về v2 được, trừ khi bỏ v1 khỏi bản chính. Sau P-F46 thì phải tạo thêm v3 từ v2.
- **Đề xuất nhỏ nhất:** (1) hộp thêm một dòng khi đang viết bản khác: «Chỗ viết chuyển sang v1. v2 giữ nguyên.»; thông báo ghi «Bản chính là v1. Bạn đang viết v1.» (2) Hàng của bản không đang viết có «Viết bản này»: chỉ dời chỗ viết, không đổi bản chính. Theo 09 `:274`, `:280`, lõi đã mở và lưu được ở phiên bản tại điểm Viết tiếp, nên có thể không cần lệnh mới; chưa thử ở lõi, người làm kiểm lại.
- **Phiếu hoặc bảng phải đổi:** thêm hai ca vào P-F46. A24 mục 2 thêm nút.
- **Ai quyết:** TL cho hai việc trên; câu hỏi 1 là của chủ dự án.

### MD-245 · 🟠 · Cùng một menu, «Sao chép Markdown» lấy bản đang viết còn «Xuất Markdown…» lấy bản chính

- **Tài liệu muốn:** «Khi xuất DOCX, đăng web… hoặc nhận lại bản biên tập, cần nhận đúng chương và phiên bản» (LD `01:103`). Bản ghi xuất hoặc gửi đọc thử giữ đúng «Doc/phiên bản/mốc» (10 `:100`).
- **Hiện đang:** ở ⋯ của tài liệu, hai lệnh đứng cạnh nhau dưới «Mang ra ngoài», ghi «giữ đoạn và nhấn mạnh» và «lưu thành tệp .md». Bản chính v1, đang viết bản khác: sao chép cho chữ của bản đang viết (đã thử), còn xuất luôn đọc bản chính (`app/src/app/StudioPage.svelte:1684`; `crates/lilikan-core/src/foundation/n1_vault/export/snapshot.rs:410`). Lúc bấm không câu nào nói; xong việc thẻ mới ghi «Bản chính hiện tại của Chương · 001-….md», không nói là v mấy. Tên tệp cũng không có. Không lối nào xuất được bản đang viết hay một bản cũ: B4 ghi «Bản tại một mốc · Cần chốt · Đợt 2 chỉ xuất bản chính», chưa phiếu hay hàng kế hoạch nào nhận tiếp. #1558 làm thanh trạng thái ghi «v2 · bản chính là v1», giúp một phần.
- **Tác giả gặp gì:** sửa xong v2, bấm Xuất ngay tại màn đang hiện v2, gửi tệp cho biên tập viên. Tệp là v1. Rồi ghi «Đã gửi» ở v2 theo P-F48: sổ gửi nói người ta đọc v2, thực ra họ đọc v1. Góp ý về sau đối chiếu sai bản, đúng việc P-F48 làm ra để tránh.
- **Đề xuất nhỏ nhất:** «Xuất Markdown…» ở Soạn thảo xuất **bản đang hiện**, như Sao chép; ở Cài đặt, trang Truyện, trang Quyển thì vẫn theo bản chính. Dòng chú trong menu và thẻ ghi rõ «v2». Nếu chưa làm lõi: khi bản đang viết khác bản chính thì hỏi «Tệp sẽ lấy v1, bản chính. Bạn đang viết v2.» trước khi chọn thư mục.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S (`vault_export` nhận thêm một mốc cho phạm vi Chương, lõi N1; menu và thẻ ở Soạn thảo), làm trước P-F48. B4 dòng «Bản tại một mốc».
- **Ai quyết:** TL. Phần xuất cả Truyện, Quyển vẫn theo câu 7 ở Kế hoạch.

### MD-246 · 🟠 · Chia Chương rồi khôi phục một mốc trước lúc chia thì nửa sau có ở hai Chương

- **Tài liệu muốn:** chia, gộp Chương «có thể lặp lại khi biên tập», rủi ro phải kiểm gồm «phiên bản» (HS `:141`). Chuyển đoạn thì «không mất chữ, không nhân đôi» (P-G45 `:29`).
- **Hiện đang:** P-A99 `:35-36` để mọi phiên bản và mốc cũ ở lại Chương đầu, và hứa mốc trước khi chia luôn mở lại được. Không ca nào ở P-A99 hay P-G45 nói về bấm «Khôi phục…» ở mốc đó. Hộp Khôi phục chỉ ghi «v2 trở về nội dung của mốc này.» (`vi.json:57`), và khôi phục là cả bản, không chọn được phần. Đây là lỗi ở phiếu, chưa có mã.
- **Tác giả gặp gì:** chia Chương 14 thành 14 và 15. Hôm sau lỡ sửa hỏng đoạn mở đầu Chương 14, vào «Các mốc» chọn mốc hôm kia, bấm Khôi phục. Chương 14 lại dài 9.000 tiếng, nửa sau trùng nguyên Chương 15. Không để ý thì xuất, đăng hai lần cùng một đoạn, và số tiếng của Truyện tăng khống.
- **Đề xuất nhỏ nhất:** thêm một ca vào P-A99 và P-G45: mốc tạo lúc chia hay chuyển mang nhãn «Trước khi chia», và lõi trả được «mốc này có trước lượt chia với Chương 15». Hộp Khôi phục khi đó thêm dòng «Mốc này có cả phần nay nằm ở Chương 15. Khôi phục thì phần đó có ở hai nơi.» Không chặn.
- **Phiếu hoặc bảng phải đổi:** P-A99 (đang chờ kế hoạch), P-G45; câu của hộp ở P-F46 hoặc phiếu nối màn chia.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Đặt một bản làm bản chính có nên dời luôn chỗ đang viết sang bản đó không?** Luật nay là có (09 `:282`). Người đang viết v2 mà chỉ muốn giữ v1 làm bản để đọc và xuất thì bị đưa về v1 (MD-244). **Đề xuất:** không dời; ai muốn viết bản đó thì bấm «Viết bản này». Chốt cùng lúc với câu 7 ở Kế hoạch đợt 5 và 6.
2. **Nhắc lại, chưa trả lời (30/12 6:15, Kế hoạch câu 7):** đang viết dở v2 thì xuất, tìm, đếm chữ theo bản nào. **Đề xuất:** giữ Q-06, hộp Tạo có ô đánh dấu sẵn «Giữ v1 làm bản chính tới khi tôi đổi». Làm cùng MD-243 thì hộp này chỉ phải sửa một lần.
3. **Nhắc lại, chưa trả lời (30/12 6:15, Kế hoạch câu 8):** lưu một phiên bản có tên cho cả Truyện, ví dụ «Nháp 1». **Đề xuất:** có, sau bản đầu.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-99 | **Đã sửa 30/12**: P-G18 đã gộp. Đọc ca thử, chưa thử với Word thật |
| MD-100, MD-102, MD-105, MD-106 | Còn. P-F46, chờ P-F69 |
| MD-101 | Còn. P-F48, chờ P-F46; đọc thêm MD-245 trước khi làm |
| MD-103 | Còn trên `main`. P-F47 đã nhập vào P-F69, PR #1558 chờ duyệt |
| MD-104 | Lõi đã xong (P-G19 đã gộp). Màn còn, ở P-F46 |

Đã có nơi nhận nên không ghi lại: bề rộng, phím, tên mốc của So sánh (P-F69); phiên nào cũng có mốc (P-F44); mốc trong ngày (P-E95); cảnh về chỗ khi quay lại bản cũ (P-G36, PR #1462 chờ duyệt); tìm trong bản cũ (MD-241).
