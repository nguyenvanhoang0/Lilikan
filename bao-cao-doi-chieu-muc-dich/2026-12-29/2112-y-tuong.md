# Đối chiếu mục đích · Ghi ý không cắt mạch viết, tìm lại và dùng được ý · 2026-12-29 21:12

- **Tạo lúc** 2026-12-29 21:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 5df7e26d718d27a58c8a558aa7f767b62777e21e · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Ghi, sửa, gắn thẻ và gắn vào Chương đã chạy; chỗ lệch nặng nhất là hộp «Ghi ý»: gõ ngay thì mất chữ đầu, lỡ bấm Esc thì mất cả đoạn. 1 🔴, 5 🟠, 1 🟡, 2 câu hỏi.

**Cách kiểm.** Trang Ý tưởng chạy thật trên Chromium 1440x900 với bộ lệnh mẫu. Tìm kiếm, phạm vi và vòng đời chạy thêm trên lõi thật (Linux) bằng một chương trình thử ngoài repo. **Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI. Ô ghi ý cạnh con trỏ, bảng Ý tưởng cạnh bản văn và Duyệt nhanh chưa có trong app thật, nên chỉ đọc thiết kế, phiếu và mã màn mẫu.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, chỉ có nháp rời (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người dựng thế giới trước, chưa có Chương nào (HS `:94`).

| Đường đi | Số lần bấm | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang ở Timeline của Truyện, ghi một ý cho Truyện đó | 7, rồi Lùi 1 lần để về | Có: phải tự bấm vào ô, và đổi «Nơi chứa» từ Thư viện sang Truyện (MD-24, MD-28) |
| Tìm lại ý bằng hai chữ còn nhớ, không liền nhau | không ra | Có: màn nói «Không có mục khớp bộ lọc» (MD-25) |
| Gắn ý vào một nháp rời, từ trang Ý tưởng | không làm được | Có: hộp chỉ cho chọn Truyện (MD-27) |
| Đưa ý đã ghi ở Thư viện vào Truyện chưa có Chương | không làm được | Có (MD-26) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và app. «LD» là Lilikan-doc `nghien-cuu/`; «09», «05», «16» là các tệp cùng số trong `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả vừa nảy ra một ý cần ghi ngay một dòng, không phải đặt tên hay phân loại, để không quên | LD `01:23`, `01:157`; 09 `:599` | **Đạt một phần** | Chỉ cần nội dung, không đòi tên, thẻ. MD-23, MD-24 |
| 2 | Tác giả đang viết cần ghi ý rồi gõ tiếp đúng chỗ cũ, để không đứt mạch | LD `01:31`; 05 `:94` (TT-11); 16 `:224` | **Chưa tới** trong Soạn thảo: P-E29. **Thiếu** ở nơi khác | MD-28 |
| 3 | Tác giả có ý rải rác cần tìm lại bằng chữ hoặc thẻ còn nhớ, để không mất công lục | LD `01:24`; 09 `:590`; 05 `:12` | **Đạt một phần** | Chỉ mục chưa chạy trong app: P-B54, P-B87. MD-25 |
| 4 | Người viết theo mạch cần gắn một ý vào nháp rời, đánh dấu đã dùng ở nháp này và dự định ở nháp kia, để dùng lại được | 09 `:610`, `:692`; HS `:90` | **Đạt** với Chương; **Thiếu** với nháp rời | MD-27 |
| 5 | Tác giả ghi ý khi chưa biết dùng ở đâu, về sau cần đưa ý vào đúng Truyện hoặc làm bản riêng, để phát triển tiếp | 09 `:582`, `:592`, `:594`; HS `:116` | **Thiếu** | Lõi có, không phiếu nào nối. MD-26 |
| 6 | Tác giả có nhiều ý tồn cần lướt nhanh, giữ hoặc để sau, và lấy lại khi lỡ tay, để kho ý không thành đống | 09 `:595`, `:693` | **Chưa tới**: P-E61 | Tắt sẵn ở Truyện mới. MD-29, Câu hỏi 1 |
| 7 | Người dựng thế giới trước cần đưa một ý, hoặc một phần, vào hồ sơ Wiki mà không gõ lại, để ý thành tư liệu | 09 `:719`, `:741-748` | **Chưa tới**: P-E45, P-E46 (lõi P-M94 đã xong) | — |

## Phát hiện

### MD-23 · 🔴 · Lỡ bấm Esc hay × ở hộp «Ghi ý» thì mất cả đoạn đang ghi

- **Tài liệu muốn:** đo «tỷ lệ lưu bền hoặc khôi phục được nháp khi đóng giữa chừng» (05 `:94`). Ý có thể «là một dòng hoặc nhiều đoạn» (09 `:588`).
- **Hiện đang:** Esc và × đóng hộp ngay, không hỏi. Mở lại thì ô trống, vì `showCapture` luôn đặt `draft = ""` (`app/src/lib/features/ideas/VaultIdeas.svelte:279`). Đã thử: gõ hai dòng, Esc, mở lại: ô trống, danh sách 0 ý. P-E60 chỉ lo lúc đóng cửa sổ và đổi màn, không nói tới Esc, ×.
- **Tác giả gặp gì:** ghi một đoạn thoại năm dòng vừa nghĩ ra, bấm nhầm Esc hoặc bấm theo thói quen. Cả đoạn mất, không có Hoàn tác. Đây đúng là thứ «quên nhanh» mà tính năng này sinh ra để giữ.
- **Đề xuất nhỏ nhất:** đóng bằng Esc hay × thì giữ chữ trong phiên, mở lại hộp còn nguyên, như ô ghi ý nhanh khi bấm ra ngoài (P-B69). Chỉ nút «Hủy» mới bỏ chữ. Ô một dòng cạnh con trỏ giữ nguyên luật «Esc là bỏ» TL đã chốt.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-E60 (đang `san_sang`, PR nháp #1235), hoặc phiếu mới cỡ S ở `features/ideas/`.
- **Ai quyết:** TL.

### MD-24 · 🟠 · Mở «Ghi ý» rồi gõ ngay: chữ đầu mất, dấu cách đóng luôn hộp

- **Tài liệu muốn:** «Một ý tưởng mới chỉ cần nội dung» (09 `:599`). Đo «từ lúc gọi phím tắt hoặc lệnh đến khi ô nhập sẵn sàng» (05 `:94`).
- **Hiện đang:** `ModalFocus` đưa focus vào phần tử Tab tới được đầu tiên, luôn là nút × (`app/src/lib/ui/overlay/modal.ts:13`). Đã thử: bấm «Ghi ý», gõ «Hạnh giấu»: ô nội dung trống, dấu cách bấm nút × và hộp đóng. Ctrl+Enter không lưu. Hộp đặt tên tag dùng chung khuôn này nên cũng vậy.
- **Tác giả gặp gì:** ý vừa đến, bấm «Ghi ý» rồi gõ luôn như ở mọi app ghi chú. Hộp biến mất, phải mở lại, bấm chuột vào ô rồi nhớ lại câu vừa gõ.
- **Đề xuất nhỏ nhất:** hộp có ô nhập thì focus vào ô nhập đầu tiên, sửa một chỗ ở `modal.ts`; hộp chỉ có nút thì giữ như nay. Thêm Ctrl+Enter để lưu ở hộp «Ghi ý».
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S ở `app/src/lib/ui/overlay/`, kèm lượt xem lại các hộp đang tự đặt focus (P-B80).
- **Ai quyết:** TL.

### MD-25 · 🟠 · Tìm ý chỉ khớp khi gõ đúng một cụm liền nhau

- **Tài liệu muốn:** «Tìm theo tiêu đề, nội dung hoặc tag» (09 `:590`). Điểm nghẽn của tác giả là ý «phân tán, khó tìm» (LD `01:24`).
- **Hiện đang:**
  - Cả ô tìm thành một cụm FTS5 trong dấu nháy, ở phạm vi một Truyện hay Thư viện (`crates/lilikan-core/src/foundation/n5_search/query.rs:169`) lẫn ở «Mọi nơi» (`crates/lilikan-core/src/modules/m01_idea/search.rs`, `index_hits`).
  - Chạy trên lõi thật, ý «Hạnh giấu lá thư trong mái chèo, định đưa cho ông Sáu.»: tìm «lá thư», «la thu», «mái chèo» ra 1; «thư mái chèo», «Hạnh lá thư», «thư ông Sáu» ra 0.
  - Màn trả lời «Không có mục khớp bộ lọc. Bỏ bớt điều kiện để xem thêm mục.», nên tác giả dễ tin là chưa từng ghi. Lúc chỉ mục đang dựng cũng ra câu này, vì `idea_list` không trả trạng thái chỉ mục.
- **Tác giả gặp gì:** ba tháng sau chỉ nhớ «lá thư» và «ông Sáu». Gõ cả hai thì không ra gì, nên ghi lại ý lần nữa hoặc bỏ luôn. Ý không bắt buộc có thẻ, nên chữ là lối tìm chính.
- **Đề xuất nhỏ nhất:** ở trang Ý tưởng, tách ô tìm thành từng từ, lấy ý chứa đủ mọi từ, ý khớp nguyên cụm lên đầu. Chỉ mục chưa kịp thì ghi «Đang cập nhật tìm kiếm…». Tìm toàn kho giữ «cả cụm» như bảng B5.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S ở `m01_idea/search.rs`, nên làm sau P-B87; một câu ở màn Ý tưởng.
- **Ai quyết:** TL.

### MD-26 · 🟠 · Ý đã ghi ở Thư viện thì không đưa vào Truyện được

- **Tài liệu muốn:** «Về sau, tác giả có thể sao chép ý chung vào truyện để phát triển riêng» (09 `:582`). Sao chép và tham chiếu đều là Cơ bản (09 `:592`, `:594`). Ý có chỗ trong Quyển (09 `:618`).
- **Hiện đang:**
  - Lõi có đủ `copy_idea`, `share_idea` (`m01_idea/copy.rs`) và `place_idea_in_volume` (`m01_idea/placement.rs:24`), nhưng không có lệnh Tauri nào. P-B41 `:83` để «phiếu lệnh sau»; P-E06 `:98` và P-E29 `:73` đều ghi «Không làm». Không phiếu nào khác nhận.
  - «Nơi chứa» mặc định là Thư viện khi đang xem «Mọi nơi» (`VaultIdeas.svelte:278`), nên ai không đổi ô này thì mọi ý nằm ở đó. Thiết kế có «Sao chép để dùng riêng…» (A26 `:120`), app không có.
  - Lối duy nhất để ý hiện trong Truyện là gắn vào một Chương, bản thảo hay cảnh của Truyện. Truyện còn trống thì không có đích nào. Lõi thật: ý ở Thư viện, lọc theo Truyện mới ra 0.
- **Tác giả gặp gì:** người dựng thế giới ghi 40 ý ở «Mọi nơi», rồi tạo Truyện. Mở Ý tưởng của Truyện thấy trống. Chọn nhầm nơi chứa cũng không sửa được, phải chép tay sang ý mới và mất thẻ, ngày ghi.
- **Đề xuất nhỏ nhất:** cột chi tiết của ý ở Thư viện có «Dùng trong Truyện…» (gọi `share_idea`, ý vẫn một bản) và «Sao chép để dùng riêng…» (gọi `copy_idea`). Đặt theo Quyển để sau.
- **Phiếu hoặc bảng phải đổi:** một phiếu lệnh cỡ S (hai lệnh trong `lenh_nen_v0.toml`), một phiếu giao diện cỡ S. Nên có trước P-E83, vì tab Ý tưởng ở trang Truyện sẽ trống với các ý này.
- **Ai quyết:** TL.

### MD-27 · 🟠 · Trang Ý tưởng không gắn được ý vào nháp rời

- **Tài liệu muốn:** «Gắn câu thoại vào hai bản thảo rời để thử» (09 `:610`). Điều kiện đạt của bước 2: «Gắn cùng ý vào hai bản thảo rời, đánh dấu đã dùng ở A, để dự định ở B» (09 `:692`).
- **Hiện đang:** hộp «Gắn nơi dùng» của ý Thư viện chỉ liệt kê Truyện (P-E06 `:55` ghi «chưa gắn vào bản thảo của Thư viện»; `VaultIdeas.svelte:681-682`). Lõi nhận bản thảo ở Thư viện (`m01_idea/uses.rs:285`), bộ thử P-M17 cũng có ca này. P-E29 sẽ gắn được khi nháp đang mở trong Soạn thảo, nhưng từ trang Ý tưởng thì vẫn không.
- **Tác giả gặp gì:** người viết theo mạch có 20 nháp rời, chưa có Truyện. Lướt lại ý, thấy một câu hợp với hai nháp: hộp không có nháp nào để chọn. Phải mở từng nháp, tìm lại ý ở đó rồi gắn.
- **Đề xuất nhỏ nhất:** thêm lựa chọn «Bản thảo ở Thư viện» lên đầu danh sách, đọc bằng `lib_draft_list` như với Quyển.
- **Phiếu hoặc bảng phải đổi:** P-E29 (đang `cho`, đã sửa hộp này) hoặc phiếu mới cỡ S.
- **Ai quyết:** TL.

### MD-28 · 🟠 · Ghi ý nhanh chỉ có trong Soạn thảo

- **Tài liệu muốn:** bảng bộ công cụ A10 giới thiệu tính năng này là «Ghi ý tưởng ở mọi nơi» (`docs/thiet-ke/bang/A10-Bo-cong-cu.dc.html:1122`). «Ghi nhanh có thể mở từ thanh lệnh của vỏ» (09 `:599`).
- **Hiện đang:** A26 `:391` và P-E29 chỉ đặt Ctrl+Shift+I ở vùng viết, thêm ⋯ tài liệu và Bảng lệnh. Bảng lệnh cũng «chỉ chạy trong Soạn thảo» (P-B96 `:52`). Đã thử: bấm Ctrl+Shift+I ở Timeline không có gì. Lối duy nhất là Thư viện › Ý tưởng › Ghi ý, 7 lần bấm nếu chọn cả Truyện.
- **Tác giả gặp gì:** người dựng thế giới trước làm việc cả buổi ở Wiki, Timeline và chưa có Chương nào. Mỗi ý chợt đến là một lần rời trang đang làm và 7 lần bấm.
- **Đề xuất nhỏ nhất:** ở mọi màn ngoài Soạn thảo, Ctrl+Shift+I mở đúng hộp «Ghi ý» đang có, «Nơi chứa» chọn sẵn Truyện của màn đó; lưu xong ở nguyên trang.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S ở vỏ, sau P-E29; A26 mục 4 «Lối vào».
- **Ai quyết:** TL.

### MD-29 · 🟡 · Ô «Vòng đời» luôn mờ ở Truyện mới, câu báo không chỉ chỗ bật

- **Tài liệu muốn:** đánh dấu vòng đời là Cơ bản (09 `:593`).
- **Hiện đang:** `idea.review` là Nâng cao và chỉ «Lập kế hoạch» bật sẵn (`docs/phat-trien/sqlite/danh_muc_ma.toml:89`, `:216-218`). Mỗi ý hiện một ô mờ kèm «Chưa thể đổi vòng đời vì tính năng duyệt ý đang tắt.» (`ideas/vi.json:85`), không nói bật ở đâu. Với ý ở Thư viện, công tắc nằm ở «Mặc định cho Truyện mới» của Bộ công cụ (P-E04 `:52`), tên không gợi gì tới Ý tưởng. Lõi thật: đổi vòng đời ý Thư viện trả `module.off`.
- **Tác giả gặp gì:** mở ý nào cũng thấy một ô hỏng và một câu như báo lỗi, không biết phải làm gì.
- **Đề xuất nhỏ nhất:** khi tắt thì ẩn cả ô và câu. Nếu chủ dự án chọn bật sẵn (Câu hỏi 1) thì mục này tự hết.
- **Phiếu hoặc bảng phải đổi:** P-E61, vì phiếu đó đã sửa trang này.
- **Ai quyết:** TL, sau Câu hỏi 1.

## Câu hỏi cho chủ dự án

1. **Truyện mới có bật sẵn «Duyệt nhanh, vòng đời» của Ý tưởng không?** Tài liệu trái nhau: đặc tả ghi Cơ bản (09 `:593`, `:595`), bảng A10 ghi Nâng cao nên đang tắt ở «Kết hợp» và «Viết tự do». Để nguyên thì người ghi nhiều ý nhất, tức người viết theo mạch, không thấy nút Duyệt nhanh. **Đề xuất:** bật sẵn ở cả ba cách viết; ai không cần thì tắt ở Bộ công cụ.
2. **Có nút «Viết từ ý này» trong bản đầu không?** Bấm thì tạo một bản thảo mới có sẵn nội dung ý, và gắn ý vào bản thảo đó. Tài liệu coi ý «chuyển thành bản thảo» là một cách dùng lại (05 `:91`), nhưng báo cáo 14/12 (§7.3) xếp nó vào hướng mở rộng và chưa có phiếu. Nay tác giả phải chép chữ, tạo nháp, dán, và chưa gắn lại được vào nháp rời (MD-27). **Đề xuất:** có, vì lõi đã đủ lệnh tạo nháp và gắn; ý gốc giữ nguyên.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: ghi ý và bảng Ý tưởng cạnh bản văn (P-E29, P-A88), Duyệt nhanh (P-E61), chỉ mục tìm chạy trong app (P-B54, P-B87), mất chữ khi đóng cửa sổ hay đổi màn (P-E60), đưa ý vào Wiki (P-E45, P-E46), tab Ý tưởng ở trang Truyện (P-E83), lỗi thẻ và nơi dùng (P-E59).
