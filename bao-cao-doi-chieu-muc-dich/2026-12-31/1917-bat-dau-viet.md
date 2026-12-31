# Đối chiếu mục đích · Từ lúc mở app tới khi gõ được chữ đầu tiên, kể cả lần đầu dùng · 2026-12-31 19:17

- **Tạo lúc** 2026-12-31 19:17 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt hai là [30/12 18:13](../2026-12-30/1813-bat-dau-viet.md).
- **Main** 91b6ed97ceb2fea99ae902827dd27da34689c766 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Đường viết thẳng đã trơn; năm trong sáu mục cũ đã sửa hẳn. Nặng nhất lượt này: người mang gói một Truyện từ máy cũ sang được bảo tạo thêm một kho, dù kho đã có sẵn từ lúc cài. 0 🔴, 2 🟠, 1 🟡, không có câu hỏi mới cho chủ dự án.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900, cầu mẫu: lần đầu mở app (`?vault=first-run`), kho trống (`?sample=empty`), kho 25 Truyện, thư mục chỉ có gói Truyện (`?backup-found=stories_only`). Chạy lại năm tệp thử của giao diện cho mở app, Viết tiếp, nơi đang viết, Timeline ở Thư viện: đạt cả 206 ca. Phần lõi của Viết tiếp: đạt cả 25 ca `continue_writing`.

