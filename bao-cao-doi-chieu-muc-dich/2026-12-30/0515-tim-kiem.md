# Đối chiếu mục đích · Tìm lại một chi tiết trong cả bộ truyện · 2026-12-30 05:15

- **Tạo lúc** 2026-12-30 05:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 351741b2ffce68b1de2c06263abf02565c9cebbe · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: chỉ tìm ra khi nhớ đúng nguyên văn; «mắt Hạnh» không ra câu «Đôi mắt nâu của Hạnh», và tên Chương thì không bao giờ tìm ra. 0 🔴, 5 🟠, 1 🟡, 2 câu hỏi.

**Cách kiểm.** Lõi thật chạy trên Linux bằng bốn ca thử tạm trong bản sao ngoài repo, không đưa lên. Màn Tìm kiếm của app chạy trên Chromium 1440x900 với cầu Tauri giả, theo cách của `app/tests/search-b29.spec.js`, có hai Truyện (1 và 33 Chương); câu trả lời của cầu giả khớp cụm liền nhau như lõi.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; Telex, VNI; tốc độ trên kho lớn (số đo có ở P-C28, việc ở P-C35); Ctrl+F (chỉ đọc mã); nhóm Hồ sơ Wiki, vì app thật chưa có (chờ P-K19).

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, dựa vào tìm kiếm thay cho hồ sơ (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người dựng thế giới trước khi có Chương (HS `:94`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Từ trang Truyện, tìm «ông Sáu» | ra ngay, đúng số đoạn, có dấu hay không dấu đều được | Không |
| Nhớ Hạnh có tả mắt, tìm «mắt Hạnh» | «Không có kết quả» | Có (MD-93) |
| Tìm Chương theo tên «Cầu Bến Gió» | «Không có kết quả», dù Chương có thật | Có (MD-94) |
| Tìm mọi chỗ nhắc «Hòa», có Chương gõ «Hoà» | ra một nửa, không nói gì | Có (MD-95) |
| Từ Thư viện, tìm trong Truyện thứ hai trên kệ | tìm nhầm Truyện thứ nhất, không đổi được | Có (MD-96) |
| Đọc quanh đoạn khớp ở Xem nhanh | ba câu cách nhau 30 đoạn hiện liền nhau | Có (MD-97) |
| Người dựng thế giới, 0 Chương, tìm một điều đã ghi ở Ý tưởng hay Wiki | «Bản thảo · 0 đoạn», «Không có kết quả» | Có (MD-98) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «05», «09», «16» ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mở lại dự án dở hoặc lâu ngày cần tra một chi tiết cách 50 đến 100 Chương, thấy mốc và câu văn để kiểm, mà mở ít tài liệu | LD `01:158`; 09 `:477` | **Đạt một phần** | Nhớ nguyên văn thì ra. Nhớ ý thì không (MD-93); câu quanh chỗ khớp không xem được (MD-97) |
| 2 | Tác giả viết tiếng Việt cần tìm tên riêng đúng, dù gõ có dấu, không dấu hay khác cách đặt dấu | LD `01:164`; 05 `:95` | **Đạt một phần** | Có dấu, không dấu, NFC, NFD đều đúng. «Hòa» và «Hoà» thì không (MD-95); câu hỏi 1 |
| 3 | Tác giả cần tìm cả tiêu đề lẫn nội dung, tiêu đề khớp đứng trước | 09 `:475`, `:484` | **Sai** với tên Chương; tên bản thảo **Đạt** | MD-94 |
| 4 | Tác giả chưa mở Truyện nào cần chọn nơi tìm trước khi tìm | 09 `:486`; 16 `:178` | **Sai** | MD-96 |
| 5 | Tác giả đang viết cần tra xong rồi trở lại đúng chỗ, giữ mạch | LD `06:9`, `06:54`, `01:55` | **Chưa tới**: P-E81, P-F32 (Ctrl+Shift+F) | MD-05, MD-06, HD-96 |
| 6 | Tác giả đã ghi điều gì ở hồ sơ hay ý tưởng thì tìm lại được, không phải nhớ đã ghi ở đâu | LD `01:24`; 09 `:476`, `:490`; 16 `:178` | Hồ sơ **Chưa tới** (P-K19); ý tưởng **Đạt một phần**, chỉ ở trang riêng | MD-98 |
| 7 | Tác giả cần biết kết quả đã đủ chưa, tính trên phạm vi nào | 09 `:482` | **Đạt một phần**; số quá 100 đoạn **Chưa tới**: P-F32, P-G08, P-C35 | Phạm vi và số đếm luôn hiện rõ. Sai ở MD-95, MD-96 |

## Phát hiện

### MD-93 · 🟠 · Tìm bản văn chỉ khớp một cụm liền nhau; nhớ ý mà quên nguyên văn thì không ra

- **Tài liệu muốn:** việc phải thử là «tra một chi tiết cách 50–100 chương» (LD `01:158`), và «tìm một chi tiết cũ rồi trở lại bản thảo» là lời hứa cần chứng minh (LD `06:9`). Cách 50 Chương thì tác giả nhớ chi tiết, không nhớ câu.
- **Hiện đang:** cả ô tìm thành một cụm trong dấu nháy (`crates/lilikan-core/src/foundation/n5_search/query.rs:169-171`). Đã thử trên lõi, với ba câu «Đôi mắt nâu của Hạnh ráo hoảnh.», «Ông Sáu có một vết sẹo dài chạy ngang cổ tay trái.», «Lá thư ông Sáu giấu trong mái chèo.»: «mắt Hạnh», «sẹo cổ tay», «thư mái chèo» đều ra **0**. Màn chỉ ghi «Không có kết quả» và mời «Tìm không dấu», cũng ra 0. Ô tìm Ý tưởng (P-G02) và Wiki (P-K19) sẽ nhận từ rời; riêng Tìm kiếm thì P-G02 `:54` ghi «giữ cả cụm», không phiếu nào nhận. Mục tiêu của chính P-E81 lấy ví dụ tìm «mắt Hạnh» để tra màu mắt.
- **Tác giả gặp gì:** đang viết Chương 80, cần nhớ vết sẹo của ông Sáu ở tay nào. Gõ «sẹo cổ tay», app nói không có. Tác giả tin là mình chưa từng tả, rồi viết «tay phải».
- **Đề xuất nhỏ nhất:** cụm liền nhau vẫn đứng trước; sau đó là các đoạn chứa đủ mọi từ trong **cùng một đoạn**, có nhãn «đủ từ, không liền nhau». Chữ trong dấu nháy kép thì chỉ khớp nguyên cụm, như P-G02 ca 3. Lõi nay trả một vùng tô mỗi đoạn, nên phiếu phải nói tô thế nào.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi N5 sau P-C35 (cùng `query.rs`), trước hoặc cùng P-G08 vì đổi số đếm; P-C35 bất biến 1 không đổi. B5 đổi chữ «cả cụm».
- **Ai quyết:** chủ dự án, câu hỏi 2, vì B5 đang ghi «cả cụm».

### MD-94 · 🟠 · Tìm theo tên Chương không bao giờ ra

- **Tài liệu muốn:** TK-01, mức Cơ bản: «Tìm tiêu đề và nội dung đã lưu… gồm nháp Thư viện, nháp Truyện/Quyển và Chương» (09 `:475`); «Ưu tiên tên hoặc tiêu đề khớp chính xác» (09 `:484`).
- **Hiện đang:** chỉ mục lấy `docs.title` (`n5_search/doc.rs:124`), nhưng P-A49 `:40` đặt tên Chương ở `chapters.title` và giữ `docs.title` của Chương luôn trống. Đổi tên Chương cũng không báo cho chỉ mục. Đã thử trên lõi: đặt tên «Cầu Bến Gió», chạy chỉ mục, tìm «Cầu Bến Gió» và «ben gio» đều ra 0; lưu lại Chương rồi tìm vẫn 0. Bản thảo thành Chương thì tên bị chuyển đi (`drafts.rs:232`), nên cũng theo luật đó.
- **Tác giả gặp gì:** Chương nào cũng đặt tên, nhớ «Lá thư gấp tư» là Chương có cảnh nhận thư. Tìm thì «Không có kết quả», dù tên đó nằm ngay ở trang Truyện.
- **Đề xuất nhỏ nhất:** bộ chiếu lấy tên Chương khi Doc là nội dung chính của Chương, và chiếu lại khi Chương đổi tên hoặc bản thảo thành Chương. Màn: dòng khớp tên đứng đầu danh sách. Kho đã có chỉ mục thì phải dựng lại một lần, dùng chung cách của P-B87. Sửa cùng lúc câu đếm: đã thử với cầu giả, dòng khớp tên hiện dưới «0 đoạn trong 0 Chương» nhưng tự ghi «1 đoạn»; Chương tên «Ông Sáu» ở vị trí 33 thì nằm trang 2, vì mức Cơ bản chỉ xếp theo thứ tự trong Truyện.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi N5 mới cỡ S (`doc.rs`, ca thử); một ca màn ở P-F32 hoặc P-G08.
- **Ai quyết:** TL.

### MD-95 · 🟠 · «Hòa» và «Hoà» bị coi là hai chữ: kết quả thiếu mà vẫn ghi số như đủ

- **Tài liệu muốn:** «Thử gõ và tìm tên riêng tiếng Việt», quan sát «Unicode, gõ dấu» (LD `01:164`). TT-12 đòi bộ ca có «sai dấu» và «biến thể tên», đếm cả lượt rỗng (05 `:95`).
- **Hiện đang:** bộ gõ tiếng Việt có hai cách đặt dấu ở vần oa, oe, uy: òa và oà, úy và uý. Hai cách khác ký tự cả sau khi chuẩn hóa NFC. Đã thử trên lõi với một Chương mỗi kiểu: «Hòa», «Thúy», «khỏe», «thủy triều» mỗi truy vấn chỉ ra 1 trong 2 Chương; gõ kiểu kia thì ra Chương còn lại. Không câu nào báo. «Tìm không dấu» ra đủ, nhưng «hoa» kéo theo hoa, hóa, họa. Bộ 17 ca chuẩn `bo_dau_mau.json` và 52 truy vấn của P-D04 không nhắc chuyện này. Đọc mã: Ctrl+F so cũng theo NFC (`app/src/lib/editor/find-match.ts:33`), nên có thể bị như vậy.
- **Tác giả gặp gì:** đổi máy, đổi bộ gõ, hoặc dán Chương cũ từ Word. Rà mọi chỗ nhắc nhân vật Hòa, app ghi «12 đoạn trong 5 Chương». Còn 7 Chương gõ «Hoà» mà tác giả không biết.
- **Đề xuất nhỏ nhất:** khi tìm có dấu, quy hai cách đặt dấu về một, ở cả chỉ mục lẫn truy vấn; bản văn giữ nguyên. Đây là đổi bộ phân tích, nên tăng `phien_ban_bo_phan_tich` và dựng lại chỉ mục theo Thiết kế SQLite §12.3. Chưa làm kịp thì tìm luôn cả hai cách viết của truy vấn, không cần dựng lại.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi N5 mới cỡ S; thêm ca vào `mau-tim/`. Khi viết phiếu nên thử thêm Ctrl+F và khớp tên trong bài (P-K05).
- **Ai quyết:** TL.

### MD-96 · 🟠 · Mở Tìm kiếm từ Thư viện: app tự lấy Truyện đầu kệ, gọi là «Truyện đang mở», không cho chọn Truyện khác

- **Tài liệu muốn:** «Khi chưa mở truyện, cho chọn phạm vi trước khi chạy» (09 `:486`); «Chọn phạm vi» thuộc nhóm Cơ bản (16 `:178`).
- **Hiện đang:** không có Truyện nào vừa mở thì lấy `shelf.stories[0]` (`app/src/lib/bridge/tauri-search.ts:79`); từ Thư viện, `App.svelte:868-873` không đặt nơi tìm nào, trừ khi trước đó đã mở Soạn thảo. Đã thử với hai Truyện: hộp «Trong» chỉ có «Truyện · Truyện ngắn thử bút · Truyện đang mở» và «Thư viện · Bản thảo độc lập». Tìm «ông Sáu» ra 0, trong khi Truyện thứ hai có 34 đoạn. Đang viết nháp độc lập thì theo mã cũng chỉ có Thư viện và nháp đó.
- **Tác giả gặp gì:** có truyện dài và ba truyện ngắn. Mở app, bấm Tìm kiếm, gõ tên nhân vật: «Không có kết quả». Phải nhận ra tên Truyện ở ô nhỏ là sai, về Thư viện, mở đúng Truyện, bấm Tìm kiếm, tìm lại.
- **Đề xuất nhỏ nhất:** hộp «Trong» liệt kê mọi Truyện, mỗi lần tìm vẫn một Truyện. Chưa mở Truyện nào thì chọn sẵn Truyện viết gần nhất. Chỉ ghi «Truyện đang mở» khi đúng vậy. Không phải «Toàn kho», việc chủ dự án đã chốt để sau (P-B27 `:65`).
- **Phiếu hoặc bảng phải đổi:** P-F32 thêm một hàng, hoặc phiếu màn cỡ S sau đó; không sửa lõi. B5 mục «Trong».
- **Ai quyết:** TL.

### MD-97 · 🟠 · Xem nhanh xếp các đoạn khớp liền nhau như một trang văn, không cho đọc đoạn thật ở trước và sau

- **Tài liệu muốn:** khi tra chi tiết cũ, quan sát «số tài liệu phải mở, mốc và câu văn dùng để kiểm tra» (LD `01:158`). B5 vẽ đoạn đang xem nằm giữa một đoạn dẫn vào và một đoạn tiếp theo (`docs/thiet-ke/bang/B5-Tim-toan-kho.dc.html:786-790`).
- **Hiện đang:** khung vẽ đoạn **khớp** trước và sau (`app/src/lib/features/search/SearchPreview.svelte:257`), không phải đoạn kề trong Chương. Đã thử: đoạn 2 «Ông Sáu chết rồi, người ta nói vậy.», đoạn 33 «Ông Sáu đứng đợi ở đầu cầu từ lúc nào.», đoạn 64 «Đêm đó, ông Sáu cười khà.» hiện thành ba đoạn liền nhau, chỉ có số đoạn của câu ở giữa. Chương chỉ có một chỗ khớp thì hiện đúng một câu.
- **Tác giả gặp gì:** đọc như một cảnh ông Sáu chết rồi lại cười. Hoặc chỉ thấy «Hạnh gật đầu.», không biết gật với ai, phải bấm mở Chương; mỗi lần mở là rời chỗ đang viết.
- **Đề xuất nhỏ nhất:** trước mắt, giữa hai đoạn không kề nhau có dấu «⋯ Đoạn 33» để không đọc nhầm. Sau đó, Xem nhanh đọc một, hai đoạn thật ở mỗi bên từ đúng mốc của kết quả.
- **Phiếu hoặc bảng phải đổi:** dấu ngăn vào P-F32; đoạn kề là một phiếu nhỏ, cần trường mới ở kết quả hoặc một lệnh đọc.
- **Ai quyết:** TL.

### MD-98 · 🟡 · Không có kết quả thì không nói là chưa tìm trong Ý tưởng, Wiki

- **Tài liệu muốn:** «Phân tán, khó tìm» là điểm nghẽn khi gom ý (LD `01:24`). Tìm kiếm phải «hiển thị phạm vi thật của kết quả» (09 `:482`).
- **Hiện đang:** Tìm kiếm chỉ đọc bản thảo. P-B87 `:86` không làm nhóm Ý tưởng, Hồ sơ Wiki; P-K19 nhận Wiki; ý tưởng thì P-T07 để «Cần chốt», mức Chuyên sâu. Màn trống ghi «Không có kết quả · «…» · Truyện · … · 0 điều kiện», kèm «Tìm không dấu». P-F32 hàng 10 sẽ đổi thành «Không có đoạn hay hồ sơ nào khớp…»; trên app thật, khi P-K19 chưa xong, câu đó nói sai vì hồ sơ chưa được tìm.
- **Tác giả gặp gì:** ghi ở Ý tưởng «Hạnh sợ nước vì vụ lật đò». Tuần sau tìm «lật đò» ở Tìm kiếm, thấy «Không có kết quả», tưởng đã mất ý. Người dựng thế giới có 30 hồ sơ, chưa có Chương, thì lần nào cũng gặp màn này.
- **Đề xuất nhỏ nhất:** ở màn trống thêm một câu «Mới tìm trong bản thảo.» và hai lối «Tìm trong Ý tưởng», «Tìm trong Wiki», mang theo câu đang gõ; công cụ tắt thì ẩn lối đó. Chưa cần nhóm kết quả mới.
- **Phiếu hoặc bảng phải đổi:** P-F32 hàng 10 đang sửa đúng câu này, thêm hai lối; hoặc ghi vào P-K19.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Tên không có dấu như Lan, An, Mai: có cho tìm đúng chữ đó không?** Nay gõ «Lan» luôn khớp cả lần, lân, lăn; đã thử: 1 đoạn có nhân vật Lan nằm trong 7 đoạn được đếm. TL chốt ẩn nút «Tìm có dấu» ngày 18/12 (P-B29 `:41`), còn đặc tả nói «người dùng đổi được bằng một thao tác» (09 `:486`). **Đề xuất:** có, một nút «Chỉ đúng «Lan»» cạnh nhãn cách khớp, thêm lựa chọn phân biệt hoa thường để bỏ «hoa lan», «lan can». Mặc định giữ như nay.
2. **Gõ nhiều từ thì tìm cả những đoạn có đủ các từ mà không liền nhau không?** Nay chỉ khớp cụm liền nhau, theo B5. **Đề xuất:** có, cụm liền nhau vẫn đứng trước; muốn đúng nguyên cụm thì đặt trong dấu nháy kép (MD-93).

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Liên quan, không ghi lại: MD-05, MD-06 (trở lại chỗ viết, P-E81); MD-25 (tìm ý bằng từ rời, P-G02); MD-34 (tìm hồ sơ theo nội dung, P-K19); HD-92 đến HD-101 (P-F32, P-G08); chỉ mục bắt kịp sau khi lưu (P-B54); tìm nhiều Truyện một lượt (chủ dự án chốt để sau, 18/12); tìm theo cảnh, quan hệ, mốc (P-T07).
