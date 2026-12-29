# Đối chiếu mục đích · Nối tên trong bản văn với hồ sơ, duyệt Wiki sau Chương · 2026-12-29 23:15

- **Tạo lúc** 2026-12-29 23:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** dd771279f08500b65048c9a2fafabe93394dc17f · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Phần này chưa có màn thật, nên sửa ở phiếu là kịp. Chỗ lệch nặng nhất: luật dò tên hợp với tên hai tiếng, còn tên một tiếng đứng đầu câu bị coi là mơ hồ; trong Chương mẫu của dự án, 6 trong 8 chỗ «Hạnh» rơi vào đó. 0 🔴, 8 🟠, 1 🟡, 2 câu hỏi.

**Cách kiểm.** Lõi thật (Linux): 22 ca có sẵn của liên kết tên đều đạt, thêm một ca thử tạm, đã xóa. Bộ tính của mục Kiểm tra: gọi thẳng `checkText` với câu tự đặt. Luật dò tên của P-K05 chưa có mã, nên viết một bản thử ngoài repo theo đúng Bất biến 3 và 4, chạy trên Chương 12 mẫu (540 tiếng, `writing-checks/sample.ts`) và bảy đoạn của A6 (256 tiếng). Các màn mẫu Kiểm tra, Hồ sơ Wiki, Hồ sơ đang dùng: Chromium 1440x900. Phần thử chạy ở `d33dbead`; `dd771279` chỉ đổi tài liệu và phiếu.

**Chưa kiểm:** màn Duyệt Wiki và tên gạch dưới trong vùng viết (chưa có mã: P-E45, P-K05, P-E47, P-E48 đều `cho`); app đóng gói trên Windows; Telex, VNI thật.

