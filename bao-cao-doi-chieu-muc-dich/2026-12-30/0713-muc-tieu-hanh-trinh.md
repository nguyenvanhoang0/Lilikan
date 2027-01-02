# Đối chiếu mục đích · Mục tiêu, phiên viết, sản lượng: giúp viết đều, không gây áp lực sai · 2026-12-30 07:13

- **Tạo lúc** 2026-12-30 07:13 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 5e33d7e9459863ad6deab7a20ca2eb933bce4ed2 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Phần «không gây áp lực» làm tốt; chỗ lệch nặng nhất là người trở lại sau hơn hai tuần được báo «Chưa có phiên được ghi», dù nhật ký còn đủ. 0 🔴, 7 🟠, 2 🟡, 2 câu hỏi.

**Cách kiểm.** Màn thật trên `main` với bộ lệnh mẫu, Chromium 1440x900, đặt đồng hồ ở 01, 08 và 22/12. Cách đếm phiên thử trên lõi thật bằng một ca tạm ngoài repo. Sản lượng, tab Hành trình viết chưa có trên màn thật nên đọc phiếu P-E34, P-E99 và lõi.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; bộ gõ thật; nhật ký nhiều năm; cửa sổ dưới 1440 px.

**Kiểu tác giả đã đi thử**, theo chiều «Nhịp làm việc» (Lilikan-doc `01:52`; «HS» là `Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:34`): người viết theo chỉ tiêu chữ, và người viết khi rảnh, nghỉ dài rồi quay lại. Người dựng thế giới trước khi viết chỉ đi phần ghi nhận công việc.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Từ trang Truyện: đặt 800 tiếng mỗi ngày | 4 thao tác, có Hoàn tác | Không |
| Đang viết, muốn thấy số hôm nay | phải tự tìm và bật ở thanh trạng thái | Có (MD-114) |
| Viết 100 phút, mở Hành trình viết | lõi trả 0 phiên | Có (MD-108) |
| Nghỉ ba tuần, mở Hành trình viết | «Chưa có phiên được ghi.» | Có (MD-107) |
| Ghim cột mốc ở Thư viện, về Thư viện tìm | không thấy | Có (MD-110) |
| Ghi «mai viết tiếp cảnh bến đò» lúc dừng | không có chỗ ghi | Có (MD-111) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «05», «09» ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo chỉ tiêu cần tự chọn cách đo, kỳ và phạm vi, để mục tiêu hợp nhịp của mình | 09 `:1096`, `:1122`, `:1140` | **Đạt một phần** | Tiếng mỗi ngày của một Truyện: chạy đúng, đổi chỉ tiêu giữ hôm nay. Phần còn lại: MD-112 |
| 2 | Tác giả quay lại sau khi nghỉ cần chỗ viết dở và ghi chú mình để lại, để vào mạch nhanh | LD `01:55`, `01:69`; 09 `:1093` | **Đạt một phần** | Thẻ Viết tiếp có. MD-107, MD-111. Ghi chú gắn đoạn: **Chưa tới**, P-G01 |
| 3 | Tác giả đang sửa, thêm ít chữ, cần thấy phần việc đó vẫn được ghi, để không tưởng mình không làm gì | 09 `:1154` | **Đạt một phần** | Phiên ghi phút. MD-108, MD-109; mục tiêu chỉ đếm tiếng: MD-112 |
| 4 | Tác giả có dán, nhập, hoàn tác cần số chữ chỉ tính phần viết mới, để tin con số | 05 `:21`; 09 `:1153` | **Đạt** | Lõi đọc `words_typed` (P-C31); 0 khác «Chưa đo» |
| 5 | Tác giả thiếu thời gian hay sức khỏe cần theo dõi mà không bị trách, và dừng ghi được khi muốn | LD `01:69`; 05 `:181`, `:224`; 09 `:1140-1142` | **Đạt một phần** | Không câu chê, không màu đỏ, không báo mất chuỗi. Không có chỗ dừng ghi: MD-113 |
| 6 | Tác giả viết trên giấy, lập dàn ý cần ghi thêm việc ngoài Soạn thảo, để nhật ký phản ánh đúng | 09 `:1119`; 05 `:63` | **Thiếu** | MD-111 |
| 7 | Tác giả muốn thấy chặng đã qua cần cột mốc, xu hướng và mở lại được bài của phiên | 09 `:1094`, `:1118`, `:1120`, `:1123-1124` | **Đạt một phần** | Tạo, đổi tên, ẩn cột mốc được. MD-109, MD-110, MD-115 |

