# Đối chiếu mục đích · Không mất chữ: tự lưu, sự cố, sao lưu, phục hồi · 2026-12-29 19:18

- **Tạo lúc** 2026-12-29 19:18 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 70fc766c147ec8b7784c1c17a392c200b005fe70 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Lúc bình thường chữ được giữ tốt; chỗ lệch nặng nhất là khi có lỗi: lỗi lưu thoáng qua cũng làm tự lưu dừng hẳn, và sao lưu của Truyện hỏng mà thanh trạng thái không báo. 2 🔴, 2 🟠, 1 🟡, 2 câu hỏi.

**Cách kiểm.** Giao diện chạy thật trên Chromium 1440x900 với cầu mẫu, giả lỗi ở lệnh lưu. Sao lưu và lịch sử chạy trên lõi và adapter thật (Linux) bằng hai ca thử tạm ngoài repo. **Chưa kiểm:** app đóng gói trên Windows, tắt nguồn thật, đầy ổ thật, rút ổ USB thật, kho lớn. Phục hồi sang máy khác chỉ đọc phiếu, vì bốn phiếu của việc đó chưa làm.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`) đi trên màn. Người dựng thế giới trước (cùng tệp, `:94`) chỉ xem qua mã: lúc nào Timeline, Wiki được sao lưu.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Gõ liền 14 giây không nghỉ | Tự lưu 1 lần trong lúc gõ | Không |
| Gõ xong đóng cửa sổ ngay, mở lại | Đủ tới chữ cuối | Không |
| Kho bận hoặc ổ đầy trong vài giây rồi hết, viết tiếp hơn 30 giây | 0 lần lưu mới, tới khi tự bấm «Thử lại» | Có: câu báo nói chữ «vẫn được giữ lại» (MD-11) |
| Lưu lỗi → ⋯ → «Sao chép văn bản thuần» | Không chép gì, không báo gì | Có (MD-14) |
| Xóa một cảnh, viết tiếp 130 nhịp, Ctrl+Z tới hết | Cảnh không trở lại | Có: không còn lối nào khác (MD-13) |
| Rời trang viết khi nơi sao lưu đã mất | Lượt sao lưu lỗi, thanh trạng thái không đổi | Không biết là có lỗi (MD-12) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và app.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang gõ mà app hoặc máy tắt đột ngột cần mở lại đúng bản đã lưu, để chỉ mất vài câu cuối | `Lilikan-03:30`, `Lilikan-09:188`, Thiết kế 17 `:247-248` | **Đạt** ở phần đã kiểm | Lưu sau 1,5 giây ngừng gõ, nhiều nhất 10 giây khi gõ liền; kho ghi `synchronous=FULL`. Chưa thử tắt nguồn |
| 2 | Tác giả gặp lỗi lưu cần thấy rõ, giữ được chữ và có lối thử lại, để không mất phần đang viết | `Lilikan-03:78`, 17 `:247`, `:254` | **Đạt một phần** | Có câu đỏ và «Thử lại», không cho rời trang khi chưa lưu. MD-11, MD-14. Trang Ý tưởng: **Chưa tới**, P-E60 |
| 3 | Tác giả lỡ xóa hoặc sửa hỏng cần lấy lại một đoạn hay bản trước đó, để dám sửa mạnh tay | Lilikan-doc `nghien-cuu/Lilikan-01:103`, `:163`; `Lilikan-09:405`, `:453` | **Đạt một phần** | Bản cuối các phiên trước: **Chưa tới**, P-E25. Trong phiên đang viết: MD-13 |
| 4 | Tác giả không nhớ việc sao lưu cần app tự làm cuối phiên và làm bù lần mở sau, kể cả nháp rời và dữ liệu Thư viện, để hỏng ổ vẫn còn truyện | `Lilikan-10:50-51`, 17 `:632` | **Đạt một phần** | Truyện, bản thảo độc lập: có. Cả Thư viện, Ý tưởng: **Chưa tới**, P-A92. Nơi lưu mặc định: P-E75. Ngồi mãi ở trang viết: Câu hỏi 1 |
| 5 | Tác giả cần biết sao lưu đã phủ tới đâu và khi nào hỏng, để kịp sửa trước khi cần tới | `Lilikan-10:46`, `:53` | **Sai** ở thanh trạng thái; đạt ở Cài đặt | MD-12 |
| 6 | Tác giả đổi máy hoặc hỏng ổ cần dựng lại cả Thư viện từ bản sao lưu, để viết tiếp | `Lilikan-03:37`, `:81`, `Lilikan-10:29`, 17 `:652` | **Chưa tới** | P-A92, P-E71, P-E75, P-E76, nghiệm thu ở P-C30 |
| 7 | Tác giả cần bộ tệp sao lưu đọc được bằng công cụ thường, để truyện không kẹt trong app | `Lilikan-10:29`, `:62`, 17 `:614` | **Đạt một phần** | Tệp là JSON chữ thường, nhưng khó tìm và khó đọc: MD-15 |

## Phát hiện

### MD-11 · 🔴 · Lỗi lưu thoáng qua cũng làm tự lưu dừng hẳn; chữ viết sau đó chỉ nằm trong bộ nhớ

- **Tài liệu muốn:** khi lỗi, «giữ phần đang sửa để thử lại» (17 `:247`); «Tự lưu cục bộ, thể hiện đang ghi, đã lưu và lỗi ghi» (`Lilikan-03:30`).
- **Hiện đang:**
  - Hết 3 lần gửi lại thì vòng lưu đặt cờ lỗi. Từ đó mỗi lần gõ, `change()` thoát sớm và không hẹn lượt lưu nào (`app/src/lib/workspace/autosave.ts:142`, nhánh `#failed !== null`). Chỉ «Thử lại» gỡ được cờ này.
  - Chạy thử: cho 4 lượt lưu trả `db.disk_full` (và một lần khác với `db.busy`), rồi hết lỗi. Viết thêm 8 câu trong hơn 30 giây: **0 lượt lưu mới**.
  - Thanh trạng thái ghi «Phần bạn đang viết vẫn được giữ lại trên màn hình», không nói app đã thôi tự lưu. Câu nêu nguyên nhân nằm ở đầu bài nên cuộn mất khi viết tiếp.
  - `loi.toml:26` viết «bản làm việc giữ ở bộ đệm cứu», nhưng chưa có mã nào ghi vào `local_rescue_buffers`.