**Hai kiểu tác giả đã đi thử.** Người viết rồi sửa, «không làm phiền khi viết; rà khi biên tập» (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:97`, viết tắt «HS») và người viết theo mạch, chưa lập hồ sơ nào (HS `:90`). Xem thêm ca 80 Chương mới bật Wiki (HS `:266`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Viết xong Chương 12 mẫu, 7 hồ sơ, muốn xác nhận tên (theo phiếu) | 20 chỗ có tên trong 540 tiếng | Có: 6 chỗ «Hạnh» bị hỏi riêng (MD-37); bấm 20 lần hay mỗi hồ sơ một lần (câu 1) |
| Cũng Chương đó, có thêm nhân vật tên Mai | «Sáng mai có chuyến đò sớm» cũng bị hỏi | Có, và hỏi lại ở mọi Chương (MD-38) |
| Người viết theo mạch, chưa có hồ sơ, mở Duyệt Wiki (theo phiếu) | không có gì để duyệt | Có: tưởng app không thấy ai trong Chương (MD-42) |
| Đổi tên nhân vật bằng Thay tất cả, rồi Hoàn tác (lõi thật) | chữ về như cũ, 4 trong 4 liên kết vẫn mất | Có (MD-41) |
| Xác nhận xong, hỏi «Ông Sáu ở những Chương nào» | không có màn thật nào trả lời | Có (MD-40) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09», «17» là 09 Đặc tả và Thiết kế hợp nhất lưu trữ trong `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần mở hồ sơ ngay tại tên trong bài, để tra mà không đứt mạch | 09 `:361`, `:720`; LD `06:54` | **Chưa tới**: P-E47, P-F15. Phiếu mới cho mở tên đã xác nhận | MD-45 |
| 2 | Tác giả có nhiều nhân vật cần app nhận tên và tên khác rồi hỏi đúng chỗ còn ngờ, để không phải tự gắn từng tên | 09 `:361`, `:737`, `:867` | **Chưa tới**: P-K05. Luật **Sai** với tên một tiếng | MD-37, MD-38 |
| 3 | Người viết rồi sửa cần dồn việc Wiki tới sau khi xong Chương, để không bị ngắt | HS `:97`; LD `01:159` | **Chưa tới**: P-E48, đúng ý (mở tự động là tùy chọn). **Thiếu** cách biết Chương nào chưa duyệt | MD-43 |
| 4 | Người viết theo mạch cần hồ sơ hình thành dần từ điều vừa viết, để không nhập hai lần | LD `01:120`, `01:159`; HS `:90` | **Đạt một phần** trên giấy: tạo từ chữ bôi (P-E47, P-K20); **Thiếu** gợi ý tên chưa có hồ sơ | MD-42 |
| 5 | Tác giả truyện dài cần biết một nhân vật có mặt hay được nhắc ở Chương nào, để viết tiếp cho khớp | LD `01:128`, `01:152`; 09 `:833`; 02 `:100` | **Thiếu** | MD-40, MD-39 |
| 6 | Tác giả đổi tên, sửa đoạn, gộp hồ sơ cần liên kết còn đúng, để không làm lại | 09 `:361`, `:737`; 17 `:535` | **Đạt** khi gõ quanh tên, đổi tên hồ sơ, gộp; **Sai** khi thay chính chữ của tên | MD-41 |
| 7 | Tác giả chưa muốn quản lý Wiki cần viết yên, và gợi ý không tự thành sự thật | HS `:266`; 09 `:904` | **Đạt** trong thiết kế và phiếu: không gì ghi trước «Ghi vào Wiki», Wiki tắt thì không gạch | MD-44 về đường lùi |

09 `:361` cho tra tên cả ở bản thảo độc lập, P-M93 chỉ nhận Doc thuộc Truyện (Bất biến 10). Không ghi là phát hiện: P-F15 vẫn mở được hồ sơ từ đó, và liên kết chỉ cần khi bản thảo đã vào Truyện.

## Phát hiện

### MD-37 · 🟠 · Tên một tiếng ở đầu câu bị coi là mơ hồ, đúng vào nhân vật chính

- **Tài liệu muốn:** hiện ứng viên theo tên đã duyệt để tác giả xác nhận (09 `:361`); mỗi Chương dưới 5 lượt nhận (A6 `:69`); chất lượng gợi ý cho tiếng Việt phải đo riêng (LD `01:130`).
- **Hiện đang:** P-K05 `:35` cho `ambiguous` mọi tên một tiếng đứng đầu câu. A7 `:59`, mục đọc bắt buộc của P-E48, đề xuất «Không có» cho chỗ mơ hồ. Chạy đúng luật trên Chương 12 mẫu: «Hạnh» 8 chỗ thì **6 chỗ mơ hồ**, trong khi «Ông Sáu» 3 trên 3 là chắc. Bảy đoạn của A6: 3 trong 13 chỗ của Dũng, Minh, Lan. Mô phỏng #1206 có thấy («Lan bước vào.») nhưng chỉ ghi «cần biết trước», chưa đếm.
- **Tác giả gặp gì:** nhân vật chính tên Hạnh, phần lớn câu mở bằng «Hạnh…». Nhận theo đề xuất thì mất ba phần tư số chỗ, và chỗ đã từ chối không được hỏi lại. Không nhận thì mỗi Chương phải tự sửa hàng chục chỗ, đúng ở người dễ nhận ra nhất.
- **Đề xuất nhỏ nhất:** giữ ca 1 («Lan can đã gỉ» vẫn phải hỏi) nhưng tách lý do «đầu câu» khỏi «viết thường». Màn gom thành một dòng trong thẻ của hồ sơ, «6 chỗ ở đầu câu», đề xuất **Nhận**, mở ra xem được từng câu. Chỉ «viết thường» mới đề xuất «Không có».
- **Phiếu hoặc bảng phải đổi:** P-K05 (Bất biến 4, một ca đếm trên Chương mẫu), P-E48.
- **Ai quyết:** TL.

### MD-38 · 🟠 · Tên trùng từ thường (Mai, Sáu, Hà) bị hỏi lại ở mọi Chương, không tắt được

- **Tài liệu muốn:** «Không làm phiền khi viết» (HS `:97`); quan sát «mức gián đoạn» khi cập nhật Wiki (LD `01:159`).
- **Hiện đang:** chỗ viết thường vẫn được trả về và gắn `ambiguous` (P-K05 `:35`). Từ chối chỉ áp cho đúng vùng đó (`:74`), «Để sau» chỉ áp cho một Chương (`:70`). P-E48 `:33` vẽ gạch chấm cho mọi ứng viên trong vùng viết, không chừa loại mơ hồ. Không phiếu nào có «đừng hỏi nữa» cho một tên. Chạy thử: có hồ sơ Mai thì «Sáng mai có chuyến đò sớm» thành ứng viên.
- **Tác giả gặp gì:** nhân vật tên Mai. Mỗi «ngày mai», «sáng mai» trong truyện có gạch chấm và một lượt hỏi, Chương nào cũng vậy. Bấm «Để sau» cho Mai ở một Chương không có Mai thật thì việc ở Cần xử lý chỉ đóng khi đã từ chối hết từng chữ «mai».
- **Đề xuất nhỏ nhất:** chỗ viết thường không gạch chấm, gom vào một dòng gập «12 chỗ viết thường, có thể không phải tên», không cần từ chối từng chỗ, và không tính khi đóng dấu «Để sau».
- **Phiếu hoặc bảng phải đổi:** P-K05 (thêm ca «Mai» với «ngày mai»), P-E48.
- **Ai quyết:** TL.

### MD-39 · 🟠 · Mục Kiểm tra đếm «ngày mai» là nhân vật Mai

- **Tài liệu muốn:** «Khớp chữ không dùng lẫn» với có mặt, được nhắc; mọi số đếm «xuất hiện» chỉ tính chỗ đã xác nhận (17 `:531`, `:533`).
- **Hiện đang:** «Từ khóa Wiki» so tên không phân biệt hoa thường (P-B98 `:113`, `writing-checks/names.ts`) và hiện «Hạnh × 8» không kèm chữ nào nói là đếm theo chữ. Đã chạy: «Sáng mai… Mai kia… Ngày mai, mai mốt…» cho **«Mai × 4»**; «Sáu giờ sáng, sáu chiếc ghe» cho **«Ông Sáu × 2»** khi «Sáu» là tên khác. Cùng lúc «mai» lặp 4 lần không còn bị báo là từ lặp; bỏ hồ sơ Mai thì báo. P-E27 (`san_sang`) sẽ nối phần này vào tên thật của cả Truyện, và P-K05 lại dùng luật khác.
- **Tác giả gặp gì:** nhìn «Mai × 4» tưởng Mai đã có trong Chương, nên không viết thêm cảnh cho Mai; thực ra Chương này không có Mai. Hai cột cạnh nhau, Kiểm tra và Duyệt Wiki, cho hai số khác nhau.
- **Đề xuất nhỏ nhất:** tên có chữ hoa thì chỉ khớp chữ viết hoa, trừ tiếng đầu của tên từ hai tiếng, như P-K05; chỗ viết thường tính là từ thường khi tìm từ lặp. Đổi nhãn số thành «8 chỗ khớp tên».
- **Phiếu hoặc bảng phải đổi:** P-E27, thêm vào trước khi có người nhận: `names.ts` và một ca cho `checks.test.js`.
- **Ai quyết:** TL.

### MD-40 · 🟠 · Xác nhận tên xong vẫn không biết nhân vật ở Chương nào

- **Tài liệu muốn:** phân biệt có mặt, được nhắc, vị trí cuối được thấy (LD `01:128`); xem «nhân vật chưa xuất hiện 20 chương» từ dữ liệu nguồn (LD `01:152`); TL-04 là Cơ bản khi có Wiki (09 `:833`); lần xuất hiện đầu, cuối của nhân vật (02 `:100`).
- **Hiện đang:** lõi chỉ đọc được chiều «Chương này có ai» (`linked_profiles`, `m02_wiki/wiki_reader.rs`), không có chiều «hồ sơ này ở đâu». Màn mẫu đã vẽ sẵn «Đang được dùng › Liên kết trong chữ 12» với danh sách Chương (P-B67, xong), nhưng không phiếu nào nối: P-E05 `:52` ghi rõ là không hiện số chỗ vì lõi chưa trả. Trang hồ sơ chỉ có tóm tắt, tên khác, nguồn. Có mặt, Được nhắc: chưa phiếu nào ghi `tl_mentions`; P-M22, P-A62, P-E42 đều nhắc một «phiếu Có mặt» chưa được viết, và bảng đợt 6 cũng không có.
- **Tác giả gặp gì:** duyệt đều 40 Chương. Muốn đưa Chị Năm trở lại, cần biết lần cuối gặp Chị Năm ở đâu. App có đủ dữ liệu nhưng không nói; phải tìm chữ «Chị Năm» rồi tự dò. Công duyệt chỉ đổi lấy nét gạch dưới, nên sớm muộn cũng bỏ duyệt.
- **Đề xuất nhỏ nhất:** một lệnh đọc trả các Chương có liên kết đã xác nhận của một hồ sơ, theo thứ tự kể, và một dòng ở trang hồ sơ: «Nhắc tới ở 8 Chương · gần nhất Chương 15», bấm thì ra danh sách, bấm nữa thì mở đúng chỗ. Có mặt hay Được nhắc theo cảnh: câu 2.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S đến M sau P-E45, nên đi cùng P-E48 để tác giả thấy lợi ngay; dùng lại `wiki-usage/PlaceGroups.svelte`.
- **Ai quyết:** TL.

### MD-41 · 🟠 · Đổi tên nhân vật trong bài làm mất liên kết, Hoàn tác không lấy lại

- **Tài liệu muốn:** đổi tên hồ sơ có tùy chọn thay chữ ở các chỗ đã xác nhận, xem trước, «Hoàn tác trả đúng 5 vị trí» (17 `:535`, chủ dự án chốt đưa vào ngày 14/12). P-E47 `:22`: «Gõ, xóa, hoàn tác quanh tên: gạch đi đúng theo chữ».
- **Hiện đang:** việc thay chữ khi đổi tên không ai nhận: P-M93 `:111` để ngoài, P-E05 `:49` ẩn ô chọn vì lõi chưa có, P-E58 `:55` ghi «chưa có màn». Tác giả chỉ còn Thay tất cả trong Chương. Lõi thật: 4 liên kết «Ông Sáu» đã xác nhận, thay hết thành «Ông Tám» rồi lưu còn **0, mất chỗ 4**; đưa chữ về như cũ rồi lưu vẫn **0, mất chỗ 4**, vì P-M93 `:111` không tự gắn lại. P-E47 không được sửa lõi nên không đạt được Mục tiêu của chính nó.
- **Tác giả gặp gì:** tới Chương 30 đổi «Ông Sáu» thành «Ông Tám». Mọi tên đã duyệt thành «mất chỗ» và phải chọn chữ, gắn lại từng cái. Thay nhầm, bấm Ctrl+Z: chữ về đủ, tưởng đã xong, nhưng liên kết không về.
- **Đề xuất nhỏ nhất:** (1) Neo tên đang mất mà lượt lưu sau trả lại đúng chữ trích ở đúng chỗ cũ thì gắn lại, giữ quyết định. (2) Một phiếu cho «Thay chữ trong bản văn» theo 17 `:535`, dùng hộp đã vẽ ở P-B67.
- **Phiếu hoặc bảng phải đổi:** (1) phiếu lõi cỡ S trước P-E47, ở `text_links.rs` và `anchor_save.rs`; (2) phiếu mới cỡ M sau P-E45 và P-E05.
- **Ai quyết:** TL.

### MD-42 · 🟠 · Tên chưa có hồ sơ không được gợi ý; người viết theo mạch mở Duyệt Wiki thấy trống

- **Tài liệu muốn:** «cấu trúc hình thành khi viết» (LD `01:116`, `01:120`). Gợi ý mức D là «hồ sơ mới», bước 2 của luồng là «Hồ sơ mới» (A1.2 #36, #37). A23 `:48`: tên gạch chấm «Bà Tư», chưa có hồ sơ, bấm để tạo.
- **Hiện đang:** P-K05 `:80` để «đoán tên chưa có hồ sơ» ngoài miền; P-E48 `:32` ghi «app không tự đoán tên chưa có hồ sơ», tác giả tự bôi từng tên. Không phiếu nào nhận phần này, cũng không ghi là chỗ lệch. Khi trống, màn dùng câu của A23 `:30`: «Chương này chưa có thay đổi để duyệt.»
- **Tác giả gặp gì:** viết mười Chương, chưa lập hồ sơ nào, bật Wiki rồi mở Duyệt Wiki. App nói không có gì để duyệt trong khi Chương có sáu nhân vật. Đây là người cần gợi ý nhất mà lại không được gì.
- **Đề xuất nhỏ nhất:** luật cố định, không cần AI: cụm viết hoa giữa câu, gặp từ 3 lần trong Chương, không trùng tên hồ sơ nào, thì vào bước «Hồ sơ mới», nhiều nhất 10 cụm; bỏ qua thì nhớ trong Truyện. Chưa làm kịp thì đổi câu trống: «Chưa thấy tên nào của hồ sơ đã có. Bôi một tên trong bài để tạo hồ sơ.»
- **Phiếu hoặc bảng phải đổi:** P-K05 hoặc một phiếu lõi sau nó; P-E48.
- **Ai quyết:** TL. Số 3 và 10 là đề nghị, cần vào `tham_so_mac_dinh.toml`.

### MD-43 · 🟠 · Không biết Chương nào chưa duyệt, hay đã sửa sau khi duyệt

- **Tài liệu muốn:** «danh sách việc cần sửa; kiểm tra theo đợt» (HS `:97`); bật Wiki khi đã có 80 Chương vẫn dùng được (HS `:266`). A7 `:79`, `:80`: Chương sau nhắc phần chưa duyệt; sửa Chương đã duyệt thì chỉ duyệt lại phần đổi.
- **Hiện đang:** P-K05 `:71` ghi revision đã duyệt vào `wiki_chapter_reviews`, nhưng không phiếu nào đọc lại. Việc «Cần duyệt Wiki sau Chương» đã có tên trong Cần xử lý (`review-queue/vi.json:48`, P-E10), nhưng không ai tạo. P-E48 `:41` để «duyệt nhiều Chương» ngoài miền, và không có nút sang Chương kế. Đóng cột giữa chừng thì hỏi rồi bỏ lựa chọn (`:32`), khác A7 `:79` là giữ.
- **Tác giả gặp gì:** bật Wiki ở Chương 80, duyệt được hai tối rồi nghỉ một tuần. Quay lại không biết đã tới Chương nào, phải mở từng Chương. Viết lại Chương 12 sau khi duyệt, app không nói có tên mới chưa duyệt.
- **Đề xuất nhỏ nhất:** đầu cột Duyệt Wiki có một dòng: «Chưa duyệt», «Đã duyệt 29/12» hoặc «Đã sửa sau khi duyệt», và nút «Chương chưa duyệt kế tiếp». Không tự tạo việc cho 80 Chương.
- **Phiếu hoặc bảng phải đổi:** P-K05 (`wiki_candidate_list` trả trạng thái đã duyệt; một lệnh đọc Chương chưa duyệt kế tiếp), P-E48.
- **Ai quyết:** TL.

### MD-44 · 🟠 · Ghi nhầm cả lượt duyệt thì phải gỡ từng chỗ

- **Tài liệu muốn:** «ghi là một lượt, hoàn tác một bước» (A7 `:78`); «mọi thay đổi hoàn tác được một bước» (A6 `:73`).
- **Hiện đang:** P-E48 `:41` để hoàn tác cả lượt ngoài miền, «gỡ từng liên kết thì được». Lõi có sẵn quyết định `clear` cho từng chỗ (`m02_wiki/text_links.rs`), nhưng `decide_candidates` chỉ nhận bốn loại (P-K05 `:68`), không có `clear`.
- **Tác giả gặp gì:** Chương có hai người tên Alex. Chọn nhầm Alex em họ cho 14 chỗ rồi bấm Ghi vào Wiki. Muốn sửa phải mở từng tên trong bài, 14 lần.
- **Đề xuất nhỏ nhất:** thêm loại `clear` vào `decide_candidates`. Thông báo sau khi ghi có «Hoàn tác», gửi một lượt đưa mọi chỗ về quyết định trước đó. Hồ sơ vừa tạo thì vào Lưu trữ, không xóa.
- **Phiếu hoặc bảng phải đổi:** P-K05 (loại thứ năm, một ca), P-E48 (bỏ dòng ngoài miền).
- **Ai quyết:** TL.

### MD-45 · 🟡 · Tên chưa xác nhận thì không xem được hồ sơ ngay tại chữ

- **Tài liệu muốn:** «Bấm để xem; tác giả xác nhận trước khi lưu liên kết» (09 `:361`): xem trước, xác nhận sau.
- **Hiện đang:** thẻ tóm tắt chỉ có ở tên đã xác nhận (P-E47 `:22`). P-E48 `:33` vẽ gạch chấm cho ứng viên nhưng không nói đưa con trỏ hay bấm vào thì có gì; A23 `:48` chỉ cho «tạo hoặc gắn».
- **Tác giả gặp gì:** người viết rồi sửa chưa duyệt Chương nào. Đang viết, muốn xem Ông Sáu ngay tại tên thì phải xác nhận trước, tức làm việc Wiki giữa lúc viết. Vẫn còn lối khác (P-F15, «Mở» ở mục Kiểm tra), nên chỉ là 🟡.
- **Đề xuất nhỏ nhất:** ứng viên khớp chắc, chỉ một hồ sơ, cũng hiện thẻ tóm tắt như tên đã xác nhận, kèm nút «Đúng là người này».
- **Phiếu hoặc bảng phải đổi:** P-E48.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Một lần bấm có được nhận mọi chỗ khớp chắc của một hồ sơ trong một Chương không?** 17 §6.9 (chốt 14/12) ghi «v0 không có xác nhận hàng loạt» (`:531`, `:547`), với ví dụ 12 chỗ «Alex» là 12 lần xác nhận. P-E48 `:22` lại viết theo hồ sơ («7 mục, nhận năm»). Chương mẫu 540 tiếng đã có 20 chỗ có tên; Chương 2.000 tiếng viết với mật độ đó sẽ có khoảng 70 chỗ, tức 70 lần bấm. **Đề xuất:** được. Mỗi hồ sơ một nút «Nhận 8 chỗ», chỉ gồm chỗ khớp chắc trong đúng Chương đang mở, xem được từng câu trước khi ghi. Chỗ trùng tên hai hồ sơ vẫn hỏi riêng. Không có nút nhận cho mọi hồ sơ hay nhiều Chương.
2. **«Có mặt» và «Được nhắc» theo Chương, cảnh có vào bản đầu không?** Đặc tả ghi Cơ bản (TL-04, 09 `:833`), nhưng chưa phiếu nào nhận và bảng đợt 6 cũng không có (MD-40). **Đề xuất:** bản đầu chỉ làm «Nhắc tới ở Chương nào», tính từ tên đã xác nhận, không bắt tác giả chọn thêm gì. Phân biệt Có mặt, Được nhắc để ở đợt 6, ghi vào bảng để không bị quên.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: gọi hồ sơ khi đang viết (MD-30, P-F15); nguồn của chi tiết (MD-36, P-K20); hồ sơ Dùng chung vào Truyện (MD-33, P-F16); gắn lại tên mất chỗ, tạo hồ sơ trong cùng lượt duyệt, khóa của «Để sau» (PR #409, đã sửa vào P-E45, P-E47, P-K05). Bước mệnh đề, giá trị theo mốc và điều giấu của A7 chờ mô-đun riêng, P-E48 đã ghi.