## Phát hiện

### MD-107 · 🟠 · Nghỉ hơn hai tuần rồi quay lại thì app nói «Chưa có phiên được ghi»

- **Tài liệu muốn:** nhu cầu đầu tiên của Hành trình viết là «Quay lại sau khi nghỉ» (09 `:1093`). Phải phân biệt «Chưa có dữ liệu» với các nghĩa khác (09 `:1154`). Người viết có thể trở lại «sau nhiều tháng» (LD `01:55`).
- **Hiện đang:** Kỳ chỉ có hai lựa chọn, bảy ngày này và bảy ngày trước (`journey.ts:11`, `JourneyPage.svelte:78`). Hễ kỳ đang chọn không có phiên nào thì hiện câu dành cho người chưa từng viết (`JourneyPage.svelte:180`). Thử: bộ mẫu có phiên từ 01 đến 05/12; mở ngày 22/12, cả hai kỳ đều ra «Chưa có phiên được ghi. … Phiên sẽ hiện khi có hoạt động viết được ghi nhận.» P-E34 để ngoài miền việc xem khoảng khác.
- **Tác giả gặp gì:** bệnh ba tuần, mở lại để xem lần cuối viết tới đâu. App nói chưa ghi phiên nào. Tác giả tưởng nhật ký cả năm đã mất, và không có nút nào để xem lùi.
- **Đề xuất nhỏ nhất:** kỳ trống mà trước đó có phiên thì ghi «Kỳ này không có phiên. Lần viết gần nhất: 05/12.» kèm nút «Xem 29/11–05/12». Ô Kỳ thêm nút lùi, tiến từng bảy ngày. Câu «Chưa có phiên được ghi» chỉ dùng khi nhật ký thật sự trống.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S sau P-E34 (cùng tệp); lõi cần trả ngày của phiên gần nhất.
- **Ai quyết:** TL.

### MD-108 · 🟠 · Đang viết thì phiên đó không có trong Hành trình viết, còn Sản lượng ghi 0 phút, 0 phiên

- **Tài liệu muốn:** «Phân biệt **Chưa có dữ liệu**, **Tạm dừng** và giá trị **0** đã đo» (09 `:1154`).
- **Hiện đang:** mọi chỗ đọc chỉ lấy phiên đã khép (`sessions.rs:102`, `output.rs:434`, `goal_progress.rs:348`). Phiên khép khi đóng app, máy ngủ, đổi đồng hồ, tắt ghi, không thao tác quá 15 phút, hoặc đủ 4 giờ (`session_recorder/mod.rs:27-28`). Ca tạm trên lõi: viết 100 phút, chưa đóng app thì danh sách có **0 phiên**, sản lượng là **992 tiếng, 0 phút, 0 phiên**; đóng app thì ra 1 phiên, 98,5 phút. P-M95 `:73` biết điều này, nhưng P-E34 chỉ giải thích cho phiên ở Wiki, và phần giải thích của màn nói «0 là đã đo mà không viết thêm» (`vi.json:71`).
- **Tác giả gặp gì:** buổi đầu dùng app, viết liền hai giờ rồi mở Hành trình viết xem được bao nhiêu: «Chưa có phiên được ghi.» Khi P-E34 xong thì thấy 1.000 tiếng trong 0 phút. Con số đầu tiên đã sai thì các số sau khó tin. Từ P-E99, mở tab này giữa lúc viết sẽ là chuyện thường.
- **Đề xuất nhỏ nhất:** danh sách có hàng «Đang viết · từ 19:10» với số phút tới lúc này; Sản lượng cộng cả phiên đang mở. Nếu chưa kịp thì P-E34 ghi «Phiên đang viết được cộng khi khép» ngay dưới số, không để số 0 đứng một mình.
- **Phiếu hoặc bảng phải đổi:** câu chữ thêm vào P-E34; phần lõi là phiếu mới cỡ S (M8, đọc phiên đang mở).
- **Ai quyết:** TL.