- **Tác giả gặp gì:** Windows cập nhật làm ổ C đầy lúc 21:00, vài phút sau tự dọn và có chỗ lại. Tác giả thấy dòng đỏ, đọc «vẫn được giữ lại» nên yên tâm viết tới 22:30. Mất điện: mất một tiếng rưỡi chữ, dù ổ đã có chỗ lại từ 21:05.
- **Đề xuất nhỏ nhất:** lỗi có `retry = true` thì tự thử lại thưa dần, ví dụ 5, 15, 30 rồi mỗi 60 giây, cùng `op_id`; lưu được thì câu lỗi tự hết. Lỗi `retry = false` vẫn dừng như nay, nên lý do của B05-Q8 («tránh vòng gửi lại vô hạn khi lõi lỗi thật») còn nguyên. Câu báo đổi thành «Chưa lưu được từ 21:00. Lilikan đang thử lại.»
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S (`autosave.ts`, một tham số ở `[luu]`, chữ của thanh); quyết định B05-Q8 ở `docs/phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md:81`.
- **Ai quyết:** TL.

### MD-12 · 🔴 · Sao lưu của Truyện hỏng mà thanh trạng thái không báo; giờ «Sao lưu» là giờ của gói khác

- **Tài liệu muốn:** «lỗi sao lưu luôn hiện dù tắt» (`docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md:79`). «Hiện Chờ sao lưu, Đang sao lưu hoặc Sao lưu lỗi khi phù hợp» (`Lilikan-10:53`).
- **Hiện đang:**
  - Thanh chỉ hỏi phạm vi Toàn Thư viện (`app/src/app/App.svelte:966`). Lượt tự động lại chỉ tạo gói từng Truyện và từng bản thảo độc lập. Lỗi của gói Truyện không tính vào Toàn Thư viện (`shown_on` ở `src-tauri/src/backup/automatic.rs`).
  - Chạy trên lõi thật: nơi lưu mất, rời trang viết → Truyện `failed`, Toàn Thư viện `pending`. Thanh không hiện gì. Ca có sẵn `an_automatic_failure_stays_on_the_card_until_the_scope_succeeds` cũng cho đúng hai giá trị này.
  - Giờ cũng sai nghĩa: sao lưu tay cả Thư viện, viết tiếp, app tự sao lưu Truyện xong; thanh vẫn giữ giờ của gói bấm tay. Chưa từng bấm tay thì mục «Lần sao lưu» không bao giờ hiện, dù đã bật.
  - Khi làm P-B61 app chưa có thanh trạng thái nên lỗi chỉ để ở Cài đặt; P-E26 thêm thanh nhưng đọc phạm vi Toàn Thư viện. P-A92 không sửa giao diện, nên sau đó thanh vẫn không báo lỗi của Truyện.
