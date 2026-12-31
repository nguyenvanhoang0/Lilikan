# Đối chiếu mục đích · Nối tên trong bản văn với hồ sơ, duyệt Wiki sau Chương · 2027-01-01 01:17

- **Tạo lúc** 2027-01-01 01:17 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; hai lượt trước là [29/12 23:15](../2026-12-29/2315-ten-trong-ban-van.md) và [31/12 00:11](../2026-12-31/0011-ten-trong-ban-van.md).
- **Main** 9e94930eb764d2a8d875164117fba91269de1b3d · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Phần tìm tên ở lõi (P-K05) nay đã chạy. Chỗ lệch nặng nhất: có hồ sơ «Lan» thì mọi chữ «Ngọc Lan» được báo là chắc chắn Lan; nhận Lan và tạo hồ sơ Ngọc Lan trong cùng lượt thì cả lượt không ghi được. 0 🔴, 5 🟠, 0 🟡, không có câu hỏi mới.

**Cách kiểm.** P-K05 chạy trên lõi thật (Linux) bằng ca thử tạm, đã xóa: tìm tên, ghi lượt, hỏi Chương kế. Tạo hồ sơ, thêm tên khác, gọi «@» đi thử trên app ở `main`, Chromium 1440x900, bộ lệnh mẫu.

**Chưa kiểm:** màn Duyệt Wiki, tên gạch dưới, dòng «Nhắc tới ở…» chưa có trong app (P-E48 `cho`; P-E47, P-F29 `san_sang`), nên phần màn chỉ đọc phiếu. App đóng gói trên Windows; Telex, VNI thật.