### MD-109 · 🟠 · Phiên mang tên bài mở đầu tiên, dù cả buổi viết ở Chương khác, và không mở được bài nào

- **Tài liệu muốn:** HTV-01, mức Cơ bản: xem phiên với «tài liệu đã làm và mở lại đúng bản» (09 `:1118`).
- **Hiện đang:** hàng phiên chỉ hiện Doc lúc bắt đầu (`SessionList.svelte:68`, `journey.ts:156`). Lõi đã trả đủ các Doc đã sửa ở `targets`, nhưng màn chỉ dùng để báo mất mốc (`SessionList.svelte:90`). Lọc theo Quyển cũng theo Doc đầu (`journey.ts:144`). Ca tạm trên lõi: 30 giây ở bài A rồi 98 phút ở bài B thì phiên mang tên A. Tên không bấm được; P-B49 `:50` chọn vậy vì khi đó chưa có chỗ mở bản cũ.
- **Tác giả gặp gì:** vào sửa một lỗi gõ ở Chương 5 rồi viết Chương 12 cả tối. Hành trình viết ghi «Chương 5 · 118 phút». Lọc theo Quyển 2, nơi có Chương 12, thì buổi đó không hiện.
- **Đề xuất nhỏ nhất:** hàng ghi mọi bài đã sửa, ví dụ «Chương 12, Chương 5»; quá ba thì «và 2 bài khác». Lọc Quyển theo mọi bài của phiên. Mỗi tên là liên kết mở bản đang viết, nhãn «Về Chương 12» như P-B72 đã có. Mở đúng bản của lúc đó thì làm sau, khi P-E25 gộp.
- **Phiếu hoặc bảng phải đổi:** gộp cùng phiếu của MD-107. Muốn bài viết nhiều nhất đứng trước thì lõi trả thêm số tiếng của từng Doc.
- **Ai quyết:** TL.

### MD-110 · 🟠 · «Đã ghim ở Thư viện» nhưng Thư viện không hiện gì

- **Tài liệu muốn:** «Một cột mốc ghim có thể hiện ở Thư viện» (09 `:1094`); trang Thư viện cơ bản hiện «một mục tiêu hoặc cột mốc do tác giả chọn» (09 `:1106`).
- **Hiện đang:** menu có «Ghim ở Thư viện», bấm thì báo «Đã ghim «Xong cảnh chậu mai» ở Thư viện.» và hàng ghi «Đã ghim ở Thư viện» (`vi.json:50-52`). Thử: về Thư viện và trang Truyện, không nơi nào có cột mốc đó. Trong app chỉ `journal.ts:122` đọc danh sách ghim, để vẽ lại chính dòng này. P-B72 `:94` để «thẻ tóm tắt ở Thư viện» ra ngoài, chưa phiếu nào nhận.
- **Tác giả gặp gì:** xong cảnh khó nhất, ghim để mỗi lần mở app thấy lại. Về Thư viện tìm không ra, ghim lại lần nữa vẫn vậy.
- **Đề xuất nhỏ nhất:** dưới thẻ Viết tiếp ở Thư viện, một dòng cho cột mốc ghim đứng đầu: «Xong cảnh chậu mai · 01/12», bấm thì mở Cột mốc. Không có ghim thì không có dòng. Nếu chưa làm trong bản đầu thì ẩn lệnh ghim.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S (Thư viện, dùng `jour_pin_list` sẵn có).
- **Ai quyết:** TL.

### MD-111 · 🟠 · Không có chỗ ghi chú lúc dừng, và không ghi được việc làm ngoài Soạn thảo

