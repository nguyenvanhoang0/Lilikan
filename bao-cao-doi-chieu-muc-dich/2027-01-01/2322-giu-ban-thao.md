# Đối chiếu mục đích · Không mất chữ: tự lưu, sự cố, sao lưu, phục hồi · 2027-01-01 23:22

- **Tạo lúc** 2027-01-01 23:22 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [31/12 21:21](../2026-12-31/2121-giu-ban-thao.md).
- **Main** 5acb1b0f8f81e64e2e6435e88b69d44fd866f9d5 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Lấy lại đoạn lỡ xóa trong ngày (MD-13) nay làm được trọn. Chỗ lệch nặng nhất: thay kho hỏng xong, app nói chữ mới hơn «nằm ở bản cũ, được cất nguyên trên máy», nhưng trong app không có lối nào đọc bản đó. 2 🔴, 0 🟠, 0 🟡, không có câu hỏi.

**Cách kiểm.** Hỏng kho, phục hồi, sao lưu chạy qua lệnh thật (IPC của adapter, Linux) bằng ba ca thử tạm ngoài repo: hai ca trên `main`, một ca trên nhánh của PR #1734 (`e4748e635`). Màn chạy trên `main`, Chromium 1440x900, cầu mẫu. Chạy lại 73 ca màn sẵn có (`damaged-vault`, `backup-failure`, `save-retry`, `vault-recovery`, `vault-list`, các ca P-E95, ca lưu lỗi khi Tập trung): đều đạt.

