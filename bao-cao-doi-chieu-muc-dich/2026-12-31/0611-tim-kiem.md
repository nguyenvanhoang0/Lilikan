# Đối chiếu mục đích · Tìm lại một chi tiết trong cả bộ truyện · 2026-12-31 06:11

- **Tạo lúc** 2026-12-31 06:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 5:15](../2026-12-30/0515-tim-kiem.md).
- **Main** 1305bd2104f81b15d25b7474ab87ccc4724ad302 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Sáu mục cũ đều còn: năm mục đã có phiếu nhưng chưa làm, một mục chờ chủ dự án. Chỗ lệch nặng nhất còn thiếu phiếu: mở một kết quả rồi quay lại thì danh sách về trang 1, dòng đầu, nên rà qua nhiều Chương phải tự dò lại chỗ mỗi lần. 0 🔴, 4 🟠, 2 🟡, 0 câu hỏi mới, 2 câu nhắc lại.

**Cách kiểm.** App chạy trên Chromium 1440x900 với cầu Tauri giả: Truyện 96 Chương, 4 Quyển, 383 đoạn có «Hạnh», khớp cụm liền nhau như lõi. Màn mẫu `#/search` (có hồ sơ Wiki) và `#/p/timeline-sample`. Một ca thử tạm trên lõi (Linux), 20 câu tìm, trong bản sao ngoài repo, không đưa lên.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; Telex, VNI; 1.100 px; kho lớn.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, dựa vào tìm kiếm (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS»), và người lập dàn ý trước khi viết (HS `:89`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Ctrl+Shift+F, gõ ngay, đọc số đếm | con trỏ sẵn ở ô tìm; nói rõ đang hiện 100 trên 383 | Không |
| Tìm nguyên một câu thoại có gạch ngang, ngoặc kép, chữ nghiêng, hai dòng thơ | ra đúng | Không |
| Mở kết quả ở trang 2, đọc xong, quay lại xem kết quả kế | về trang 1, dòng đầu | Có (MD-237) |
| 383 đoạn, app khuyên «chọn phạm vi hẹp hơn» | ô «Trong» không có Quyển nào | Có (MD-238) |
| Dàn ý nhiều cảnh, chưa có Chương, tìm một cảnh theo chữ | không có chỗ gõ | Có (MD-239) |
| Rà mọi chỗ nhắc ông Sáu, có đoạn gọi «chú Sáu» | phải tự gõ từng tên | Có (MD-240) |
| Tìm một đoạn đã cắt khỏi Chương khi viết v2 | «Không có đoạn… nào khớp» | Có (MD-241) |
| Đang viết Chương 80, xem vết sẹo được nhắc gần nhất ở đâu | phải tự dò từ Chương 3 | Có (MD-242) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước, đọc lại nguồn, vẫn đúng. Bảng này gộp lại còn sáu và thêm mong muốn 7. «LD» là Lilikan-doc `nghien-cuu/`; «09», «16» ở `docs/hien-hanh/`; «B5» ở `docs/thiet-ke/van-ban/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mở lại dự án dở hay lâu ngày cần tra một chi tiết cách 50 đến 100 Chương, có câu văn để kiểm, mà mở ít tài liệu | LD `01:158`; 09 `:484` | **Đạt một phần** | Nhớ nguyên văn thì ra; MD-93 chờ chốt, MD-97 ở P-F43 |
| 2 | Tác giả viết tiếng Việt cần tìm tên riêng đúng, dù khác cách gõ dấu | LD `01:164` | **Đạt một phần** | MD-95 ở P-G16; câu hỏi 1 |
| 3 | Tác giả cần tìm cả tên Chương lẫn nội dung | 09 `:475`, `:484` | **Chưa tới** | P-G16, P-F43 |
| 4 | Tác giả cần chọn nơi tìm và biết kết quả tính trên phạm vi nào | 09 `:482`, `:486`; 16 `:73`, `:178` | **Đạt một phần** | Chọn Truyện: P-F43. Còn hở MD-238, MD-241 |
| 5 | Tác giả đang viết cần tra xong rồi trở lại đúng chỗ, giữ mạch | LD `06:9`, `06:54`, `01:55` | **Đạt một phần** | Về chỗ viết: P-E81 đã gộp; mở bên cạnh: P-F39. Về lại **kết quả** thì mất chỗ (MD-237) |
| 6 | Tác giả cần tìm lại điều đã ghi ở hồ sơ, ý tưởng, dàn ý | LD `01:24`; 09 `:476`; TH `:143` | Hồ sơ, ý **Chưa tới** (P-K19, P-G02); cảnh **Thiếu** | MD-239, MD-240 |
| 7 | Tác giả sửa một chi tiết chạm nhiều Chương cần đi hết các chỗ nhắc | LD `01:71` | **Đạt một phần** | Đủ Chương: P-G08; đi lần lượt: MD-237 |

«TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`.

## Phát hiện

### MD-237 · 🟠 · Mở một kết quả rồi quay lại thì danh sách về trang 1, dòng đầu

- **Tài liệu muốn:** «Khi quay lại từ đích, khôi phục cả trang và mục đang duyệt» (16 `:112`, nói cho mỗi danh sách). Sửa một chi tiết thường «chạm nhiều chương» (LD `01:71`), tức là mở lần lượt nhiều kết quả.
- **Hiện đang:** App chỉ giữ câu tìm, phạm vi, bộ lọc. Trang, dòng chọn, đoạn đang xem là biến của riêng màn (`app/src/lib/features/search/SearchPage.svelte:87-89`), mất khi sang Soạn thảo. Đã thử: trang 2, chọn Chương 74, «Mở ở đoạn này», rồi quay lại bằng ba cách (Ctrl+Shift+F, nút Lùi, «Tìm kiếm» trên thanh điều hướng). Cả ba đều về «1–25», xem nhanh Chương 3. P-F39 ca 2 thử «mở liền năm kết quả, mỗi lần quay lại Tìm kiếm» nhưng chỉ nói về khung, không nói về danh sách. P-F19 giữ được, nhưng chỉ khi mở Tìm kiếm thành tab, và phiếu còn chờ P-F39.
- **Tác giả gặp gì:** đổi mắt Hạnh từ nâu sang đen, có 40 Chương nhắc. Sửa Chương 30, quay lại: trang 1. Bấm trang 2, cuộn, nhớ xem đã làm tới đâu; lặp lại cho từng Chương. Dễ sót một Chương mà không biết.
- **Đề xuất nhỏ nhất:** giữ trang, dòng chọn và đoạn đang xem cùng chỗ với câu tìm; quay lại thì focus ở đúng dòng đó. Kết quả đã đổi thì tới dòng gần nhất còn lại. Gõ câu mới thì về đầu như nay. Ctrl+Shift+F vẫn đưa con trỏ vào ô tìm nhưng không làm mất dòng đang xem.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F39 (đã có `features/search/` trong Phạm vi).
- **Ai quyết:** TL.

### MD-238 · 🟠 · App khuyên «chọn phạm vi hẹp hơn», nhưng ô «Trong» không cho chọn Quyển

- **Tài liệu muốn:** lọc theo «truyện, quyển» (TK-04, 09 `:478`); trang Quyển có «tìm trong Quyển» (16 `:73`). Câu báo phải chỉ đúng việc làm được.
- **Hiện đang:** Quyển chỉ có trong «Trong» khi mở Tìm kiếm từ trang Quyển đó hoặc từ một Chương của nó (`app/src/lib/bridge/tauri-search.ts`, `searchScopes`). Đã thử từ trang Truyện: «Đang hiện 100 trên 383 đoạn. Gõ thêm chữ hoặc chọn phạm vi hẹp hơn để xem hết.», còn «Trong» chỉ có Truyện này và «Thư viện · Bản thảo độc lập». «Thêm điều kiện» ở Nâng cao cũng không có Quyển. Vế «gõ thêm chữ» dễ hỏng: «Hạnh dòng nước» ra 0, vì phải là cụm liền nhau (MD-93). P-F43 ca 1 thêm các Truyện, không thêm Quyển. P-G08 sẽ cho tải hết, nhưng không giúp thu hẹp.
- **Tác giả gặp gì:** nhớ cảnh Hạnh khóc ở Quyển 2. Gõ «Hạnh», được 383 đoạn. Làm theo lời khuyên thì không có Quyển để chọn; gõ thêm «khóc» thì «Không có đoạn… nào khớp». Muốn tìm trong Quyển 2 phải về Truyện, mở trang Quyển 2, rồi mở lại Tìm kiếm.
- **Đề xuất nhỏ nhất:** trong «Trong», dưới Truyện đang chọn có các Quyển của Truyện đó, thụt vào một bậc; lõi đã có phạm vi Quyển. Truyện không có Quyển thì câu báo bỏ vế «chọn phạm vi hẹp hơn».
- **Phiếu hoặc bảng phải đổi:** P-F43 ca 1 (đang sửa đúng ô này). B5 mục «Trong» chỉ vẽ Quyển đang mở: ghi Chỗ lệch.
- **Ai quyết:** TL.

### MD-239 · 🟠 · Không tìm được cảnh trong dàn ý, và không phiếu hay đợt nào nhận việc này

- **Tài liệu muốn:** tắt Tìm kiếm thì «tìm/lọc danh sách của Ý tưởng, Wiki, Timeline vẫn có thể hoạt động» (TH `:143`), tức Timeline có tìm riêng. Tìm cảnh theo tiêu đề, tóm tắt là TK-06 (09 `:480`, Chuyên sâu).
- **Hiện đang:** ở Timeline chỉ có ô «Tìm Arc» (`app/src/lib/features/timeline/ArcColumn.svelte:92-98`). Đã thử ở màn mẫu: Ctrl+F không mở gì. Trang Tìm kiếm chỉ đọc bản thảo, không đọc tên hay tóm tắt cảnh; màn trống theo P-F43 ca 9 cũng chỉ dẫn sang Ý tưởng, Wiki. P-T07 mới vẽ mức Chuyên sâu và đang `cho`. Kế hoạch đợt 6 không có hàng nào cho Tìm kiếm, trong khi hai gói «Trinh thám» và «Đa tuyến» bật sẵn «Tìm cảnh» (`danh_muc_ma.toml:269`, `:275`); P-F62 chỉ thêm dấu «chưa có trong bản này».
- **Tác giả gặp gì:** người lập dàn ý ghi 200 cảnh dự kiến trước khi viết, đúng miền của P-F27 (500 cảnh). Nhớ có cảnh «Hạnh mở bức thư» mà quên đặt ở Quyển nào. Không có chỗ gõ, phải mở từng nhóm và cuộn. Tìm kiếm trả lời 0, nên có thể ghi lại cảnh đó lần nữa.
- **Đề xuất nhỏ nhất:** một ô «Tìm cảnh» ở Timeline, khớp tên và tóm tắt, bỏ dấu như ô tìm Arc; Enter tới cảnh kế. Chưa cần điều kiện theo Arc, góc nhìn, nhân vật. Phần còn lại của TK-04 đến TK-07 thành một hàng «N5 bước 2» ở Kế hoạch đợt 6 để không rơi mất.
- **Phiếu hoặc bảng phải đổi:** một phiếu màn cỡ S sau P-F27; P-F43 ca 9 thêm lối «Tìm trong Timeline» khi phiếu đó xong; Kế hoạch đợt 5 và 6, mục 3.
- **Ai quyết:** TL; đưa vào bản đầu hay không thì theo mục 3 của Kế hoạch.

### MD-240 · 🟠 · «Tìm chỗ nhắc tên và bí danh» sẽ chỉ tìm tên chính khi hồ sơ vào màn Tìm kiếm thật

- **Tài liệu muốn:** tìm theo «tên, bí danh» (TK-02, 09 `:476`). B5 vẽ lối này và ghi là lối dùng được hôm nay: «gõ «ông Sáu» → chọn hồ sơ → «Tìm chỗ nhắc tên và bí danh»».
- **Hiện đang:** màn đã có nút và gửi kèm `aliases`. Bản mẫu làm đúng: «ông Sáu» 53 đoạn, bấm nút thành 54. Cầu nối thật bỏ qua trường đó (`tauri-search.ts`, `searchQuery` chỉ lấy `query, scope, limit, doc_kinds, matchMode`), lõi cũng chỉ nhận một câu tìm. Nay chưa ai thấy vì app thật chưa có nhóm Hồ sơ Wiki. P-K19 nối nhóm đó («Màn Tìm kiếm chung có nhóm «Hồ sơ Wiki» trên dữ liệu thật»), nhưng không có ca nào cho nhóm này hay cho bí danh, và Phạm vi sửa không có `features/search/`. Nối theo phiếu thì nút hiện ra, màn ghi «theo tên và bí danh», mà lõi chỉ tìm tên chính.
- **Tác giả gặp gì:** hồ sơ Ông Sáu có hai tên khác: chú Sáu, ông lái đò. Bấm nút để rà trước khi cho ông chết ở Chương 81. Danh sách không có các đoạn gọi «chú Sáu», mà màn nói đã tính bí danh. Tác giả bỏ sót chính những chỗ nút này sinh ra để tìm.
- **Đề xuất nhỏ nhất:** `search_query` nhận thêm các cách gọi, trả mỗi đoạn một lần, đếm trên hợp của chúng. Chưa làm kịp thì P-K19 giữ nút ẩn, và màn không ghi «theo tên và bí danh».
- **Phiếu hoặc bảng phải đổi:** P-K19: thêm ca cho nhóm Hồ sơ Wiki ở Tìm kiếm và cho nút này, thêm `features/search/` vào Phạm vi. Phần lõi vào P-G08 (cùng sửa `query.rs` và số đếm).
- **Ai quyết:** TL.

### MD-241 · 🟡 · Màn không nói là chỉ tìm trong bản chính; đoạn đã cắt ở bản cũ trông như đã mất

- **Tài liệu muốn:** «hiển thị phạm vi thật của kết quả» (TK-08, 09 `:482`). «Khó tìm đoạn cũ» là khó khăn đã ghi (LD `01:71`). B5 ghi phạm vi là «Mùa gió chướng · bản chính hiện tại».
- **Hiện đang:** dòng phạm vi của app chỉ có «Truyện · Mùa gió chướng» (`SearchPage.svelte:1071`), bỏ vế «bản chính hiện tại». Chỉ mục chỉ có bản chính, theo thiết kế (16 `:87`): chữ của bản cũ rời kết quả ngay khi đổi bản chính, ca thử `follows_main_version_changes…` (`n5_search/tests.rs:708`) xác nhận. Màn trống: P-F43 ca 9 sẽ thêm «Mới tìm trong bản thảo.», P-F65 ca 9 thêm «Chưa tìm trong Lưu trữ.»; không câu nào nhắc bản cũ.
- **Tác giả gặp gì:** viết v2 của Chương 12, cắt cảnh Hạnh đốt thư. Hai tháng sau muốn dùng lại, gõ «đốt thư»: «Không có đoạn hay hồ sơ nào khớp». Cảnh vẫn còn ở v1, nhưng không gì trên màn gợi ý như vậy.
- **Đề xuất nhỏ nhất:** trả lại vế «bản chính hiện tại» ở dòng phạm vi. Ở màn trống, câu của P-F43 ca 9 thành «Mới tìm trong bản hiện tại của các Chương và bản thảo; chưa tìm trong bản cũ.» Tìm hẳn trong bản cũ (16 `:179`, Mở rộng) thì vào hàng «N5 bước 2» của MD-239.
- **Phiếu hoặc bảng phải đổi:** P-F43 ca 9, cộng một ca cho dòng phạm vi.
- **Ai quyết:** TL.

### MD-242 · 🟡 · Tìm từ Chương đang viết mà danh sách không cho biết chỗ nào ở trước, chỗ nào ở sau Chương đó

- **Tài liệu muốn:** tra bản thảo khi viết cảnh cũ thì «kiểm tra nguy cơ dùng trạng thái tương lai» (LD `01:124`).
- **Hiện đang:** App biết tác giả đi từ Chương nào (`App.svelte:1216`), nhưng chỉ dùng để chọn phạm vi. Đã thử từ Chương 80, tìm «vết sẹo»: danh sách là Chương 3, 41, 77, 90, chọn sẵn Chương 3, không có dấu nào ở chỗ Chương 80. Tên hay gặp thì Chương 79 nằm ở trang 4.
- **Tác giả gặp gì:** sửa lại Chương 80, cần biết vết sẹo lần gần nhất được tả ra sao. Câu đúng là ở Chương 77. Chọn nhầm Chương 90 thì tả vết sẹo đã lành trước khi nó lành.
- **Đề xuất nhỏ nhất:** một vạch «Đang viết · Chương 80» giữa hai dòng đứng trước và sau nó, kèm lối «Tới chỗ gần nhất trước đó». Thứ tự danh sách giữ như nay.
- **Phiếu hoặc bảng phải đổi:** P-G08 hoặc một phiếu màn nhỏ sau nó, vì cần đủ danh sách Chương mới đặt vạch đúng.
- **Ai quyết:** TL.

MD-237 và MD-238 rẻ và gặp hằng ngày, nên vào P-F39, P-F43 trước khi có người nhận.

## Câu hỏi cho chủ dự án

Không có câu mới. Hai câu của lượt 30/12 5:15 vẫn «chưa», và **không có trong Kế hoạch đợt 5 và 6, mục 4**, nên có thể chưa được hỏi. P-G16, P-F43 đều ghi tìm từ rời «chờ chủ dự án»:

1. **Tên riêng trùng với chữ thường: có cho tìm đúng tên đó không?** Lượt trước nêu «Lan» (khớp cả lần, lân, lăn, lan can). Lượt này thử thêm trên lõi: «Hạnh» gõ đủ dấu vẫn khớp «hạnh phúc», vì không phân biệt hoa thường. **Đề xuất:** có, một lựa chọn «Phân biệt hoa thường» và một nút «Chỉ đúng «Lan»»; mặc định như nay.
2. **Gõ nhiều từ thì tìm cả đoạn có đủ các từ mà không liền nhau không?** **Đề xuất:** có, cụm liền nhau vẫn đứng trước; trong nháy kép thì đúng nguyên cụm. Câu này còn quyết định vế «Gõ thêm chữ» ở MD-238 có đúng không.

Ghi chú cho TL: câu 1 ở mục 4 của Kế hoạch hỏi ba việc nhưng dòng «Đã chốt» chỉ trả lời việc nhập. «Tìm trong mọi Truyện» và giao diện tiếng Anh chưa có câu trả lời ở đó.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-93 | Còn, chờ câu 2. Thử lại trên lõi: «sẹo tay» không ra «Vết sẹo ở cổ tay trái.» |
| MD-94, MD-95 | Còn, ở P-G16 (`san_sang`, chưa ai nhận). Mã chưa đổi |
| MD-96, MD-97, MD-98 | Còn, ở P-F43 (`cho` P-G16). Chỉ ca 8 của phiếu cần P-G16, nên TL có thể cho làm trước các ca còn lại |

Đã khớp từ lượt trước: Ctrl+Shift+F và con trỏ ở ô tìm, câu «Đang hiện 100 trên…», dấu đang tìm (P-F32); tìm từ hay gặp không còn chậm (P-C35); về đúng Chương đang viết (P-E81).
