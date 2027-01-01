# Đối chiếu mục đích · Ghi ý không cắt mạch viết, tìm lại và dùng được ý · 2027-01-02 01:20

- **Tạo lúc** 2027-01-02 01:20 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [31/12 23:18](../2026-12-31/2318-y-tuong.md).
- **Main** 0d05fdbab0b4fa0e0519f1435f33b52e7bc3acd8 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nháp có ý nay vào Truyện và thành Chương được, ý đi theo; tìm bằng vài từ rời ra ngay (MD-304, 305, 25, 197 đã sửa). Chỗ lệch nặng nhất: ý để dành cho một cảnh **chưa viết** vẫn không hiện ở đâu lúc viết cảnh đó. 0 🔴, 2 🟠, 0 🟡, không có câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Lịch sử của ý (MD-389) thử trên lõi thật (Linux) bằng một ca tạm, trong bản sao ngoài repo; màn thì bộ lệnh mẫu.

**Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI, kho nhiều ý. P-F38 đang chờ duyệt (#1895): chỉ đọc mô tả PR, không chạy.

**Hai kiểu tác giả đã đi thử.** Người lập dàn ý trước, có cảnh dự kiến (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:89`, viết tắt «HS») và người viết theo mạch, bắt đầu từ nháp rời (HS `:90`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang gõ dở câu, Ctrl+Shift+I, ghi ý, Enter, gõ tiếp | chữ nối đúng chỗ: «… Mưa rơi» | Không |
| Nháp rời có một ý, dời vào Truyện, tạo Chương, mở cột Ý tưởng | thấy ý, không phải gắn lại | Không |
| Tìm «thư ông Sáu», «đồng hồ Sáu»; lọc «Chưa sử dụng» rồi đánh dấu «Đã dùng» | ra đúng ý; đánh dấu xong thì ý rời danh sách | Không |
| Gắn ý vào cảnh dự kiến «Lời hẹn ở bến», mở Chương cùng Quyển để viết cảnh đó | cột Ý tưởng, cột Timeline, màn Timeline đều không có dấu gì | Có (MD-388) |
| Lỡ gõ đè lên một ý dài, đóng cột, mở lại | chỉ còn chữ gõ nhầm | Có (MD-389) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «00», «05», «09», «10», «16» là tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả vừa nảy ra ý, ở bất cứ màn nào, cần ghi ngay mà không phải đặt tên, để không quên | LD `01:23`, `01:157`; 09 `:599` | **Đạt** | Đi thử |
| 2 | Tác giả đang viết cần ghi ý rồi gõ tiếp đúng chỗ cũ, để không đứt mạch | LD `01:31`; 16 `:224` | **Đạt** | Đi thử |
| 3 | Người viết theo mạch cần đưa nháp vào Truyện sau mà ý vẫn theo | 00 `:9`; 09 `:613`, `:692` | **Đạt** | Đi thử; P-G75 |
| 4 | Tác giả có ý rải rác cần tìm lại bằng chữ, hay theo việc đã dùng hay chưa | LD `01:24`; 09 `:645` | **Đạt** | Đi thử; P-G02 |
| 5 | Tác giả đang viết cần đọc trọn ý và ghi là đã dùng ở đúng nơi | 05 `:12`; 09 `:668` | **Chưa tới** | P-F45 hàng 17, chưa ai nhận |
| 6 | Người lập dàn ý cần để dành một ý cho một cảnh rồi gặp lại nó khi viết cảnh đó | 09 `:582`, `:677` | **Đạt một phần** | Cảnh đã có bản văn thì thấy; cảnh chưa viết thì không: MD-388 |
| 7 | Ý đã ghi cần còn nguyên để tìm lại và dùng lại, kể cả khi tác giả sửa nhầm | LD `01:150`; 10 `:86`; 05 `:12` | **Thiếu** | MD-389 |

## Phát hiện

### MD-388 · 🟠 · Ý để dành cho một cảnh chưa viết thì lúc viết cảnh đó vẫn không thấy đâu

- **Tài liệu muốn:** «gắn ý hoặc bản sao vào nhiều bản thảo và đặt dành cho một cảnh» (09 `:582`). «Soạn thảo hiển thị ý đã gắn. Timeline tra ý dự định» (09 `:677`).
- **Hiện đang:** P-G75 đã sửa MD-306 cho cảnh **có** bản văn: cột Ý tưởng của Chương nêu ý kèm «ở cảnh «…»». Cảnh dự kiến thì chưa.
  - Lõi chỉ tính cảnh có phần văn đầu tiên ở Chương (`crates/lilikan-core/src/modules/m04_tl/reader.rs:56-62`). Ca thử của phiếu cũng kỳ vọng ý gắn vào «Cảnh chưa viết» không có trong cột (`src-tauri/src/tests/idea/draft_moves.rs:453`, `:463`).
  - Đi thử: gắn một ý vào «Lời hẹn ở bến», cảnh dự kiến của Quyển 2, rồi mở Chương 1 của Quyển 2. Cột Ý tưởng ghi «Chưa có ý gắn với Chương này.». Cột Timeline cạnh bài có cảnh ấy dưới «Dự kiến của Quyển 2», kèm tóm tắt, nhưng không nhắc tới ý; ⋯ của cảnh chỉ có «Sửa cảnh…», «Xóa cảnh…». Màn Timeline cũng vậy.
  - Còn hai cách gặp lại: đổi cột sang «Trong Truyện này» rồi dò cả danh sách, mà hàng ở đó chỉ ghi «Tham khảo · 1», không nói cảnh nào; hoặc tự nhớ ra ý rồi mở nó ở trang Ý tưởng.
- **Chưa ai nhận:** P-G75 `:74` ghi «Dấu «Ý đã để dành» ở ⋯ của cảnh trên Timeline: để phiếu Timeline sau». Phiếu đó chưa có: P-F82, phiếu Timeline đang chờ, và Kế hoạch đợt 5, 6 đều không có dòng này. Sổ thì đang ghi MD-306 đã có P-G75 nhận.
- **Tác giả gặp gì:** lập 30 cảnh, rải 20 ý vào đó. Hai tháng sau viết tới «Lời hẹn ở bến», đọc tóm tắt ở cột Timeline rồi viết luôn. Chỉ sau khi viết xong và gắn đoạn văn vào cảnh, cột mới hiện «Lá thư viết bằng mực tím, có vết cháy ở góc». Ý hiện ra đúng lúc không còn cần nữa.
- **Đề xuất nhỏ nhất:** ở cột Timeline cạnh bài, cảnh có ý thì thêm một dòng nhỏ «2 ý để dành», bấm thì mở các ý đó trong cột Ý tưởng. Lõi đã lọc được theo một cảnh (`idea_list` với `target_id`), chỉ cần thêm số ý theo từng cảnh để khỏi hỏi từng cảnh một. Màn Timeline dùng cùng dòng. Cảnh không có ý thì không hiện gì.
- **Phiếu hoặc bảng phải đổi:** một phiếu nhỏ, hoặc Phần 3 của P-F82. A25 và A26 chưa vẽ dòng này.
- **Ai quyết:** TL.

### MD-389 · 🟠 · Lỡ sửa đè một ý thì app không có lối lấy lại, dù kho vẫn giữ bản trước

- **Tài liệu muốn:** «Bảo toàn nguồn: Giữ bản thảo, ký hiệu, cấu trúc, lịch sử, ghi chú» (LD `01:150`). «Wiki, Ý tưởng và ghi chú có thể dùng cơ chế Doc chung cho nội dung và phiên bản» (10 `:86`). Tác giả phải «tìm và dùng lại được những gì từng ghi» (05 `:12`).
- **Hiện đang:** ô nội dung tự lưu 0,8 giây sau phím cuối (`app/src/lib/features/ideas/idea-editor.svelte.ts:71`), không báo và không có lịch sử.
  - Đi thử: ý hai dòng, Ctrl+A, gõ «x», đóng cột rồi mở lại: còn «x», Ctrl+Z không làm gì.
  - Không đóng cột mà sang ý khác rồi quay lại thì Ctrl+Z trả chữ cũ, nhưng dính liền sau chữ gõ nhầm: «gioBà Tư biết ông Sáu…». Không nên coi đó là lối lấy lại.
  - Cột chi tiết và ⋯ của trang không có «Bản trước». Cột Phiên bản chỉ mở cho bài trong Soạn thảo.
  - Kho thì vẫn giữ: trên lõi thật, tạo một ý, sửa đè hai lần, rồi chạy lượt dọn lịch sử với giờ đẩy tới 400 ngày sau. Nội dung đầu tiên còn đủ và đọc ra được, vì mỗi lần lưu ý ghi một mốc loại «thủ công» (`crates/lilikan-core/src/foundation/n3_editor/body.rs:50`) mà lượt dọn không bỏ.
- **Phiếu đang chờ không phủ:** P-F45, P-E61, P-F38 không nhắc. P-G85 giữ bản cũ nhưng chỉ trước lượt **nhập gói**. Chủ dự án đã chốt cho trường hợp đó là cần lấy lại được (Kế hoạch đợt 5 và 6, câu 53).
- **Tác giả gặp gì:** ý ba dòng cho hồi kết, ghi từ năm ngoái. Mở ra đọc, con trỏ ở trong ô, tưởng đang ở ô tìm nên Ctrl+A rồi gõ chữ cần tìm. Sang màn khác làm việc tiếp. Tháng sau mở lại chỉ còn một chữ. Bản sao lưu cũ có thể còn, nhưng phải phục hồi cả kho để lấy ba dòng.
- **Đề xuất nhỏ nhất:** ⋯ đầu cột chi tiết có «Bản trước…»: danh sách mốc theo ngày giờ, xem chữ, «Lấy lại bản này». Lấy lại thì ghi thành một lần sửa mới, có Hoàn tác. Đọc từ mốc kho đang giữ, không đổi dữ liệu.
- **Phiếu hoặc bảng phải đổi:** một phiếu mới cỡ S đến M (một lệnh đọc mốc theo ý ở `m01_idea/`, một hộp ở `features/ideas/`), làm sau P-F38 vì phiếu đó đang thêm ⋯ đầu cột. A26 chưa vẽ. Bài viết ở hồ sơ Wiki (P-E53) cũng dùng loại Doc này: nên xét cùng một khuôn.
- **Ai quyết:** TL. Làm trước hay sau bản beta thì tùy TL xếp.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-25, MD-197 | **Đã sửa** (P-G02, #1688): đi thử tìm từ rời và lọc «Chưa sử dụng» |
| MD-304, MD-305 | **Đã sửa** (P-G75, #1752): đi thử từ nháp rời tới Chương, ý còn trong cột; lõi có ca thử của phiếu |
| MD-306 | **Đã sửa một phần** (P-G75): cảnh đã có bản văn. Cảnh dự kiến: MD-388 |
| MD-307 | Còn. P-F45 hàng 22b, sẵn sàng, chưa ai nhận |
| MD-29 | Còn. Đi thử: ô «Vòng đời» vẫn mờ. P-E61 chờ P-T25; bật sẵn ở Truyện mới: P-F62 hàng 17 |
| MD-195, MD-199, MD-200 | Còn. P-F45 hàng 17, 9b, 18; sẵn sàng, chưa ai nhận |
| MD-196 | Còn trên `main`. P-F38 Phần 2 đang chờ duyệt (#1895) |
| MD-198 | Còn. Kế hoạch đợt 6 |

Đã có nơi nhận hoặc đã chốt nên không ghi lại: tab Ý tưởng ở trang Truyện (P-F41), đưa ý vào Wiki (P-E46), nháp ở ô ghi ý chỉ giữ trong phiên (P-F11, Hợp đồng), ô tìm mờ khi xem Lưu trữ (P-B46 `:47`), nhãn «Gắn vào» còn tên bản thảo ngay sau khi tạo Chương (P-G75, Còn mở).
