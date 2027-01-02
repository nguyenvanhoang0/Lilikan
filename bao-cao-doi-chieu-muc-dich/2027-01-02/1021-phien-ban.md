# Đối chiếu mục đích · Viết lại mà không sợ mất bản cũ, bản gửi đi và bản đang sửa · 2027-01-02 10:21

- **Tạo lúc** 2027-01-02 10:21 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 8:17](../2027-01-01/0817-phien-ban.md).
- **Main** 2f4d6bbf001283d36f07f0e5f52345eb42f28d50 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Bỏ bản viết lại để về v1 thì chữ về đủ, nhưng tên đã nối vào Wiki ở các đoạn từng viết lại thì mất chỗ và không tự về. 1 🔴, 2 🟠, 1 🟡, 0 câu hỏi mới, 2 câu nhắc lại.

**Cách kiểm.** Màn: app trên Chromium với bộ lệnh mẫu, 1.440 x 900 và 1.900 x 900, ở `main` sau khi P-F46, P-F44, P-A99 đã gộp. Lõi: hai ca tạm trong bản sao ngoài repo (Linux), đi qua đúng `ver_create`, `ver_set_working`, `ver_restore` và đường lưu thật; cũng là các hàm mà lệnh Tauri gọi.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; Word thật; Telex, VNI; nhánh truyện; phiên bản của bản dịch và của bài Wiki; lượt dọn chạy nền (P-G70 chưa có mã).

**Hai kiểu tác giả đã đi thử**, theo `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md` (viết tắt «HS»): người viết rồi sửa (`:97`), chỉ có một nháp rời rồi một Chương; và người gửi bản đọc thử, nhận góp ý nhiều vòng (`:100`), ghim v1 làm bản chính.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Nháp rời ở Thư viện: gõ, «Tạo phiên bản…» | có v1, v2 như ở Chương | Không |
| Viết lại ở v2, thấy một đoạn của v1 hay hơn: So sánh, chép đoạn «Bớt», đóng, dán vào v2 | 6 thao tác, đúng chữ; cả hai bề rộng | Không |
| Viết lại hết ở v2, mở mốc của v1, «Khôi phục…» | đúng chữ; Ctrl+Z ngay sau đó không làm gì | Có (MD-423) |
| Ghim v1, viết v2, sang Tìm kiếm rồi bấm Esc | về v1, gõ không ra chữ | Có (MD-421) |
| Ba bản: v1 gửi chị Lam, v2 sửa theo góp ý, v3 đang viết; muốn xem v1 và v2 khác gì | không có lối; chỉ so được với v3 | Có (MD-422) |
| Bỏ v2, «Viết bản này» ở v1 (lõi) | chữ đúng; tên đã nối mất chỗ, cảnh báo mất chỗ | Có (MD-420) |

## Mong muốn và hiện trạng