**Hai kiểu tác giả đã đi thử.** Người viết rồi sửa, «không làm phiền khi viết; rà khi biên tập» (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:97`, viết tắt «HS»), và người dựng thế giới trước khi viết (HS `:94`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Dựng trước: từ Chương, Bảng lệnh › Hồ sơ mới, tạo «Linh Thạch», nhãn Vật phẩm | Được: Ctrl+Shift+P, gõ lệnh, Enter, chọn nhãn, gõ tên, Enter | Không |
| Bài viết «linh thạch»; thêm tên khác «linh thạch» để app nhận ra | App đáp «Trùng tên chính», không thêm | Có (MD-314) |
| Đang viết, gõ «@linh thạch», Ctrl+Enter | Hồ sơ mở ở khung bên, bài còn nguyên | Không |
| Viết rồi sửa: duyệt xong Chương 1, 2; sửa một lỗi chính tả ở Chương 1; hỏi Chương kế | Chương 1 trở lại, không còn tên nào để hỏi | Có (MD-315) |
| Có Lan, duyệt Chương có cả Ngọc Lan | Bốn chỗ «chắc» cho Lan, chỉ một chỗ đúng | Có (MD-313) |

## Mong muốn và hiện trạng

Đọc lại nguồn trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09», «17» là 02, 09 và Thiết kế hợp nhất lưu trữ ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần mở hồ sơ ngay cạnh bài, để tra mà không đứt mạch | 09 `:361`; LD `06:54` | **Đạt một phần**: «@» đã chạy; mở tại chữ **chưa tới** (P-E47) | Đi thử |
| 2 | Tác giả có nhiều nhân vật, vật phẩm cần app nhận đúng tên và tên khác, để không phải tự gắn từng chỗ | 09 `:361`, `:737`; 02 `:89`, `:220` | **Đạt một phần** ở lõi; **Sai** với tên có họ, đệm đứng trước và tên viết thường trong bài | MD-313, MD-314 |
| 3 | Người viết rồi sửa cần dồn việc Wiki tới sau khi xong Chương, để không bị ngắt | HS `:97`; LD `01:159` | **Chưa tới** phần màn (P-E48); lõi còn hỏi lại Chương không có gì để hỏi | MD-315, MD-317 |
| 4 | Người viết theo mạch cần hồ sơ hình thành dần từ điều vừa viết, để không nhập hai lần | LD `01:116`, `01:120`; HS `:90` | **Chưa tới**: P-E48 Phần 2 | Đọc phiếu |
| 5 | Tác giả truyện dài cần biết một nhân vật được nhắc ở Chương nào, để viết tiếp cho khớp | LD `01:128`, `01:152`; 02 `:100` | **Chưa tới**: P-F29; hai chỗ làm số ấy sai | MD-315, MD-316 |
| 6 | Tác giả sửa đoạn, đổi tên cần liên kết còn đúng, để không làm lại | 09 `:737`; 17 `:311` | **Chưa tới** khi tách, nối, dời đoạn: P-G47 | MD-207 còn |
| 7 | Tác giả chưa muốn quản lý Wiki cần viết yên, và gợi ý không tự thành sự thật | HS `:266`; 09 `:904`; 17 `:531` | **Đạt**: tìm tên không ghi gì; vùng viết chưa có gì của Wiki | Ca thử P-K05; đi thử |

## Phát hiện

### MD-313 · 🟠 · «Ngọc Lan» bị coi là chắc chắn Lan; nhận Lan rồi tạo Ngọc Lan thì cả lượt không ghi được

- **Tài liệu muốn:** hiện ứng viên theo tên để tác giả xác nhận đúng người (09 `:361`); «đồng tên không luôn cùng người» (02 `:220`); giống tên «không chứng minh cùng danh tính» (02 `:161`).
- **Hiện đang:** lõi chỉ xem tiếng đứng **sau** tên có viết hoa không (P-K05 `:38`; `candidates/scan.rs:160`), không xem tiếng đứng **trước**. Tên người Việt có họ và đệm đứng trước, nên đúng ca hay gặp lại lọt.

| Hồ sơ | Trong bài | Lõi trả |
|---|---|---|
| Lan | «gặp Lan Anh» | hỏi, vì có thể là tên dài hơn |
| Lan | «gặp Ngọc Lan», «cô Nguyễn Thị Lan» | chắc chắn là Lan |
| Hạnh | «đi tìm Mỹ Hạnh» | chắc chắn là Hạnh |
| Hậu | «xuôi Sông Hậu, ghé bến Vàm Hậu» | chắc chắn là Hậu, cả hai chỗ |

- **Tác giả gặp gì:** Chương có Lan một lần, Ngọc Lan ba lần, mới có hồ sơ Lan. Cột báo Lan bốn chỗ, đều chắc. P-E48 Phần 2 lại gợi ý tạo «Ngọc Lan · 3 chỗ». Làm đúng cả hai rồi Ghi: lõi trả `conflict.state` vì hai mục giành cùng chữ, và **không mục nào được ghi**. Nếu chỉ nhận Lan rồi hôm sau mới tạo hồ sơ Ngọc Lan: ba chỗ đó đã thuộc về Lan, app không hỏi lại nữa.
- **Đề xuất nhỏ nhất:** (1) tiếng liền trước viết hoa, không phải từ xưng hô (danh sách đã có ở P-E48) và không đứng đầu câu thì trả `longer_name` như «Lan Anh». «Rồi Lan đi», «Chị Lan» giữ như nay. (2) Chỗ nằm trong một cụm tên mới đang được gợi ý thì hỏi theo cụm, không tính vào số chỗ của Lan; chọn cái này thì bỏ cái kia trước khi gửi.
- **Phiếu hoặc bảng phải đổi:** P-E48 Phần 2, hai ca (phần này được sửa `m02_wiki/`). Ca 9 của phiếu mới nói tới lúc Lan **đã** xác nhận từ trước.
- **Ai quyết:** TL.

### MD-314 · 🟠 · Đặt hồ sơ «Linh Thạch» mà bài viết «linh thạch» thì app không bao giờ hỏi, và không thêm được tên khác

- **Tài liệu muốn:** nhận theo tên và tên khác đã duyệt (09 `:361`). Người dựng thế giới trước lập Wiki cho địa điểm, tổ chức, luật trước khi có Chương (HS `:94`).
- **Hiện đang:** tên viết hoa mà bài viết thường thì xếp vào phần «không phải việc của tác giả» (P-K05 `:43`): không gạch chấm, không hỏi, «Chương kế» theo hồ sơ đó cũng bỏ qua (`candidates.rs:294`). Màn chỉ có dòng gập «có thể không phải tên» (P-E48 `:39`). Luật này sinh từ MD-38 của chính sổ này, để «ngày mai» không thành nhân vật Mai; nhưng nó áp cho cả tên nhiều tiếng, nơi gần như không thể trùng ngẫu nhiên.

| Hồ sơ | Trong bài | Hỏi | Phần «viết thường» |
|---|---|---|---|
| Linh Thạch | «viên linh thạch. Linh thạch hạ phẩm, còn linh thạch thượng phẩm» | 0 | 3 |
| Bà Ngoại | «Bà ngoại ngó ra bến. Hạnh gọi bà ngoại.» | 0 | 2 |
| Thanh Vân Tông | «về Thanh Vân tông» | 0 | 1 |
| Linh thạch (chỉ hoa chữ đầu) | như dòng đầu | 3, đều chắc | 0 |

- **Tác giả gặp gì:** dựng sẵn 40 vật phẩm, tông môn, viết hoa từng tiếng như mục từ điển. Viết xong, Duyệt Wiki không nhắc tới món nào. Đoán là phải thêm tên khác «linh thạch» thì app đáp «Trùng tên chính» (đã thử; `profile/names.rs:108`; P-G47 ca 9 giữ như vậy). Lối thoát duy nhất là đổi tên hồ sơ thành «Linh thạch», mà không chỗ nào nói.
- **Đề xuất nhỏ nhất:** tên từ hai tiếng trở lên mà bài viết thường thì vẫn hỏi, kèm lý do riêng, gom thành một dòng trong thẻ «3 chỗ viết thường». Tên một tiếng giữ luật cũ. Không cần đổi luật trùng tên.
- **Phiếu hoặc bảng phải đổi:** P-E48 Phần 2, một ca ở lõi và một dòng ở thẻ.
- **Ai quyết:** TL.

### MD-315 · 🟠 · Sửa một lỗi chính tả là Chương trở lại «chưa duyệt», còn Chương bỏ sót tên lại tính là xong

- **Tài liệu muốn:** «chỉ cảnh đổi được duyệt lại, không bắt duyệt cả Chương» (A7 `:80`); Chương sau nhắc «Ch.20 còn N mục chưa duyệt» (A7 `:79`). Quan sát «mức gián đoạn» khi cập nhật Wiki (LD `01:159`).
- **Hiện đang:** «đã duyệt» chỉ so chữ của Chương (`candidates.rs:254`), không xem còn tên nào chờ trả lời. Đã thử:

| Việc | App nói | Tên còn chờ | «Chương kế» |
|---|---|---|---|
| Chương 2 có Lan ba chỗ, nhận một, ghi | Đã duyệt | 2 | bỏ qua Chương 2 |
| Chương 1 đã trả lời hết, sửa «Trơi» thành «Trời» | Đã sửa sau khi duyệt | 0 | trả Chương 1 |

  P-F29 đếm «25 Chương chưa duyệt tên» bằng đúng phép so này (`:53`).
- **Tác giả gặp gì:** duyệt hết 40 Chương, rồi đọc lại và sửa chính tả ở 30 Chương. Mọi hồ sơ ghi «30 Chương chưa duyệt tên». Bấm vào thì đi qua 30 Chương trống, Chương nào cũng phải bấm Ghi mới hết. Người biên tập kỹ nhất chịu nhiều nhất, và sẽ thôi tin con số. Hai chỗ bỏ sót thật ở Chương 2 thì không ai nhắc.
- **Đề xuất nhỏ nhất:** «Chương kế» bỏ qua Chương đã sửa mà không còn tên hay cụm mới nào chờ trả lời. Đầu cột ghi «Đã duyệt 29/12 · còn 2 chỗ». Số ở P-F29 chỉ đếm Chương **chưa duyệt lần nào**, vẫn không cần đọc bản văn.
- **Phiếu hoặc bảng phải đổi:** P-E48 (Phần 2 và dòng Đầu cột), P-F29 ca 2b. P-F29 đang `san_sang`, nên sửa trước khi có người nhận. Lượt dò thêm này nên đi cùng phần chậm của «Chương kế» mà kiểm định mã nguồn 31/12 17:48 đã nêu.
- **Ai quyết:** TL.

### MD-316 · 🟠 · «Thu về trên bến» thành một chỗ của nhân vật Thu, và app đề xuất Nhận

- **Tài liệu muốn:** khớp mơ hồ thì đề xuất «Không có» (A7 `:59`); kết quả tra phải «hiển thị độ chắc chắn» (LD `01:152`).
- **Hiện đang:** chỗ tên một tiếng ở đầu câu được gom thành một dòng, **đề xuất Nhận** (P-E48 `:39`, từ MD-37), và nằm luôn trong nút «Nhận 8 chỗ» (`:40`). Điều này đúng với Hạnh. Với tên trùng từ thường thì không. Đã thử ở lõi, Chương không có nhân vật nào trong số này: «Thu về trên bến.», «Sương giăng kín bến.», «Xuân sang, chợ đông.», «Mai tính tiếp.» đều ra một chỗ «đầu câu», không có chỗ chắc nào.
- **Tác giả gặp gì:** nhân vật Thu rời truyện từ Chương 9. Chương 14 mở bằng «Thu về trên bến». Nhận theo đề xuất, hồ sơ Thu ghi «gần nhất Chương 14». Sau này tra xem Thu vắng từ bao giờ thì nhận câu trả lời sai.
- **Đề xuất nhỏ nhất:** chỉ đề xuất Nhận chỗ đầu câu khi cùng Chương có ít nhất một chỗ **chắc** của hồ sơ đó. Không có thì mở sẵn các câu, chưa chọn gì. Chương mẫu có một chỗ chắc của Hạnh nên bảy chỗ đầu câu vẫn được đề xuất Nhận.
- **Phiếu hoặc bảng phải đổi:** P-E48 `:39`, `:40` và một ca. Không cần sửa lõi: lý do đã có sẵn ở từng chỗ.
- **Ai quyết:** TL.

### MD-317 · 🟠 · Đang duyệt dở mà sang tab khác xem lại thì lựa chọn không giữ được

- **Tài liệu muốn:** «Đóng giữa chừng giữ nguyên lựa chọn» (A7 `:79`).
- **Hiện đang:** P-E48 `:37` ghi «Chọn giữ trong màn tới lúc ghi; đóng cột thì hỏi nếu đã chọn», trái A7 (đã nêu ở MD-43, chưa vào phiếu), và không nói gì về đổi công cụ hay đổi tab. Cột công cụ gỡ hẳn nội dung khi đổi công cụ, và mỗi tab nhớ một công cụ riêng (`tool-rail/ToolRail.svelte:314`, `:67`). Màn chưa có nên phần này suy từ mã của cột, chưa đi thử.
- **Tác giả gặp gì:** Chương 20 có hai người tên Alex, đã chọn xong mười mục. Mở Chương 3 ở tab khác để xem Alex nào từng giữ lá thư. Theo mã nay, cột ở tab kia không phải Duyệt Wiki; quay lại thì mười lựa chọn mất, hoặc bị hỏi có bỏ không đúng lúc đang đi tra.
- **Đề xuất nhỏ nhất:** giữ lựa chọn theo Chương trong lần mở app (`RailMemory` đã giữ theo cách này cho cột đang mở). Đóng cột, đổi công cụ, đổi tab không hỏi gì; mở lại thì còn, đối chiếu lại với chữ hiện tại như phiếu đã ghi cho lúc Chương đổi. Chỉ hỏi khi đóng app.
- **Phiếu hoặc bảng phải đổi:** P-E48 `:37`, thêm một dòng nghiệm thu.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Hai câu từ lượt 29/12 23:15 chưa có trả lời; câu 1 quyết hình dạng của P-E48:

1. Một lần bấm có được nhận mọi chỗ khớp chắc của một hồ sơ trong Chương đang mở không? **Đề xuất:** được, sau khi sửa MD-313, vì nay «khớp chắc» còn gồm cả Ngọc Lan.
2. «Có mặt», «Được nhắc» theo Chương, cảnh có vào bản đầu không? **Đề xuất:** chưa; bản đầu chỉ có «Nhắc tới ở Chương nào».

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-37, 38 | **Đã sửa** ở lõi (P-K05, #1600), phần màn ở P-E48. MD-314, MD-316 là hai chỗ hụt của chính hai đề xuất đó |
| MD-39 | **Đã sửa** (P-E27) |
| MD-40, 209 | **Còn**: P-F29 `san_sang`, chưa làm |
| MD-41 | **Đã sửa một phần**: tự gắn lại (P-G03); đổi tên kèm thay chữ còn ở P-F21 |
| MD-42, 45, 210, 211 | **Còn**: P-E48, đang chờ P-E47 và P-G66 |
| MD-43 | **Đã sửa một phần** ở lõi: có trạng thái và Chương kế; hai chỗ hụt là MD-315, MD-317 |
| MD-44 | **Đã sửa** ở lõi: hoàn tác cả lượt; nút «Hoàn tác» ở P-E48 |
| MD-207 | **Còn**: P-G47 `san_sang`, chưa ai nhận; P-G36 đã gộp nhưng chỉ cho cảnh |
| MD-208 | **Đã sửa** ở lõi: hỏi theo hồ sơ thì trả cả Chương đã duyệt (đã thử); thông báo ở P-E48 |
