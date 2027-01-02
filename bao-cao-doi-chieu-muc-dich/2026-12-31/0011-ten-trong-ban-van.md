# Đối chiếu mục đích · Nối tên trong bản văn với hồ sơ, duyệt Wiki sau Chương · 2026-12-31 00:11

- **Tạo lúc** 2026-12-31 00:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [29/12 23:15](../2026-12-29/2315-ten-trong-ban-van.md).
- **Main** a404b4724a423e1ddc23b87b081ffdc7ef10c252 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: tên đã xác nhận mất chỗ khi tác giả bấm Enter tách đoạn, nối đoạn hay dời đoạn, dù chữ còn nguyên. 0 🔴, 5 🟠, 0 🟡, không có câu hỏi mới. Màn chưa làm, nên bốn trong năm mục chỉ cần sửa phiếu.

**Cách kiểm.** MD-207 thử hai chặng: thao tác trên trình soạn thảo thật (Chromium 1440x900, bộ lệnh mẫu), rồi đưa đúng các bản văn đó qua đường lưu của lõi thật (Linux) bằng một ca thử tạm, đã xóa. MD-210, MD-211: lõi chưa có mã, nên viết bản thử ngoài repo theo luật ở Phần 2 của P-E48, chạy trên Chương 12 mẫu và một đoạn tự đặt. MD-208, MD-209 chỉ đọc phiếu.

**Chưa kiểm:** màn Duyệt Wiki, tên gạch dưới, dòng «Nhắc tới ở…» (chưa có mã: P-K05, P-E47, P-E48, P-F29 đều `cho`); app đóng gói trên Windows; Telex, VNI thật; PR #1497 (P-E27) chỉ đọc phiếu.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, chưa lập hồ sơ (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người viết rồi sửa, «không làm phiền khi viết; rà khi biên tập» (HS `:97`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết, tạo hồ sơ Ông Sáu từ Bảng lệnh, lùi về Chương, gõ «@ông sáu», Ctrl+Enter | Hồ sơ mở ở khung bên, con trỏ còn trong bài | Không; lượt trước chưa làm được |
| Bôi «Chị Năm» trong bài để tạo hồ sơ | Chưa có lối, menu chuột phải chỉ có «Tạo cảnh từ vùng chọn…» | Chờ P-E47 |
| Bảy tên đã xác nhận, đọc lại và tách một đoạn dài làm hai | Hai tên mất chỗ | Có (MD-207) |
| Chương 12 mẫu, chưa có hồ sơ nào, chạy luật gợi ý tên mới | Chỉ ra «Hạnh», không ra «Ông Sáu» | Có (MD-211) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước, đọc lại nguồn, vẫn đúng. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09», «17» là 02, 09 và Thiết kế hợp nhất lưu trữ ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần mở hồ sơ ngay cạnh bài, để tra mà không đứt mạch | 09 `:361`; LD `06:54` | **Đạt một phần**: «@» đã chạy; mở tại chữ **chưa tới** (P-E47) | Đi thử |
| 2 | Tác giả có nhiều nhân vật cần app nhận tên và tên khác, để không phải tự gắn từng tên | 09 `:361`, `:737`; 02 `:89` | **Chưa tới**: P-K05. **Thiếu** cách nhận một cách gọi mới của người đã có | MD-210 |
| 3 | Người viết rồi sửa cần dồn việc Wiki tới sau khi xong Chương, để không bị ngắt | HS `:97`; LD `01:159` | **Chưa tới**: P-E48 | Phiếu đã nhận MD-38, MD-43 |
| 4 | Người viết theo mạch cần hồ sơ hình thành dần từ điều vừa viết, để không nhập hai lần | LD `01:116`, `01:120`; HS `:90` | **Chưa tới**: P-E48 Phần 2, còn hai chỗ hụt | MD-208, MD-211 |
| 5 | Tác giả truyện dài cần biết một nhân vật được nhắc ở Chương nào, để viết tiếp cho khớp | LD `01:128`, `01:152`; 02 `:100` | **Chưa tới**: P-F29; câu trên màn dễ hiểu sai | MD-209 |
| 6 | Tác giả sửa đoạn, đổi tên cần liên kết còn đúng, để không làm lại | 09 `:737`; 17 `:311` | **Đạt** khi gõ quanh tên, và khi Hoàn tác; **Sai** khi tách, nối, dời đoạn | MD-207 |
| 7 | Tác giả chưa muốn quản lý Wiki cần viết yên, và gợi ý không tự thành sự thật | HS `:266`; 09 `:904` | **Đạt** trong thiết kế và phiếu; vùng viết nay chưa có gì của Wiki | Đi thử |

