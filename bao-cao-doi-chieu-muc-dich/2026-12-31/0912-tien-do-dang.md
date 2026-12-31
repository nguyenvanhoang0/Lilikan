# Đối chiếu mục đích · Đăng kỳ, tiến độ từng Chương, bản nào đã đăng ở đâu · 2026-12-31 09:12

- **Tạo lúc** 2026-12-31 09:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 8:15](../2026-12-30/0815-tien-do-dang.md).
- **Main** c49a9a5c210d63b3b12a1fef75d14b928e3af7ec · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Lõi của các mục cũ đã xong (P-G22), màn thì chưa (P-F57). Chỗ lệch mới nặng nhất: sửa một câu trong Chương đã xác nhận sẵn sàng, thì Kho không còn ghi được lần đăng cho đúng bản đó và không nói vì sao. 0 🔴, 3 🟠, 0 🟡, không có câu hỏi mới, 2 câu còn chờ.

**Cách kiểm.** Màn thật trên `main`, Chromium 1440x900, bộ lệnh mẫu của app. Lượt đọc của bộ mẫu chỉ trả bản mới nhất, nên lúc thử có chèn thêm bản mà mốc sẵn sàng hay lần đăng đang trỏ tới, đúng như lõi trả. Hai ca tạm trên lõi thật (Linux), viết trong một bản chép ngoài repo, xác nhận lõi trả như vậy.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; cửa sổ dưới 1440 px; nhiều ngôn ngữ; Đăng kỳ tắt. Phần của P-F57, P-F46, P-F05, P-E91 chỉ đọc phiếu vì chưa làm. Số lần bấm cho 28 và 16 Chương ở MD-252 là nhân từ một Chương, không bấm thật cả loạt.