- **Tác giả gặp gì:** chọn nơi lưu ở ổ USB, tháng sau ổ hỏng. Mỗi tối lượt sao lưu đều lỗi, nhưng Soạn thảo và Thư viện không có dấu hiệu nào; chỉ Cài đặt › Dữ liệu mới ghi. Tới lúc máy hỏng thì bản sao lưu gần nhất đã cũ một tháng.
- **Đề xuất nhỏ nhất:** thanh lấy phạm vi của tài liệu đang viết, và báo lỗi khi **bất kỳ** phạm vi nào đang lỗi. Adapter đã giữ danh sách lỗi, chỉ cần trả thêm một cờ ở `vault_backup_list`. Đọc lại sau mỗi lượt tự động, vì nay chỉ đọc khi mở Soạn thảo hoặc trở lại cửa sổ. Thư viện hiện cùng câu ở dòng nhắc sẵn có.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S; liên quan P-E26, P-A92. Thiết kế đã đúng.
- **Ai quyết:** TL.

### MD-13 · 🟠 · Lỡ xóa một cảnh trong lúc viết: qua khoảng 100 nhịp gõ là không còn lối lấy lại

- **Tài liệu muốn:** «Khôi phục một đoạn» là một bài thử riêng (Lilikan-doc `nghien-cuu/Lilikan-01:103`). «Lịch sử phiên gần đây nhóm các bước sửa nhỏ… Chế độ nâng cao mở mốc theo phiên và các bước còn lưu» (`Lilikan-09:405`). Mốc tự lưu giữ «để cứu phiên và hoàn tác» (17 `:270`).
- **Hiện đang:**
  - Hoàn tác giữ 100 nhóm thao tác (mặc định của thư viện), mỗi lần ngừng nửa giây là một nhóm mới. Chạy thử: xóa cảnh, gõ 40 nhịp thì Ctrl+Z về được; gõ 130 nhịp thì không.
  - Mốc chỉ được tạo khi đổi Chương, rời trang hoặc đóng app. P-E25 sẽ kê mốc cuối phiên và ghi rõ «không kê lần tự lưu» (dòng 85). Vậy phần viết rồi xóa trong cùng một phiên không có ở đâu trên màn, dù kho vẫn giữ.
  - Luật dọn đã có nhưng chưa nối. Chạy thử trên lõi: 60 lần tự lưu có cảnh, 30 lần sau khi xóa, rồi dọn: còn đúng **12** lần tự lưu sau cùng, tức không còn bản nào có cảnh. Khi viết liên tục, 12 lần chỉ là khoảng 2 phút.
- **Tác giả gặp gì:** 20:00 viết xong cảnh chia tay, 20:30 bôi nhầm cả cảnh rồi xóa, tới 21:00 mới thấy thiếu. Ctrl+Z không tới, cột Phiên bản chỉ có bản tối qua.
- **Đề xuất nhỏ nhất:** trong 24 giờ gần nhất, giữ và cho xem một bản mỗi 10 phút, thay cho 12 lần cuối. P-E25 thêm nhóm «Hôm nay» đóng sẵn trong «Các mốc», mở và khôi phục như mốc cuối phiên. Phải đổi luật giữ **trước khi** có phiếu nối `prune_history`.
- **Phiếu hoặc bảng phải đổi:** P-E25 (Chọn mốc); phiếu nhỏ cho `[lich_su] moc_ky_thuat_*` (đang là `thu`) và `retention.rs`; A13 mục 2 (câu «giữ tối đa 12 trong 24 giờ»).
- **Ai quyết:** TL.

### MD-14 · 🟠 · Lúc lưu lỗi, «Sao chép» không chép gì và không báo; hộp đóng chỉ có lối bỏ chữ