## Phát hiện

### MD-207 · 🟠 · Tách đoạn, nối đoạn hay dời đoạn thì tên đã xác nhận mất chỗ, dù chữ còn nguyên

- **Tài liệu muốn:** dò neo «qua bản đồ chỉnh sửa và ID đoạn trước, rồi so dấu vùng», tự dùng chỗ mới khi có «một vị trí duy nhất đủ căn cứ» (17 `:311`). Bài thử của Soạn thảo có bước «dời đoạn đã gắn ghi chú» (03 `:72`).
- **Hiện đang:** đoạn mới tách nhận ID mới (`app/src/lib/editor/extensions.ts:207`). Lõi chỉ tìm tên trong đoạn mang ID cũ, không thấy thì coi là mất (`n3_editor/anchor/scan.rs:326`). P-A47 `:67` để tách, gộp đoạn ở ngoài miền. P-G36 sửa đúng chuyện này cho **cảnh** (ca 4, 5, 8) nhưng ghi «Liên kết tên và neo khác giữ luật cũ» (`:35`).
- **Đã thử,** bốn đoạn, bảy tên đã xác nhận:

| Thao tác, rồi lưu | Còn chỗ | Mất chỗ | Sau Ctrl+Z |
|---|---|---|---|
| Gõ thêm trước tên, cùng đoạn (đối chứng) | 7 | 0 | 7 |
| Enter giữa đoạn, trước hai tên | 5 | 2 | 7 |
| Enter ở **đầu** đoạn để chừa một dòng trống phía trên | 5 | 2 | 7 |
| Backspace nối đoạn vào đoạn trên | 5 | 2 | 7 |
| Cắt cả đoạn, dán xuống cuối Chương | 5 | 2 | 7 |
| Cắt một câu, dán sang đoạn khác | 6 | 1 | 7 |

