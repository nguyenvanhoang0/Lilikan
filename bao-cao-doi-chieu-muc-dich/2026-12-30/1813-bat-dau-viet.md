# Đối chiếu mục đích · Từ lúc mở app tới khi gõ được chữ đầu tiên, kể cả lần đầu dùng · 2026-12-30 18:13

- **Tạo lúc** 2026-12-30 18:13 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [29/12 17:34](../2026-12-29/1734-bat-dau-viet.md).
- **Main** e7e763ec033c7c0e7b8be16718a40b8242bc081b · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Ba trong bốn mục cũ đã sửa trong app. Chỗ lệch nặng nhất lượt này: một mốc cũ của một Chương bị hỏng là khởi động dừng ở màn lỗi, không vào được Thư viện hay Truyện nào khác. 1 🔴, 1 🟠, không có câu hỏi mới cho chủ dự án.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900, cầu mẫu: kho rỗng (`?sample=empty`), kho 25 Truyện, và lỗi đọc điểm Viết tiếp đặt bằng móc thử của cầu mẫu. Chạy 34 ca P-E71, P-E76 của `vault-gate.spec.js`: đạt cả 34. Phần lõi: đọc mã và chạy lại ca `damaged_history_is_not_purged` có sẵn: đạt.

**Chưa kiểm:** app đóng gói trên Windows, hộp chọn thư mục thật, Telex/VNI thật, thời gian mở nguội, chép kho giữa hai máy thật. Kho hỏng thật chưa thử trong cửa sổ Tauri; hai nửa (lõi trả lỗi, màn nhận lỗi) đã thử riêng.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không lập dàn ý, và người dựng thế giới trước khi viết (Hồ sơ `:90`, `:94`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Kho rỗng → «Tạo nháp» → gõ | 1 lần bấm, con trỏ sẵn trong bài | Không |
| Kho rỗng → «Truyện mới» → «Chương mới» → gõ | 2 lần bấm, không hỏi gì | Không |
| Viết dở, mở lại app → gõ | 0 lần bấm; chữ mới nối đúng cuối câu cũ | Không |
| Kho rỗng → tab Wiki → «+ Tạo hồ sơ» → tên → Enter | 1 lần bấm, gõ tên, Enter | Không |
| Kho rỗng → Timeline → «+ Timeline» → tên → «Tạo» | 3 lần bấm; «Độc lập» chọn sẵn (lượt trước 5 bước) | Không |
| Đã có Timeline, chưa viết chữ nào → mở lại app | Thấy «Chưa có gì trong Thư viện.» | Có (MD-186) |
| Mở app khi điểm Viết tiếp đọc lỗi | Chỉ có nút «Đọc lại», bấm mấy lần cũng vậy | Có (MD-185) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «00», «03», «09», «10», «13», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần vào thẳng đoạn đang dở để viết tiếp ngay | 00 `:9`; 03 `:70`; 13 `:32`; LD `06:45` | **Đạt**, kể cả khi thư mục kho vắng (thêm một lần bấm) | Đi thử; các ca P-E76. Dòng đang viết nằm sát mép dưới: MD-10, P-E81 |
| 2 | Tác giả gặp đúng tài liệu đang mở lỗi cần thử lại hoặc chọn tài liệu khác, để buổi viết không mất | 16 `:53`; 09 `:272` | **Sai** | MD-185 |
| 3 | Tác giả vừa có ý cần gõ được dòng đầu trước khi đặt tên, chọn Truyện hay Quyển | 00 `:9`; 13 `:32`; Hồ sơ `:209` | **Đạt** | «Tạo nháp», một lần bấm |
| 4 | Tác giả viết tự do tạo Truyện trống cần vào viết ngay, không bị bắt lập Wiki, Timeline hay chọn phân loại | Hồ sơ `:303` (CFG-01) | **Đạt** | Hai lần bấm. Nút «Bộ công cụ cho Truyện mới» còn ở màn đầu: MD-143, P-E57 |
| 5 | Tác giả dựng thế giới trước cần bắt đầu bằng Wiki, Timeline khi chưa có Chương nào, và gặp lại chúng ở lần mở sau | Hồ sơ `:94`, `:209`; 09 `:233`; 16 `:70` | **Đạt một phần** | Bắt đầu: đạt. Mở lại: MD-186 |
| 6 | Tác giả có truyện ở Word cần đưa một phần vào rồi viết tiếp ngay | LD `06:44`; 16 `:53` (lối «Nhập») | **Chưa tới** | P-F66 (Word, `.md`, `.txt`), P-E28 (gói) |
| 7 | Tác giả lần đầu mở app cần viết được ngay, và biết truyện của mình nằm ở đâu | 00 `:7`; 10 `:28-29` | **Chưa tới** | Không còn hộp chọn bật ra trước (MD-03). Tự tạo kho: P-E78. Câu nói đúng chỗ giữ truyện: P-E75 |

## Phát hiện

### MD-185 · 🔴 · Một mốc cũ của một Chương bị hỏng thì không mở được app để viết bất cứ gì

- **Tài liệu muốn:** «Nếu Doc đã chọn tạm mở lỗi, giữ lịch sử mở và cho thử lại **hoặc chọn Doc khác**» (16 `:53`). Vị trí cũ không còn dùng được mà bài còn đúng thì giữ bài, dùng neo gần nhất rồi tới đầu Doc (09 `:272`). 17 `:257` nói khác: đọc điểm lỗi, mọi mã, thì chỉ hiện lỗi kèm nút đọc lại. Hai tài liệu trái nhau, app theo 17.
- **Hiện đang:**
  - Khởi động đọc điểm Viết tiếp lỗi thì ra màn `resume_failed` (`app/src/app/App.svelte:1657-1668`): một câu lỗi, một nút «Đọc lại». Không có thanh điều hướng, Cài đặt, «Mở kho khác…»; Ctrl+N và Ctrl+Shift+F không chạy. Đi thử với `db.integrity`: bấm «Đọc lại» bao nhiêu lần vẫn đứng đó. Câu hiện ra không nói Chương nào: «Dữ liệu trong kho có chỗ không khớp. Lilikan đã ghi lại để kiểm tra.»
  - Lõi trả đúng lỗi này không chỉ khi bài đang viết hỏng. Đoạn chứa con trỏ đã bị xóa thì lõi đọc **mốc cũ** để tìm đoạn hàng xóm (`n3_editor/resume.rs:416-456`); mốc đó hỏng là cả lượt đọc lỗi, dù bài hiện tại còn nguyên. Ca có sẵn `damaged_history_is_not_purged` (`n4_versions/tests/continue_writing.rs:508`) đang khóa đúng hành vi này.
  - Cũng lỗi ấy, khi đã ở Thư viện thì chỉ thẻ Viết tiếp báo lỗi, phần còn lại vẫn dùng được (`LiveResumeCard.svelte`).
- **Tác giả gặp gì:** ổ đĩa có một chỗ hỏng, trúng một mốc cũ của Chương 12. Tối mở app để viết: màn gần như trống với một câu lỗi. Hai mươi Truyện khác và cả Chương 12 bản mới nhất vẫn tốt nhưng không có đường nào vào, cũng không tới được Cài đặt để sao lưu phần còn tốt. Người này tin là mất hết. Trường hợp hiếm, nhưng khi gặp thì app không dùng được nữa.
- **Đề xuất nhỏ nhất:** (1) màn lỗi này thêm «Mở Thư viện», dùng đúng đường `point = null` đang có; giữ «Đọc lại» là nút chính. (2) Ở lõi, mốc cũ chỉ dùng để dò hàng xóm mà đọc hỏng thì coi như không tìm được đoạn, mở ở đầu Doc như ca `DocumentStart`; bài đang viết hỏng thì vẫn báo lỗi như nay.
- **Phiếu hoặc bảng phải đổi:** phần (1) thêm một hàng vào P-F28, cạnh hàng 6 về màn kho hỏng. Phần (2) thêm vào P-G11, cạnh ca 6c: ca đó nói «đọc một Chương thì báo hỏng» nhưng chỉ dẫn tới phục hồi cả kho, và chưa tính trường hợp lỗi ngay lúc khởi động. Sửa câu ở 17 `:257` cho khớp 16 `:53`.
- **Ai quyết:** TL.

### MD-186 · 🟠 · Đã có hồ sơ, ý tưởng hay Timeline mà Thư viện vẫn ghi «Chưa có gì trong Thư viện»

- **Tài liệu muốn:** người dựng thế giới bắt đầu bằng Wiki, Timeline lịch sử, «có thể chưa có một chương nào» (Hồ sơ `:94`). Thư viện là nơi có Wiki, Ý tưởng, Timeline độc lập (16 `:71`).
- **Hiện đang:** Thư viện coi là trống khi không có Truyện và bản thảo, không xét ba loại kia (`LibraryPage.svelte:118-122`). Đi thử:
  - Tạo ba hồ sơ rồi mở lại app: tiêu đề lớn «Chưa có gì trong Thư viện. Viết câu đầu tiên đi.», ngay dưới là «3 hồ sơ».
  - Chỉ tạo Timeline «Lịch sử Bến Gió» rồi mở lại app: tab Wiki mở sẵn, nên cả màn chỉ có «Chưa có gì trong Thư viện.» và «Chưa có hồ sơ nào.». Timeline còn đó nhưng nằm ở tab thứ tư, và nhãn tab không có số. Ý tưởng độc lập đi cùng đường.
- **Tác giả gặp gì:** dành cả buổi chiều lập dòng lịch sử cho thế giới của mình, hôm sau mở app và đọc thấy hai lần chữ «chưa có». Phản ứng đầu tiên là chưa lưu được gì. Người viết theo mạch ghi vài ý trước khi viết cũng gặp y vậy.
- **Đề xuất nhỏ nhất:** chỉ hiện câu này khi cả ba loại kia cũng trống; có rồi thì dùng câu «Chưa có Truyện nào.» với cùng các nút. Nhãn tab kèm số như bảng B1 vẽ («Wiki 6», «Ý tưởng 4», «Timeline 8»), và kho chưa có bản thảo thì mở sẵn tab đầu tiên có nội dung.
- **Phiếu hoặc bảng phải đổi:** Phần 3 của P-E73, nơi đang sửa `LibraryGroups.svelte` và ghi «Kho trống giữ như P-B59». P-E78 cũng dùng nghĩa «kho trống» cho dòng «Đã có truyện ở máy khác?»: nên theo cùng một điều kiện.
- **Ai quyết:** TL.

## Ghi chú cho TL, không tính là phát hiện

- P-C30 có ca «viết lần đầu» nhưng dòng «Cần có trước» không có P-E78. P-E78 cần P-E75, và còn chờ P-A93 (P-A93 lại chờ P-E90) chỉ vì liên kết «Đổi chỗ…». Theo thứ tự này, người thử bản beta có thể vẫn gặp màn Chưa mở kho, trái chốt 29/12 18:17. Đề xuất: thêm P-E78 vào P-C30, và cho P-E78 làm trước P-A93 với liên kết «Đổi chỗ…» để sau.

## Câu hỏi cho chủ dự án

Không có câu mới. Ba câu của lượt trước đã trả lời 29/12 18:17: thư mục kho vắng vẫn viết được (P-E76, đã có trong app); thư mục kho là nơi sao lưu đầu tiên (P-E75, chưa làm); lần đầu không hỏi chỗ đặt kho (P-E78, chưa làm).

## Mục cũ của việc này

- **MD-01** 🔴: còn. Câu «Kho là thư mục giữ các Truyện, Wiki và bản sao lưu của bạn» vẫn ở `vi.json` (`shell.vault.empty_description`). P-E75 đã nhận đủ, đang `san_sang`.
- **MD-02** 🔴: đã sửa (P-E71). Thư mục có bản sao lưu thì hỏi «Phục hồi từ bản này…», thư mục lạ thì hỏi trước khi tạo kho. Thử giữa hai máy Windows thật còn ở P-C30.
- **MD-03** 🟠: đã sửa (P-E71). Khởi động không tự bật hộp chọn; lần đầu «Tạo kho mới…» là nút chính.
- **MD-04** 🟡: đã sửa (P-E70). Kho chưa có Truyện thì hộp «Timeline mới» chọn sẵn «Độc lập».

Cập nhật ở sổ: MD-179 đến MD-184 ghi `TL nhận` theo bình luận của TL ở PR #1200 (30/12, 17:39).
