# Đối chiếu mục đích · Từ lúc mở app tới khi gõ được chữ đầu tiên, kể cả lần đầu dùng · 2026-12-29 17:34

- **Tạo lúc** 2026-12-29 17:34 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 98c421a134ca0fb4bbcd2d702ce7580dc5fd1097 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Khi kho đã mở, viết được ngay sau một lần bấm; chỗ lệch nặng nhất là bước chọn kho trước đó: app nói thư mục kho giữ Truyện, nhưng thư mục đó trống, và mở lại nó ở máy khác thì ra Thư viện rỗng. 2 🔴, 1 🟠, 1 🟡, 3 câu hỏi.

**Cách kiểm.** Màn chạy thật trên Chromium 1440x900 với dữ liệu mẫu (`?sample=empty`, `?sample=error`). Màn Chưa mở kho chạy với cầu Tauri giả. Phần kho chạy trên lõi và adapter thật (Linux) bằng một ca thử tạm ngoài repo, đã xóa. **Chưa kiểm:** app đóng gói trên Windows, hộp chọn thư mục thật của Windows, Telex/VNI thật, thời gian mở nguội.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, không lập dàn ý (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`), và người dựng thế giới trước khi viết (cùng tệp, dòng 94).

| Đường đi, tính từ lúc kho đã mở | Số bước tới chữ hoặc mục đầu tiên | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Kho trống → «Tạo nháp» → gõ | 1 lần bấm; con trỏ đã ở vùng viết | Không |
| Kho trống → «Truyện mới» → «Chương mới» → gõ | 2 lần bấm; không hỏi tên, bộ công cụ, Wiki hay Timeline | Không |
| Viết dở, tải lại trang không kèm địa chỉ → gõ | 0 lần bấm; chữ mới nối đúng cuối câu cũ | Không |
| Dựng thế giới → tab Timeline → «+ Timeline» → «Độc lập» → tên → «Tạo» | 5 bước | Hộp mặc định «Thuộc Truyện» khi chưa có Truyện (MD-04) |
| Dựng thế giới → «Truyện mới» → «Timeline» → «Cảnh dự kiến» | 3 lần bấm tới lệnh tạo cảnh, 0 Chương (trình duyệt chỉ có màn Timeline mẫu) | Không |

Lần đầu dùng còn phải qua bước chọn kho trước các đường trên (MD-01 đến MD-03).

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và app.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần vào thẳng bản thảo và đoạn đang dở để viết tiếp ngay | `Lilikan-00:9`, `Lilikan-03:70`, `Lilikan-16:53`; Lilikan-doc `nghien-cuu/Lilikan-06:45` | **Đạt** khi mở được kho; **Sai** khi thư mục kho vắng mặt (Câu hỏi 1) | Đi thử; ca `a_library_draft_is_created_reused_and_resumed` ở `src-tauri/src/tests/drafts.rs`. Thẻ Viết tiếp ở Thư viện và câu báo khi mất bản: P-E26 |
| 2 | Tác giả vừa có ý, cần gõ được dòng đầu rồi đặt tên, xếp vào Truyện sau | `Lilikan-00:9`, `Lilikan-03:70`, `Lilikan-Ho-so…:209` | **Đạt** | «Tạo nháp» một lần bấm; tên mờ lấy từ dòng đầu; Thư viện có dòng nháp kèm «Đưa vào Truyện…» |
| 3 | Tác giả viết tự do cần tạo Truyện trống và vào soạn thảo để viết, không bị bắt lập Timeline, Wiki hay chọn phân loại | `Lilikan-Ho-so…:303` (CFG-01), `:83` | **Đạt** | Hai lần bấm. Bộ công cụ mặc định Kết hợp theo A1.2 #88 |
| 4 | Tác giả dựng thế giới trước cần bắt đầu bằng Wiki, Timeline khi chưa có Chương | `Lilikan-Ho-so…:94`, `Lilikan-09:233`, `Lilikan-16:70` | **Đạt một phần** | Timeline được, hơi vòng (MD-04). Tạo hồ sơ Wiki: **Chưa tới**, P-E05 |
| 5 | Tác giả có truyện ở Word, Google Docs cần đưa một phần vào rồi viết tiếp ngay | Lilikan-doc `nghien-cuu/Lilikan-06:44`; `Lilikan-16:53` (lối «Nhập») | **Chưa tới** | Dán được ngay sau «Tạo nháp». Nhập gói: P-E28. Nhập .docx, .md, .txt: BS-07 ở PR #521, chờ chủ dự án chốt phạm vi bản đầu |
| 6 | Tác giả lần đầu mở app cần hiểu ngay chỗ bắt đầu và truyện của mình nằm ở đâu, để viết mà không lo mất | `Lilikan-00:5`, `Lilikan-10:28-29`, đặc tả 02/12 `:99` | **Sai** | MD-01, MD-02, MD-03. Màn kho trống sau đó thì rõ |

«Đặc tả 02/12» là `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md`.

## Phát hiện

### MD-01 · 🔴 · App nói thư mục kho giữ Truyện, nhưng thư mục đó trống

- **Tài liệu muốn:** bản làm việc «đi kèm ứng dụng», còn «thư mục kho là bộ tệp người dùng chọn chỗ, đọc được, mang đi được» (đặc tả 02/12 `:99`); bộ tệp là bản sao lưu tự động «tại nơi người dùng chọn» (`Lilikan-10:29`).
- **Hiện đang:**
  - Màn Chưa mở kho ghi «Kho là thư mục giữ các Truyện, Wiki và bản sao lưu của bạn» (`app/src/lib/i18n/vi.json:49`). Cài đặt › Dữ liệu ghi «Nơi giữ Truyện, bản thảo và hồ sơ Wiki» (`vi.json:836`). Thiết kế cũng ghi vậy (`A19:153`, `B4:26`).
  - Truyện thật ra nằm ở vùng dữ liệu ứng dụng (`src-tauri/src/main.rs:307`). Nơi sao lưu là thiết lập khác, mặc định rỗng (`docs/phat-trien/sqlite/danh_muc_ma.toml:284`), và rỗng thì không tự sao lưu (P-B61, Bất biến 5).
  - Chạy thử: chọn thư mục kho, tạo Truyện, viết một Chương, lưu. Thư mục kho có **0 tệp**.
- **Tác giả gặp gì:** chọn `D:\Viết\Kho Lilikan` vì muốn truyện nằm ở ổ D, rồi cài lại Windows hoặc chép thư mục đó sang máy mới. Truyện nằm ở ổ C nên mất, nếu chưa từng chọn nơi sao lưu. Câu «Nên khác ổ với kho» ở mục nơi lưu (`vi.json:733`) còn khiến người này chọn sao lưu sang ổ C, đúng ổ đang giữ bản thật. Dòng nhắc «Chưa có bản sao lưu.» ở Thư viện có giúp, nhưng không nói thư mục đã chọn đang trống.
- **Đề xuất nhỏ nhất:** sửa ba câu cho đúng, ví dụ: «Lilikan giữ bản đang viết trên máy này. Thư mục kho là nơi đặt bộ tệp mang đi được; chưa chọn nơi sao lưu thì thư mục còn trống.» Câu ở nơi lưu đổi thành khác ổ với bản đang viết, kèm tên ổ. Sửa tận gốc: Câu hỏi 2.
- **Phiếu hoặc bảng phải đổi:** A19 mục 4, B4 (khối Kho, Nơi lưu gói); phiếu mới cỡ S cho `vi.json`. Liên quan mục 1 lượt 29/12 15:30 ở PR #409: P-C29 cũng coi «thư mục kho còn nguyên» là truyện còn nguyên.
- **Ai quyết:** TL sửa chữ; chủ dự án với Câu hỏi 2.

### MD-02 · 🔴 · «Mở kho…» vào thư mục kho có sẵn ở máy khác ra Thư viện rỗng, không báo gì

- **Tài liệu muốn:** bộ tệp «có thể nhập vào thư viện trống để tạo SQLite mới» (`Lilikan-10:29`). Mở kho khác thì xem trước số Truyện, rồi mở chỉ đọc hoặc thêm thành Thư viện mới (đặc tả 02/12 `:105`, `F7:175-179`). Có ca thử «cài lại, đổi máy» (`Lilikan-13:76`).
- **Hiện đang:**
  - «Tạo kho mới…» và «Mở kho…» gọi cùng một hàm (`app/src/app/VaultGate.svelte:149`, `:172`; `App.svelte:1048`). Màn này mời «Chọn thư mục kho có sẵn».
  - Thư mục chưa có trong sổ của máy thì adapter luôn dựng kho mới trống, không đọc xem trong đó có bộ tệp hay không (`src-tauri/src/vault.rs:182-196`).
  - Chạy thử: máy A có 1 Truyện, sao lưu vào chính thư mục kho (16 tệp). Máy B với vùng dữ liệu trống mở đúng thư mục đó: `opened`, **0 Truyện**, không lỗi, không cảnh báo. Thư mục chỉ có một tệp .docx cũng mở thành kho như vậy.
- **Tác giả gặp gì:** thay máy, chép thư mục kho sang, bấm nút chính «Mở kho…», thấy «Chưa có gì trong Thư viện. Viết câu đầu tiên đi.» và tin là mất hết truyện. Bản sao lưu vẫn còn nguyên, nhưng lối «Phục hồi toàn Thư viện…» nằm trong Cài đặt › Dữ liệu và không được nhắc ở màn này.
- **Đề xuất nhỏ nhất:** khi thư mục chưa có trong sổ mà có bộ tệp Lilikan thì không dựng kho trống; hiện «Thư mục này có bản sao lưu Lilikan» với «Phục hồi từ bản này…» và «Chọn thư mục khác…». Thêm liên kết «Phục hồi từ bản sao lưu…» ở màn Chưa mở kho. «Mở kho…» vào thư mục không có gì của Lilikan thì hỏi «Tạo kho mới ở đây?».
- **Phiếu hoặc bảng phải đổi:** A19 hình 4a; phiếu mới (adapter và `VaultGate`). KHO-05 (`Lilikan-09:192`) chưa thấy phiếu nào nhận. Nên thêm vào ca «đổi máy» của P-C30.
- **Ai quyết:** TL.

### MD-03 · 🟠 · Lần đầu mở app, hộp chọn thư mục của Windows hiện trước mọi lời giải thích

- **Tài liệu muốn:** «Mở Lilikan là có thể viết ngay» (`Lilikan-00:5`). Chưa có Doc thì «mở Thư viện với Tạo nháp và Nhập» (`Lilikan-16:53`). A19 xếp «lần đầu dùng» vào hình 4a, tức màn có lời giải thích kho là gì (`A19:156`).
- **Hiện đang:** app gọi `vault_open` không kèm thư mục ngay khi khởi động (`App.svelte:1095`); sổ kho trống thì adapter mở hộp chọn (`vault.rs:166-173`), không đặt tiêu đề (`main.rs:309-314`). Màn 4a chỉ hiện **sau khi** tác giả bấm Hủy. Ở 4a, nút chính nhận tiêu điểm là «Mở kho…», trong khi người mới cần «Tạo kho mới…».
- **Tác giả gặp gì:** người mới cài xong mở app để gõ thử một câu, thấy ngay hộp «chọn thư mục» mà không biết chọn để làm gì. Họ chọn đại Tài liệu hoặc Màn hình nền, và nơi đó thành kho không hỏi lại. Con số «một lần bấm» ở nghiệm thu P-B59 chưa tính đoạn này.
- **Đề xuất nhỏ nhất:** sổ kho trống thì vào thẳng 4a, không mở hộp chọn; ở lần đầu, «Tạo kho mới…» là nút chính. Bỏ hẳn bước này: Câu hỏi 3.
- **Phiếu hoặc bảng phải đổi:** hợp đồng giao tiếp `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md:42` (chưa tách ca sổ trống); A19 hình 4a; cùng phiếu với MD-02.
- **Ai quyết:** TL.

### MD-04 · 🟡 · Tạo Timeline đầu tiên khi chưa có Truyện: hộp chọn sẵn lựa chọn không dùng được

- **Tài liệu muốn:** người dựng thế giới trước bắt đầu bằng Timeline lịch sử, «có thể chưa có một chương nào» (`Lilikan-Ho-so…:94`).
- **Hiện đang:** `NewTimelineDialog.svelte:53` và `:63` luôn đặt «Thuộc Truyện». Trên kho trống, ô Truyện ghi «Chưa chọn», không có Truyện nào, nút «Tạo» mờ cho tới khi tác giả tự đổi sang «Độc lập».
- **Tác giả gặp gì:** gõ tên «Lịch sử Bến Gió» rồi thấy «Tạo» vẫn mờ, dễ hiểu là phải tạo Truyện trước.
- **Đề xuất nhỏ nhất:** kho chưa có Truyện thì chọn sẵn «Độc lập».
- **Phiếu hoặc bảng phải đổi:** gộp vào P-E59 hoặc phiếu dọn lỗi kế tiếp.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Ổ chứa kho chưa cắm thì có cho viết tiếp luôn không?** Chốt 07/12 (hợp đồng giao tiếp `:42`, nhắc lại ở P-B22) là hiện hộp chọn khi thư mục kho không còn. Nay chốt này gây hại rõ: kho ở ổ E: chưa cắm, app hiện hộp chọn thư mục, bấm Hủy thì ra «Chưa mở kho nào», không nhắc kho cũ, không có lối viết tiếp, dù bản đang viết còn nguyên trên máy (ca `startup_shows_the_picker_when_the_recent_vault_folder_is_gone`; `App.svelte:1112` ẩn dòng «Kho lần trước» khi thư mục mất). Đặc tả 02/12 `:104` và `F7:167-171` nói ca này «vẫn viết được». **Đề xuất:** có. Khởi động mở bản làm việc và hiện màn 4c đã dựng, với «Để sau, vẫn viết».
2. **Thư mục kho có nên là nơi sao lưu mặc định không?** Chốt 18/12 tách nơi sao lưu thành thiết lập riêng, rỗng tới khi tác giả chọn. **Đề xuất:** có. Chọn thư mục kho xong thì dùng luôn làm nơi sao lưu đầu tiên và vẫn khuyên thêm nơi khác ổ. Khi đó câu «thư mục giữ Truyện và bản sao lưu» thành đúng sau lần sao lưu đầu, và MD-01 hết từ gốc.
3. **Lần đầu mở app có cần hỏi chỗ đặt kho không?** **Đề xuất:** không hỏi. Tạo sẵn kho ở một thư mục mặc định trên ổ cục bộ, vào thẳng «Viết câu đầu tiên đi.», cho đổi chỗ ở Cài đặt sau. Cần có «Chuyển kho…» (BS-23 ở PR #521) và tránh thư mục Tài liệu đang đồng bộ OneDrive (MHT-09).

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi khác nhận nên không ghi lại: thẻ Viết tiếp ở Thư viện (P-E26), nhập tệp văn bản (BS-07), chuyển kho (BS-23), thiếu nút Nhập và menu ⋯ ở Thư viện (HD-05), tạo hồ sơ Wiki (P-E05).
