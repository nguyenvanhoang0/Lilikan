# Đối chiếu mục đích · Cảnh, Arc, thứ tự kể và thứ tự xảy ra · 2026-12-31 02:19

- **Tạo lúc** 2026-12-31 02:19 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 1:15](../2026-12-30/0115-timeline.md).
- **Main** e3fdc46291be62343f4af84c714510533f0213a5 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Lỗi đỏ của lượt trước đã hết: cảnh đã viết nằm đúng dưới Chương, bấm là mở đúng đoạn. Chỗ lệch nặng nhất còn lại: xóa một cảnh rồi mà app vẫn đòi «gắn lại» cảnh đó. 0 🔴, 4 🟠, 1 🟡, nhắc lại hai câu hỏi.

**Cách kiểm.** App chạy trên Chromium 1440x900 với cầu mẫu, làm từ Truyện trống: viết ba Chương, đánh dấu ba cảnh (một cảnh hồi tưởng), mở Timeline, tạo hai Arc, đổi chỗ Chương, xóa cảnh, mở cảnh từ Timeline. Lõi thật (Linux): hai ca thử tạm trong bản sao ngoài repo, không đưa lên.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; bàn phím; PR nháp #1557 (P-F27), #1462 (P-G36) chỉ đọc phiếu và phần mã đổi; trục thế giới (P-E40 còn `cho`).

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, đánh dấu cảnh sau khi viết (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người viết đăng kỳ, lập kế hoạch gần rồi thêm Chương dần (HS `:92`). Người lập dàn ý trước chưa đi lại trọn đường, vì P-F27 đang làm; chỉ xem lại cột cạnh bản văn.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đánh dấu ba cảnh ở hai Chương rồi mở Timeline | «1.1», «1.2», «2.1» đúng chỗ; bấm thì mở Chương và tô đúng đoạn | Không |
| Tìm lại cảnh hồi tưởng vừa đánh dấu | Loại đã chọn không hiện ở Timeline | Có (MD-219) |
| Bỏ một cảnh, giữ chữ | Hộp hỏi không nói chữ còn hay mất | Có (MD-222) |
| Bỏ một cảnh cùng đoạn chữ của nó (lõi) | Việc «Cần gắn lại» của cảnh đã xóa vẫn mở | Có (MD-220) |
| Viết thêm một Chương cho Arc đang dở | 8 lần bấm, bắt đầu từ trang Truyện | Có (MD-221) |
| Đổi chỗ Chương có cảnh | Cảnh đi theo Chương, số thành «3.1»; hộp xem trước nói ngược lại | Có (MD-223) |

## Mong muốn và hiện trạng

Sáu mong muốn của lượt trước, đọc lại nguồn, vẫn đúng; thêm mong muốn 7. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» ở `docs/hien-hanh/`; «TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Người lập dàn ý, khi chưa có Chương, cần dựng chuỗi cảnh và đổi được về sau, để có khung trước khi viết | TH `:134`; HS `:89`, `:117` | **Chưa tới** phần xếp lại: P-F27, PR #1557 | MD-57 |
| 2 | Tác giả đang viết cần nhìn dàn ý cạnh bản văn, rồi gắn phần đã viết vào đó, để biết còn gì phải viết | TH `:135`, `:136` | Phần nhìn **đạt**, có tóm tắt; phần gắn **thiếu** ở màn | MD-59 xong; MD-58 |
| 3 | Người viết theo mạch cần đánh dấu cảnh từ chữ đã viết, sửa hay bỏ đi mà không bị phiền, để giữ mạch viết | TH `:54` đến `:59`; HS `:90`, `:97` | Đánh dấu **đạt**; sửa chữ **chưa tới** (P-G36, #1462); bỏ cảnh **sai** | MD-220, MD-222 |
| 4 | Tác giả truyện dài cần xem cả Truyện theo thứ tự kể tới từng cảnh và mở đúng chỗ, để tìm lại và sửa cấu trúc | 09 `:830`, `:841` đến `:845`, `:910` | **Đạt** | MD-56, MD-60 xong |
| 5 | Tác giả cần gắn Arc theo Chương hoặc cảnh, chồng lấn được, để theo một chặng qua nhiều Quyển | 09 `:831`, `:847`; 02 `:51`, `:58` | **Đạt một phần** | MD-221; cảnh vào Arc ở P-F27 |
| 6 | Tác giả kể phi tuyến cần tách thứ tự kể với thứ tự xảy ra, tìm được chỗ hồi tưởng, kể cả khi chỉ biết trước, sau | HS `:96`; LD `06:47`; 09 `:875`, `:953` | **Chưa tới** (P-E40, P-T24); **thiếu** cách ghi trước, sau và cách nhận ra cảnh hồi tưởng | MD-62, MD-219 |
| 7 | Tác giả sắp lại Chương sau khi viết cần biết điều gì đổi, điều gì giữ, để dám dời | LD `06:56`; 09 `:834`, `:890` | **Đạt một phần**: dời đúng, câu giải thích sai ý | MD-223 |

## Phát hiện

### MD-219 · 🟠 · Đánh dấu cảnh là «Hồi tưởng» nhưng Timeline không cho thấy

- **Tài liệu muốn:** xem theo thứ tự kể để «tìm hồi tưởng hoặc lần thuật lại» (09 `:875`). P07 chốt «Tô màu theo: Loại cảnh…, chú giải bấm vào để lọc» và «Cảnh mang icon theo loại» (`docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md:235`, `:238`; A1.2 #55).
- **Hiện đang:** hộp tạo cảnh và hộp Sửa đều hỏi loại (P-F14 hàng 5). `tl_narrative_list` có trả `type_code`, nhưng `SceneRow.svelte` chỉ vẽ số, tên, tóm tắt. Thử: tạo «Cha đi biển» loại «Hồi tưởng»; ở Timeline nó giống hệt cảnh thường. Loại chỉ hiện ở cột cạnh bản văn, từng Chương một. #1557 không đổi chỗ này; không phiếu nào, không hàng nào của bảng đợt 6 nhận.
- **Tác giả gặp gì:** Truyện 60 Chương có bảy cảnh hồi tưởng. Muốn đọc lại riêng chúng để xem có mâu thuẫn không, tác giả mở Timeline và phải nhớ tên, hoặc mở hộp Sửa từng cảnh. Vì chưa ghi được «trước, sau» (câu 2), loại cảnh đang là dấu duy nhất của hồi tưởng.
- **Đề xuất nhỏ nhất:** ghi tên loại ở dòng phụ của cảnh khi có, bỏ qua «Hành động» vì là mặc định. Thêm một ô lọc «Loại cảnh» cạnh «Chỉ hiện Arc này», dùng chung cách ẩn dòng của P-F27. Màu và icon để sau.
- **Phiếu hoặc bảng phải đổi:** Phần 2 của P-F27 (chưa bắt đầu), hoặc một phiếu cỡ S ngay sau; A25 mục 1. Phần tô màu theo lớp: thêm vào hàng «M4 bước 3» của Kế hoạch đợt 6.
- **Ai quyết:** TL.

### MD-220 · 🟠 · Cảnh đã xóa vẫn đòi «Cần gắn lại»

- **Tài liệu muốn:** «Không làm phiền khi viết» (HS `:97`); sửa chữ bình thường không được tạo cảnh báo neo hỏng (TH `:59`). Xóa cảnh là đưa vào Lưu trữ như mọi loại mục (A25 `:304`).
- **Hiện đang:** hai ca thử ở lõi thật. (a) Xóa cảnh, rồi xóa đoạn chữ của nó và lưu: sinh một việc `anchor_relink` **mới**, đang mở, cho cảnh đang ở Lưu trữ. (b) Xóa đoạn chữ trước, rồi xóa cảnh: việc cũ **vẫn mở**. `anchor_save.rs:92` mở việc mà không xem cảnh còn dùng không; `archive_scene` không đóng việc. Hàng hiện «Cần gắn lại đoạn cho cảnh · Trong Lưu trữ». P-F67 ca 4 chỉ cho nút mở trang Lưu trữ; P-G36 không nhắc cảnh ở Lưu trữ.
- **Tác giả gặp gì:** cắt bỏ tám cảnh thừa của Quyển 1, cả cảnh lẫn chữ. Cần xử lý có thêm tám việc đòi gắn lại đúng những thứ vừa cố ý bỏ, và số ở thanh trạng thái tăng thêm tám.
- **Đề xuất nhỏ nhất:** cảnh ở Lưu trữ thì vẫn ghi dấu mất chỗ nhưng không mở việc; xóa cảnh thì app tự đóng việc của nó. Lấy cảnh lại mà vẫn mất chỗ thì mở việc, theo Bất biến 2 của P-G37 («app tự đóng thì mở lại được»).
- **Phiếu hoặc bảng phải đổi:** Phần 2 của P-F67 (lõi, còn `cho`): thêm một Bất biến và hai ca. Không cần chạm #1462.
- **Ai quyết:** TL.

### MD-221 · 🟠 · Chương viết thêm không vào Arc đang dở, và nhìn Chương không biết nó thuộc Arc nào

- **Tài liệu muốn:** Arc có «mốc mở/khép nếu có» (09 `:843`), trạng thái «bắt đầu, phát triển, đã khép» (02 `:58`); «Hai Arc chồng lấn… đều hiển thị đúng thứ tự» là ca đạt của bước 1 (09 `:910`). Người viết cuốn chiếu «thêm/chuyển các chương tương lai thường xuyên» (HS `:92`).
- **Hiện đang:** Chương mới không tự vào Arc, đúng như đã chốt ở P-B70 `:55`. Nhưng lối thêm tay dài: từ trang Truyện là Timeline › ⋯ › Arc… › ⋯ của Arc › Sửa Arc… › Từ Chương › chọn › Lưu, tám lần bấm cho một Chương. Dòng Chương không có menu. P-F27 thêm «Thuộc Arc…» cho **cảnh**, không cho Chương. Mỗi lần chỉ tô một Arc: Chương 2 nằm ở cả «Lá thư» và «Mùa lũ» thì chỉ hiện tên Arc đang chọn, đóng cột thì không hiện gì. Mốc mở, khép được P-B43 `:83` để cho «phiếu lệnh sau», không phiếu nào nhận.
- **Tác giả gặp gì:** đăng mỗi tuần hai Chương, Arc «Mùa lũ» đang chạy từ Chương 20. Sau hai tháng, cột vẫn ghi «Chương 20–24» vì tác giả quên thêm. Nhìn vào tưởng chặng đã khép ở Chương 24, và lọc theo Arc thì thiếu mười sáu Chương.
- **Đề xuất nhỏ nhất:** dùng lại hộp «Thuộc Arc…» của P-F27 cho Chương: ⋯ của dòng Chương ở Timeline. Hộp đó cũng trả lời «Chương này thuộc những Arc nào». Chương mới vẫn không tự vào Arc.
- **Phiếu hoặc bảng phải đổi:** một hàng ở Phần 2 của P-F27, làm khi #1557 còn mở là rẻ nhất. Mốc mở, khép: ghi vào hàng «M4 bước 3» của đợt 6.
- **Ai quyết:** TL.

### MD-222 · 🟠 · Hộp «Xóa cảnh» không nói chữ trong Chương còn nguyên

- **Tài liệu muốn:** A25 viết sẵn câu này: «Chữ trong bản văn giữ nguyên. Cảnh vào Lưu trữ; các mục dưới mất neo tới cảnh này.» (`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html:686`). A11 `:49` cũng ghi «Không xóa văn bản».
- **Hiện đang:** hộp chỉ có «Cảnh vào Lưu trữ, khôi phục được.» (`timeline/vi.json:44`), dùng cho cả Timeline và cột cạnh bản văn. Hộp xóa Arc thì có «Chương và cảnh giữ nguyên.» (`:40`).
- **Tác giả gặp gì:** đánh dấu nhầm 1.200 chữ thành một cảnh, muốn bỏ dấu. Hộp nút đỏ hỏi «Xóa cảnh «Ra bến»?» và nói «vào Lưu trữ». Tác giả tưởng 1.200 chữ sẽ rời Chương nên bấm Hủy, để nguyên cảnh sai.
- **Đề xuất nhỏ nhất:** cảnh đã có bản văn thì ghi «Chữ trong Chương giữ nguyên. Cảnh vào Lưu trữ, khôi phục được.» Cảnh dự kiến giữ câu như nay.
- **Phiếu hoặc bảng phải đổi:** một câu ở Phần 2 của P-F27, cùng chỗ với câu xóa Arc (HD-176).
- **Ai quyết:** TL.

### MD-223 · 🟡 · Hộp đổi chỗ Chương nói «Cảnh có neo không tự dời đoạn văn.»

- **Tài liệu muốn:** trước khi dời phải «hiển thị phần bị chạm và đích» (`docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md:242`); cảnh nằm trong Chương (09 `:847`).
- **Hiện đang:** đổi chỗ hai Chương liền nhau thì hộp luôn kèm câu này (`structure/vi.json:105`, `MovePreview.svelte:101`), kể cả Truyện chưa có cảnh nào. Câu có trong A21 `:57`; F5 `:101` dùng nó cho việc đổi thứ tự **cảnh**. Thử: đổi Chương 3 lên trước Chương 2, cảnh «2.1 · Cha đi biển» đi theo Chương thành «3.1», không có gì phải làm thêm.
- **Tác giả gặp gì:** đổi chỗ hai Chương có chín cảnh, đọc câu này rồi tưởng cảnh ở lại chỗ cũ và phải tự dời từng cái.
- **Đề xuất nhỏ nhất:** bỏ câu này ở hộp đổi chỗ Chương, hoặc thay bằng «Cảnh đi theo Chương.» khi Chương có cảnh.
- **Phiếu hoặc bảng phải đổi:** P-F74 Phần 2 (đang sửa câu ở hộp Dời); A21 mục 1.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Hai câu của lượt 30/12 1:15 **chưa có trong danh sách chờ chốt** ở Kế hoạch đợt 5 và 6 mục 4 (23 câu, không câu nào nói tới), nên có thể chủ dự án chưa được hỏi. TL chép sang giúp.

1. **Gắn đoạn vừa viết vào một cảnh dự kiến có sẵn: để ở mức Cơ bản được không?** Điều mới: P-F67 Phần 2 ca 2b đã nhận phần lõi (gắn cảnh dự kiến vào vùng chọn, giữ tóm tắt, Arc). Chỉ còn thiếu lối bấm ở thanh nổi. **Đề xuất:** có; hộp «Tạo cảnh từ vùng chọn» thêm ô chọn «Cảnh mới» hoặc một cảnh dự kiến. Chia một cảnh ra nhiều phần vẫn ở Nâng cao.
2. **Bản đầu có ghi được «cảnh này xảy ra trước cảnh kia» mà không cần ngày giờ không?** **Đề xuất:** có. Để sau bản đầu thì MD-219 càng cần, vì loại «Hồi tưởng» là cách duy nhất để đánh dấu.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-56, MD-60 | **Đã sửa**, P-F26 (#1424). Đã thử trên cầu mẫu; ca thử lõi của phiếu không chạy lại |
| MD-59 | **Đã sửa**, P-F14 (#1425). Cột hiện tóm tắt của cả sáu cảnh dự kiến |
| MD-57, MD-61, MD-63, MD-64 | **Còn** trên `main`. Phần 1 của P-F27 đã làm ở PR nháp #1557; sự kiện ở Timeline độc lập chờ P-T24 |
| MD-58 | **Còn**, câu 1. Phần lõi đã có chỗ ở P-F67 |
| MD-62 | **Còn**, câu 2 |
| MD-65 | **Còn**, đã vào Kế hoạch đợt 6 (M4 bước 3) |

Đã có nơi nhận nên không ghi lại: sửa một chữ là cảnh mất chỗ (P-G36), gắn lại cảnh (P-F67), chỗ tô kẹt sau khi rời bài và lối về «← Truyện» (P-F71), Arc tên dài ở dòng Chương (P-F27 Phần 2).
