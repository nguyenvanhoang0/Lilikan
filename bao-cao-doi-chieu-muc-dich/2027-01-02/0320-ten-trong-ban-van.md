# Đối chiếu mục đích · Nối tên trong bản văn với hồ sơ, duyệt Wiki sau Chương · 2027-01-02 03:20

- **Tạo lúc** 2027-01-02 03:20 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; ba lượt trước là [29/12 23:15](../2026-12-29/2315-ten-trong-ban-van.md), [31/12 0:11](../2026-12-31/0011-ten-trong-ban-van.md) và [01/01 1:17](../2027-01-01/0117-ten-trong-ban-van.md).
- **Main** ce083df1855f59604723022cf27f6cb3c6ae5dce · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Tách, nối, dời đoạn nay không làm mất tên đã nối (P-G47). Chỗ lệch nặng nhất: nút «tên mất chỗ» mà P-E47 sắp làm sẽ đếm cả những tên tác giả tự xóa khi viết lại, nên Chương nào sửa kỹ cũng mang một con số không tự hết. 0 🔴, 2 🟠, 0 🟡, một câu hỏi cũ nhắc lại.

**Cách kiểm.** Bốn ca thử tạm trên lõi thật (Linux), đã xóa. Bộ thử sẵn có về tên trong bản văn: 100 ca đạt, 6 ca bỏ qua. Vùng viết và Bảng lệnh đi thử trên app ở `main`, Chromium 1440x900, bộ lệnh mẫu.

**Chưa kiểm:** gạch dưới tên, hộp Ctrl+Shift+K, nút «tên mất chỗ», màn Duyệt Wiki, dòng «Nhắc tới ở…», thay chữ khi đổi tên. App chưa có các phần này (P-E47, P-F29, P-F21 `san_sang`; P-E48 `cho`), nên hai phát hiện dưới đây ghép từ phiếu và kết quả ở lõi, chưa thấy trên màn. Tạo hai hồ sơ chỉ khác dấu cũng chưa đi hết trên màn, mới có ca thử của P-G47. Chưa thử Windows, Telex, VNI.

