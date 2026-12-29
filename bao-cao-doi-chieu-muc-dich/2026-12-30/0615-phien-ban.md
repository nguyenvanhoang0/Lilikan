# Đối chiếu mục đích · Viết lại mà không sợ mất bản cũ, bản gửi đi và bản đang sửa · 2026-12-30 06:15

- **Tạo lúc** 2026-12-30 06:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 82a2879c9c1bb15bce5c054a43cdda5645da567d · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chữ ở bản cũ được giữ tốt; chỗ lệch nặng nhất là lúc bản thảo đi ra rồi quay về: dán bản biên tập về thì So sánh báo cả Chương là khác, và «Mở bản v1» ở Tiến độ không mở được bản đã đăng. 0 🔴, 7 🟠, 1 🟡, 2 câu hỏi.

**Cách kiểm.** Cột Phiên bản chưa có trên `main`. Lượt này chạy mã của P-E25 ở PR [#1262](https://github.com/nguyenvanhoang0/Lilikan/pull/1262) (`77ad8795`, đang chờ duyệt) trên Chromium, 1440x900 và 1920x900, với bộ lệnh mẫu. Trang Tiến độ chạy ở màn mẫu, mã giống `main`. Phép so sánh đã thử thêm trên lõi thật bằng một ca tạm ngoài repo. Dòng ghi «#1262» là số dòng ở nhánh đó.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; Word thật (dán HTML kiểu Word tự dựng); nhánh truyện (Nâng cao); phiên bản của bản dịch (P-B50); phiên bản của bài viết ở mục Wiki.

**Hai kiểu tác giả đã đi thử**, theo `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md` (viết tắt «HS»): người viết xong rồi mới sửa (`:97`), và người gửi bạn đọc, biên tập góp ý (`:100`). Người đăng kỳ (`:99`) chỉ đi phần mở lại bản đã đăng.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Tạo v2 rồi viết lại, mở v1 đọc | 2 lần bấm; v1 còn nguyên chữ | Không |
| Lấy lại một đoạn của v1: bôi, chép, dán vào bản đang viết | được, đúng một đoạn | Không |
| Nhận bản biên tập sửa 2 câu trong 6 đoạn, dán vào v2, So sánh | «1 / 12», cả 6 đoạn ghi Bớt rồi Thêm | Có (MD-99) |
| Tiến độ › Lần đăng › «Mở bản v1» | một câu chữ và nút «Quay lại» | Có (MD-100) |
| Đang viết v2, muốn viết v3 từ v1 | phải đổi bản chính trước | Có (MD-102) |
| So sánh xong, bấm «Đóng so sánh» ở 1440 px | trang trống «Tab mới», Chương khuất | Có (MD-105) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «09», «10», «16» ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết lại một nháp thô cần một bản mới có tên, tạo từ bản đang viết hoặc bản cũ, để bản cũ còn nguyên | LD `01:50`; 09 `:451`, `:453`, `:1253` | **Đạt một phần** (khi P-E25 gộp) | Tạo từ bản đang viết: đúng, chữ vào đúng bản. Từ bản cũ: MD-102. Tên: MD-104 |
| 2 | Tác giả sửa hỏng cần quay lại bản trước biên tập, hay chỉ một đoạn, để dám sửa mạnh tay | LD `01:103`; 09 `:405`, `:453` | **Đạt một phần** | Khôi phục cả bản có xem trước, một đoạn thì chép được. Mốc cuối phiên còn sót: **Chưa tới**, P-F44; trong ngày: P-E95 |
| 3 | Tác giả sửa xong cần thấy hai bản khác nhau chỗ nào, để quyết định giữ bản nào | 09 `:453`; LD `06:46` | **Đạt một phần** | Sửa ngay trong app: tới đúng đoạn. MD-99, MD-106 |
| 4 | Tác giả đã đăng một bản và đang sửa bản mới cần đọc lại đúng bản đã đăng | 09 `:270`, `:1202`; LD `01:107` | **Sai** ở màn; kho giữ đúng bản | MD-100 |
| 5 | Tác giả gửi Chương cho người đọc thử hay biên tập cần biết đã gửi bản nào cho ai, để đối chiếu góp ý | 10 `:87`, `:100`, `:124`; LD `01:135`, `01:162` | **Thiếu** | MD-101. Gói cho người dịch, biên tập: **Chưa tới**, P-E35, chỉ khi bật Đối chiếu bản dịch |
| 6 | Tác giả nhận lại bản đã biên tập cần đưa vào đúng Chương và thấy đã sửa gì | LD `01:103`; 03 `:91` | **Đạt một phần** | Dán vào được, so thì không đọc được: MD-99 |
| 7 | Tác giả có nhiều bản cần biết mình đang ở bản nào, và bản nào được đọc, xuất, đăng | 09 `:263-271`; 10 `:124`; 16 `:257` | **Đạt một phần** | Có dòng «Bạn đang viết v2» và số bản ở thanh trạng thái. MD-103, câu hỏi 1 |

## Phát hiện

### MD-99 · 🟠 · Dán bản biên tập về rồi So sánh thì cả Chương bị báo là khác

- **Tài liệu muốn:** «nhận lại bản biên tập, cần nhận đúng chương và phiên bản… và kiểm tra phần phải sửa tay» (LD `01:103`). «Luồng góp ý có thể bắt đầu qua xuất chương và đối chiếu bản sửa» (03 `:91`).
- **Hiện đang:** lõi ghép đoạn hai bên chỉ theo ID đoạn; ghép theo vị trí chỉ dùng khi một bên không có ID (`crates/lilikan-core/src/foundation/n4_versions/compare.rs:200-236`). Chữ dán từ ngoài thì đoạn nào cũng nhận ID mới (`app/src/lib/editor/extensions.ts`, `assignBlockIds`). Chạy thử: Chương 6 đoạn, bản dán về chỉ sửa 2 câu, So sánh ghi «1 / 12»: 6 đoạn «Bớt», 6 đoạn «Thêm». Ca tạm trên lõi thật cho cùng số: 6 thêm, 6 bớt, 0 sửa, 0 không đổi.
- **Tác giả gặp gì:** gửi chị Lam Chương 12 dài 90 đoạn, chị sửa 8 câu trong Word rồi gửi lại. Tác giả tạo v2, dán vào, bấm So sánh để xem chị sửa gì: 180 chỗ. Phải đọc lại từng câu bằng mắt, hoặc nhận hết mà không biết đã nhận gì.
- **Đề xuất nhỏ nhất:** sau bước ghép ID, ghép tiếp các đoạn còn lại: trước hết đoạn có chữ giống hệt, rồi đoạn giống phần lớn nằm giữa hai đoạn đã ghép. Đoạn ghép kiểu này không giống hệt thì là «Sửa». Ca đo: bản 90 đoạn dán về, sửa 8 câu, phải ra đúng 8 chỗ.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi N4 mới cỡ S (`compare.rs`, bộ thử). P-E25 không phải chờ, vì kiểu trả về không đổi.
- **Ai quyết:** TL.

### MD-100 · 🟠 · «Mở bản v1» ở Tiến độ không mở bản nào

- **Tài liệu muốn:** «Bản đã đăng hoặc gói đã xuất» mở «đúng mốc nội dung đã ghim» (09 `:270`). «Khi Chương 8/v2 đã đăng, v3 đang sửa, có thể mở bản v2 đã ghim và tiếp tục v3» (09 `:1202`).
- **Hiện đang:** ở Tiến độ › Lần đăng, bấm «Mở bản v1» chỉ bung một dòng dưới hàng: «Mở bản v1 để đọc lại đúng chữ đã công bố.» và một nút «Quay lại» (`app/src/lib/features/progress/ProgressPage.svelte:400-463`, `ProgressRow.svelte:28-36`). «Mở bản đã lưu» ở Kho sẵn sàng cũng vậy. Lần đăng có giữ `revision_id`, nhưng không màn nào mở nó; cột Phiên bản cũng chỉ kê mốc cuối phiên, không ghi bản nào đã đăng (#1262 `version-book.ts:34-50`). P-B73, P-E09, P-E25 không nhận việc này.
- **Tác giả gặp gì:** độc giả báo Chương 12 trên blog có câu sai. Bản đang viết đã sửa khác nhiều. Tác giả bấm «Mở bản v1» để xem câu đã đăng, app bảo hãy mở bản v1, và không có gì để bấm.
- **Đề xuất nhỏ nhất:** hai nút đó mở khung chỉ đọc của P-E25 với đúng `revision_id` của lần đăng, tên khung «v1 · đã đăng 01/12». Câu «Mở bản v1 để đọc lại…» bỏ đi. Cột Phiên bản thêm một dòng «Đã đăng 01/12» ở phiên bản có lần đăng.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S sau P-E25 (đường mở khung chỉ đọc đã có sẵn ở đó).
- **Ai quyết:** TL.

### MD-101 · 🟠 · Không ghi được đã gửi bản nào cho ai

- **Tài liệu muốn:** bản ghi gửi đọc thử có «người nhận… Doc/phiên bản/mốc… ngày» (10 `:100`); mở «v3.2 từ lịch sử gửi» (10 `:124`). Chủ dự án chốt 02/12 (XN-02): đây là ghi chú tại Chương do tác giả tự thêm (`docs/phat-trien/Lilikan-Chia-nhom-luu-tru-SQLite-2026-12-02.md:261`).
- **Hiện đang:** bảng `chapter_notes` có sẵn loại `beta_read`, `feedback`, tên người và bản đã gửi, nhưng không lệnh nào ghi vào. P-G01 (ghi chú gắn đoạn) ghi rõ là không gộp (`docs/phieu/P-G01-ghi-chu-gan-doan.md:61`), và không phiếu nào khác nhận. Trong khi đó hộp «Đặt làm bản chính» đã nói «Mốc đã gửi và chỗ gắn cũ mở ở đúng phiên bản đã gắn», về một thứ app chưa có.
- **Tác giả gặp gì:** gửi Chương 12 cho chị Lam hôm 18/11, cho anh Tú hôm 25/11 sau khi đã sửa. Tháng sau chị Lam góp ý «đoạn thứ ba thừa». Tác giả không biết chị đọc bản nào, đoạn thứ ba nay là đoạn khác.
- **Đề xuất nhỏ nhất:** ở cột Phiên bản, mỗi phiên bản có «Ghi là đã gửi…»: tên người, ngày, ghim đúng bản đó. Hàng hiện «Đã gửi chị Lam 18/11», bấm thì mở chỉ đọc. Phần góp ý từng đoạn để sau.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ M (lõi N1, lệnh, một hộp ở cột Phiên bản) sau P-E25. Tới lúc đó thì bỏ «Mốc đã gửi» ở câu của hộp bản chính.
- **Ai quyết:** TL; chỗ đặt đã có ở A13 §8.

### MD-102 · 🟠 · Đứng ở bản cũ chỉ có «Khôi phục…»: không viết tiếp thành bản mới, không so được một mốc

- **Tài liệu muốn:** PB-03, mức Cơ bản: «So sánh hai bản, xem trước rồi khôi phục, viết bản mới từ một mốc» (09 `:453`). «**Tạo phiên bản mới** dùng bản đang chọn hoặc một mốc cũ làm nguồn» (09 `:1253`).
- **Hiện đang:** khung đọc một phiên bản hay một mốc chỉ có «Khôi phục…» và «Đóng khung Phụ». Đang đọc v1 mà bấm «Tạo phiên bản…» thì hộp vẫn ghi «Nguồn: v2 · bản đang viết». Lõi đã nhận nguồn tùy chọn (`create.rs`, `source_revision_id`). Cách duy nhất trên màn là đặt v1 làm bản chính rồi mới tạo v3: 4 lần bấm, và bản chính bị ghim ở v1. Mốc thì chỉ hiện ngày giờ, không có So sánh.
- **Tác giả gặp gì:** viết lại Chương 12 thành v2, thấy hướng này hỏng nhưng chưa muốn bỏ, muốn thử hướng thứ ba từ v1. App chỉ mời «Khôi phục…», tức chép v1 đè lên v2. v2 lùi vào danh sách mốc chỉ có ngày giờ.
- **Đề xuất nhỏ nhất:** khung đó thêm hai nút: «Viết bản mới từ đây…» (mở hộp Tạo với nguồn là bản đang đọc) và «So sánh với bản đang viết». Cả hai dùng lệnh sẵn có.
- **Phiếu hoặc bảng phải đổi:** thêm vào P-E25 nếu #1262 còn sửa, không thì phiếu nối cỡ S. A24 mục 4 đã có «So sánh với bản đang thao tác» trên mốc.
- **Ai quyết:** TL.

### MD-103 · 🟠 · «Bản chính» trên cùng một màn nghĩa là hai thứ khác nhau

- **Tài liệu muốn:** bản chính là phiên bản mà mở thông thường, Thư viện và Tìm kiếm đọc (09 `:266`, `:452`; A13 §1).
- **Hiện đang:** đặt v1 làm bản chính, viết v2, mở thêm một tab: thanh trạng thái ghi «★ Bản chính: Chương chưa đặt tên» rồi «v2», còn cột bên cạnh ghi «Bản chính» ở v1. Chữ trên thanh nói về **tab** giữ bài đang sửa (`app/src/lib/features/resume/vi.json:42`, `:77`; L3 dòng 42), không nói về phiên bản. Hộp «Đặt làm chính» của khung cũng viết «đặt “…” làm bản chính» (`studio-tabs/vi.json:73`), chỉ khác «Đặt làm bản chính…» của phiên bản một chữ. Không chỗ nào trên thanh nói v2 chưa phải bản chính. Đã tự chọn bản chính thì cũng không quay về tự động được, trừ Hoàn tác ngay lúc đó.
- **Tác giả gặp gì:** thấy «★ Bản chính» khi đang viết v2 nên tin v2 là bản sẽ xuất. Xuất cả Truyện cho biên tập: tệp mang chữ của v1, vì bản xuất đọc bản chính.
- **Đề xuất nhỏ nhất:** giữ «Bản chính» cho phiên bản. Phần của khung, tab đổi thành «Bài đang viết» (hoặc «Khung chính»). Khi bản đang viết khác bản chính, mục phiên bản trên thanh ghi «v2 · bản chính là v1», như A13 §8 đã vẽ. Menu của phiên bản thêm «Để bản chính tự theo bản viết gần nhất».
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S (`resume/vi.json`, `studio-tabs/vi.json`, `StudioStatus.svelte`); L3 §3, A0.
- **Ai quyết:** TL chọn chữ.

### MD-104 · 🟠 · Phiên bản không đổi tên được, v1 không bao giờ có tên, tạo nhầm không bỏ được

- **Tài liệu muốn:** «Tên phiên bản dùng để đọc và đổi được» (09 `:1251`), ví dụ ở cùng mục là «VI v1 · Bản đầu». Phiên bản có thể vào Lưu trữ (09 `:276`).
- **Hiện đang:** lõi tạo v1 không kèm tên (`n4_versions/mod.rs:86`) và không có lệnh nào sửa `label`. Tên chỉ gõ được một lần, lúc tạo. Tạo phiên bản cũng không có Hoàn tác (P-E25, Hợp đồng). A24 §6 ghi cả hai việc là «Cần chốt», chưa phiếu nào nhận.
- **Tác giả gặp gì:** sau ba lần sửa, cột có «v4 · Sửa đoạn kêt» gõ sai, một v3 bấm nhầm, và «v1». v1 chính là bản đã gửi đi thi mà chỉ hiện ngày tạo. Muốn tìm bản cũ thì phải mở từng bản ra đọc.
- **Đề xuất nhỏ nhất:** lệnh `ver_rename` và F2 ở hàng phiên bản, cho cả v1. Lưu trữ phiên bản làm sau; trước mắt phiên bản vừa tạo mà chưa gõ chữ nào thì có Hoàn tác.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S (lõi N4, một lệnh, cột Phiên bản).
- **Ai quyết:** TL.

### MD-105 · 🟠 · Ở cửa sổ 1440 px, đóng bản cũ hay So sánh thì ra trang trống, Chương đang viết khuất đi

- **Tài liệu muốn:** quay lại thì về «phiên bản và vị trí đọc của chính khung đó» (16 `:92`). A24 dòng 200: «Esc trả về vị trí con trỏ; đóng khung Phụ về hàng phiên bản».
- **Hiện đang:** cột Phiên bản đang mở thì vùng viết 1440 px không đủ cho hai khung. So sánh mở ở tab mới; «Mở ở khung Phụ» và mở một mốc thì hỏi «Không đủ chỗ để mở thêm khung» trước. Bấm «Đóng so sánh» hay «Đóng khung Phụ»: tab ở lại thành «Tab mới · Khung trống · mở một tài liệu vào đây», Chương nằm khuất ở tab bên trái. Ở 1920 px thì đúng.
- **Tác giả gặp gì:** đang viết, mở So sánh xem một chỗ, đóng lại thì chữ biến mất, chỉ còn trang trống. Người hay lo mất bài sẽ giật mình đúng lúc đang kiểm bản cũ.
- **Đề xuất nhỏ nhất:** tab mở ra chỉ để đọc bản cũ thì đóng khung là đóng luôn tab, về Chương, focus ở hàng phiên bản. «Mở ở khung Phụ» khi hẹp thì vào thẳng tab mới, như So sánh.
- **Phiếu hoặc bảng phải đổi:** P-E25, sửa được ngay ở #1262.
- **Ai quyết:** TL.

### MD-106 · 🟡 · So sánh chỉ tô cả đoạn, không chỉ ra chữ nào đổi

- **Tài liệu muốn:** so sánh bản sửa là việc tác giả đang có ở công cụ khác, Lilikan phải để tác giả «hiểu» thay đổi (LD `06:46`).
- **Hiện đang:** đổi «vàng vọt» thành «vàng úa» trong một đoạn 39 tiếng: hai bên tô nguyên đoạn, nhãn «Sửa», không dấu ở chữ. P-A76 `:69` để việc này cho giao diện; P-B82, P-E25 không nhận.
- **Tác giả gặp gì:** đoạn dài 150 tiếng đổi một chữ thì phải dò từng dòng hai bên, mỗi chỗ một lần.
- **Đề xuất nhỏ nhất:** trong đoạn «Sửa», tô đậm phần chữ khác, tính ở giao diện từ `before`, `after` sẵn có. Vẫn «một chỗ là một đoạn» như P-B82.
- **Phiếu hoặc bảng phải đổi:** gộp vào phiếu của MD-102 hoặc MD-105.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Đang viết lại dở thì bản nào được xuất, tìm và đếm chữ?** Chốt 02/12 (Q-06): bản chính tự động là bản có chữ mới nhất. Nên vừa gõ vài chữ vào v2 thì Thư viện, Tìm kiếm và bản xuất cả Truyện đọc v2 đang viết dở, không còn đọc v1 đã xong. 09 `:1253` lại ghi «Bản chính chỉ đổi khi tác giả xác nhận». **Đề xuất:** giữ Q-06, nhưng hộp «Tạo phiên bản…» có một ô đánh dấu sẵn «Giữ v1 làm bản chính tới khi tôi đổi». Người viết lại thì được bảo vệ, người chỉ lưu thêm một bản thì bỏ dấu. Sửa câu ở 09 `:1253` cho khớp.
2. **Có tạo phiên bản cho cả Truyện hay cả Quyển một lượt không?** Người viết xong nháp một rồi sửa lại từ đầu (HS `:97`) nay phải vào từng Chương bấm «Tạo phiên bản…»: 60 Chương là 60 lượt, sót Chương nào thì Chương đó chỉ còn mốc cuối phiên. **Đề xuất:** có, sau bản đầu: ở trang Truyện, «Lưu phiên bản cho cả Truyện…» đặt một tên chung, ví dụ «Nháp 1», cho phiên bản hiện có của mọi Chương rồi mở bản mới khi tác giả sửa từng Chương. Làm sau lệnh đổi tên của MD-104.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: cột Phiên bản, khôi phục, mốc (P-E25); phiên nào cũng có mốc (P-F44); mốc trong ngày (P-E95, MD-13); mục Phiên bản… ở menu tài liệu (P-F05); gói cho người dịch, biên tập (P-E35); nhánh (đợt sau).