- **Tác giả gặp gì:** duyệt xong Chương 12, hôm sau đọc lại, chia ba đoạn dài cho dễ đọc. Mọi tên ở nửa sau mỗi đoạn rơi vào phần «mất chỗ», phải gắn lại từng tên (P-E47), đồng thời Duyệt Wiki hỏi lại chính những chữ đó (P-K05 chỉ bỏ qua chỗ còn liên kết). Theo mã, chỗ đã từ chối cũng bị hỏi lại. «Nhắc tới ở … Chương» giảm mà không ai báo. Người biên tập kỹ nhất chịu nhiều nhất.
- **Đề xuất nhỏ nhất:** cho vai tên dùng lại phép tách, nối đoạn mà P-G36 viết thành hàm chung (`:66`). Đoạn cắt rồi dán trong cùng Chương: gắn theo khi đúng nguyên đoạn đó chỉ có một chỗ. Không chắc thì để mất như nay.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S sau P-G36 (#1462), trước P-E47. Dời sang Chương khác đã có P-A99, P-G45.
- **Ai quyết:** TL.

### MD-208 · 🟠 · Tạo hồ sơ ở Chương 10 thì các Chương đã duyệt trước đó không được hỏi lại

- **Tài liệu muốn:** «Dữ liệu cấu trúc có thể hình thành dần khi tác giả tra cứu, viết» (LD `01:120`); «lần xuất hiện đầu/cuối, lần được nhắc» (02 `:100`).
- **Hiện đang:** «Chương chưa duyệt kế tiếp» chỉ trả Chương chưa duyệt, hoặc đã sửa sau khi duyệt (P-K05 `:78`). Có thêm hồ sơ hay tên khác thì Chương cũ vẫn là «Đã duyệt». Bước Hồ sơ mới chỉ gắn chỗ trong Chương đang mở, và chỉ gợi ý tên gặp từ ba lần (P-E48 `:58`, ca 6).
- **Tác giả gặp gì:** duyệt đều từng Chương. Chị Năm được nhắc một lần ở Chương 3, hai lần ở Chương 5, chưa đủ để gợi ý. Tới Chương 10 Chị Năm thành người quan trọng, tạo hồ sơ. Hồ sơ ghi chỉ nhắc ở Chương 10. Hai chỗ gieo trước, đúng thứ cần nhớ nhất, không được hỏi tới, và «Chương chưa duyệt kế tiếp» báo đã hết.
- **Đề xuất nhỏ nhất:** ghi xong một lượt có hồ sơ mới thì thông báo có thêm «Chị Năm còn ở 2 Chương khác · Xem». `wiki_review_next` nhận thêm một hồ sơ, khi đó trả Chương kế còn chỗ chưa quyết định của đúng hồ sơ ấy. Không tạo việc ở Cần xử lý, không đổi trạng thái «Đã duyệt».
- **Phiếu hoặc bảng phải đổi:** P-K05 (tham số, một ca), P-E48 (thông báo).
- **Ai quyết:** TL.

### MD-209 · 🟠 · «Gần nhất Chương 15» mà không nói các Chương sau chưa duyệt

- **Tài liệu muốn:** tra cứu phải «hiển thị độ chắc chắn» (LD `01:152`) và «giữ được mức “chưa xác định” khi thiếu nguồn» (LD `01:161`). «Thiếu dữ kiện không bằng 0», phải nêu số chưa có (17 `:541`).
- **Hiện đang:** dòng ở hồ sơ là «Nhắc tới ở 8 Chương · gần nhất Chương 15» (P-F29 `:23`), chỉ đếm tên đã xác nhận (`:44`). Phiếu không có ca nào cho Chương chưa duyệt.
- **Tác giả gặp gì:** viết tới Chương 40, mới duyệt tới Chương 15. Mở hồ sơ Ông Sáu thấy «gần nhất Chương 15», tin là đã 25 Chương không nhắc tới Ông Sáu, nên viết một cảnh «lâu ngày gặp lại». Thật ra Ông Sáu có ở Chương 38.
- **Đề xuất nhỏ nhất:** thêm một vế khi còn Chương chưa duyệt: «Nhắc tới ở 8 Chương · gần nhất Chương 15 · 25 Chương chưa duyệt tên». Số này đếm từ `wiki_chapter_reviews`, không đọc bản văn nào. Bấm vào thì mở Duyệt Wiki ở Chương chưa duyệt kế tiếp.
- **Phiếu hoặc bảng phải đổi:** P-F29, một ca và một trường trong lệnh đọc; chờ P-K05, hoặc P-K05 thêm vế này sau. Bộ lọc «Chưa nhắc tới» ở MD-205 cần cùng câu.
- **Ai quyết:** TL.

### MD-210 · 🟠 · Gợi ý tên mới chỉ cho tạo hồ sơ, không cho nói «đây là Ông Sáu»

- **Tài liệu muốn:** một nhân vật có «tên thật/giả, biệt danh, danh xưng» (02 `:89`). Tên gạch chấm là «để tạo **hoặc gắn** hồ sơ» (A23 `:48`).
- **Hiện đang:** mỗi cụm gợi ý chỉ có tạo hồ sơ và «Bỏ qua», thêm «Lấy lại hồ sơ cũ» khi trùng tên (P-E48 ca 4b, `:84`). «Gộp cách gọi khác nhau của một người» ở ngoài miền (`:89`): app không tự đoán là đúng, nhưng tác giả cũng không có chỗ tự nói. Màn mẫu Kiểm tra đã vẽ sẵn cách này: «Sáu lái đò» đề xuất gắn vào Ông Sáu (`writing-checks/sample.ts:60`).
- **Đã thử:** đã có hồ sơ Ông Sáu, đoạn hồi tưởng ba câu gọi «anh Sáu» ba lần, «Sáu Đò» ba lần. Luật ra hai gợi ý hồ sơ mới: «Anh Sáu», «Sáu Đò».
- **Tác giả gặp gì:** bấm nhận thì có ba hồ sơ cho một người, về sau phải gộp. Bấm «Bỏ qua» thì sáu chỗ đó không bao giờ được tính là Ông Sáu, và cả Truyện không gợi ý lại. Muốn đúng phải rời lượt duyệt, mở hồ sơ, thêm hai tên khác, rồi quay lại duyệt từ đầu.
- **Đề xuất nhỏ nhất:** thẻ gợi ý có thêm «Là tên khác của…», mở ô chọn hồ sơ, đề sẵn hồ sơ có chung một tiếng viết hoa («Sáu»). Cùng lượt ghi: thêm tên khác rồi xác nhận các chỗ; Hoàn tác gỡ cả hai.
- **Phiếu hoặc bảng phải đổi:** P-E48 Phần 2 (một ca, một loại quyết định). Tên chỉ khác dấu còn vướng MD-202.
- **Ai quyết:** TL.

### MD-211 · 🟠 · Nhân vật luôn đứng đầu câu thì không bao giờ được gợi ý: Chương mẫu mất «Ông Sáu»

- **Tài liệu muốn:** gợi ý «hồ sơ mới» sau mỗi Chương (A1.2 #36, #37). Chất lượng gợi ý cho tiếng Việt phải đo riêng (LD `01:130`).
- **Hiện đang:** luật chỉ tính cụm viết hoa **giữa câu**; có rồi thì chỗ đầu câu mới cộng vào (P-E48 ca 2, `:65`). Chạy trên Chương 12 mẫu: «Hạnh» 8 chỗ, may có 1 chỗ giữa câu nên ra. «Ông Sáu» 3 chỗ đều ở đầu câu nên **không ra**. Nghiệm thu của chính phiếu lại đòi ra cả «Hạnh» và «Ông Sáu» (`:105`), nên người làm sẽ kẹt giữa hai dòng.
- **Tác giả gặp gì:** «Ông Sáu kéo ghe vào. Ông Sáu bảo cứ để vậy.» là kiểu câu kể thường gặp. Viết theo mạch, mở Duyệt Wiki thấy có Hạnh mà không có Ông Sáu, tưởng app chỉ nhận được một người.
- **Đề xuất nhỏ nhất:** ở đầu câu, cụm từ hai tiếng trở lên mà tiếng thứ hai cũng viết hoa («Ông Sáu», «Chị Năm») thì tính như giữa câu. «Hôm sau», «Rồi», «Nhưng» vẫn bị loại vì tiếng sau viết thường. Tên một tiếng giữ luật cũ.
- **Phiếu hoặc bảng phải đổi:** P-E48 Phần 2, ca 2; nghiệm thu `:105` giữ nguyên thì khớp.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Hai câu của lượt trước chưa có trả lời, và P-E48, P-F29 đang chờ:

1. Một lần bấm có được nhận mọi chỗ khớp chắc của một hồ sơ trong Chương đang mở không? **Đề xuất:** được.
2. «Có mặt», «Được nhắc» theo Chương, cảnh có vào bản đầu không? **Đề xuất:** chưa; bản đầu chỉ có «Nhắc tới ở Chương nào».

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-37, 38, 43, 44 | **Còn**, đã vào P-K05 và P-E48 đủ như đề xuất; cả hai chưa làm |
| MD-39 | **Còn** trên `main`. P-E27 đã sửa luật và có ca «Mai», ở #1497, chờ gộp |
| MD-40 | **Còn**: phần này đã tách sang P-F29, chưa làm. MD-209 là phần phiếu chưa có |
| MD-41 | **Đã sửa một phần**: thay chữ rồi Hoàn tác thì liên kết trở lại (P-G03), app đã nối điểm lưu (P-E45); thử lại đạt. Đổi tên kèm thay chữ còn ở P-F21 |
| MD-42 | **Còn**: P-G04 đã nhập vào P-E48 Phần 2. MD-210, MD-211 là hai chỗ hụt của phần đó |
| MD-45 | **Còn**: P-E48 |
| MD-30 (việc «Hồ sơ») | **Đã sửa** trên `main`: «@ông sáu» ra hồ sơ và mở ở khung bên (P-F15) |