**Hai kiểu tác giả đã đi thử** («HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`): người vừa viết vừa đăng, giữ kho Chương (HS `:99`); và người viết theo mạch, đã đăng rồi quay lại sửa (HS `:270`). Người đã có sẵn nhiều Chương (Lilikan-doc `06:7`) chỉ thử việc đặt nhãn. Người dựng thế giới trước chưa có gì để đăng nên không đi.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Xác nhận Chương 1 sẵn sàng, mở Kho, ghi lần đăng | ghi được | Không |
| Như trên, nhưng viết thêm một câu trước khi ghi | «Ghi lần đăng» mờ, «Bản v1» không được chọn, không có câu nào | Có (MD-250) |
| Đăng xong, sửa một câu độc giả báo, mở Tiến độ | màn y như lúc chưa sửa | Có (MD-251) |
| Đặt «Đã biên tập» cho một Chương ở trang Quyển | 2 lần bấm; không chọn được nhiều Chương | Có, khi còn 27 Chương nữa (MD-252) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng; mong muốn 2 và 4 nói rõ thêm. «LD» là Lilikan-doc `nghien-cuu/`; «09» là `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`; «TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đăng kỳ vừa đăng xong cần ghi đúng bản nào đã đăng ở đâu, để sau này mở lại được đúng chữ đó | LD `01:103`, `01:107`; TH `:155-158`; 09 `:1202` | **Đạt một phần** | Lõi đã có bản cuối mỗi buổi, sửa và bỏ lần ghi nhầm. Màn: P-F57. Còn hở khi ghi từ Kho: MD-250. Mở lại: P-F46 |
| 2 | Tác giả giữa hai kỳ, hoặc lúc tạm nghỉ, cần biết kho còn bao nhiêu Chương đăng được ngay, để giữ lịch | LD `01:69`, `01:75`, `01:105`; 09 `:1204` | **Đạt một phần** | Tách bản cập nhật: P-F57 Phần 2. Kho không biết Chương đã sửa sau khi xác nhận: MD-250 |
| 3 | Tác giả truyện dài cần thấy ba tiến độ viết, biên tập, đăng tách nhau, để biết tác phẩm đang ở đâu | LD `01:103`; 09 `:1095`, `:1198-1204` | **Chưa tới** | P-F57 Phần 2. Đặt nhãn cho nhiều Chương: MD-252 |
| 4 | Tác giả sửa Chương đã đăng cần biết Chương nào nay khác bản trên mạng, để đăng lại đủ | LD `01:103`; HS `:66`, `:69`; 09 `:1095` | **Thiếu** | MD-251; P-F57 chỉ nhận Chương đã xác nhận sẵn sàng lại |
| 5 | Tác giả đăng nhiều nơi hoặc đổi nền tảng cần theo dõi riêng từng nơi mà không mất lịch sử | LD `01:75`; 09 `:1192`, `:1206` | **Chưa tới** | Đổi tên, đổi nơi: P-F57 ca 5. Nhiều nơi cùng lúc: câu 14 Kế hoạch |
| 6 | Tác giả có lịch cần thấy ngày tới hạn, và app không tự coi là đã đăng | LD `01:72`; HS `:99`; 09 `:1206` | **Chưa tới** | Kế hoạch đợt 6, «M9 bước 2» |
| 7 | Tác giả đã đăng nhiều Chương trước khi dùng Lilikan cần ghi lại việc đó, kể cả khi không còn đúng bản | LD `06:7`; 09 `:1202`; HS `:272` | **Chưa tới** | P-F57 ca 4, lõi đã có. «Chưa rõ bản»: câu 13 Kế hoạch |

## Phát hiện

### MD-250 · 🟠 · Sửa một câu sau khi xác nhận sẵn sàng thì Kho không ghi được lần đăng cho đúng bản đó, và không nói Chương đã đổi

- **Tài liệu muốn:** Sẵn sàng đăng ghi «trên đúng Chapter, nhánh, ngôn ngữ và mốc nội dung» (09 `:1200`); «cần nhận đúng chương và phiên bản» khi đăng web (LD `01:103`).
- **Hiện đang:** thử: xác nhận Chương 1 sẵn sàng, viết thêm một câu, mở Kho › «Ghi lần đăng…». Hộp có đúng một nút «Bản v1» không được chọn, «Ghi lần đăng» mờ, không câu nào giải thích. Bấm «Bản v1» thì ghi được, nhưng lệnh gửi đi mang bản **vừa sửa**, không phải bản đã xác nhận; hai bản cùng tên «v1». Hàng ở Kho vẫn ghi «Bản đã xác nhận sẵn sàng», không có dấu nào về câu vừa thêm.
  - Nguyên nhân: Kho đưa vào hộp đúng bản đã xác nhận (`ProgressPage.svelte`, `stockRows`), còn hộp chỉ nhận bản mới nhất của mỗi phiên bản (`RecordDialog.svelte`, `revisions` lọc `pickable`).
  - P-F57 làm xong vẫn còn: ô bản đổi sang danh sách `saves`, là bản cuối mỗi **buổi**. Ca tạm trên lõi: xác nhận lúc 21:00, viết tiếp tới 21:10 cùng buổi, thì `saves` chỉ có bản 21:10; bản đã xác nhận không nằm trong đó.
  - Cũng trên lõi: đặt Chương đó về «Đang viết» để viết lại thì nhãn đổi, mà Kho vẫn đếm nó.
- **Tác giả gặp gì:** tối thứ Hai chốt Chương 12, xác nhận sẵn sàng, rồi tiện tay thử một đoạn kết khác. Thứ Sáu đăng đúng bản đã chốt (P-F46 sẽ mở được bản đó từ Kho), bấm ghi thì nút mờ. Bấm thử «Bản v1» cho sáng lên, thế là app giữ đoạn kết đang thử làm chữ đã đăng, đúng cái sai của MD-116. Người định nghỉ hai tuần thì thấy «16 trong kho» mà không biết ba Chương trong đó đang viết lại dở.
- **Đề xuất nhỏ nhất:** ghi từ Kho thì ô bản luôn có bản đã xác nhận, chọn sẵn, ghi «v1 · đã xác nhận sẵn sàng», dù bản đó không có trong `saves`. Hàng ở Kho thêm «Đã sửa sau khi xác nhận» khi bản mới nhất khác bản đã xác nhận, kèm «Xác nhận lại bản mới». Chương đã đặt về «Đang viết» thì hàng ghi thêm «Đang viết lại»; số trong kho giữ cách đếm của 09.
- **Phiếu hoặc bảng phải đổi:** P-F57, thêm hai ca (một ở Phần 1, một ở Phần 2). `readiness` và `revisions` của lượt đọc đã đủ dữ liệu cho phần chọn bản, trừ **giờ lưu** của bản đã xác nhận; muốn hiện giờ thì lượt đọc thêm một trường. Nên xong trước hoặc cùng P-F46.
- **Ai quyết:** TL.

### MD-251 · 🟠 · Sửa Chương đã đăng xong thì không nơi nào nói Chương nào nay khác bản trên mạng

- **Tài liệu muốn:** «Chương đã đăng vẫn có thể có bản sửa sau công bố» (LD `01:103`). Tiến độ phát hành có mức «có bản sửa sau phát hành» (HS `:66`). «Biết tác phẩm đang ở đâu» gồm «số đã đăng, phần đang sửa tiếp» (09 `:1095`).
- **Hiện đang:** thử: ghi lần đăng Chương 1, viết thêm một câu, mở lại Tiến độ. Hàng vẫn là «Đã đăng bản v1», phần chi tiết vẫn «Bản đã công bố giữ mốc riêng; bản đang viết có tiến độ riêng.» Ca tạm trên lõi: `published` đúng, `readiness` trống, số bản cập nhật bằng 0. Nhãn «chờ đăng» của P-F57 Phần 2 ca 3 theo 09 `:1202`, chỉ có khi tác giả tự xác nhận sẵn sàng lại từng Chương: thêm 3 lần bấm mỗi Chương, và phải nhớ là đã sửa Chương nào. P-F46 cho so sánh, nhưng phải mở từng Chương.
- **Tác giả gặp gì:** độc giả báo lỗi ở năm Chương rải từ 3 đến 41. Tối sửa trong Soạn thảo, hôm sau lên trang truyện sửa theo. Trong 41 Chương đều ghi «Đã đăng bản v1», không biết năm Chương nào vừa sửa; sót một Chương thì độc giả vẫn đọc bản sai mà app không nhắc.
- **Đề xuất nhỏ nhất:** Theo Chương thêm vào dòng phụ «Đã đăng v1 · đã sửa sau khi đăng», và một nhóm lọc được các Chương đó. Chỉ là dấu báo, không tính vào kho, không vào Cần xử lý; nhãn «chờ đăng» giữ đúng nghĩa của 09. So theo nội dung, để sửa rồi hoàn tác về như cũ thì không báo. Ghi lần đăng mới là dấu tự hết.
- **Phiếu hoặc bảng phải đổi:** P-F57 Phần 2 thêm một ca. Hợp đồng ở đó cấm giao diện tự suy cờ, nên cần một phiếu lõi cỡ S: lượt đọc của M9 trả thêm cờ này cho mỗi Chương. A26 mục 4, hàng «Theo Chương».
- **Ai quyết:** TL.

### MD-252 · 🟠 · Đưa truyện đã viết dài vào thì phải đặt nhãn từng Chương; phần này của MD-120 chưa phiếu nào nhận

- **Tài liệu muốn:** tệp thử đầu tiên là người «đã có nhiều chương» (LD `06:7`); ba tiến độ 60, 48, 32 phải tách nhau và đúng (LD `01:103`; 09 `:1204`).
- **Hiện đang:** MD-120 đã nêu cả nhãn Xong nháp, Đã biên tập, nhưng P-F57 ca 4 chỉ nhận lần **đăng** nhiều Chương. P-E11 `:118` và P-B88 `:67` để «nhiều Chương một lượt» ra ngoài. P-E91 cho chọn nhiều Chương ở trang Quyển, mà việc làm được chỉ là Dời. Thử: đổi nhãn một Chương là 2 lần bấm, trang Quyển không có ô chọn nhiều; xác nhận sẵn sàng là 3 lần bấm.
- **Tác giả gặp gì:** nhập 60 Chương từ Word (P-F66), ghi 32 Chương đã đăng bằng một lượt. Còn 28 Chương: P-F57 Phần 2 ca 6 ghi hết là «Đang viết», dù 16 Chương đã biên tập và 12 Chương xong nháp. Muốn số đúng thì bấm 56 lần, thêm 48 lần nếu 16 Chương kia đã sẵn sàng đăng. Bỏ dở thì màn nói «32 xong nháp» trong khi thật ra là 60.
- **Đề xuất nhỏ nhất:** thanh chọn nhiều Chương của P-E91 thêm «Đặt nhãn…» cho bốn nhãn viết, một thông báo, Hoàn tác cả lượt. Xác nhận sẵn sàng nhiều Chương để sau cũng được, vì kho thường thêm từng Chương.
- **Phiếu hoặc bảng phải đổi:** P-E91, phần chọn nhiều Chương; phiếu đó ghi «Không Rust», nên cần nói rõ gửi từng lệnh `lib_progress_confirm` hay viết phiếu lõi cỡ S cho cả lượt. A21.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Hai câu của lượt trước còn chờ, ở [Kế hoạch đợt 5 và 6](https://github.com/nguyenvanhoang0/Lilikan/blob/main/docs/phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md) mục 4. P-F57 đang «sẵn sàng», nên chốt trước khi có người nhận thì đỡ phải sửa hộp hai lần:

1. **Câu 13:** Chương đăng từ trước mà không còn đúng bản thì có cho ghi «Chưa rõ bản» không? **Đề xuất:** có. Chưa chốt thì người nhập truyện cũ gần như không dùng được «Ghi nhiều Chương»: bản nhập vào đều mới hơn ngày đăng, nên ca 4 của P-F57 để trống ô bản ở mọi Chương và bắt chọn từng cái.
2. **Câu 14:** Bản đầu có ghi được nhiều nơi đăng cùng lúc không? **Đề xuất:** có; lịch đăng, gỡ và đăng lại vẫn để sau.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-116, MD-117, MD-119, MD-120, MD-123 | **Còn ở màn.** Lõi xong ở P-G22 (#1423); màn chờ P-F57, chưa có người nhận. Phần đặt nhãn của MD-120 tách thành MD-252 |
| MD-122 | **Còn một phần.** Lõi đã trả nhãn đặt gần nhất (thử: đặt lại «Đang viết» thì đọc ra «Đang viết»). Chương chưa đặt nhãn vẫn «Dự kiến» ở trang Quyển, «Chưa có nhãn» ở Tiến độ: P-F57 Phần 2 ca 6 |
| MD-118, MD-121 | **Còn**, chờ P-F57 |
| MD-124 | **Còn**, P-F05 ca 1b, chờ P-F63 (#1521) |
| MD-125 | **Còn**: đã có dòng ở Kế hoạch đợt 6; câu về ngày lịch trong hộp vẫn hiện, P-F57 bỏ |

Đã có nơi báo nên không ghi mã mới: số Chương lúc đăng không được lưu, trong khi 09 `:1210` nói «số đã đăng giữ» và HS `:270` cần biết «thứ tự cũ ra sao» (#409 · 29/12 23:30 mục 7). Tới sha trên, `pub_records` vẫn chưa có cột này và mình chưa thấy phiếu nào nhận. P-F13 đang sẵn sàng làm, và mỗi lần đăng ghi từ nay tới lúc sửa đều thiếu số.
