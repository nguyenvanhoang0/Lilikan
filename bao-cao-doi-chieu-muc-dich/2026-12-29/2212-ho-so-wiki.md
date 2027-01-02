# Đối chiếu mục đích · Hồ sơ nhân vật, nơi chốn: tra nhanh khi viết, không thành việc nhập liệu · 2026-12-29 22:12

- **Tạo lúc** 2026-12-29 22:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 241b26f66b6428d65cd4d1882f131a2427af4e1d · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Danh sách và trang đọc hồ sơ đã chạy; chỗ lệch nặng nhất là đang viết thì không gọi thẳng được một hồ sơ: gõ «@ông sáu» app trả «Không có kết quả khớp» dù hồ sơ có thật. 0 🔴, 7 🟠, 0 🟡, 2 câu hỏi.

**Cách kiểm.** Đi thử trên Chromium 1440x900 với bộ lệnh mẫu. Phần tạo hồ sơ, trường có sẵn, tham chiếu và tìm trong Truyện chạy thêm trên lõi thật (Linux) bằng một chương trình thử ngoài repo. Phần thử trên màn chạy ở `90b10a22`; hai commit sau đó chỉ đổi tài liệu và phiếu. **Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI. Tạo, sửa và soạn hồ sơ chưa có trong app thật (P-E05, P-E31, P-E53), nên chỉ đọc thiết kế, phiếu và mã.