- **Tài liệu muốn:** HTV-02: «Ghi chú kết phiên hoặc ghi riêng một việc đã làm ngoài Soạn thảo, như lập dàn ý, tra tư liệu, sửa trên giấy»; ghi chú ở mức Cơ bản (09 `:1119`). «Lúc dừng, một điểm neo hoặc ghi chú có thể giúp họ trở lại sau nhiều tháng» (LD `01:55`).
- **Hiện đang:** lệnh `jour_note_add`, `jour_note_edit`, `jour_note_delete` có đủ, nhưng không màn nào gọi; màn chỉ đọc ghi chú, nên trên kho thật luôn trống. P-B49 `:86` để ra ngoài, chưa phiếu nào nhận. Việc ngoài Soạn thảo có bảng `journey_manual_entries` và được cộng vào phút, nhưng không có lệnh ghi. Mô tả ở Bộ công cụ (P-E04, chưa nối) lại ghi «Xem phiên, cột mốc và ghi chú.»
- **Tác giả gặp gì:** dừng lúc 23 giờ, muốn để lại «mai cho Hạnh phát hiện lá thư», không có chỗ. Người dựng thế giới vẽ sơ đồ gia tộc ba tối liền: Hành trình viết ghi ba ngày không làm gì.
- **Đề xuất nhỏ nhất:** mỗi hàng phiên có «Thêm ghi chú…». Ghi chú của phiên gần nhất hiện một dòng ở thẻ Viết tiếp. «Ghi việc đã làm…» (ngày, số phút, một dòng chữ) làm phiếu sau, vì cần lệnh lõi.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S cho ghi chú; phiếu lõi và màn cỡ S cho việc ghi tay. Phiên đang viết cần MD-108 trước thì mới ghi chú được ngay lúc dừng.
- **Ai quyết:** TL.

### MD-112 · 🟠 · Chỉ đặt được «số tiếng mỗi ngày» cho một Truyện; phần còn lại có lõi, có thiết kế, chưa có phiếu