**Chưa kiểm:** app đóng gói trên Windows, tắt nguồn thật, đầy ổ, rút USB thật, kho lớn. Tự sao lưu khi ngừng gõ 10 phút (P-E97) chỉ đọc mã và phiếu. Bộ thử adapter sẵn có không chạy lại. Các PR #1667, #1679, #1706, #1814, #1894 không chạy.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (Hồ sơ `:90`): viết sau bản sao lưu rồi ổ đĩa làm hỏng một Chương. Người sửa trong lúc viết (Hồ sơ `:98`): lỡ xóa một cảnh, và quay về bản trước khi sửa hỏng.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Lỡ xóa một cảnh lúc 20:30, viết tiếp, 21:00 mới thấy | Phiên bản › «Các mốc» › «24 giờ qua» › mốc 20:25: 4 lần bấm, mốc mở cạnh bài; chép đoạn, dán lại, phần viết thêm còn nguyên | Không |
| Nháp rời ở Thư viện | Có cùng cột Phiên bản và «Các mốc» | Không |
| Lưu lỗi khi đang Tập trung | Dải lỗi hiện kèm «Thử lại», gõ tiếp được | Không |
| Kho hỏng cả phần → «Phục hồi từ bản sao lưu…» | 3 lần bấm, kho về đúng chỗ cũ, giữ thiết lập | Có: chữ mới hơn ở «bản cũ» thì lấy thế nào (MD-385) |
| Một Chương hỏng → phục hồi | Như trên, nhưng các Chương còn lành cũng lùi về bản sao lưu | Có (MD-385) |
| Thay kho hỏng bằng bản cũ hơn, viết tiếp, lần sau hỏng máy (nhánh #1734) | Ra lại bản đã bỏ, hoặc thiếu buổi cuối | Có (MD-386) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã của lượt này. «LD» là Lilikan-doc `nghien-cuu/`; «03», «10», «13» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun, lưu trữ và sao lưu; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang gõ mà app hoặc máy tắt đột ngột, hay lưu bị lỗi, cần giữ được chữ và mở lại đúng bản đã lưu | 03 `:30`, `:78`; 17 `:247-248` | **Đạt** ở phần đã kiểm | Các ca `save-retry`; ca lưu lỗi khi Tập trung (P-E87) |
| 2 | Tác giả lỡ xóa hoặc sửa hỏng cần lấy lại một đoạn hay bản trước đó, để dám sửa mạnh tay | LD `01:103`, `:163`; 17 `:271` | **Đạt** trong 24 giờ | P-E95 đã gộp, đi thử đủ. Mốc cuối phiên hay thiếu: **Chưa tới**, P-F44 (#1894) |
| 3 | Tác giả không nhớ việc sao lưu cần app tự làm cuối phiên, lúc ngừng gõ, và làm bù lần mở sau | 10 `:50-51`; 17 `:635` | **Đạt** với bản văn (đọc mã) | P-E97 đã gộp. Chỉ sửa Wiki, Timeline: **Chưa tới**, P-C47 (#1814) |
| 4 | Tác giả cần biết bản sao lưu phủ tới đâu, và lúc phục hồi thì thiếu gì | 10 `:46`, `:53` | **Đạt một phần** | Hộp nói đúng giờ chụp; câu về nơi còn chữ mới thì làm tác giả tin sai: MD-385 |
| 5 | Tác giả đổi máy hoặc hỏng ổ cần dựng lại cả Thư viện, có đủ buổi viết cuối | 03 `:37` (P0); 10 `:29`; LD `07:103` | **Chưa tới** | P-G72 (#1734, chờ duyệt) làm đúng ca chính; còn hở một ca: MD-386 |
| 6 | Tác giả có kho hỏng cần cứu mọi phần còn đọc được, không chỉ phần đã sao lưu | LD `07:17` (chặn mất bản thảo khi lỗi ghi, khôi phục; giữ khả năng đọc, xuất); 10 `:20` | **Sai** với chữ viết sau bản sao lưu | MD-385 |
| 7 | Tác giả lên bản app mới cần quay lui được nếu bước nâng cấp làm hỏng kho | 17 `:659`, `:873`; LD `07:17` | **Chưa tới** | P-G73, làm được ngay, chưa có người nhận |

## Phát hiện

### MD-385 · 🔴 · Thay kho hỏng xong, chữ mới hơn bản sao lưu còn nguyên trên máy mà không lấy ra được

- **Tài liệu muốn:** «Chặn mất bản thảo khi cập nhật, … lỗi ghi, khôi phục», giữ «khả năng đọc/xuất» (LD `07:17`). Sau sự cố phải rõ việc nào «cần người dùng xử lý» (10 `:20`).
- **Hiện đang:** hộp phục hồi ghi chữ viết sau giờ chụp «nằm ở bản cũ, được cất nguyên trên máy» (`vi.json:1080`), và «Các Chương khác có thể vẫn đọc được ở bản cũ đã cất» (`:1076`). Xong thì có nút «Mở thư mục» (`:1081`, `:1085`).
  - Thử qua lệnh thật: ba Chương. Sao lưu, rồi sửa Chương 1, 2 và viết Chương 3. Làm hỏng một trang dữ liệu của Chương 1. Kho vẫn mở; Chương 2 và 3 đọc được, chỉ Chương 1 lỗi. Phép kiểm trả «hỏng» nên app mời phục hồi cả kho.
  - Phục hồi xong: Chương 2 về bản trước khi sửa, Chương 3 không còn. Thư mục «bản cũ» chỉ có `workspace.sqlite3`, `journal.sqlite3`, `index.sqlite3`.
  - Thử mọi lối trong app với thư mục đó: «Mở kho khác…» coi là thư mục lạ, không có bản sao lưu; «Nhập gói…» thấy 0 gói; danh sách kho không có nó. Đọc thẳng bằng SQLite thì nội dung mới nhất của Chương 2, 3 vẫn còn.
  - Nút «Mở thư mục» chỉ có ở hộp này (`App.svelte:2543`). Đóng hộp là không còn lối tìm lại.
- **Phiếu đang chờ không phủ:** P-G11 để «ghép chữ mới hơn từ bản cũ» ngoài miền (`:75`). Báo cáo định kỳ 1/1 18:30 mục 2 đã thấy chỗ hở này nhưng chỉ đề nghị sửa P-G73. TL đã thêm P-G73 ca 7c: trước khi quay về bản cũ thì xuất các bài sửa sau ra Markdown, với đúng lý do này. P-G72 lấy thêm gói Truyện mới hơn nên bớt được nhiều, nhưng không có chữ viết sau gói cuối, và gói cuối có thể cũ nhiều tuần khi ổ sao lưu đang rút. P-G92 cho cứu riêng một Chương, nhưng xếp sau bản beta và không lo kho hỏng cả phần.
- **Tác giả gặp gì:** USB sao lưu để quên ở nhà ba tuần. Ổ máy lỗi, Chương 12 không mở được; 40 Chương kia vẫn đọc bình thường. App mời phục hồi, nói chữ mới nằm ở bản cũ nên tác giả yên tâm bấm. Xong thì mất ba tuần chữ ở mọi Chương. Mở thư mục ra chỉ thấy ba tệp không đọc được.
- **Đề xuất nhỏ nhất:** làm một hàm chung cho lượt này và P-G73 ca 7c. Trước khi cất bản cũ, mở nó chỉ đọc; bài nào có mốc mới hơn bản sẽ phục hồi và đọc được thì ghi ra Markdown, đặt cạnh bản cất. Hộp nêu «Có 2 Chương, 0 bản thảo viết sau bản sao lưu. Đã xuất ra thư mục để bạn lấy lại», nút mở đúng thư mục đó; bài không đọc được thì nêu tên. Không đọc được gì thì nói thẳng là không lấy lại được trong Lilikan. Cài đặt › Dữ liệu giữ một dòng có nút mở thư mục ấy. Không ghép vào kho.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S hoặc M (N1, `src-tauri/src/vault/restore.rs`), làm sau #1734; nên có trước P-C30. P-G73 ca 7c dùng lại hàm đó. Sửa ba câu `vi.json:1076`, `:1077`, `:1080`.
- **Ai quyết:** TL.

### MD-386 · 🔴 · Thay kho hỏng làm số mốc đi lùi, nên lần phục hồi sau lấy lại đúng bản đã bỏ (nên sửa trong #1734)

- **Tài liệu muốn:** bộ tệp dùng để dựng lại dự án tới mốc đã ghi bền (10 `:29`, `:50`). P-G72 Bất biến 1: không gói nào có chữ mới hơn mà app không lấy hoặc không nói.
- **Hiện đang:** lượt thay kho hỏng giữ nguyên mã kho, nhưng kho mới đếm tiếp từ mốc của gói được chọn (`rebuild/payload.rs:55`). Các gói chụp trước lúc hỏng còn nằm trong cùng thư mục với số lớn hơn. PR #1734 lại coi số mốc lớn hơn là mới hơn (`backup/later.rs:72`, `:151`; `rebuild/restore.rs:394`; `RestoreDialog.svelte:106-110`).
  - Trên `main`: gói cả kho lần lượt ở mốc 7, 23; thay kho hỏng bằng gói mốc 7, viết tiếp, sao lưu: gói mới là mốc 10.
  - Trên nhánh #1734, hai Truyện A, B: gói cả kho mốc 12, sửa hỏng cả hai, gói ở mốc 44. Kho hỏng, chọn gói 12 để về lúc trước khi sửa. Viết tiếp A, gói cả kho mốc 15, viết buổi cuối, gói Truyện A mốc 17. Sang máy mới phục hồi gói gần nhất (mốc 15).
  - App báo «2 Truyện được sao lưu sau đó», thật ra chỉ có một. Lấy phần viết sau: A và B đều thành **bản hỏng đã bỏ**, kết quả ghi đã lấy, không có mục nào lỗi. Không lấy: A thiếu buổi cuối. Ô chọn lại bỏ sẵn, vì hộp coi gói mốc 44 mới là bản mới nhất.
- **Tác giả gặp gì:** ổ sắp hỏng thường hỏng hai lần. Tuần trước kho hỏng, tác giả nhân tiện quay về bản trước khi lỡ thay nhầm tên cả truyện. Tuần này ổ chết hẳn, mua máy mới, phục hồi, đánh dấu «Lấy cả phần viết sau bản này». Cả truyện trở lại bản thay nhầm tên, một tuần viết không thấy đâu, mà app nói đã lấy đủ. Chữ vẫn còn trong gói mốc 17.
- **Mức độ gặp:** hẹp. Cần một lượt thay kho hỏng bằng bản không phải mới nhất (hoặc không lấy phần viết sau), rồi một lần hỏng nữa. Dựng kho bản sao (P-G43) không dính vì mã kho mới. Phần ghép gói chưa vào `main`.
- **Đề xuất nhỏ nhất:** lúc thay kho hỏng, số mốc của kho mới bắt đầu từ số lớn nhất từng thấy của kho đó cộng một: trong mọi gói cùng mã kho ở các nơi sao lưu, và trong bản cũ nếu còn đọc được. Khi đó gói cũ luôn nhỏ hơn gói cả kho chụp sau, không phải sửa chỗ so nào. Nơi sao lưu cũ đang rút và bản cũ không đọc được thì vẫn còn hở: lúc dò gặp số thế hệ tăng mà số mốc giảm thì theo số thế hệ của chính phạm vi đó.
- **Phiếu hoặc bảng phải đổi:** P-G72 thêm ca 6b: «thay kho hỏng bằng bản cũ hơn, viết tiếp, rồi phục hồi ở máy khác: đủ buổi cuối, không lấy gói chụp trước lúc thay». Sửa ở #1734 trước khi gộp.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-11, MD-12, MD-14, MD-190, MD-191 | Đã sửa từ các lượt trước; ca thử sẵn có còn đạt. Rút ổ USB thật vẫn chờ Người kiểm |
| MD-13 | **Đã sửa** (P-E95, #1636): đi thử đủ, cả với nháp rời |
| MD-15 | Còn. P-A94 làm được ngay, chưa có người nhận |
| MD-298 | Còn. P-G72 xong ở #1734, chờ duyệt; xem MD-386 trước khi gộp |
| MD-299 | Còn. P-F88 hàng 24, #1706 |
| MD-300 | Còn. P-G73 làm được ngay, chưa có người nhận |

Đã có nơi nhận nên không ghi lại: hộp «Đã phục hồi» bật lên khi đang viết (P-K34), nút chính ở màn kho hỏng và hộp che lối phục hồi của Chương hỏng (P-G97, P-G92 ca 3b), nhật ký viết sau phục hồi (P-G65), đầu trang Dữ liệu chưa nói tới lượt ngừng gõ 10 phút (P-F94 hàng 29), mất điện làm hỏng sổ kho (P-C47), một bản sao lưu cũ hỏng làm dừng cả lượt (P-G59).