Đọc lại nguồn trước khi xem màn. «LD» là Lilikan-doc `nghien-cuu/`; «09», «10», «16» ở `docs/hien-hanh/`; «17» là `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết lại một nháp thô cần một bản mới có tên, bản cũ còn nguyên | LD `01:50`; 09 `:451`, `:1251` | **Đạt** | Hộp nói rõ bản nào giữ, bản nào viết tiếp, đặt tên được cả hai |
| 2 | Tác giả sửa hỏng cần quay lại bản trước, hay chỉ một đoạn, và tự quyết giữ bản nào lâu | LD `01:103`, `01:107`; 17 `:272` | **Đạt một phần** | Một đoạn: đạt. Cả bản: chữ đạt, MD-423. Giữ lâu: P-G86 |
| 3 | Tác giả đổi bản cần «giữ neo vào cảnh, Wiki hoặc ghi chú» | LD `01:103`; 09 `:1251` | **Sai** với tên đã nối; cảnh **Đạt một phần** | MD-420 |
| 4 | Tác giả sửa xong cần thấy hai bản khác nhau chỗ nào | 09 `:453` | **Đạt** với bản đang viết; hai bản cũ **Thiếu** | Tô đúng chữ khác; MD-422 |
| 5 | Tác giả đã đăng hay gửi một bản và đang sửa bản mới cần tra rồi trở lại đúng bản đang sửa | 16 `:91`; 09 `:269`; 10 `:124` | **Đạt một phần** | Mở lại app: về đúng v2. Trở lại từ màn khác: MD-421. Mở từ cảnh: P-F99 |
| 6 | Tác giả đã đăng cần đọc lại đúng bản đã đăng | 09 `:270`; LD `01:107` | **Đạt** | P-F46 ca 1, 3 |
| 7 | Tác giả gửi bài cho người đọc thử cần biết đã gửi bản nào cho ai | 10 `:87`, `:100`; LD `01:137` | **Chưa tới** | P-F48, sau P-G52 |

## Phát hiện

### MD-420 · 🔴 · Bỏ bản viết lại, về v1: tên đã nối ở các đoạn từng viết lại mất chỗ và không tự về

- **Tài liệu muốn:** lúc biên tập và phục hồi, cần «nhận đúng chương và phiên bản, giữ neo vào cảnh, Wiki hoặc ghi chú» (LD `01:103`). «Định danh và liên kết vẫn theo cùng bản» (09 `:1251`). P-G36 ca 11 (`:54`): «Khôi phục mốc cũ, đổi phiên bản: như lượt lưu».
- **Hiện đang:** chỉ lưu và Khôi phục mới dò lại chỗ gắn (`n3_editor/mod.rs:452`, `:566`). «Viết bản này» (`ver_set_working`, `n4_versions/main_version.rs:108`) và «Viết bản mới từ đây…» (`ver_create`, `n4_versions/create.rs:83`) thì không. Thử ở lõi: v1 có một tên đã nối và hai cảnh; tạo v2, viết lại mất các đoạn đó, rồi về bản v1 bằng ba lối:

  | Lối về | Ngay sau khi về | Sau khi gõ thêm một chữ và lưu |
  |---|---|---|
  | «Khôi phục…» mốc của v1 | tên và cảnh về đủ | (không cần) |
  | «Viết bản này» ở v1 | tên mất chỗ; 2 việc «Cần gắn lại» | cảnh về; **tên vẫn mất** |
  | «Viết bản mới từ đây…» | như trên | cảnh về; **tên vẫn mất** |

  Tên không về vì P-G03 (Bất biến 1) chỉ gắn lại khi chính lượt lưu đó đưa chữ trở về. Ở hai lối này, chữ đã có sẵn từ lúc đổi bản nên lượt lưu sau không tính. Gõ thêm ngay trong đoạn đó cũng không về.
- **Tác giả gặp gì:** Chương 12 đã xác nhận 40 chỗ nhắc nhân vật. Viết lại ở v2 hai tuần, không ưng, bấm «Viết bản này» ở v1 để viết tiếp bản cũ. Chữ v1 còn nguyên từng dấu, nhưng ở mọi đoạn từng viết lại, chỗ nhắc đã xác nhận thành «mất chỗ», phải gắn lại từng chỗ (màn gắn lại còn chờ P-E47, P-E48). App vừa nói «v1 giữ nguyên như bây giờ».
- **Đề xuất nhỏ nhất:** `ver_set_working` và `ver_create` dò lại chỗ gắn trong cùng giao dịch, so bản **vừa rời** với bản vừa tới, như `with_restore` đang làm. Ca thử: ba lối về v1 cho cùng kết quả, cho cả tên và cảnh; đi v1 → v2 → v1 → v2 không mất thêm chỗ nào; Hoàn tác lượt tạo cũng vậy.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi mới cỡ S ở N3, N4. Nên có trước bản beta: chốt 2/1 10:07 (câu 5 của Kế hoạch) ghi còn lỗi mất dữ liệu đã ghi ở Wiki mà không Hoàn tác được thì chưa phát hành.
- **Ai quyết:** TL.

### MD-421 · 🟠 · Ghim v1, đang viết v2: rời Soạn thảo rồi trở lại là ra v1, gõ không ra chữ

- **Tài liệu muốn:** «Với vùng viết, trở về đúng Doc, **revision** và vị trí tương ứng» (16 `:91`). «Trở lại vùng viết» phải về «đúng con trỏ» (P-E81 ca 1).
- **Hiện đang:** về đúng Chương nhưng sai bản. Đặt v1 làm bản chính, tạo v2, gõ, sang màn khác rồi quay lại:

  | Lối về | Ra |
  |---|---|
  | Thư viện › «Trở lại vùng viết» | v1, chỉ đọc |
  | Thư viện, Tìm kiếm, Cài đặt › lùi | v1, chỉ đọc |
  | Tìm kiếm › Esc | v1, chỉ đọc |
  | Đóng So sánh; đổi tab trong Soạn thảo; đóng app rồi mở lại | v2, gõ tiếp được |

  Khung dựng lại thì quên bản đang viết và mở như từ mục lục (`app/src/app/DocPane.svelte:473-494`). Chốt ở P-F46 ca 12c chỉ nói mở từ mục lục, trang Truyện, Mở nhanh. #1924 và #1916 vẫn giữ cách này (đọc mã). Đã thử trên bộ lệnh mẫu; lõi cũng trả bản chính khi không phải Viết tiếp (P-A61). Bản chính tự động thì không gặp.
- **Tác giả gặp gì:** v1 đã gửi biên tập nên ghim lại. Đang viết v2, sang Tìm kiếm xem tên con đò, Esc về, gõ tiếp: không ra chữ nào (đã thử). Trên màn là chữ của bản cũ, câu vừa viết biến đâu mất. Phải đọc dải báo rồi bấm «Mở v2», lần tra nào cũng vậy. Bấm nhầm nút bên cạnh, «Viết bản này», thì từ đó viết vào bản đã gửi.
- **Đề xuất nhỏ nhất:** «Trở lại vùng viết», Esc ở Tìm kiếm và lùi về vùng viết thì mở bản đang viết ở điểm Viết tiếp, dùng lại đường của nút «Mở v2». Mở từ mục lục, trang Truyện, Mở nhanh giữ như ca 12c.
- **Phiếu hoặc bảng phải đổi:** P-F99 thêm một ca; phiếu đó đang chờ P-F29, P-F67, mà lỗi này gặp hằng ngày, nên tách một phiếu S làm ngay thì hơn. Nếu chủ dự án đồng ý câu 1 dưới đây thì mọi người tạo phiên bản đều gặp.
- **Ai quyết:** TL.

### MD-422 · 🟠 · Không so được hai bản cũ với nhau

- **Tài liệu muốn:** PB-03, mức Cơ bản: «So sánh **hai bản**» (09 `:453`). Người nhận góp ý nhiều vòng cần biết mỗi vòng đã đổi gì (HS `:100`).
- **Hiện đang:** «So sánh» ở hàng và «So sánh với bản đang viết» ở khung mốc đều lấy bản đang viết làm một bên (P-B82 `:48`). Lệnh lõi `ver_compare` nhận hai mốc bất kỳ. Muốn xem v1 với v2 khi đang viết v3: «Viết bản này» ở v2, So sánh, đóng, rồi «Viết bản này» ở v3.
- **Tác giả gặp gì:** chị Lam đọc v1, tác giả sửa theo thành v2, nay viết lại kết ở v3. Chị hỏi «em đã sửa những gì chị góp?». So sánh v1 với v3 trộn cả phần kết mới vào. Đi đường vòng thì phải dời chỗ viết hai lần; quên lần thứ hai là chữ mới vào v2.
- **Đề xuất nhỏ nhất:** đầu khung So sánh, tên mỗi bên là một dropdown liệt kê các phiên bản; đổi thì so lại, chỗ viết giữ nguyên. Mặc định như nay.
- **Phiếu hoặc bảng phải đổi:** phiếu S sau bản beta, hoặc thêm một hàng vào P-F48, vì lúc đó cột có «Đã gửi chị Lam 18/11» và câu hỏi này tới ngay sau. Chưa có trong A24: ghi Chỗ lệch.
- **Ai quyết:** TL.

### MD-423 · 🟡 · Ctrl+Z ngay sau khi Khôi phục không làm gì

- **Tài liệu muốn:** «hoàn tác các thao tác có nghĩa» (10 `:87`). Cùng chuyện ở lượt chia Chương, P-F84 ca 9b đã cho Ctrl+Z chạy đúng Hoàn tác của lượt chia.
- **Hiện đang:** Khôi phục xong có thông báo kèm «Hoàn tác», tự ẩn sau 8 giây (`tham_so_mac_dinh.toml:69`). Bấm Ctrl+Z trong lúc đó: chữ không đổi, không câu nào (đã thử). Hết 8 giây thì phải tự tìm trong «Các mốc».
- **Tác giả gặp gì:** khôi phục nhầm mốc, phản xạ là Ctrl+Z, không thấy gì, tưởng bản viết lại đã mất. Chữ vẫn còn một mốc.
- **Đề xuất nhỏ nhất:** chưa gõ gì sau khi khôi phục thì Ctrl+Z chạy đúng Hoàn tác của lượt đó, dùng chung cách với ca 9b của P-F84.
- **Phiếu hoặc bảng phải đổi:** P-F84, hoặc P-G86 khi chạm khung mốc.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Hai câu cũ chưa trả lời:

1. **Câu 7 của Kế hoạch (từ 30/12 6:15):** đang viết dở v2 thì xuất, tìm, đếm chữ theo bản nào. **Đề xuất:** giữ như nay, hộp «Tạo phiên bản» có ô đánh dấu sẵn «Giữ v1 làm bản chính tới khi tôi đổi». Nếu đồng ý thì nên sửa MD-421 trước.
2. **Câu 8 (từ 30/12 6:15):** lưu một phiên bản có tên cho cả Truyện, ví dụ «Nháp 1». **Đề xuất:** có, sau bản đầu.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-99, MD-103 | Đã sửa từ trước |
| MD-100, MD-102, MD-104, MD-105, MD-106 | **Đã sửa 02/01**: P-F46 (#1678). MD-102, MD-105, MD-106 đã thử lại trên màn; MD-100, MD-104 theo bộ thử của app, 78 trên 78 ca đạt |
| MD-243, MD-244 | **Đã sửa 02/01**: P-F46. Hộp Tạo có hai ô tên; đặt v1 làm bản chính vẫn viết ở v2. Phần trở lại từ màn khác là MD-421 |
| MD-101, MD-345 | Còn. P-F48 (`cho`), sau P-G52 |
| MD-245 | Còn. P-G52 (`san_sang`) |
| MD-246 | Lõi xong (P-A99). Câu ở hộp Khôi phục: P-F84 ca 12 |
| MD-342, MD-343 | Còn. P-G86 (`san_sang`), P-G70 chờ sau nó |
| MD-344 | Còn. P-F99 (`cho`) |

Đã có nơi nhận nên không ghi lại: dải báo bị cất khi Tập trung (P-F95 ca 4d); hộp Tạo đặt tên v1 lỗi sau khi v2 đã có (#409, 2/1 3:30); đổi tên hồ sơ không đụng v1 (P-F21). Hộp «Đặt làm bản chính» vẫn ghi «Mốc đã gửi… mở ở đúng phiên bản» dù chưa có chỗ ghi đã gửi: P-F48 làm cho câu đó đúng.
