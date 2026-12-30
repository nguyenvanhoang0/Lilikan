# Đối chiếu mục đích · Hồ sơ nhân vật, nơi chốn: tra nhanh khi viết, không thành việc nhập liệu · 2026-12-30 23:12

- **Tạo lúc** 2026-12-30 23:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [29/12 22:12](../2026-12-29/2212-ho-so-wiki.md).
- **Main** a03b62a476489a6724125b55bef775bdad0357d7 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Tạo hồ sơ chỉ với một cái tên, đổi tên, tên khác, nhãn và Lưu trữ nay đã chạy trong app. Chỗ lệch nặng nhất là ở series: tạo «Ông Sáu» trong Truyện mới thì app không nói Dùng chung đã có Ông Sáu, và hai hồ sơ đó về sau không gộp được. 0 🔴, 4 🟠, 2 🟡, không có câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Luật trùng tên, tên khác chạy thêm trên lõi thật (Linux) bằng một chương trình thử ngoài repo. Hai nơi cho kết quả khác nhau ở MD-201, nên mục đó tính theo lõi.

**Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI, kho nhiều hồ sơ. Các PR chưa gộp chỉ đọc phiếu, chưa chạy: #1434 (P-F15), #1398 (P-E31), #1475 (P-E45), #1473 (P-G32).

