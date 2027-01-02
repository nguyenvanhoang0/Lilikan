# Đối chiếu mục đích · Tìm lại một chi tiết trong cả bộ truyện · 2027-01-01 07:13

- **Tạo lúc** 2027-01-01 07:13 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 6:11](../2026-12-31/0611-tim-kiem.md).
- **Main** f30f206c06380cb6b79f1dfbda173feb853062bc · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: chọn tìm trong một Quyển hay một Chương một lần thì lần tìm sau, từ Chương khác, app tự thu hẹp vào Quyển hay Chương mới đó, nên trả lời thiếu hoặc «Không có». 0 🔴, 3 🟠, 1 🟡, 0 câu hỏi mới.

**Cách kiểm.** App chạy trên Chromium 1.440 x 900 (một lượt 1.100 x 800) với cầu Tauri giả: Truyện 96 Chương, 4 Quyển, khớp cụm liền nhau như lõi. Chạy cùng các bước trên `main` và trên nhánh của PR #1676 (P-F43, `0af1a354`, đang chờ duyệt) để không báo điều PR đó đã sửa. Một ca thử tạm trên lõi thật (Linux), 21 câu tìm, trong bản sao ngoài repo.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; Telex, VNI; kho lớn; hồ sơ Wiki trong Tìm kiếm (P-K19 chưa làm).

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, dựa vào tìm kiếm (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`), và người lập dàn ý, chia Quyển trước khi viết (`:89`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Chương 30, tìm «Hạnh» trong Quyển 2; về sau đang ở Chương 80, tìm «vết sẹo» | chỉ tìm Quyển 4: ra 1 trên 3 chỗ | Có (MD-338) |
| Chọn «Chỉ Chương này» ở Chương 41, rồi tìm từ Chương 80 | «Không có đoạn hay hồ sơ nào khớp», dù Truyện có 3 chỗ | Có (MD-338) |
| Ctrl+F «cổ tay» trong Chương 81: không có; bấm Ctrl+Shift+F để tìm cả Truyện | ô tìm vẫn là câu cũ, phải gõ lại | Có (MD-339) |
| Tìm ở Truyện có đoạn tả dài 165 tiếng | màn hình chỉ đủ 2 kết quả | Có (MD-340) |
| Nhớ tên «Seraph…», gõ nửa tên | Tìm kiếm ra 0; Ctrl+F thì ra | Có (MD-341) |
| Gõ tên Chương (lõi) | ra đầu tiên, nhờ P-G16 | Không |
| Câu thoại có gạch ngang, phẩy; ngày «12/3/1975»; «Ca mê lia» cho «Ca-mê-lia» (lõi) | ra đúng | Không |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước, đọc lại nguồn, vẫn đúng. «LD» là Lilikan-doc `nghien-cuu/`; «04», «09», «16» ở `docs/hien-hanh/`; «B5» ở `docs/thiet-ke/van-ban/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mở lại dự án dở hay lâu ngày cần tra một chi tiết cách 50 đến 100 Chương, có câu văn để kiểm | LD `01:158`; 09 `:484` | **Đạt một phần** | Nhiều từ rời: P-G57. Còn hở MD-338, MD-340 |
| 2 | Tác giả viết tiếng Việt, hay cả tiếng Anh, cần tìm tên riêng đúng dù khác cách viết | LD `01:164`; 04 `:18` | **Đạt một phần** | «Hòa», «Hoà» đã là một (P-G16); tên gõ dở, số nhiều: MD-341 |
| 3 | Tác giả cần tìm cả tên Chương lẫn nội dung | 09 `:475`, `:484` | **Đạt một phần** | Lõi xong (P-G16); dòng riêng trên màn ở #1676 |
| 4 | Tác giả cần chọn nơi tìm và biết kết quả tính trên phạm vi nào | 09 `:482`, `:484`; 16 `:221` | **Đạt một phần** | Chọn Truyện, Quyển: #1676. App tự đổi nơi tìm: MD-338 |
| 5 | Tác giả đang viết cần tra xong rồi trở lại đúng chỗ, giữ mạch, không gõ lại | LD `06:9`, `01:55`, `01:57` | **Đạt một phần** | Lối về: P-E81 xong, P-F39 chưa. Lối đi: MD-339 |
| 6 | Tác giả cần tìm lại điều đã ghi ở hồ sơ, ý tưởng, dàn ý | LD `01:24`; 09 `:476` | Ý tưởng **Đạt**; còn lại **Chưa tới** | P-G02 đã gộp (không thử lại ở lượt này); P-K19, P-F82 |
| 7 | Tác giả sửa một chi tiết chạm nhiều Chương cần đi hết các chỗ nhắc | LD `01:71` | **Chưa tới** | P-G08, P-F39 Phần 3 |

## Phát hiện

### MD-338 · 🟠 · Nơi tìm hẹp của lần trước tự chuyển sang Quyển, Chương đang mở

- **Tài liệu muốn:** «Ô tìm kiếm mặc định ở truyện đang mở» (09 `:484`); B5 `:35` cũng ghi «Truyện đang mở (mặc định)». Khi không ra, màn có «nút theo việc còn làm được», trước hết là tìm rộng hơn (B5 `:112`).
- **Hiện đang:** app nhớ **loại** nơi tìm («Quyển», «Chương», «Thư viện»), không nhớ nơi nào, rồi áp loại đó vào chỗ đang đứng (`app/src/lib/features/search/SearchPage.svelte:121`, `:862`). Đã thử: ở Chương 30 chọn «Quyển 2»; sang Chương 80, Ctrl+Shift+F, ô «Trong» tự là «Quyển 4», nơi tác giả chưa chọn bao giờ. «Chỉ Chương này» cũng vậy; chọn «Thư viện» thì vẫn ở Thư viện. Cả ba kéo dài tới khi đóng app. Màn trống chỉ có nút «Tìm không dấu». Nhánh #1676 cho cùng kết quả: `App.svelte` giữ `kind`, xóa `key`, và `scopes.ts` lấy mục cùng loại đang mở.
- **Tác giả gặp gì:** sáng rà Hạnh trong Quyển 2. Chiều viết Chương 80, tìm «vết sẹo» để tả cho khớp. App trả lời 1 đoạn ở Chương 77, không có Chương 3 (sẹo ở **cổ tay trái**) và 41. Tác giả tin đó là lần đầu nhắc tới và tả sẹo ở tay phải. Sau lần chọn «Chỉ Chương này» thì câu trả lời là «Không có», dễ hiểu là chưa từng viết.
- **Đề xuất nhỏ nhất:** mở Tìm kiếm từ chỗ viết mà chỗ đó không nằm trong nơi đã chọn thì về Truyện đang mở. Quay lại từ một kết quả thì giữ nguyên nơi đã chọn, kể cả khi kết quả mở ở khung phụ (P-F39). Màn trống ở Quyển, Chương, Thư viện có thêm «Tìm trong cả Truyện».
- **Phiếu hoặc bảng phải đổi:** P-F43 đang chờ duyệt ở #1676 và đã viết lại đúng chỗ này; không muốn chặn PR thì thêm ca vào P-F39 Phần 3.
- **Ai quyết:** TL.

### MD-339 · 🟠 · Từ thanh Tìm của Chương sang tìm cả Truyện thì phải gõ lại

- **Tài liệu muốn:** cần để ý «công gõ lại» và «thời gian lấy đúng chi tiết» (LD `01:57`); tra một chi tiết rồi trở lại viết là lời hứa cần chứng minh (LD `06:9`).
- **Hiện đang:** đã thử: Ctrl+F «cổ tay» ở Chương 81 báo «Không có kết quả trong Bến thứ 81», không có lối nào sang cả Truyện (`app/src/lib/editor/FindBar.svelte`). Bấm Ctrl+Shift+F ngay ở thanh đó: ô tìm hiện câu của lần trước, «vết sẹo», kèm kết quả của câu đó. Bôi một câu rồi bấm Ctrl+Shift+F: ô tìm trống, trong khi Ctrl+F thì lấy chữ đang bôi. `App.svelte:1206-1229` chỉ đổi trang, không mang chữ theo. P-F39, P-F43, P-F91 không có ca này.
- **Tác giả gặp gì:** đang viết, không nhớ sẹo ở tay nào. Ctrl+F là phím quen, gõ «cổ tay», không có. Phải mở Tìm kiếm, gõ lại; màn lại đang đầy kết quả của câu khác nên dễ đọc nhầm.
- **Đề xuất nhỏ nhất:** Ctrl+Shift+F mang theo chữ trong thanh Tìm đang mở, không có thì chữ đang bôi (một đoạn, theo đúng giới hạn của Ctrl+F); không có cả hai thì giữ câu cũ như nay. Thanh Tìm báo không có thì có thêm nút «Tìm trong cả Truyện».
- **Phiếu hoặc bảng phải đổi:** P-F39 Phần 2 hoặc Phần 3; nút ở thanh Tìm theo bố cục một hàng của P-F91. A0 chưa vẽ: ghi Chỗ lệch.
- **Ai quyết:** TL.

### MD-340 · 🟠 · Danh sách in trọn đoạn văn, nên truyện có đoạn dài chỉ thấy một, hai kết quả mỗi màn

- **Tài liệu muốn:** «200 Chương có ông Sáu vẫn đọc được» (B5 `:71`); tìm kiếm là để «xem đoạn trích» (TK-03, 09 `:477`).
- **Hiện đang:** mỗi dòng in hết đoạn, không cắt (`SearchResults.svelte:193`; `.excerpt` chỉ có màu và cỡ chữ). Dòng đang chọn còn in đoạn đó thêm lần nữa ngay dưới. Số đo ở 1.440 x 900, mỗi Chương một chỗ khớp, khớp nằm khoảng hai phần ba đoạn:

  | Đoạn khớp dài | Kết quả thấy trọn | Chỗ khớp ở Xem nhanh |
  |---|---|---|
  | dưới 10 tiếng | 7 | thấy ngay |
  | 84 tiếng | 3 | thấy ngay |
  | 165 tiếng | 2 (1.100 x 800: 1) | thấy ngay |
  | 246 tiếng | 1 | thấy ngay |
  | 489 tiếng | 1 | nằm dưới mép khung, không tự cuộn tới |

  Nhánh #1676 cho cùng số đo. P-B27 để «đoạn dài» trong miền.
- **Tác giả gặp gì:** truyện nhiều đoạn tả, tìm «Hạnh» có 96 Chương. Thay vì lướt bảy dòng mỗi màn, tác giả cuộn qua từng đoạn văn để tìm chữ được tô, hơn ba mươi màn nếu đoạn dài 165 tiếng.
- **Đề xuất nhỏ nhất:** ở danh sách, cắt còn khoảng hai dòng quanh chỗ khớp, có «…» ở chỗ cắt; đoạn đủ đã có ở Xem nhanh. Chương có một chỗ khớp thì không in lại đoạn đó ở dưới. Xem nhanh tự cuộn tới chỗ khớp.
- **Phiếu hoặc bảng phải đổi:** P-G08 (đang sắp sửa danh sách này, và sẽ làm nó dài thêm). Cắt ở giao diện, không đổi lõi.
- **Ai quyết:** TL.

### MD-341 · 🟡 · Tìm kiếm chỉ khớp trọn từ, Ctrl+F khớp cả nửa từ, và màn không nói điều đó

- **Tài liệu muốn:** tìm tên riêng không được có «sai lệch giữa cách dùng hoặc ngôn ngữ» (LD `01:164`); bản Windows gồm viết tiếng Anh (04 `:18`).
- **Hiện đang:** thử trên lõi: «Seraph» không ra «Seraphina», «brother» không ra «The brothers left», «bến sôn» không ra «bến sông». Ctrl+F «sẹ» thì ra «sẹo». Câu tìm gửi cho FTS5 là cụm trọn từ (`n5_search/matches.rs`, `Pattern`). Màn chỉ ghi «cả cụm». P-G57 để ngoài miền ký tự đại diện, không nhắc số nhiều hay tên gõ dở.
- **Tác giả gặp gì:** khi P-G25, P-F60 xong, người dịch đổi «Heart Sword», bấm «Tìm «Heart Sword» trong bản dịch EN» (P-F60 ca 8b) để sửa từng chỗ. Các chỗ viết «Heart Swords» không có trong danh sách, và số đếm trông như đã đủ.
- **Đề xuất nhỏ nhất:** với bản văn tiếng Anh, từ cuối của câu tìm khớp cả phần đầu của từ (FTS5 có sẵn, không phải dựng lại chỉ mục). Tiếng Việt giữ trọn từ, vì «Lan» sẽ ra cả «lang», «lành»; chỉ khi ra 0 mới mời «Tìm cả từ bắt đầu bằng «Seraph»».
- **Phiếu hoặc bảng phải đổi:** P-G57 (một ca); P-F60 ca 8b dẫn tới ca đó.
- **Ai quyết:** TL.

MD-338 nên xem trước khi gộp #1676. MD-339 và MD-340 rẻ, gặp hằng ngày.

## Câu hỏi cho chủ dự án

Không có câu mới. Hai câu của lượt 30/12 5:15 đã được trả lời 31/12 08:03 (P-G57). Ở Kế hoạch mục 4 câu 1, «tìm trong mọi Truyện» có trong bản đầu hay không vẫn chưa có câu trả lời; P-F43 đang làm theo «mỗi lần một Truyện».

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-93 | Còn, đã chốt làm ở P-G57 (`cho` P-F43, P-G08) |
| MD-94 | Lõi **đã sửa** ở P-G16: thử lại, «Cầu Bến» ra Chương «Cầu Bến Gió». Dòng riêng trên màn ở #1676 |
| MD-95 | **Đã sửa** ở P-G16 (theo ca thử của phiếu) |
| MD-96, 97, 98, 238, 241 | Còn trên `main`; #1676 đang chờ duyệt. Đã thấy trên nhánh đó: mọi Quyển có trong «Trong», vế «bản chính hiện tại», câu «chưa tìm trong bản cũ» |
| MD-237 | Còn, ở P-F39 Phần 3 (`san_sang`) |
| MD-239 | Còn, ở P-F82 (`cho` P-F43) |
| MD-240 | Còn, ở P-G08 và P-K19 (`san_sang`) |
| MD-242 | Còn, ở P-G08 |
