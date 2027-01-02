# Đối chiếu mục đích · Lưu trữ, xóa, khôi phục: dọn được mà không sợ · 2027-01-02 17:17

- **Tạo lúc** 2027-01-02 17:17 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 15:16](../2027-01-01/1516-luu-tru-xoa.md).
- **Main** 8be0d7ecb01afae72cd402c88c6a8aae0550637c · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: cất Chương có lượt mệnh đề thì bảng «ai biết gì» thôi tính điều nhân vật biết ở Chương đó. Hộp chỉ nói «sẽ mất chỗ», và ô «Ẩn luôn» thực ra chỉ tắt lời nhắc. 0 🔴, 2 🟠, 1 🟡, không có câu hỏi mới. Mục nặng nhất của lượt trước (MD-365) đã sửa ở lõi.

**Cách kiểm.** Lượt này soát phần mới gộp: hộp cất Chương, Quyển khi có mệnh đề (P-E42), cất cả Truyện (P-G31), dời Quyển (P-G80).

- App trên `main`, Chromium 1440x900, bộ lệnh mẫu: cất một Chương có lượt mệnh đề, cả khi chọn và không chọn ẩn; cất cả Quyển; xóa một cảnh; lấy lại Chương từ Lưu trữ; cất hai Chương liền nhau ở trang Quyển.
- Lệnh thật (Linux): một ca tạm ở bản sao ngoài repo, cất Chương và xóa cảnh rồi đọc lại bảng. Kết quả khớp với màn.

**Chưa kiểm:** cửa sổ Tauri; Windows; 1.100 px và chủ đề khác (việc của prompt A). Cất cả Truyện chưa có nút, nên chỉ đọc phiếu và bàn giao. Các ca của P-G80, P-G71 cũng chỉ đọc, không chạy lại. Phần chưa gộp ở #2019 chỉ đọc danh sách và phần sửa ở màn Lưu trữ.

**Kiểu tác giả đã đi thử:** người viết bí ẩn, theo dõi ai biết gì qua từng Chương; người viết theo mạch, viết lại và bỏ cả một tuyến.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Trang Truyện › ⋯ của Chương có một lượt › Lưu trữ | Hộp có dòng về lượt; 3 lần bấm | Có: «mất chỗ» là gì, «ẩn» để làm gì (MD-447) |
| Timeline › ⋯ của cảnh có một lượt › Xóa cảnh… | Hộp chỉ nói chữ trong Chương giữ nguyên | Không dừng, và đó là vấn đề (MD-448) |
| Lưu trữ › Khôi phục Chương đã cất kèm «Ẩn luôn» | Về đúng chỗ, lượt tính lại, Hạnh lại «Biết» | Không |
| Cất hai Chương liền nhau ở trang Quyển | 4 lần bấm; chỉ còn Hoàn tác của Chương sau | Có (MD-449) |

## Mong muốn và hiện trạng