- **Tài liệu muốn:** mục tiêu theo «số phiên, thời lượng, lượng chữ hoặc số cảnh/chương», «tác giả tự đặt kỳ, tạm dừng hoặc đổi chỉ tiêu» (09 `:1140`); tuần, tháng (09 `:1122`, mức Nâng cao).
- **Hiện đang:** hộp chỉ có một ô «Số tiếng mỗi ngày». Lõi P-M29 đã làm đủ tiếng, phút, phiên, Chương; ngày, tuần, tháng; mọi Truyện; tạm dừng. A27 đã vẽ. Phiếu «Mục tiêu theo kỳ» mới được nhắc là «dự kiến» (P-E07 `:8`) và không có trong Kế hoạch đợt 5 và 6. Báo cáo định kỳ (#409) cũng nhắc là «chưa viết», không phải như một phát hiện riêng.
- **Tác giả gặp gì:** người chỉ viết hai buổi cuối tuần mở ra là thấy «0 trên 800» suốt năm ngày trong tuần. Người đang sửa bản thảo làm ba giờ, thêm 40 tiếng: «40 trên 800». Người viết nhiều ở bản thảo rời thì chữ không vào mục tiêu của Truyện nào. Muốn nghỉ một tuần chỉ có cách bỏ mục tiêu.
- **Đề xuất nhỏ nhất:** viết phiếu dựng A27, ghi vào Kế hoạch. Phần nào ở mức Cơ bản: câu hỏi 1.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ M sau P-E99; mười một lệnh `jour_goal_*` đã đủ.
- **Ai quyết:** TL viết phiếu; chủ dự án chọn mức (câu hỏi 1).

### MD-113 · 🟠 · App luôn ghi giờ viết, mà không có chỗ tắt, xuất hay xóa

- **Tài liệu muốn:** nhật ký của tác giả «cho phép tạm dừng, xóa và xuất lịch sử» (05 `:181`); «Dừng ghi nhận» và «Lịch sử đã ghi mở ở P10 để đọc, xuất hoặc xóa» (09 `:1142`).
- **Hiện đang:** `journal.enabled` mặc định bật (`danh_muc_ma.toml:282`), lõi nghe đúng khóa này, nhưng không màn nào ghi nó. Cài đặt › Dữ liệu chỉ có «Đưa nhật ký vào bản sao lưu kho». A22 `:144-152` đã vẽ «Ghi hoạt động trên máy» và «Xuất nhật ký cá nhân», chưa phiếu nào nhận. Tắt «Mục tiêu, phiên viết» ở Bộ công cụ thì app vẫn ghi (P-B12 `:64`); bộ câu của Bộ công cụ, nay còn là màn mẫu chờ P-E04, không nói điều đó.
- **Tác giả gặp gì:** không thích bị đếm giờ, tìm khắp Cài đặt không có chỗ tắt. Khi P-E04 xong thì tắt ở Bộ công cụ và tin là đã dừng. Bật lại sau hai tháng thấy đủ mọi phiên. P-E34 sẽ giải thích «Chưa đo là khoảng tắt ghi», một trạng thái tác giả không có cách nào tạo ra.
- **Đề xuất nhỏ nhất:** công tắc «Ghi hoạt động trên máy» ở Cài đặt › Dữ liệu, kèm câu «Tắt thì chữ vẫn lưu như thường». Khi tắt công cụ, hộp nói «Nhật ký vẫn được ghi. Tắt ghi ở Cài đặt › Dữ liệu.»
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S (đọc, ghi thiết lập đã có lệnh); xuất, xóa cần phiếu lõi.
- **Ai quyết:** TL; phạm vi bản đầu ở câu hỏi 2.

### MD-114 · 🟡 · Đặt mục tiêu xong, về viết thì không thấy số; hộp không chỉ chỗ bật

- **Tài liệu muốn:** mục tiêu là để «theo dõi» trong lúc làm (09 `:1085`); A26 mục 2: «số hôm nay hiện ở thanh trạng thái».
- **Hiện đang:** mục «Mục tiêu hôm nay» trên thanh trạng thái tắt sẵn, đúng chốt của P-E26. Bật rồi thì hiện «0 / 800 tiếng», đúng. Nhưng câu trong hộp viết từ trước khi có P-E26, chỉ dẫn về mục Phiên (`vi.json:20`).
- **Tác giả gặp gì:** đặt 800, quay lại viết, không thấy gì đổi. Muốn biết còn bao nhiêu thì rời bài, mở Hành trình viết.
- **Đề xuất nhỏ nhất:** thông báo sau khi đặt có nút «Hiện khi viết», bấm thì bật mục đó; câu trong hộp thêm «hoặc ở thanh trạng thái». Mặc định vẫn tắt.
- **Phiếu hoặc bảng phải đổi:** gộp vào P-E99 hoặc phiếu của MD-112.
- **Ai quyết:** TL.

### MD-115 · 🟡 · Xu hướng dài hạn và chuỗi ngày viết không có trong bảng đợt nào

- **Tài liệu muốn:** HTV-06, xu hướng theo thời gian, mức Nâng cao (09 `:1123`). Chuỗi ngày là lựa chọn, mặc định tắt, có ngày nghỉ (09 `:1140`; A1.2 #85).
- **Hiện đang:** P-E34 dừng ở hai kỳ bảy ngày; P-B72 `:94` để chuỗi ngày ra ngoài; Kế hoạch đợt 6 không có dòng nào cho Hành trình viết. Lõi `jour_output_get` đọc được tới 366 ngày.
- **Tác giả gặp gì:** viết một năm, muốn biết tháng nào mình viết được nhiều nhất: chỉ xem được 14 ngày.
- **Đề xuất nhỏ nhất:** thêm một dòng «M8 bước 2» vào bảng đợt 6: xem theo tháng, chuỗi ngày.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6, mục 3.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Mức Cơ bản có cho đặt mục tiêu theo tuần và theo phút không?** Chốt 24/12 (A1.2 #118): Cơ bản chỉ có số tiếng mỗi ngày, phần còn lại ở Nâng cao. Người viết cuối tuần và người đang sửa bản thảo vì vậy luôn thấy mình thiếu (MD-112), mà họ không hẳn là người dùng Nâng cao. **Đề xuất:** có. Cùng hộp đó thêm «Đo theo: tiếng, phút» và «Mỗi: ngày, tuần», mặc định vẫn là tiếng mỗi ngày. Phiên, Chương, tháng, mọi Truyện, danh sách mục tiêu vẫn ở Nâng cao.
2. **Bản đầu có chỗ tắt ghi hoạt động và xóa nhật ký không?** Nhật ký chỉ nằm trên máy, nhưng cũng đi vào bản sao lưu. **Đề xuất:** có công tắc tắt ghi cho cả Thư viện và từng Truyện, và lệnh xóa toàn bộ nhật ký có hỏi lại; xuất nhật ký để sau bản đầu.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: Sản lượng, «Chưa đo», xem kèm Wiki (P-E34); mở Hành trình viết ngay trong Soạn thảo (P-E99); chữ dán không tính vào mục tiêu (P-C31, xong); ghi chú gắn đoạn (P-G01). Chữ ở hồ sơ Wiki không vào mục tiêu là chốt của P-C32.