**Hai kiểu tác giả đã thử.** Người viết rồi sửa, «không làm phiền khi viết; rà khi biên tập» (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:97`, viết tắt «HS»), và người dựng thế giới trước khi viết (HS `:94`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Viết rồi sửa (lõi): chín chỗ đã quyết định, bỏ một đoạn và viết lại một câu | Hai chỗ còn, bảy chỗ vào phần mất chỗ | Có (MD-395) |
| Viết rồi sửa (lõi): dời một câu sang đoạn khác, duyệt lại tên ở chỗ mới | Tên mới đã nối, chỗ cũ vẫn nằm ở phần mất chỗ | Có (MD-395) |
| Dựng trước (lõi): đã có hồ sơ Ông Sáu, nối riêng chữ «Sáu» trong «Ông Sáu» | Nhận; chỗ đó không được hỏi lại nữa | Có (MD-396) |
| Đang viết (app): gõ thêm câu, Ctrl+Shift+P, «@sáu» | Ra Ông Sáu | Không |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» là tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần mở hồ sơ ngay cạnh bài, để tra mà không đứt mạch | 09 `:361`; LD `06:54` | **Đạt một phần**: «@» chạy; mở tại chữ **chưa tới** (P-E47) | Đi thử |
| 2 | Tác giả cần app nhận đúng tên và tên khác, để không phải tự gắn từng chỗ | 09 `:361`, `:737`; 02 `:89`, `:220` | **Đạt một phần** ở lõi; phần còn lại **chưa tới** (P-E48 ca 11, 12) | Ca thử; MD-396 |
| 3 | Người viết rồi sửa cần dồn việc Wiki tới lúc biên tập, để không bị ngắt | HS `:97`, `:98`; LD `01:159` | **Chưa tới** (P-E48); nút ở P-E47 đi ngược điều này | MD-395 |
| 4 | Người viết theo mạch cần hồ sơ hình thành dần từ điều vừa viết, để không nhập hai lần | LD `01:116`, `01:120` | **Chưa tới**: P-E48 Phần 2 | Đọc phiếu |
| 5 | Tác giả truyện dài cần biết nhân vật được nhắc ở Chương nào, để viết tiếp cho khớp | LD `01:128` | **Chưa tới**: P-F29 | Đọc phiếu |
| 6 | Tác giả sửa đoạn, đổi tên cần liên kết còn đúng, để không làm lại | 09 `:737`; `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md:59` | **Đạt** khi tách, nối, dời cả đoạn; thay chữ khi đổi tên **chưa tới** (P-F21) | Ca thử P-G47 |
| 7 | Tác giả chưa muốn quản lý Wiki cần viết yên, gợi ý không tự thành sự thật | HS `:266`; 09 `:867` | **Đạt**: tìm tên không ghi gì | Ca thử P-K05 |

## Phát hiện

### MD-395 · 🟠 · Nút «tên mất chỗ» sẽ đếm cả tên tác giả tự xóa, và không tự hết

- **Tài liệu muốn:** chỉ cảnh báo Cần gắn lại «khi có nhiều đích hợp lý» (09 `:361`). Người viết rồi sửa: «không làm phiền khi viết» (HS `:97`). «Việc sửa câu chữ bình thường không được tạo hàng loạt cảnh báo neo hỏng» (Tổng hợp quyết định `:59`; quy tắc này viết cho cảnh, tên nên theo cùng tinh thần).
- **Hiện đang:** P-E47 `:56` đặt ở khung bài một nút «2 tên mất chỗ», hiện khi danh sách mất chỗ của lõi có mục, mỗi mục có «Gắn lại» và «Bỏ». Danh sách đó gồm mọi chỗ đã quyết định mà chữ không còn, không phân biệt lý do (`crates/lilikan-core/src/modules/m02_wiki/text_links/reader.rs`, hàm `list`). Đã thử ở lõi:

| Việc tác giả làm | Phần mất chỗ |
|---|---|
| Bỏ một đoạn có năm tên, viết lại câu «Mai tính tiếp, Ông Sáu nói.» | 7 mục |
| Trong bảy mục đó có «Mai», chỗ tác giả đã trả lời «không phải nhân vật Mai» | vẫn được tính |
| Viết Hạnh, Ông Sáu ở câu khác rồi nhận cả hai | vẫn 7 mục |
| Dời một câu sang đoạn khác, duyệt lại tên ở đó | vẫn 1 mục |

- **Tác giả gặp gì:** duyệt tên xong Chương 12, tuần sau bỏ hẳn một cảnh 14 tên. Khung bài hiện «14 tên mất chỗ», nghe như vừa làm hỏng thứ gì. Không có chữ nào để gắn lại; muốn hết phải bấm «Bỏ» 14 lần. Sửa 40 Chương thì Chương nào cũng có một con số như vậy, nên lúc có chỗ cần gắn lại thật thì không ai nhìn nữa.
- **Đề xuất nhỏ nhất:** không đặt nút ở khung bài. Để phần này ở cột Duyệt Wiki, chỉ kể chỗ **đã xác nhận** mà hồ sơ đó còn chỗ khớp tên đang chờ trả lời trong Chương; nhận chỗ mới thì mục cũ thôi hiện. Chỗ đã từ chối không bao giờ kể. Lõi vẫn giữ neo cũ như nay, vì chữ trở về thì liên kết trở về (P-G03). Nếu vẫn muốn có ở P-E47 thì thêm «Bỏ hết» và áp cùng bộ lọc.
- **Phiếu hoặc bảng phải đổi:** P-E47 `:56` và dòng nghiệm thu «Sửa ngay trong tên rồi lưu»; một ca ở P-E48. P-E47 đang `san_sang`, chưa ai nhận, nên sửa trước.
- **Ai quyết:** TL.

### MD-396 · 🟠 · Ctrl+Shift+K không bôi chữ: phiếu chỉ ghi «lấy từ đó», dễ thành lấy một tiếng của tên

- **Tài liệu muốn:** hiện ứng viên theo tên và bí danh đã duyệt (09 `:361`); nghiên cứu cần thử «tên riêng tiếng Việt» (LD `01:164`).
- **Hiện đang:** P-E47 ca 6 (`:39`) ghi con trỏ «đứng trong một từ thì lấy từ đó». Phiếu không nói «từ» là một tiếng hay cả tên; hiểu theo khoảng trắng thì «Ông Sáu» chỉ còn «Sáu», «Hạ Vy» chỉ còn «Vy». Đã thử ở lõi: nối riêng «Sáu» với hồ sơ Ông Sáu thì được nhận, và cả cụm «Ông Sáu» không được hỏi nữa.
- **Tác giả gặp gì:** đặt con trỏ vào «Sáu», Ctrl+Shift+K, chọn Ông Sáu. Tới Chương 30 đổi tên thành Ông Tám và chọn thay chữ: P-F21 (`:45`, `:74`) chỉ thay chỗ có chữ đúng bằng tên chính, nên chỗ này vẫn là «Ông Sáu». Câu «Còn 42 chỗ ghi «Ông Sáu»» (`:47`) tính theo cùng luật thì cũng bỏ sót nó. Với người chưa có hồ sơ, dòng tạo sẽ ghi «Tạo hồ sơ «Vy»» thay vì «Hạ Vy».
- **Đề xuất nhỏ nhất:** không bôi chữ thì lấy theo thứ tự: (1) chỗ khớp tên hồ sơ mà lõi đang trả và chứa con trỏ; (2) chuỗi tiếng viết hoa liền nhau quanh con trỏ, kèm từ xưng hô đứng ngay trước theo danh sách ở P-E48; (3) một tiếng. Hộp hiện rõ cụm đang lấy.
- **Phiếu hoặc bảng phải đổi:** P-E47 ca 6, thêm ví dụ «Ông Sáu», «Hạ Vy».
- **Ai quyết:** TL.

**Ghi chú cho TL, không tính là phát hiện.** Sau P-G95 ca 3, cột Kiểm tra sẽ đếm «Hòa», «Hoà» là một tên, còn Duyệt Wiki chỉ hỏi cách viết trùng tên hồ sơ. Đã thử: hồ sơ «Hòa», «Thúy», bài ghi «Hoà», «Thuý» thì không được hỏi chỗ nào. P-K05 `:90` đã để việc này ngoài miền, viết trước khi có P-G95; nên xem lại khi làm lõi của P-E48 Phần 2.

## Câu hỏi cho chủ dự án

Không có câu mới. Một câu từ 29/12 23:15 còn chờ, đã nhắc lại 01/01, và chưa thấy ở danh sách câu hỏi của Kế hoạch đợt 5 và 6 mục 4:

1. Một lần bấm có được nhận mọi chỗ khớp chắc của một hồ sơ trong Chương đang mở không? **Đề xuất:** có; điều kiện đi kèm (Ngọc Lan không còn bị coi là Lan) đã vào P-E48 ca 11. Chưa có trả lời thì P-E48 để tác giả nhận từng chỗ.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-207 | **Đã sửa** ở lõi: P-G47, đã gộp; chạy lại bộ thử đạt. Dời một câu thì vẫn mất chỗ, đúng ca 5 của phiếu |
| MD-313, 314, 315, 316, 317 | **Còn**: đã vào P-E48 (ca 11 đến 13, gom chỗ mơ hồ, giữ lựa chọn) và P-F29 ca 2b; phiếu ghi đủ |
| MD-40, 209 | **Còn**: P-F29 `san_sang` |
| MD-41 | **Còn một phần**: thay chữ khi đổi tên ở P-F21 `san_sang` |
| MD-42, 43, 44, 45, 208, 210, 211 | **Còn phần màn**: P-E48, chờ P-F67, P-G66, P-E47 |
| MD-37, 38, 39 | **Đã sửa** ở lõi hoặc app; phần màn của 37, 38 ở P-E48 |