Nguồn đọc lại trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09» là tệp cùng số ở `docs/hien-hanh/`; «02/12» là `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả cắt một Chương khỏi mạch truyện cần cất nó cùng cảnh, bản thảo, phiên bản, có Hoàn tác, để cắt mà không mất chữ | 02/12 `:113`; 09 `:193` | **Đạt** | Đi thử lại: cất, khôi phục, lượt mệnh đề cũng về |
| 2 | Tác giả bỏ cả một Quyển ở giữa cần lấy lại được đúng chỗ, đủ mọi thứ | 02/12 `:64` đến `:73`; 09 `:244` | **Đạt một phần** | Hộp cất Quyển nói đúng hồ sơ, ý, cảnh dự kiến sẽ về lại. Lời báo chỗ đặt: P-F65 ca 10e |
| 3 | Tác giả đổi ý sau nhiều ngày, khi truyện đã sắp lại, cần Chương về đúng chỗ | 09 `:193`, `:244`; A20 | **Đạt** ở lõi, theo phiếu | P-G80 ca 9, 9b, 9c; nút ở P-E91 |
| 4 | Tác giả cần tìm, nhận ra và lấy lại mọi loại mục đã bỏ | 09 `:193`; LD `01:75`, `01:107` | **Chưa tới** ở màn | P-F65, nay `san_sang`. Mệnh đề nay đã có hàng và nút Khôi phục |
| 5 | Tác giả cất một thứ đang được nơi khác dùng cần biết chỗ nào bị ảnh hưởng, để không vỡ mạch mà không hay | 02/12 `:113`; F8 `:25`; A1.2 #77 | **Đạt một phần** với Chương, Quyển; **Thiếu** với cảnh | MD-447, MD-448. Dữ kiện: P-E44. Hồ sơ: P-G50 |
| 6 | Tác giả thay cấu trúc, viết lại cốt truyện cần bỏ cả một tuyến mà vẫn giữ và lấy lại được | LD `01:70`, `01:75`; P-T25 `:30` | **Đạt một phần** | Được từng Chương một: MD-449 |
| 7 | Tác giả có truyện, nháp, dòng thời gian bỏ dở cần đưa khỏi đường mà vẫn giữ và lấy lại dùng tiếp | LD `01:75`; 09 `:193`, `:630` | **Chưa tới** ở màn | Truyện: lõi xong, nút ở P-E82. Nháp: P-F65 ca 8. Timeline độc lập: P-G68 |

Quyền xóa hẳn (LD `01:107`): chủ dự án đã chốt 2/1 10:07 là không có ở bản beta, nên không xét nữa.

## Phát hiện

### MD-447 · 🟠 · Cất Chương có lượt mệnh đề: hộp không nói nhân vật sẽ thôi biết, còn «Ẩn luôn» chỉ tắt lời nhắc

- **Tài liệu muốn:** hộp ghi tên từng mệnh đề bị động tới: «Cha Hạnh còn sống sau đêm lũ?» (lượt 3) (F8 `:25`), để tác giả «ẩn lượt hoặc gắn cảnh khác» (02/12 `:113`). F8 `:28`: «Ẩn chỉ đưa lượt ra khỏi chuỗi lượt».
- **Hiện đang:** hộp ghi «1 lượt của các mệnh đề đang đứng ở đây sẽ mất chỗ. Khôi phục thì các lượt trở lại.» và ô «Ẩn luôn các lượt này» (`archive/vi.json:156`, `:157`). Không có tên câu hỏi, không có tên người. Lượt mất chỗ ra khỏi bảng **dù có ẩn hay không** (P-M70, bất biến 7; `answers/load.rs:15`). Câu hỏi thử: «Ai giữ lá thư gấp tư?», ông Sáu nói cho Hạnh ở Chương bị cất.

  | Sau khi cất | Không chọn ẩn | Chọn «Ẩn luôn» |
  |---|---|---|
  | Hạnh ở bảng «ai biết gì» | từ «Biết» thành «Chưa rõ» | từ «Biết» thành «Chưa rõ» |
  | Thông báo | «1 việc mới ở Cần xử lý» | chỉ nói đã cất |
  | Việc ở Cần xử lý | 1 | **0** |

  Ở lệnh thật, người chỉ có mặt trong lượt đó còn mất hẳn hàng của mình ở bảng. Trong khi đó P-E44 sắp thêm vào **cùng hộp này** một dòng nói ngược lại cho dữ kiện: «6 điều đổi ở Chương 12 sẽ tính từ Chương 13». Vết thương thì đi tiếp, điều đã biết thì không.
- **Tác giả gặp gì:** cắt Chương 12 cho truyện nhanh hơn. Hạnh biết ông Sáu giữ lá thư ở đúng Chương đó, và Chương 20 viết dựa vào việc này. Đọc «Ẩn luôn các lượt này», tác giả hiểu là cho gọn màn nên chọn. Từ đó không còn việc nào nhắc, và Chương 20 thành chỗ hở mạch. Dấu duy nhất là dải «1 lượt mất cảnh đang ẩn» ở trang của chính câu hỏi ấy. Không mất gì, khôi phục là đủ, nên không xếp 🔴.
- **Đề xuất nhỏ nhất:** không đổi luật ở lõi.
  1. Dòng trong hộp: «1 lượt mệnh đề ở Chương này sẽ không được tính: ai biết được điều gì ở đây thì từ nay coi như chưa biết, tới khi bạn khôi phục Chương hoặc gắn lượt sang chỗ khác.»
  2. Ô chọn: «Không nhắc ở Cần xử lý», thay «Ẩn luôn các lượt này».
  3. Chọn ô đó thì thông báo vẫn nêu số: «1 lượt mệnh đề thôi được tính.»
  4. Nếu tiện, `prop_chapter_turns_count` trả thêm tên tối đa ba câu hỏi để hộp liệt kê như F8.
  5. Cùng chỗ: thông báo đang có hai dấu chấm liền nhau, «Đã lưu trữ «Bên kia mùa nước lớn».. 1 việc mới ở Cần xử lý.» (`archive/vi.json:158`).
- **Phiếu hoặc bảng phải đổi:** ý 1, 2, 3, 5 vào P-F65 (`san_sang`, đang sửa đúng thư mục `archive/`). Ý 4 cần Rust nên để P-F34. P-E44 giữ dòng dữ kiện, đặt cạnh dòng mới. F8 `:28` ghi Chỗ lệch.
- **Ai quyết:** TL.

### MD-448 · 🟠 · Xóa một cảnh thì lượt mệnh đề ở đó cũng thôi tính, mà hộp và thông báo không nhắc

- **Tài liệu muốn:** quyết định 02/12 nói cả hai: «Xóa Chương **hoặc cảnh**», «Hộp xóa có tùy chọn ẩn luôn» (02/12 `:113`; A1.2 `:87`, #77; 09 `:1000`).
- **Hiện đang:** P-E42 chỉ làm cho Chương và Quyển. Hộp xóa cảnh ghi «Chữ trong Chương giữ nguyên. Cảnh vào Lưu trữ, khôi phục được.» (`timeline/vi.json:48`; `TimelineTab.svelte:900`), thông báo ghi «Đã đưa cảnh «Lời ông Sáu» vào Lưu trữ.». Thử ở màn và ở lệnh thật: lượt ở cảnh đó ra khỏi bảng, Hạnh từ «Biết» thành «Chưa rõ», và Cần xử lý có thêm một việc. P-B70 `:56` để phần của mô-đun khác ra ngoài vì lúc đó là dữ liệu mẫu. Từ đó chưa phiếu nào nhận: P-F34, P-U14, P-K54, P-G68 đều không nhắc.
- **Tác giả gặp gì:** sắp lại Timeline, thấy cảnh «Lời ông Sáu» chia vụn quá nên xóa dấu cảnh; đoạn văn vẫn nằm trong Chương, ông Sáu vẫn nói với Hạnh. Hộp vừa bảo mọi thứ giữ nguyên, nhưng bảng «ai biết gì» nay ghi Hạnh chưa rõ, và các Chương sau cũng vậy. Dọn mười cảnh thì có thể có cả chục việc mới mà không biết vì đâu.
- **Đề xuất nhỏ nhất:** `prop_chapter_turns_count` nhận thêm `scene_id`. Khác 0 thì hộp xóa cảnh có cùng dòng với MD-447, và thông báo nêu số việc mới. Cảnh đã có chữ thì thêm một ô chọn sẵn: «Giữ các lượt này ở cả Chương 12», vì chữ vẫn còn ở đó. Làm gọn hơn thì bản đầu chỉ cần dòng báo và số việc.
- **Phiếu hoặc bảng phải đổi:** P-F34 thêm một hàng; phiếu này đã được sửa `m06_prop/commands`, cần thêm `app/src/lib/features/timeline/` vào Phạm vi sửa. A25 chưa vẽ dòng này.
- **Ai quyết:** TL.

### MD-449 · 🟡 · Bỏ một tuyến nhiều Chương, hay dọn nhiều nháp, phải cất từng mục; ba phiếu chỉ sang nhau

- **Tài liệu muốn:** viết lại có thể là «thay cấu trúc, viết lại cốt truyện» (LD `01:70`). P-T25 `:30`, mục Đã chốt: chọn nhiều mục thì có lệnh cho nhóm «Gom, Dời…, **Lưu trữ**».
- **Hiện đang:** P-E91 `:132` để «lưu trữ nhiều Chương một lượt» ngoài miền, trong khi cùng phiếu có dời và đặt nhãn nhiều Chương. P-F65 `:68` đẩy «cất nhiều nháp một lượt» sang P-F08, nhưng P-F08 không có ca nào về việc này. Ở màn: mỗi Chương 2 lần bấm, có lượt mệnh đề thì 3; cất Chương thứ hai là mất nút Hoàn tác của Chương thứ nhất.
- **Tác giả gặp gì:** bỏ tuyến phụ gồm sáu Chương nằm rải trong hai Quyển: 12 đến 18 lần bấm. Đổi ý ngay thì Hoàn tác chỉ trả Chương cuối, năm Chương kia phải sang Lưu trữ tìm từng cái. Vẫn làm được và không mất gì, nên xếp 🟡.
- **Đề xuất nhỏ nhất:** một phiếu lõi cỡ S: cất một nhóm Chương hoặc bản thảo trong một giao dịch, một Hoàn tác; `vault_file_import_discard` (P-G35) đã có sẵn cách làm gần giống. Rồi thêm «Lưu trữ» vào thanh lệnh của nhóm ở P-E91 Phần 3 và P-F08. Để sau bản beta được; trước mắt chỉ cần ghi vào Kế hoạch để không rơi mất, và sửa câu dẫn ở P-F65 `:68`.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6, P-E91, P-F08, P-F65.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mục | Nay |
|---|---|
| MD-365 Dời Quyển thì Chương đã cất ở lại chỗ cũ | **Đã sửa ở lõi** 02/01: P-G80 ca 9, 9b, 9c. Chưa có nút; màn ở P-E91 |
| MD-156 Cất Chương có mệnh đề, dữ kiện thì không báo | **Một phần**: mệnh đề đã có ở hộp (P-E42), chữ còn dễ hiểu sai: MD-447. Dữ kiện ở P-E44, `cho` |
| MD-155 Cất cả Truyện | Lõi **đã xong** (P-G31, #1769); nút ở P-E82, `cho` |
| MD-274, MD-275 Cảnh, hồ sơ, ý ở Lưu trữ | Lõi **đã xong** (P-G31); màn ở P-F65 ca 6b, 6c, 11b |
| MD-151, MD-152, MD-154 Đọc chữ, mục chưa tên, nháp rời | **Còn trên màn.** P-F65 nay `san_sang`, không còn chờ phiếu nào |
| MD-153 Arc | **Còn**, P-F65 ca 6; phần đếm ở P-F97, đang gộp ở #2019 |
| MD-273 Timeline độc lập | **Còn**, P-G68 `san_sang` |
| MD-366 Lấy lại Quyển không nói đã đặt ở đâu | **Còn**, P-F65 ca 10e |
| MD-367 Lưu trữ nhận là có đủ mọi thứ | **Còn trên màn**, P-F65 ca 10f. P-F24, P-F30 đã đổi sang «Bỏ hệ…», «Bỏ cây…» |

**Thứ tự nên làm:** P-F65 đang giữ phần màn của bảy mục ở bảng trên và nhận được ngay. Đây là phiếu giúp việc này nhiều nhất trước bản beta.

Đã có nơi nhận nên không ghi lại: câu «chuyển sang Neo cần gắn lại» ở hộp cất (P-A95); «Bắt đầu ở Ngụ ý từ mệnh đề khác» và «Chưa có lượt» khi Chương ở Lưu trữ (HD-561, HD-565, P-U14, #2012); Hoàn tác lượt khôi phục thì lượt hết ẩn (P-K54); bấm đúp Khôi phục lấy lại hai mục (HD-543, P-F65).

Cập nhật ở sổ: MD-443, MD-444 ghi `TL nhận: P-F66`; MD-445 ghi Kế hoạch câu 68; MD-446 ghi `TL nhận: P-C54`, theo phiếu trên `main`. PR này chưa có bình luận mới của TL từ 31/12 2:00.