**Chưa kiểm:** app đóng gói trên Windows, hộp chọn thư mục thật, Telex/VNI thật, thời gian mở nguội, chép kho và gói giữa hai máy thật. MD-292 thử trên cầu mẫu; phần lõi (nhận ra thư mục, nhập gói từ thư mục) chỉ đọc mã.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không lập dàn ý, và người dựng thế giới trước khi viết (Hồ sơ `:90`, `:94`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Lần đầu mở app → «Tạo nháp» → gõ | 1 lần bấm, không hộp thoại nào trước đó | Không |
| Kho trống → «+ Tạo Truyện» → «Chương mới» → gõ | 2 lần bấm, không hỏi gì | Không |
| Viết dở, mở lại app → gõ | 0 lần bấm; chữ mới nối đúng cuối câu cũ | Không |
| Ctrl+N ba lần liền khi chưa gõ | Vẫn một nháp trống, không đẻ thêm | Không |
| Kho trống → «+ Tạo hồ sơ» → tên → Enter → mở lại app | 1 lần bấm, gõ tên, Enter; mở lại thấy «Wiki 1», tab Wiki mở sẵn | Không |
| Kho trống → Timeline → «+ Timeline» → gõ luôn «Lịch sử Bến Gió» → Enter | Không tạo được gì; phải bấm lại «Độc lập», bấm vào ô Tên, gõ lại | Có (MD-293) |
| Ba nháp chưa đặt tên → đưa cái thứ hai vào Truyện | 3 lần bấm khi chỉ có một Truyện | Có (MD-294) |
| Lần đầu mở app → «Đã có truyện ở máy khác?» → thư mục chỉ có gói Truyện | Được mời «Tạo kho mới»; làm theo thì lại về màn trống | Có (MD-292) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «00», «03», «09», «10», «13», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần vào thẳng đoạn đang dở để viết tiếp ngay | 00 `:9`; 03 `:70`; 13 `:32`; LD `06:45` | **Đạt** | Đi thử; các ca P-E81 |
| 2 | Tác giả gặp đúng tài liệu đang mở lỗi cần thử lại hoặc chọn tài liệu khác, để buổi viết không mất | 16 `:53`; 09 `:272`; 17 `:257` | **Đạt** | P-G40: màn lỗi có «Mở Thư viện» (`App.svelte:2247`) |
| 3 | Tác giả vừa có ý cần gõ dòng đầu trước khi đặt tên, rồi đặt tên hoặc đưa vào Truyện sau | 00 `:9`; 13 `:32`; 03 `:70` | **Đạt một phần** | Gõ ngay: đạt. Đưa vào Truyện sau: MD-294 |
| 4 | Tác giả viết tự do tạo Truyện trống cần vào viết ngay, không bị bắt lập Wiki, Timeline hay chọn phân loại | Hồ sơ `:303` (CFG-01) | **Đạt** | Hai lần bấm |
| 5 | Tác giả dựng thế giới trước cần bắt đầu bằng Wiki, Timeline khi chưa có Chương nào, và gặp lại chúng ở lần mở sau | Hồ sơ `:94`, `:209`; 09 `:233` | **Đạt một phần** | Wiki và lần mở sau: đạt. Timeline đầu tiên: MD-293 |
| 6 | Tác giả có truyện sẵn ở nơi khác cần đưa từng phần vào ngay từ Thư viện trống rồi viết tiếp | 16 `:53` («Tạo nháp và Nhập»), `:70`; LD `06:44`, `06:50` | **Sai** với gói Truyện, **Chưa tới** với tệp Word | MD-292; Word, `.md`, `.txt`: P-F66 |
| 7 | Tác giả lần đầu mở app cần viết được ngay, và biết bộ tệp của mình nằm ở đâu | 00 `:7`; 10 `:28-29` | **Đạt** | P-E78: kho có sẵn, dòng «Kho của bạn ở…» dưới khung trống |

## Phát hiện

### MD-292 · 🟠 · Mang gói một Truyện từ máy cũ sang: app bảo tạo thêm một kho, dù kho đã có sẵn

- **Tài liệu muốn:** thiếu bài để mở thì vào Thư viện «với **Tạo nháp** và **Nhập**» (16 `:53`). Tác giả «có thể chuyển từng phần» (LD `06:50`). Từ 29/12 18:17 chủ dự án đã chốt lần đầu mở app là có kho sẵn, không phải đi tạo.
- **Hiện đang:**
  - «Đã có truyện ở máy khác?» chỉ có «Mở kho…» và «Phục hồi từ bản sao lưu…» (`LibraryPage.svelte:237`). «Nhập gói…» đã có trong app (P-E28) nhưng nằm ở ⋯ góc phải.
  - Chọn thư mục chỉ có gói Truyện, bằng lối nào cũng ra hộp: «Đây là gói của từng Truyện, không đủ để phục hồi cả kho. Hãy tạo kho mới, rồi dùng Nhập gói để đưa Truyện vào.» Nút duy nhất ngoài «Hủy» là «Tạo kho mới» (`VaultQuestion.svelte:84`). Câu này theo ca 11 của P-E71, viết khi lần đầu mở app còn chưa có kho.
  - Bấm «Tạo kho mới»: app chuyển sang một kho thứ hai đặt **ngay trong thư mục chứa gói**, thường là ổ USB. Màn hiện ra giống hệt màn vừa rời, chỉ khác dòng «Kho của bạn ở E:\…». Từ Cài đặt › «Mở kho khác…» trên máy đang viết cũng ra đúng hộp này, và làm theo là rời kho đang viết.
  - Tìm ra «Nhập gói…» › «Chọn thư mục gói…» rồi chỉ lại đúng thư mục đó thì vẫn lỗi: lõi đòi `manifest.json` nằm ngay trong thư mục được chọn (`import/directory.rs:62`), còn gói nằm sâu ở `backup\<mã>\story\<mã>\<thế hệ>\package`. Câu báo là «Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.» (đọc mã, chưa chạy).
- **Tác giả gặp gì:** ở máy cũ đổi nơi lưu sang USB, bấm «Sao lưu ngay» ở dòng «Mùa gió chướng», rồi rút USB. Cài Lilikan ở laptop mới, bấm đúng câu «Đã có truyện ở máy khác?», chỉ vào USB, làm theo nút chính. Thư viện vẫn trống, và từ nay thư mục kho nằm trên chiếc USB. Thử tiếp «Nhập gói» thì đọc thấy «có thể bị hỏng»: người này tin là mất truyện, dù gói còn nguyên. Khi P-A90 xong thì gặp nhiều hơn, vì tệp `.lilikan` nằm một mình trong thư mục sẽ ra «Không thấy bản sao lưu Lilikan ở đây» mà không nhắc gì tới Nhập gói.
- **Đề xuất nhỏ nhất:**
  1. Menu «Đã có truyện ở máy khác?» thêm «Nhập gói của một Truyện…», mở đúng màn của P-E28.
  2. Đang có kho mở mà gặp thư mục chỉ có gói Truyện: câu đổi thành «Đây là gói của từng Truyện. Dùng Nhập gói để đưa vào kho đang mở.», nút chính «Nhập gói…». Chỉ giữ «Tạo kho mới» ở màn Chưa mở kho.
  3. «Chọn thư mục gói…» nhận cả thư mục nơi lưu hay thư mục kho: có một gói thì lấy bản mới nhất, có nhiều thì cho chọn theo tên Truyện. Chưa làm kịp thì ít nhất câu lỗi phải chỉ đúng thư mục cần chọn, không nói «bị hỏng».
- **Phiếu hoặc bảng phải đổi:** phần 1, 2 vào P-F88, cạnh ca 1 và 4b (cùng hộp, cùng thư mục mã). Phần 3 cần lõi, P-F88 ghi «Không sửa lõi»: hợp với P-A90, đang `san_sang`, chưa ai nhận.
- **Ai quyết:** TL.

### MD-293 · 🟠 · «Timeline mới» ở kho chưa có Truyện: gõ tên ngay thì mất chữ, và hộp tự đổi sang «Thuộc Truyện»

- **Tài liệu muốn:** người dựng thế giới bắt đầu bằng Timeline lịch sử, «có thể chưa có một chương nào» (Hồ sơ `:94`); Truyện «có thể bắt đầu bằng Wiki/Timeline khi có 0 Chapter» (09 `:233`). P-F11 ca 9: hộp có nhóm nút thì con trỏ «vào nút **đang chọn**».
- **Hiện đang:** đã thử với kho trống.
  - Bấm «+ Timeline»: «Độc lập» được chọn sẵn đúng như P-E70 sửa, nhưng con trỏ lại nằm ở nút **không** được chọn, «Thuộc Truyện».
  - Gõ «Lịch sử Bến Gió»: không chữ nào vào ô Tên. Dấu cách đầu tiên bật «Thuộc Truyện», hiện thêm ô «Truyện: Chưa chọn». Enter không làm gì, «Tạo» mờ, vì kho không có Truyện nào để chọn.
  - Đóng rồi mở lại hộp thì con trỏ vào đúng «Độc lập». Nguyên nhân khớp với điều này: hộp đổi phạm vi ngay lúc mở (`NewTimelineDialog.svelte:64`), còn phép đặt con trỏ (`modal.ts`, `focusFirst`) đọc nút đang chọn trước khi màn kịp vẽ lại.
  - Hộp tạo hồ sơ Wiki thì gõ được tên ngay.
- **Tác giả gặp gì:** việc đầu tiên của người dựng thế giới là đặt tên cho dòng lịch sử. Bấm nút, gõ tên, Enter: tên biến mất và hộp đòi chọn một Truyện chưa hề có. Người này hiểu là phải tạo Truyện trước mới được lập Timeline, đúng điều MD-04 đã sửa.
- **Đề xuất nhỏ nhất:** trong hộp này, con trỏ vào thẳng ô Tên khi phạm vi đã chọn sẵn đúng: kho chưa có Truyện. Chỗ khác thì sửa phép đặt con trỏ để chờ màn vẽ xong rồi mới tìm nút đang chọn. Thêm ca «mở lần đầu, gõ tên có dấu cách, Enter» ở `live-timelines.spec.js`: ca P-E70 hiện chỉ kiểm nút nào được chọn.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F88, cần thêm `scene-forms/` và `ui/overlay/` vào Phạm vi sửa.
- **Ai quyết:** TL.

### MD-294 · 🟡 · Đưa nháp vào Truyện: danh sách gọi bằng câu đầu, hộp lại gọi là «Chưa đặt tên»

- **Tài liệu muốn:** «bắt đầu một bản thảo mới, rồi đặt tên **hoặc** đưa vào truyện sau» (00 `:9`): đưa vào Truyện khi chưa có tên là đường đi bình thường.
- **Hiện đang:** Thư viện và «Viết tiếp» gọi nháp bằng câu đầu, ví dụ «Hạnh đốt lá thư cuối.» (`DraftList.svelte`). Bấm «Đưa vào Truyện…» ở dòng đó thì cả ba chỗ kiểm lại đều mất tên: tiêu đề «Đưa «Chưa đặt tên» vào Truyện», bước xem trước «Chưa đặt tên → …», thông báo «Đã dời «Chưa đặt tên» vào …» (`draft-moves.ts`, `draftName`). Hộp «Tạo Chương từ bản thảo…» dùng chung hàm này.
- **Tác giả gặp gì:** viết theo mạch, có tám nháp chưa đặt tên, lần lượt đưa từng cái vào Truyện. Bước xem trước sinh ra để khỏi nhầm lại không cho biết đang dời nháp nào, và sau tám lượt thì tám thông báo giống hệt nhau. Dời nhầm thì hôm nay chưa có lối dời ra (MD-18, P-F08).
- **Đề xuất nhỏ nhất:** `draftName` lấy câu đầu khi chưa có tên, bằng `draftStandIn` mà danh sách đang dùng. Cùng họ với MD-152 ở Lưu trữ.
- **Phiếu hoặc bảng phải đổi:** P-F08, nơi đang làm việc dời nhiều bản thảo.
- **Ai quyết:** TL.

## Ghi chú cho TL, không tính là phát hiện

- P-F66, lối đưa tệp Word vào từ Thư viện trống, còn chờ P-G67 và P-G35; cả hai đang `san_sang`, chưa ai nhận. Đây là mong muốn duy nhất của việc này chưa có gì trong app, và P-C30 cần nó.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

- **MD-01** 🔴: đã sửa (P-E75). Màn Chưa mở kho và Cài đặt nay nói bản đang viết nằm trên máy, thư mục kho là «nơi đặt bộ tệp mang đi được».
- **MD-02** 🔴, **MD-03** 🟠: vẫn đạt (P-E71, P-E78). Thử giữa hai máy Windows thật còn ở P-C30.
- **MD-04** 🟡: «Độc lập» vẫn chọn sẵn, nhưng gõ tên ngay thì bị đổi lại: MD-293.
- **MD-185** 🔴: đã sửa (P-G40). Mốc cũ hỏng thì mở bản mới nhất ở đầu bài; bản đang viết hỏng thì có «Mở Thư viện».
- **MD-186** 🟠: đã sửa (P-E73). Có một hồ sơ thì Thư viện ghi «Chưa có Truyện nào.», tab ghi «Wiki 1» và mở sẵn.

Cập nhật ở sổ: MD-289 ghi `TL nhận` theo P-F88 hàng 20 trên `main`.