**Hai kiểu tác giả đã đi thử.** Người sửa trong lúc viết, cần Wiki bên cạnh (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:98`, viết tắt «HS») và người dựng thế giới trước, chưa có Chương nào (HS `:94`).

| Đường đi | Số thao tác | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết, xem hồ sơ Ông Sáu qua Thư viện | 3 lần bấm và 1 lần gõ; rời hẳn trang viết | Có: «Trở lại vùng viết» tắt ở trang hồ sơ (đã có MD-06, P-E81) |
| Cũng việc đó qua Bảng lệnh | 1 phím tắt, gõ «wiki», Enter, gõ tên, bấm hàng | Có: phải biết gõ «wiki» trước, gõ tên người thì không ra (MD-30) |
| Tìm «ông Sáu» trong một Truyện khi hồ sơ ở Dùng chung (lõi thật) | không ra | Có: danh sách của Truyện không có hồ sơ đó (MD-33) |
| Tìm hồ sơ bằng một chi tiết còn nhớ, «chuyến đò» | không ra | Có: màn nói «Không có hồ sơ khớp.» dù chữ đó đang hiện ở hàng Ông Sáu (MD-34) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và app. «LD» là Lilikan-doc `nghien-cuu/`; «09», «16» là các tệp cùng số trong `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần tra một chi tiết của nhân vật ngay cạnh bản văn, để không đứt mạch | LD `06:54`, `01:55`; 09 `:720`; 16 `:140` | **Chưa tới**: P-E47, P-E49. **Thiếu** lối gọi thẳng | MD-30 |
| 2 | Người viết theo mạch cần có hồ sơ chỉ với một cái tên, rồi thêm dần khi cần, để không phải điền biểu mẫu | LD `01:115`, `01:120`; HS `:95`; 09 `:735` | **Chưa tới**: P-E05, P-E31, P-E53. Cách tạo ở phiếu đúng ý; **Thiếu** trường gợi ý | MD-32 |
| 3 | Người dựng thế giới trước cần lập và xếp nhiều hồ sơ khi chưa có Chương, để có bộ tư liệu riêng | HS `:94`, `:126`; 09 `:771` | **Đạt một phần**: lõi tạo được khi chưa có Chương; xếp mới có theo loại | MD-35 |
| 4 | Tác giả có nhiều nhân vật cần tìm lại hồ sơ bằng tên, tên khác, loại, thẻ hay nội dung, để khỏi lục từng cái | 09 `:716`, `:476`; LD `01:71` | **Đạt** với tên, tên khác, loại; **Thiếu** với thẻ, nội dung | MD-31, MD-34, MD-35 |
| 5 | Tác giả series cần một hồ sơ dùng chung cho nhiều Truyện, để không chép hai lần | 09 `:717`, `:737`; HS `:272` | **Thiếu** trên màn; lõi có | MD-33 |
| 6 | Tác giả vừa viết ra một chi tiết cần đưa vào hồ sơ kèm chỗ nguồn, để sau này kiểm lại được | LD `01:118`, `01:120`, `01:159`; 09 `:718` | **Chưa tới** với tên hồ sơ (P-E47); **Thiếu** với từng chi tiết | MD-36 |
| 7 | Tác giả cần đổi tên, gộp, bỏ và lấy lại hồ sơ mà không mất nội dung, liên kết | 09 `:715`, `:722` | **Chưa tới**: P-E05, P-E30 (lõi đã có) | — |

## Phát hiện

### MD-30 · 🟠 · Đang viết không gọi thẳng được một hồ sơ; gõ «@» thì bị báo là không có

- **Tài liệu muốn:** «tra được chi tiết đúng theo vị trí trong truyện mà vẫn giữ nhịp viết» là khoảng trống đáng chú ý của thị trường (LD `06:54`). Tra hồ sơ trong Soạn thảo là Cơ bản (09 `:720`). Thiết kế: «@» tìm hồ sơ Wiki (A24 `:27`), Bảng lệnh @ là một lối vào hồ sơ (A23 `:120`).
- **Hiện đang:**
  - Đã thử trong Soạn thảo: Ctrl+P rồi «@ông sáu» ra nhãn «Chỉ hồ sơ Wiki» và câu «Không có kết quả khớp. Thử sửa chữ tìm.», dù Ông Sáu có trong danh sách. Gõ «ông sáu» ở Bảng lệnh cũng không ra.
  - P-B96 `:51` chốt vậy vì lúc đó «chưa có màn đích». Nay đã có trang hồ sơ (P-B47), nhưng không phiếu nào nhận «@».
  - P-E49 mở Wiki cạnh bản văn, nhưng chờ P-E53 (viết bài ở hồ sơ), tức sau P-E05, P-E31, P-K08, P-E60. Phần chỉ đọc không cần những phiếu này.
- **Tác giả gặp gì:** viết tới Chương 40, quên mắt Ông Sáu màu gì. Gõ «@ông sáu», app bảo không có, nên tưởng chưa lập hồ sơ và lập thêm một cái nữa; hoặc rời trang viết để đi tìm.
- **Đề xuất nhỏ nhất:** (1) «@» đọc `wiki_profile_list`, Enter mở trang hồ sơ, Ctrl+Enter mở ở khung phụ như P-E84. Chưa làm kịp thì bỏ nhãn «Chỉ hồ sơ Wiki» và câu báo sai. (2) Tách khỏi P-E49 phần mở trang hồ sơ **chỉ đọc** ở khung phụ, chỉ chờ P-E68.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S ở `features/command-palette/`; P-E49.
- **Ai quyết:** TL.

### MD-31 · 🟠 · Dòng tóm tắt của hồ sơ không ai ghi được

- **Tài liệu muốn:** tra nhanh khi viết (09 `:720`); trích dẫn «hiện Tổng quan của hồ sơ gốc» (A15 `:138`).
- **Hiện đang:**
  - Hàng trong danh sách và mục Tổng quan của trang hồ sơ đều hiện `summary` (`app/src/lib/features/wiki-browse/WikiBrowse.svelte:223`, `WikiProfile.svelte:73`). Hợp đồng `wiki.v1` cũng đưa trường này vào thẻ hồ sơ (`m02_wiki/wiki_reader.rs`, `read_card`).
  - Không lệnh nào ghi nó: `WikiProfileCreateReq` không có (`m02_wiki/commands.rs:93`), không có lệnh sửa. Chỉ lượt đưa ý vào Wiki và nhập gói ghi được. Lõi thật: hồ sơ vừa tạo có tóm tắt trống.
  - P-E05, P-E31, P-E53 không nhắc tới. Bài viết ở mục Tổng quan (P-E53) là một Doc riêng, không đổ vào tóm tắt. Bộ mẫu có sẵn tóm tắt nên màn thử trông vẫn đủ.
- **Tác giả gặp gì:** lập 60 hồ sơ. Danh sách chỉ còn tên và loại, không phân biệt được hai người cùng tên Sáu. Thẻ tóm tắt khi đưa con trỏ vào tên trong bản văn (P-E47 `:22`) nếu lấy từ trường này thì cũng trống, phải mở hồ sơ.
- **Đề xuất nhỏ nhất:** một ô «Tóm tắt» một dòng, không bắt buộc, ở đầu trang hồ sơ, kèm một lệnh ghi. Chưa điền thì danh sách và thẻ lấy dòng đầu của bài ở Tổng quan.
- **Phiếu hoặc bảng phải đổi:** thêm vào P-E31, kèm một lệnh `wiki_*` ở lõi; P-E47 ghi rõ thẻ lấy chữ từ đâu.
- **Ai quyết:** TL.

### MD-32 · 🟠 · Hồ sơ chỉ có sẵn hai trường, phần còn lại tác giả phải tự tạo

- **Tài liệu muốn:** mỗi loại hồ sơ có «Trường gợi ý» (09 `:724-733`); bảng mục ghi sẵn trường, ví dụ Tính cách và động cơ có Tính cách, Giọng nói, Ham muốn, Nỗi sợ (A15 `:30`; đặc tả 30/11 `:55`). Biểu mẫu có «công điền và bảo dưỡng» (LD `01:115`).
- **Hiện đang:** lõi chỉ tạo sẵn «Vai trong dàn» và «Giới tính» (`m02_wiki/catalog.rs:24`), chạy thật ra đúng hai trường, đều ở Tổng quan. Sáu mục còn lại được gợi ý cho Nhân vật không có trường nào. Từ điển riêng cho từng Truyện, không lấy thêm từ Thư viện (P-K13 `:39`). P-E31 «+ Trường» liệt kê trường đã có rồi tới «Tạo trường mới»; không phiếu nào thêm trường gợi ý. Màn mẫu lại có sẵn Ngoại hình, Giọng nói, Nỗi sợ (`features/wiki-edit/sample.ts:84-93`).
- **Tác giả gặp gì:** muốn ghi giọng nói của ba nhân vật. Phải nghĩ tên trường, chọn kiểu, tạo; sang Truyện thứ hai làm lại từ đầu. Đây là việc nhập liệu mà mô-đun này phải tránh.
- **Đề xuất nhỏ nhất:** đưa bảng trường ở đặc tả 30/11 §1.2 vào danh mục làm **gợi ý trong menu «+ Trường»** của đúng mục, kiểu Chữ; chỉ tạo khi tác giả chọn, không dựng sẵn ô trống. Bỏ các trường thuộc Quan hệ, Mệnh đề, tự tính.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S ở `m02_wiki/catalog.rs` và `danh_muc_ma.toml`, nên trước P-E31.
- **Ai quyết:** TL.

### MD-33 · 🟠 · Hồ sơ Dùng chung không đưa vào Truyện được; chọn nhầm nơi chứa thì không sửa được

- **Tài liệu muốn:** «Một truyện có thể tham chiếu hồ sơ chung», hồ sơ riêng dùng khi cần dị bản, và khi sửa hồ sơ chung thì hiện các Truyện đang dùng (09 `:737`). Thiết kế có «Sao chép để chỉnh riêng» (A15 `:70`).
- **Hiện đang:**
  - Lõi có `reference_profile`, `unreference_profile` (`m02_wiki/scope.rs:27`, `:55`) và `copy_profile` (`copy.rs:58`), nhưng không có lệnh Tauri. P-B42 `:72` để «phiếu lệnh sau»; không phiếu nào nhận. P-F12 mới làm việc này cho Ý tưởng.
  - Danh sách và phép tìm theo Truyện chỉ gồm hồ sơ đã tham chiếu. Lõi thật: Ông Sáu ở Dùng chung, tìm trong Truyện ra 0; sau khi gọi `reference_profile` thì ra 1.
  - Quan hệ chỉ tự thêm khi tác giả xác nhận tên trong bản văn (P-M93 `:44`), nhưng bước gợi ý tên lại chỉ dò hồ sơ «đã có trong Truyện» (P-K05 `:66`).
  - Tạo từ Thư viện › Wiki thì hồ sơ mặc định thuộc Truyện của điểm Viết tiếp (P-E05 `:45`; tạo từ tab Wiki của Truyện, P-E82, thì đúng Truyện), và «chuyển hồ sơ sang phạm vi khác» ngoài miền (P-E05 `:62`).
- **Tác giả gặp gì:** đang viết Truyện A, lập tư liệu cho Truyện B chưa có Chương. Hồ sơ rơi vào A, nhận ra sau mười cái thì chỉ còn cách gõ lại. Hoặc để nhân vật của series ở Dùng chung: tab Wiki của Quyển tiếp theo trống, app không nhận ra tên nào.
- **Đề xuất nhỏ nhất:** ⋯ của hồ sơ Dùng chung có «Dùng trong Truyện…»; mọi hồ sơ có «Sao chép sang Truyện…», kèm mời Lưu trữ bản cũ. Đầu hồ sơ Dùng chung ghi «Đang dùng ở N Truyện».
- **Phiếu hoặc bảng phải đổi:** một phiếu lệnh và giao diện cỡ S đến M, theo khuôn P-F12; nên trước P-E82 Phần 2 và P-K05.
- **Ai quyết:** TL.

### MD-34 · 🟠 · Tìm hồ sơ chỉ theo tên, không theo điều đã ghi trong hồ sơ

- **Tài liệu muốn:** «Tìm hồ sơ theo tên, bí danh và nội dung trong phạm vi truyện», Cơ bản khi có Wiki (09 `:476`).
- **Hiện đang:**
  - Danh sách chỉ so tên và tên khác (`features/wiki-browse/browse.ts:29-43`). Đã thử: «chuyến đò» ra 0, dù hàng Ông Sáu ghi «Người giữ chuyến đò cuối ngày.».
  - Bộ chiếu chỉ đưa tên và tên khác vào chỉ mục (`m02_wiki/search.rs`, `project`). P-B87 để «tìm chữ trong bài Wiki» cho phiếu sau (`:52`) và không hiện nhóm Hồ sơ Wiki ở màn Tìm kiếm (`:86`). Chưa có phiếu sau đó. Nhóm này hiện chỉ có ở dữ liệu mẫu, app thật chưa nối.
- **Tác giả gặp gì:** nhớ có một nhân vật phụ «bị sẹo ở cổ tay» nhưng quên tên. Tìm ở Wiki, ở Tìm kiếm đều không ra, phải mở từng hồ sơ. Càng ghi kỹ thì càng khó tìm lại.
- **Đề xuất nhỏ nhất:** bộ chiếu thêm tóm tắt, giá trị trường kiểu chữ và bài của mục; ô tìm của danh sách trả cả hồ sơ khớp nội dung, xếp sau hồ sơ khớp tên, kèm mẩu chữ khớp. Tách từ như P-C35 Phần 2.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ M sau P-B87 và P-K08. Trong lúc chờ, nhãn ô đang ghi đúng «Tìm theo tên hoặc bí danh», giữ nguyên.
- **Ai quyết:** TL.

### MD-35 · 🟠 · Hồ sơ không gắn thẻ được, chỉ xếp được theo loại

- **Tài liệu muốn:** «Tìm và lọc theo tên, bí danh, loại hồ sơ, tag và phạm vi», Cơ bản (09 `:716`). Đầu hồ sơ có nhãn và Thẻ (A15).
- **Hiện đang:** bảng `wiki_tags`, `wiki_tag_links` có từ migration đầu, đi theo sao lưu và sao chép, nhưng không hàm nào cho tác giả tạo, gắn hay lọc thẻ. P-B66 `:108` ghi «Không vẽ», P-M73 `:85` để ngoài miền, P-E05 và P-E31 không nhắc. Không phiếu nào nhận.
- **Tác giả gặp gì:** người dựng thế giới có 200 nhân vật thuộc bốn phe. Bộ lọc «Nhân vật» trả đủ 200 hàng, 24 hàng mỗi trang. Muốn xem riêng phe Bến Gió thì không có cách nào, trừ khi nhét tên phe vào tên hồ sơ.
- **Đề xuất nhỏ nhất:** thẻ như ở Ý tưởng: ô «Thẻ» ở trang hồ sơ và một bộ lọc ở danh sách, dùng lại luật tên thẻ đã có. Màu thẻ và trang quản lý để sau.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi kèm lệnh cỡ S, một phiếu giao diện cỡ S, sau P-E05.
- **Ai quyết:** TL, sau Câu hỏi 2.

### MD-36 · 🟠 · Chi tiết trong hồ sơ không ghi được là lấy từ đoạn nào

- **Tài liệu muốn:** «đính kèm nguồn từ ý tưởng, chương hoặc đoạn», Cơ bản (09 `:718`). «Khi trích từ bản văn, giữ nguồn» (LD `01:120`). Bài thử tra một chi tiết cách 50–100 chương đo cả «mốc và câu văn dùng để kiểm tra» (LD `01:158`). Thiết kế: tạo từ chữ chọn thì «căn cứ là đoạn đó» (A15 `:15`).
- **Hiện đang:** bảng `wiki_citations` giữ được Chương, đoạn và trường (`docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql:100`), nhưng không ca dùng nào ghi (P-M73 `:85`: «lõi chưa có ca dùng»). Codec cũng để «phiếu codec sau» (P-M34 `:91`). P-E47 `:33` khi tạo hồ sơ từ chữ đang bôi chỉ mang theo tên. Không phiếu nào nhận phần còn lại.
- **Tác giả gặp gì:** hồ sơ ghi «mất ngón út bàn tay trái». Tới Chương 70 cần viết lại cảnh đó, không biết chi tiết đã được kể ở Chương nào, bằng câu nào, hay mới chỉ là dự định. Phải tìm trong cả bản thảo, và chữ trong hồ sơ thường khác chữ trong truyện.
- **Đề xuất nhỏ nhất:** P-E47 thêm: hồ sơ tạo từ chữ đang bôi thì nhớ đoạn đó làm căn cứ. Trang hồ sơ có dòng «Nguồn: Chương 12, đoạn 8», bấm thì mở đúng chỗ. Gắn nguồn cho từng trường để sau.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ M (ca dùng, codec, neo), rồi P-E47.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Khi chưa bật «Dữ kiện theo mốc», nhóm «Tình trạng tại mốc» ở trang hồ sơ có đổi thành «Tình trạng» không?** Tên này đã chốt ở A1.2 #40, và app ghi cứng (`features/wiki-browse/vi.json:24`). Nhưng khi mô-đun đó tắt, mỗi trường chỉ có một giá trị, không theo Chương nào (A9 `:109`), và cách viết «Kết hợp» không bật nó (`danh_muc_ma.toml:217`). Người sửa Chương 3 đọc «Tình trạng tại mốc: mất tay trái» dễ tin là đúng ở Chương 3, trong khi việc đó xảy ra ở Chương 30. Đây đúng là nhầm lẫn LD `06:54` nêu. **Đề xuất:** có. Tắt thì ghi «Tình trạng», bật thì ghi «Tình trạng tại mốc».
2. **Thẻ của hồ sơ Wiki có vào bản đầu không?** Đặc tả ghi Cơ bản, nhưng mọi phiếu tới nay đều để ngoài (MD-35). **Đề xuất:** có, chỉ gắn và lọc; màu và trang quản lý thẻ để sau.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: tạo, đổi tên, Lưu trữ (P-E05); mục, trường và bài viết (P-E31, P-E53); gộp (P-E30); tab Wiki ở trang Truyện và Quyển (P-E82, P-E32); quay lại vùng viết (MD-06, P-E81); trang đọc chưa hiện bài viết (P-E53); nối tên trong bản văn và duyệt sau Chương (P-E47, P-E48), việc này soát riêng ở mục `ten-trong-ban-van`.