**Hai kiểu tác giả đã đi thử.** Người sửa trong lúc viết, cần Wiki bên cạnh (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:98`, viết tắt «HS») và người dựng thế giới trước, chưa có Chương nào (HS `:94`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết, gọi hồ sơ Ông Sáu bằng «@ông sáu» | không ra | Có: vẫn như lượt trước (MD-30, chờ #1434) |
| Ở danh sách Wiki, tạo thêm một hồ sơ trong Truyện rồi về danh sách | 2 lần bấm, gõ tên, Enter | Không; lượt trước chưa làm được |
| Cũng việc đó cho Dùng chung, danh sách đang lọc «Dùng chung» | 5 lần bấm, gõ tên, Enter | Có: phải tự đổi «Thuộc về» mỗi lần (MD-203) |
| Thêm tên khác «Thành» cho nhân vật Thanh | không làm được | Có: app nói «Trùng tên chính» (MD-202) |
| Đọc lần lượt các hồ sơ | 2 lần bấm mỗi hồ sơ | Có: phải nhớ vừa đọc tới ai (MD-204) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «TH» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần tra một chi tiết ngay cạnh bản văn, để không đứt mạch | LD `06:54`, `01:55`; 09 `:720` | **Chưa tới**: P-F15, rồi P-E47, P-E49 | MD-30 còn trên `main` |
| 2 | Người viết theo mạch cần có hồ sơ chỉ với một cái tên, rồi thêm dần, để không phải điền biểu mẫu | LD `01:115`, `01:120`; 09 `:735` | **Đạt** phần tạo; **Chưa tới** phần thêm dần: P-E31, P-E53 | Đi thử; MD-206 |
| 3 | Người dựng thế giới trước cần lập nhiều hồ sơ khi chưa có Chương, để có bộ tư liệu riêng | HS `:94`, `:126`; 09 `:712` | **Đạt** trong Truyện; **Đạt một phần** ở Dùng chung | MD-203 |
| 4 | Tác giả series cần một hồ sơ dùng cho nhiều Truyện, để không chép hai lần | 09 `:717`, `:737`; HS `:272` | **Chưa tới**: P-F16; **Thiếu** lời nhắc lúc tạo | MD-201 |
| 5 | Tác giả có nhân vật mang nhiều tên cần ghi đủ các tên đó, để tìm và nhận ra đúng người | 09 `:716`, `:730`, `:737`; 02 `:89` | **Đạt một phần**: tên chỉ khác dấu thì không ghi được | MD-202 |
| 6 | Tác giả sắp viết tiếp cần đọc lại một loạt hồ sơ theo bộ lọc, để khỏi mất công khôi phục bối cảnh | LD `01:32`; 16 `:151`; TH `:279` | **Thiếu** | MD-204 |
| 7 | Người dựng thế giới cần biết hồ sơ nào đã vào truyện, để tư liệu không thành đống chi tiết chưa dùng | LD `01:29`; 09 `:739`; 16 `:162` | **Chưa tới** ở từng hồ sơ (P-F29); **Thiếu** ở danh sách | MD-205 |

## Phát hiện

### MD-201 · 🟠 · Tạo hồ sơ trong Truyện thì app không nói Dùng chung đã có hồ sơ cùng tên

- **Tài liệu muốn:** «Một truyện có thể tham chiếu hồ sơ chung» và «Tên trùng trả về các ứng viên để tác giả chọn» (09 `:737`).
- **Hiện đang:**
  - Lõi chỉ tra hồ sơ của Truyện và hồ sơ Dùng chung mà Truyện **đã** dùng (`crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs:150`, `:575`). Chạy trên lõi thật: Ông Sáu ở Dùng chung, tra «Ông Sáu» trong Truyện ra rỗng, tạo được ngay hồ sơ thứ hai.
  - Bộ lệnh mẫu lại báo trùng, vì coi mọi hồ sơ Dùng chung là của Truyện (`app/src/lib/bridge/sample-wiki.ts:97`). Màn thử và bộ thử giao diện vì vậy trông đúng.
  - Sửa lại rất khó: gộp hồ sơ khác phạm vi bị từ chối và nằm ngoài miền (P-G32 ca 8 và `:79`, P-E30 `:77`).
- **Phiếu đang chờ không phủ:** P-F16 cho dùng hồ sơ chung từ ⋯ của **chính hồ sơ đó**. Tác giả phải tự nhớ là đã có. [Báo cáo định kỳ 27/12 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-27/0530.md) từng đề xuất «không báo» ca này, khi chưa có P-F16; nay có lối dùng chung thì nên xét lại.
- **Tác giả gặp gì:** viết xong bộ một, để Ông Sáu ở Dùng chung. Sang Truyện thứ hai gõ «Ông Sáu», Enter, có ngay một Ông Sáu trống. Viết 20 Chương, tên trong bản văn gắn vào hồ sơ mới. Lúc thấy hai Ông Sáu ở Thư viện thì không gộp được nữa.
- **Đề xuất nhỏ nhất:** tạo trong Truyện thì tra thêm ở Thư viện. Có hồ sơ trùng thì dải báo ghi «Dùng chung đã có «Ông Sáu»», kèm nút «Dùng hồ sơ đó trong Truyện này» và «Vẫn tạo hồ sơ mới». Lệnh `wiki_profile_find` gọi được ở Thư viện, không cần đổi lõi. Bộ lệnh mẫu sửa cho giống lõi.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F16 (`san_sang`, chưa ai nhận; phiếu đó đã có `wiki_profile_share` và đã sửa `wiki-browse/`, `bridge/`).
- **Ai quyết:** TL.

### MD-202 · 🟠 · Tên khác chỉ khác dấu thì không thêm được, app nói là «Trùng tên chính»

- **Tài liệu muốn:** ghi được «Tên thật/giả, biệt danh, danh xưng» của nhân vật (02 `:89`), «cách viết, biến thể» của thuật ngữ (09 `:730`). Tìm theo bí danh là Cơ bản (09 `:716`).
- **Hiện đang:**
  - Hồ sơ «Thanh», ⋯ › Tên khác…, gõ «Thành»: ô báo «Trùng tên chính», không thêm. Lõi so hai tên sau khi **bỏ dấu** (`m02_wiki/profile/names.rs:108`, `:141`). Trên lõi thật, Thanh/Thành, Hòa/Hoà, Tú/Tư đều bị trả trống.
  - Kho vẫn chứa được: đổi tên Thanh thành Thành rồi đổi về thì «Thành» nằm ở Tên khác. Chỉ hộp thêm tên là chặn.
  - P-K05 lại so tên **có dấu**, «khác dấu không khớp» (`:36`), và dặn với «Hoà», «Hòa» thì «tác giả thêm tên khác» (`:89`). Việc được dặn đó không làm được.
- **Tác giả gặp gì:** Thanh giả trai, lấy tên Thành suốt Quyển 2. Không ghi được tên Thành vào hồ sơ. Khi có Duyệt Wiki, mọi chỗ «Thành» không được nhận ra là Thanh. Câu «Trùng tên chính» còn làm tác giả tin app đã hiểu hai tên là một.
- **Đề xuất nhỏ nhất:** thêm và sửa tên khác thì chỉ coi là trùng khi giống cả dấu (không phân biệt hoa thường, dạng tổ hợp), như P-F17 đã chốt cho tag «Bến Gió» và «Bến Giò». Tìm kiếm vẫn khớp không dấu như nay.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S ở `profile/names.rs`, sửa câu mô tả `wiki_alias_add` ở `lenh_nen_v0.toml:119` (ghi từ 20/12, trước P-K05); nên trước P-K05.
- **Ai quyết:** TL.

### MD-203 · 🟠 · Đang lọc «Dùng chung» mà bấm «+ Tạo hồ sơ» thì hồ sơ vẫn vào Truyện đang viết

- **Tài liệu muốn:** tạo từ tab Wiki thì «Phạm vi là Truyện đang chọn, hoặc Dùng chung ở phạm vi Độc lập» (`docs/thiet-ke/van-ban/A15-Soan-Wiki.md:11`). Quản lý Wiki dùng chung là Cơ bản (09 `:717`).
- **Hiện đang:**
  - Nút tạo không gửi bộ lọc sang trang tạo (`app/src/lib/features/wiki-browse/WikiBrowseView.svelte:79`). «Thuộc về» luôn là Truyện của điểm Viết tiếp (`new-profile.ts:64`).
  - Đã thử: lọc «Dùng chung», tạo «Bến Gió», Quay lại. Danh sách vẫn chỉ có Ông Sáu, không thấy Bến Gió. Muốn đúng chỗ thì mỗi hồ sơ thêm ba lần bấm, và lần sau ô lại về Truyện.
- **Phiếu đang chờ không phủ:** P-F41 chọn sẵn Truyện khi tạo ở trang Truyện. P-F16 chỉ nhắc nơi mặc định phải hiện rõ và đổi được, tức như nay.
- **Tác giả gặp gì:** dựng thế giới chung cho ba Truyện, lập một lượt 20 nơi chốn. Quên đổi ô ở vài cái thì chúng rơi vào Truyện đang viết và không hiện ở danh sách đang lọc, nên tưởng chưa tạo và tạo lại. Sửa bằng P-F16 là sao chép từng cái rồi Lưu trữ bản cũ.
- **Đề xuất nhỏ nhất:** đang lọc «Dùng chung» thì trang tạo chọn sẵn «Dùng chung». Tạo xong mà hồ sơ không khớp bộ lọc thì thông báo ghi nơi chứa: «Đã tạo hồ sơ «Bến Gió» ở Mùa gió chướng.».
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F54 (`san_sang`, đang sửa đúng danh sách này) hoặc P-F16.
- **Ai quyết:** TL.

### MD-204 · 🟠 · Đọc lần lượt nhiều hồ sơ thì lần nào cũng phải quay về danh sách

- **Tài liệu muốn:** «Duyệt mục trước hoặc sau cùng loại Chương, Wiki hoặc Ý tưởng theo phạm vi, tìm kiếm, bộ lọc và thứ tự của danh sách nguồn, kể cả khi qua trang» (16 `:151`). Chủ dự án đã chốt có cho Wiki, làm ở trang hồ sơ (TH `:279`, V-23).
- **Hiện đang:**
  - Trang hồ sơ chỉ có «Quay lại» và ⋯ (`app/src/lib/features/wiki-browse/WikiProfile.svelte:148`).
  - Khung danh sách cạnh trang đọc chốt 30/12 (A1.2 #121) sẽ giải việc này cho Chương, Ý tưởng và Timeline, nhưng P-T25 `:59` và P-F73 `:66` để Wiki ở ngoài.
  - Không phiếu, không bảng đợt nào nhắc tới lối trước và sau của hồ sơ; V-23 không có ở `docs/phieu/`.
- **Tác giả gặp gì:** nghỉ hai tháng, trước khi viết tiếp muốn đọc lại 12 nhân vật chính. Mỗi người là một lần quay lại và một lần bấm, vừa bấm vừa nhớ mình đọc tới ai.
- **Đề xuất nhỏ nhất:** mở hồ sơ từ danh sách thì đầu trang có «‹ 3 / 12 ›» theo đúng thứ tự và bộ lọc đang có, qua được ranh giới trang. Tới đầu hoặc cuối thì nút mờ. Mở từ nơi khác thì không hiện.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F54, vì phiếu đó đang giữ bộ lọc, cách xếp và đường quay lại; phần đổi trang khi còn chữ chưa lưu để P-E31, P-E53.
- **Ai quyết:** TL.

### MD-205 · 🟡 · Danh sách không cho biết hồ sơ nào chưa có trong truyện

- **Tài liệu muốn:** «Hồ sơ Wiki ghi **Đã sử dụng** hoặc **Chưa sử dụng** từ các nơi dùng hoặc tham chiếu đã được tác giả xác nhận» (09 `:739`). Chỗ vướng khi xây dựng thế giới là «Quá nhiều chi tiết chưa dùng» (LD `01:29`).
- **Hiện đang:** hàng trong danh sách có tên, tóm tắt, loại, nơi chứa, ngày sửa (`WikiBrowse.svelte:195-233`), bộ lọc chỉ có Loại và Nguồn. P-F29 cho xem ở từng hồ sơ. P-F54 `:51` ghi «Số nơi dùng… để sau», nhưng Kế hoạch đợt 5 và 6 không có dòng nào giữ lại. Bên Ý tưởng, việc tương tự đã có P-G02 ca 7b (MD-197).
- **Tác giả gặp gì:** lập 200 hồ sơ trước khi viết. Tới Quyển 2 muốn biết ai, nơi nào chưa từng xuất hiện để dùng hay bỏ. Phải mở từng hồ sơ.
- **Đề xuất nhỏ nhất:** bộ lọc «Chưa nhắc tới» ở danh sách, tính từ tên đã xác nhận như P-F29, kèm câu «Chỉ tính tên đã xác nhận trong bản văn» để không ai tưởng là đếm chữ.
- **Phiếu hoặc bảng phải đổi:** P-F29 thêm một hàng, hoặc một dòng ở Kế hoạch đợt 6. Chỉ có ích sau P-E47, P-E48.
- **Ai quyết:** TL.

### MD-206 · 🟡 · Gõ tên hồ sơ rồi «Quay lại» thì tên mất, không hỏi

- **Tài liệu muốn:** rời trang mới «đã có nhãn, mục hay chữ» thì hỏi trước khi bỏ, «trang còn trống thì đóng luôn» (P-B66 `:50`, chốt 23/12). Tạo hồ sơ là «có ngay một trang trống mở trong Soạn thảo», không qua biểu mẫu (09 `:735`).
- **Hiện đang:** đã thử hai lần. Gõ «Người gác đèn», bấm «Quay lại»: về danh sách, không hộp hỏi, không có hồ sơ; mở lại thì ô tên trống. Không gõ tên, chỉ chọn nhãn «Nhân vật», bấm «Quay lại»: app hỏi «Bỏ trang hồ sơ mới?». Phép kiểm chỉ xét nhãn (`WikiNewView.svelte:220`).
- **Tác giả gặp gì:** trang trông như tài liệu, mà tài liệu ở app này tự lưu. Gõ tên xong bấm «Quay lại» để ghi người kế tiếp; cuối buổi mới thấy thiếu vài người.
- **Đề xuất nhỏ nhất:** điều kiện hỏi tính cả ô tên có chữ. Hộp có thêm nút «Tạo hồ sơ» đứng trước «Bỏ trang mới».
- **Phiếu hoặc bảng phải đổi:** một dòng ở P-F71 (dọn lỗi nhỏ, `san_sang`) hoặc P-F54.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có. Hai câu của lượt trước đã được trả lời ngày 29/12 23:05.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-30 | **Còn** trên `main`: «@ông sáu» vẫn báo «Không có kết quả khớp». P-F15 đang ở #1434, chờ gộp |
| MD-31 | **Còn một phần.** Lõi ghi được tóm tắt (P-K18 đã gộp), ô nhập ở P-E31 (#1398). Phần «chưa có tóm tắt thì danh sách hiện dòng đầu của bài»: lõi đã trả `body_line`, nhưng danh sách không đọc (`wiki-browse/live.ts:27`) và không phiếu nào nhận. Nên thêm một dòng vào P-E53 |
| MD-32 | **Còn** trên màn. Lõi có 29 trường gợi ý (P-K18), menu «+ Trường» ở P-E31 (#1398) |
| MD-33 | **Còn**: P-F16, `san_sang`, chưa ai nhận. MD-201 và MD-203 là hai phần phiếu đó chưa có |
| MD-34 | **Còn**: P-K19, chờ P-C35 |
| MD-35 | **Còn**: P-F17, `san_sang`, chưa ai nhận |
| MD-36 | **Còn**: P-K20 rồi P-F53, chờ P-E45 (#1475) |
| Câu 29/12 về «Tình trạng tại mốc» | Đã chốt; trang đọc còn ghi cứng tên cũ (`wiki-browse/vi.json`), P-F15 ca 11 nhận |

Phần lượt trước chưa đi thử được vì chưa có trong app nay **đã chạy**: tạo, đổi tên, tên khác, nhãn, Lưu trữ kèm Hoàn tác (P-E05).