- **Tài liệu muốn:** lỗi lưu thì «giữ phần đang sửa», «để tác giả không bị kẹt» (17 `:254`). «Bảo toàn nguồn: giữ bản thảo» (Lilikan-doc `nghien-cuu/Lilikan-01:150`).
- **Hiện đang:**
  - «Sao chép Markdown» và «Sao chép văn bản thuần» đều lưu trước rồi mới chép (P-B51 dòng 39). Lưu lỗi thì `savedBody()` trả `null` và lệnh thoát lặng lẽ (`app/src/app/DocPane.svelte:198-222`, `StudioPage.svelte:998-1003`). Chạy thử: clipboard giữ nguyên nội dung cũ, màn không có câu nào.
  - Đóng cửa sổ lần hai có hộp với hai nút: «Tiếp tục viết» và «Đóng và bỏ phần chưa lưu». Không có nút mang chữ đi.
- **Tác giả gặp gì:** ổ C đầy, không lưu được. Tác giả bấm «Sao chép văn bản thuần», sang Word dán ra thứ đã chép từ trước. Người không để ý sẽ tưởng đã chép xong, quay lại bấm «Đóng và bỏ phần chưa lưu».
- **Đề xuất nhỏ nhất:** «Sao chép văn bản thuần» lấy thẳng chữ đang trên màn khi lưu lỗi, báo «Đã sao chép phần đang viết, gồm chữ chưa lưu». «Sao chép Markdown» lỗi thì phải có câu báo. Hộp đóng thêm nút «Sao chép phần đang viết».
- **Phiếu hoặc bảng phải đổi:** làm cùng phiếu với MD-11; A19 hình 2e thêm một nút.
- **Ai quyết:** TL.

### MD-15 · 🟡 · Không có Lilikan thì khó tìm và khó đọc truyện trong bộ tệp sao lưu

- **Tài liệu muốn:** bản sao lưu «có thể đọc bằng công cụ thông thường, sao chép hoặc đưa vào hệ thống lưu trữ khác» (`Lilikan-10:29`); «có thể kèm Markdown để đọc hoặc trích nội dung nhanh» (`:62`, cũng ở 17 `:614`).
- **Hiện đang:** chạy thử, gói của một Truyện nằm ở `backup/<mã kho>/story/<mã Truyện>/2-<mã>/package/content/000001.jsonl`. Đường dẫn toàn mã, không có tên Truyện. Chữ nằm trong JSON một dòng, xen mã đoạn. Lõi chưa ghi thư mục `readable/`, và không phiếu nào nhận.
- **Tác giả gặp gì:** máy hỏng, máy mượn không cài được Lilikan mà tối nay phải nộp Chương. Mở thư mục sao lưu ra chỉ thấy mã, dễ tin là bản sao lưu hỏng. P-E75 sắp đặt bộ tệp này ngay trong thư mục kho, nên sẽ có nhiều người mở ra xem hơn.
- **Đề xuất nhỏ nhất:** mỗi nơi lưu có một tệp «Đọc trước.txt» nói đây là gì, cách phục hồi, và Truyện nào ở thư mục nào. Kèm Markdown: Câu hỏi 2.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S sau P-E75.
- **Ai quyết:** TL với tệp hướng dẫn; chủ dự án với Câu hỏi 2.

## Câu hỏi cho chủ dự án

1. **Đang ngồi ở trang viết thì có tự sao lưu không?** Nay chỉ sao lưu khi rời trang viết, hoặc bù ở lần mở sau; đóng thẳng cửa sổ thì không kịp sao lưu (chốt 22/12, P-B61 bất biến 2, 3). Người để app mở nhiều ngày ở một Chương thì không có bản sao lưu nào mới. Người chỉ làm Timeline, Wiki cũng chờ tới lần mở sau. **Đề xuất:** có. Ngừng gõ 10 phút mà còn phần chưa sao lưu thì sao lưu Truyện đó trong nền; đóng cửa sổ vẫn không phải chờ.
2. **Bản sao lưu có kèm mỗi Chương một tệp Markdown không?** Tài liệu ghi là «có thể». **Đề xuất:** có, chỉ cho gói mới nhất, tên thư mục và tệp theo tên Truyện, số Chương. Đổi lại, nơi lưu lớn hơn một chút và ai mở thư mục cũng đọc được truyện.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: mất chữ ở trang Ý tưởng khi đóng app (P-E60), gói cả Thư viện tự động (P-A92), nơi lưu mặc định (P-E75), ổ kho vắng mặt (P-E76), nhận ra bản sao lưu ở máy mới (P-E71), xem và khôi phục bản cuối phiên (P-E25), lấy một Truyện từ gói (P-E28), Quan hệ, Lịch, Mệnh đề đi cùng gói (P-M84, P-M99, P-M86).
