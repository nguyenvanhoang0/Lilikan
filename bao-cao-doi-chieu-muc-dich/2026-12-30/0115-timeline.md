# Đối chiếu mục đích · Cảnh, Arc, thứ tự kể và thứ tự xảy ra · 2026-12-30 01:15

- **Tạo lúc** 2026-12-30 01:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 40cabab0fbf847e7358fa7c74b5e3f188c9dcb41 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: trên kho thật, cảnh đã viết hiện ở Timeline với nhãn «Dự kiến», dồn xuống cuối Quyển theo thứ tự tạo, không nằm ở Chương của nó. 1 🔴, 6 🟠, 3 🟡, 2 câu hỏi.

**Cách kiểm.** App chạy trên Chromium 1440x900 với cầu mẫu: trang Timeline, cột Timeline cạnh bản văn, thanh nổi, hộp Arc, Timeline độc lập. Lõi thật (Linux): một ca thử tạm trong bản sao ngoài repo, không đưa lên. Lịch, giờ của cảnh và Sự kiện chưa nối vào app thật nên chỉ đọc phiếu, thiết kế và mã.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; bàn phím; màn mẫu `#/p/world-time`; Truyện dài hàng trăm Chương.

**Hai kiểu tác giả đã đi thử.** Người lập dàn ý trước, chưa có Chương nào (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:89`, `:117`, viết tắt «HS») và người viết theo mạch, đánh dấu cảnh sau khi viết (HS `:90`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Truyện trống, lập ba cảnh dự kiến ở Timeline | mỗi cảnh 2 lần bấm và gõ tên, xong | Không |
| Xếp cảnh thứ ba lên đầu, đưa cảnh vào Quyển | ⋯ của cảnh chỉ có Sửa, Xóa | Có (MD-57) |
| Gom ba cảnh đó thành một Arc | hộp chỉ có ô tên, Arc trống | Có (MD-61) |
| Mở Chương trong Quyển để viết, nhìn dàn ý bên cạnh | cảnh vừa lập không có trong cột; cảnh khác chỉ có tên | Có (MD-57, MD-59) |
| Viết xong, gắn đoạn vào cảnh đã lập | chỉ có «Tạo cảnh từ vùng chọn…» | Có (MD-58) |
| Viết hai Chương, đánh dấu ba cảnh từ chữ đã viết | mỗi cảnh 2 lần bấm sau khi bôi, cột đúng thứ tự đoạn | Không |
| Mở Timeline xem cả Truyện, bấm vào một Chương | cảnh sai chỗ hoặc không có; bấm không mở gì | Có (MD-56, MD-60) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» ở `docs/hien-hanh/`; «TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`; «ĐT» là `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Người lập dàn ý, khi chưa có Chương, cần dựng chuỗi cảnh và đổi được về sau, để có khung trước khi viết | TH `:134`; HS `:89`, `:117` | **Đạt một phần**: lập được, không xếp lại được | MD-57 |
| 2 | Tác giả đang viết cần nhìn dàn ý cạnh bản văn, rồi gắn phần đã viết vào đó, để biết còn gì phải viết | TH `:135`, `:136` | **Thiếu** phần gắn; phần nhìn **đạt một phần** | MD-57, MD-58, MD-59 |
| 3 | Người viết theo mạch cần đánh dấu cảnh từ chữ đã viết, sửa chữ không mất dấu, để không ngắt mạch viết | TH `:54`–`:59`; LD `01:31`; HS `:90` | **Đạt** | Đã đi thử phần đánh dấu; phần giữ neo dựa vào ca thử có sẵn của P-B48, P-A47, lượt này không chạy lại |
| 4 | Tác giả truyện dài cần xem cả Truyện theo thứ tự kể tới từng cảnh và mở đúng chỗ, để tìm lại và sửa cấu trúc | 09 `:830`, `:841`–`:845`, `:910` | **Sai** | MD-56, MD-60 |
| 5 | Tác giả cần gắn Arc theo Chương hoặc cảnh, chồng lấn được, để theo một chặng qua nhiều Quyển | 09 `:831`, `:847`; 02 `:58` | **Đạt một phần**: theo dãy Chương thì được, theo cảnh thì không | MD-61, MD-63 |
| 6 | Tác giả kể phi tuyến cần tách thứ tự kể với thứ tự xảy ra, kể cả khi chỉ biết trước, sau, để rà hồi tưởng và độ tuổi | HS `:94`, `:96`; LD `06:47`, `06:56`; 09 `:875`–`:877`, `:953` | **Chưa tới** (P-E40, P-T24, P-E63); **Thiếu** cách ghi trước, sau cho cảnh và làn góc nhìn | MD-62, MD-64, MD-65 |
| 7 | Tác giả cần biết Chương, cảnh nào có ai, để tra một chi tiết cách xa 50–100 Chương | 09 `:833`; LD `01:158` | **Chưa tới**: «Nhắc tới» ở P-G03; «Có mặt» chờ câu hỏi của lượt 29/12 23:15 | Không ghi lại |

## Phát hiện

### MD-56 · 🔴 · Cảnh đã viết hiện là «Dự kiến», dồn xuống cuối Quyển

- **Tài liệu muốn:** Timeline cơ bản «xem truyện theo thứ tự chương và cảnh»; ở cấp Quyển có «cảnh đã gắn», ở cấp Chương có «Thứ tự cảnh, tóm tắt ngắn» (09 `:842`, `:844`). A25 vẽ cảnh nằm dưới từng Chương (P-B70 `:122` tự ghi chỗ lệch này).
- **Hiện đang:** cảnh tạo từ vùng chọn vẫn mang mã `planned` và không chỗ nào đổi mã đó. `read_planned` không loại cảnh đã có bản văn (`m04_tl/view.rs:127`). Lõi thật, viết Chương 2 trước rồi đánh dấu một cảnh ở Chương 1: nhóm dự kiến của Quyển trả «cảnh dự kiến, cảnh ở Chương 2, cảnh ở Chương 1». Màn vẽ cả ba với viền đứt, nhãn «Dự kiến», sau Chương cuối của Quyển. P-M72 `:69` đã thấy và để «phiếu nối tab Timeline quyết», nhưng P-E19 không nhắc. Cầu mẫu lại **giấu** cảnh đã viết (`sample-timelines.ts:211`), nên bộ thử không bắt được: trên app mẫu, ba cảnh vừa tạo không có ở Timeline.
- **Tác giả gặp gì:** đánh dấu 40 cảnh ở 25 Chương rồi mở Timeline để rà cấu trúc. Hai mươi lăm Chương trơn, bên dưới là 40 cảnh «Dự kiến» theo thứ tự tạo. Tác giả tin là app chưa ghi nhận phần đã viết, hoặc xóa bớt vì tưởng là dàn ý cũ; xóa thì mất luôn dấu cảnh ở bản văn.
- **Đề xuất nhỏ nhất:** một luật ở lõi: cảnh có phần bản văn thì không thuộc nhóm dự kiến, như `read_unwritten` đang làm cho cột. Màn đặt cảnh đã viết dưới Chương của nó, đọc bằng lệnh của P-E65. Sửa cầu mẫu cho giống lõi. Câu «Timeline này chưa có cảnh.» đếm cả cảnh đã viết.
- **Phiếu hoặc bảng phải đổi:** một phiếu cỡ M sau P-E65 (đang mô phỏng ở #1293). Phần lọc ở lõi nhỏ, nên làm trước, nhưng phải đi cùng phần màn, nếu không cảnh đã viết biến mất hẳn như ở app mẫu.
- **Ai quyết:** TL.

### MD-57 · 🟠 · Cảnh dự kiến không xếp lại, không đưa vào Quyển được; lập ở Timeline thì không hiện cạnh Chương đang viết

- **Tài liệu muốn:** người lập dàn ý cần «Dễ tổ chức từ sớm nhưng vẫn phải đổi được» (HS `:89`). Dời mục còn ít phụ thuộc là Cơ bản cho thứ tự kể (TL-05, 09 `:834`). «Có thể nhìn Timeline/dàn ý khi viết» (TH `:135`).
- **Hiện đang:** lõi và adapter có `tl_scene_move`, không màn nào gọi. P-B70, P-E19 (`:107`), P-F14 đều để việc dời ngoài phiếu. Cảnh thêm ở trang Timeline luôn vào cuối «Chưa phân bổ» (`LiveTimeline.svelte:142`), còn cột cạnh bản văn chỉ hiện nhóm của Quyển chứa Chương. Đã thử ở «Mùa gió chướng»: thêm «Trả lại lá thư» ở Timeline, mở Chương 1 thuộc Quyển 2: cột có sáu cảnh của Quyển, không có cảnh vừa thêm.
- **Tác giả gặp gì:** lập 20 cảnh cho Quyển 2 ở trang Timeline. Ngồi viết Quyển 2, cột trống như chưa có dàn ý. Muốn chèn một cảnh vào giữa thì phải xóa và gõ lại mọi cảnh phía sau.
- **Đề xuất nhỏ nhất:** ⋯ của cảnh thêm «Lên», «Xuống», «Chuyển tới…» (các Quyển, Chưa phân bổ), dùng `tl_scene_move`, có Hoàn tác. Hộp thêm cảnh có ô «Đặt ở». Cột hiện thêm nhóm «Chưa phân bổ», thu sẵn, khi nhóm đó có cảnh.
- **Phiếu hoặc bảng phải đổi:** một phiếu màn cỡ S đến M; phần của cột có thể vào P-F14 (đang `san_sang`).
- **Ai quyết:** TL.

### MD-58 · 🟠 · Viết xong cảnh đã lập kế hoạch thì phải tạo cảnh thứ hai

- **Tài liệu muốn:** «tác giả chủ động chia hoặc phân bổ phần nội dung đã viết», «Phần dàn ý còn lại giữ nguyên» (TH `:135`, `:136`). «Gắn Bản văn giữ neo Dàn ý» (`docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md:118`).
- **Hiện đang:** bôi đoạn thì thanh nổi chỉ có «Tạo cảnh từ vùng chọn…». Lõi có hàm gắn phần vào cảnh có sẵn (`m04_tl/parts.rs:200`), không lệnh Tauri nào gọi. P-B48 `:61` ghi «gắn cảnh dự kiến có sẵn vào đoạn» là ngoài miền; không phiếu nào khác, cũng không hàng nào ở bảng đợt 6 nhận. Thiết kế có «Gắn vào cảnh…» (A22 `:28`).
- **Tác giả gặp gì:** cảnh «Bão tới» có tóm tắt, thuộc Arc «Mùa nước lớn». Viết xong, tác giả tạo cảnh từ đoạn đó và có hai «Bão tới». Giữ cả hai thì dàn ý không bao giờ vơi. Xóa cảnh dự kiến thì mất tóm tắt, Arc và ý tưởng đã gắn vào nó.
- **Đề xuất nhỏ nhất:** hộp tạo cảnh có ô «Cảnh»: «Cảnh mới» hoặc một cảnh dự kiến của Quyển và nhóm Chưa phân bổ. Chọn cảnh có sẵn thì giữ ID, tên, tóm tắt, chỉ thêm phần bản văn.
- **Phiếu hoặc bảng phải đổi:** một lệnh mới gọi hàm có sẵn, một phiếu màn nhỏ. Mức công cụ: câu 1.
- **Ai quyết:** chủ dự án (câu 1), rồi TL.

### MD-59 · 🟠 · Dàn ý cạnh bản văn chỉ có tên cảnh, không có tóm tắt

- **Tài liệu muốn:** «Có thể nhìn Timeline/dàn ý khi viết» (TH `:135`); «Dàn ý ngắn lưu cùng cảnh» (09 `:849`).
- **Hiện đang:** lệnh đọc của cột có trả tóm tắt, nhưng `scenes.ts:150` bỏ đi. Cột ghi tên và «Chưa có văn bản» (`ScenePanel.svelte:179`). P-F14 không nhắc tóm tắt; sau phiếu đó phải mở ⋯ › Sửa cảnh… từng cảnh mới đọc được.
- **Tác giả gặp gì:** dàn ý ghi «Sáu giấu thư, Hạnh thấy nhưng không nói». Đang viết đúng cảnh đó, cột chỉ có «Gặp ông lái đò · Chưa có văn bản». Phải bỏ trang viết sang Timeline để đọc lại ý của mình.
- **Đề xuất nhỏ nhất:** hiện tóm tắt dưới tên cảnh dự kiến, tối đa ba dòng, bấm thì mở đủ. Có tóm tắt thì thôi câu «Chưa có văn bản».
- **Phiếu hoặc bảng phải đổi:** P-F14, thêm một hàng; A25 mục 2.
- **Ai quyết:** TL.

### MD-60 · 🟠 · Từ Timeline không mở được Chương hay đoạn văn

- **Tài liệu muốn:** cấp Cảnh có «lối mở Soạn thảo» (09 `:845`); ca đạt của bước 1 là «Có thể mở cảnh từ Timeline khi đã gắn bản thảo» (09 `:910`); TL-03 «mở đúng neo khi có văn bản» (09 `:832`).
- **Hiện đang:** «Tên Chương là chữ, không phải nút» (P-B70 `:48`), và app làm đúng như vậy (`TimelineTab.svelte:412`). Bấm, chuột phải lên Chương không có gì. Bản đồ Chương chỉ cuộn danh sách. Cảnh chỉ có Sửa, Xóa. P-E19, P-E40, P-E49 không nhận.
- **Tác giả gặp gì:** nhìn Timeline thấy Chương 14 đứng lạc chỗ, muốn đọc lại ngay. Phải Quay lại trang Truyện, tìm Chương 14 trong danh sách, mở, rồi khi về Timeline lại tìm chỗ cũ từ đầu.
- **Đề xuất nhỏ nhất:** tên Chương mở Chương; cảnh đã viết mở Chương và tô đoạn, dùng cách cột Timeline đang tô. Quay lại thì về đúng chỗ cuộn.
- **Phiếu hoặc bảng phải đổi:** cùng phiếu với MD-56.
- **Ai quyết:** TL.

### MD-61 · 🟠 · Truyện chưa có Chương thì Arc luôn trống

- **Tài liệu muốn:** «Gắn Arc theo phạm vi chương hoặc cảnh», mức Cơ bản (TL-02, 09 `:831`); «một cảnh có thể góp vào hai Arc» (09 `:847`); người chỉ có dàn ý thì «Lập cảnh dự kiến, Arc và mốc» (HS `:117`).
- **Hiện đang:** hộp Arc chỉ thêm được dãy Chương (`ArcDialog.svelte:154`); Truyện chưa có Chương thì hộp còn mỗi ô tên. Cảnh đã ở trong Arc thì gỡ được, nhưng không có chỗ thêm. Lõi nhận cảnh sẵn. P-B70 ghi «chưa có lối thêm cảnh vào Arc», P-E19 `:107` để ở «Không làm», không phiếu nào nhận tiếp.
- **Tác giả gặp gì:** lập 30 cảnh cho ba chặng, tạo ba Arc, và cả ba ghi «Chưa có thành viên». Một Chương có hai cảnh thuộc hai tuyến khác nhau cũng không tách được: phải đưa cả Chương vào cả hai Arc. Arc mẫu «Lá thư cha để lại» gồm ba cảnh, nhưng tác giả không tự làm được Arc như vậy.
- **Đề xuất nhỏ nhất:** ⋯ của cảnh có «Thuộc Arc…», danh sách Arc đánh dấu nhiều cái, có «Arc mới». Dùng `tl_arc_save` đang có.
- **Phiếu hoặc bảng phải đổi:** cùng phiếu với MD-57; A25 mục 1.
- **Ai quyết:** TL.

### MD-62 · 🟠 · Chỉ biết cảnh nào xảy ra trước cảnh nào thì không ghi được

- **Tài liệu muốn:** mốc của cảnh có thể «tương đối với cảnh khác, ước lượng, khoảng, chỉ biết thứ tự» (09 `:953`; ĐT `:106`). Người kể phi tuyến cần «thứ tự đọc và thời gian sự kiện» (HS `:96`).
- **Hiện đang:** lõi chỉ nhận phút thế giới hoặc ngày theo lịch; mốc tương đối ở ngoài miền (P-M89 `:106`). A25 `:75` có vẽ «Sau cảnh», «Bao lâu», nhưng P-E23 không dựng. Hàng «M5 bước 2» của đợt 6 không kể việc này. Thứ tự trước, sau chỉ có cho **sự kiện** (P-M90), màn Sự kiện còn chờ P-T24, và cảnh gắn vào sự kiện không lấy chỗ của sự kiện trên trục.
- **Tác giả gặp gì:** Chương 9 là hồi tưởng, xảy ra «trước khi Hạnh rời bến». Để thấy nó đúng chỗ trên trục, tác giả phải bịa «ngày 12, 8 giờ» cho nó và cho mọi cảnh xung quanh. Không bịa thì cảnh nằm ở «Chưa đặt được lên trục» và vào Cần xử lý như một việc thiếu.
- **Đề xuất nhỏ nhất:** hộp Gắn thời gian thêm cách ghi thứ ba «Xảy ra trước / sau / cùng lúc với cảnh…», không cần con số. Trục có dạng danh sách xếp theo thứ tự đó, chỗ chưa biết khoảng cách thì ghi «chưa rõ bao lâu».
- **Phiếu hoặc bảng phải đổi:** phiếu lõi M5 và phiếu màn sau P-E40; xem câu 2 về đợt.
- **Ai quyết:** chủ dự án (câu 2).

### MD-63 · 🟡 · Chọn một Arc chỉ tô màu, không lọc và không đưa tới chỗ

- **Tài liệu muốn:** «xem và lọc theo Arc» (09 `:831`); «Đổi bộ lọc Arc giữ thứ tự kể của các mục còn hiển thị» (09 `:847`).
- **Hiện đang:** chọn Arc thì các Chương, cảnh thành viên được tô, mọi mục khác vẫn hiện (thử: tô 3, danh sách giữ nguyên). Danh sách không cuộn tới thành viên đầu tiên (`TimelineTab.svelte:373`). Đóng cột Arc là hết tô.
- **Tác giả gặp gì:** Arc báo thù rải ở Chương 8, 40, 41, 120, 210 của Truyện 300 Chương. Muốn đọc riêng tuyến này phải cuộn 300 dòng để tìm năm dòng có màu.
- **Đề xuất nhỏ nhất:** trong cột Arc, một công tắc «Chỉ hiện Arc này»; chọn Arc thì cuộn tới thành viên đầu tiên.
- **Phiếu hoặc bảng phải đổi:** cùng phiếu với MD-57 hoặc P-E59.
- **Ai quyết:** TL.

### MD-64 · 🟡 · Timeline độc lập ghi «1 sự kiện» nhưng bên trong là «Cảnh dự kiến · Chưa phân bổ»

- **Tài liệu muốn:** người dựng thế giới cần «Timeline lịch sử», «Có thể chưa có một chương nào» (HS `:94`); dòng thời gian ngoài truyện là Cơ bản (09 `:215`).
- **Hiện đang:** tạo Timeline độc lập «Lịch sử Bến Gió», thêm «Vỡ đê»: danh sách ghi «Không gắn Truyện · 1 sự kiện» (`TimelineList.svelte:123`), mở ra thì «Vỡ đê» mang nhãn «Dự kiến» trong nhóm «Chưa phân bổ». Lúc trống, màn mời «bôi đoạn văn rồi chọn Tạo cảnh từ vùng chọn», nơi này không có đoạn văn nào. P-T24 vẽ sự kiện cho Truyện, không nhắc Timeline độc lập.
- **Tác giả gặp gì:** ghi mười biến cố lịch sử, thấy mục nào cũng «Dự kiến, Chưa phân bổ» như việc chưa làm xong, và chờ một chỗ ghi năm mà không có.
- **Đề xuất nhỏ nhất:** ở Timeline độc lập, bỏ nhãn «Dự kiến», bỏ tiêu đề «Chưa phân bổ» và câu mời bôi đoạn; danh sách đếm «mục», không gọi «sự kiện» khi chưa có sự kiện thật. P-T24 thêm một dòng: sự kiện có dùng được ở Timeline độc lập không.
- **Phiếu hoặc bảng phải đổi:** P-E59 (chữ), P-T24.
- **Ai quyết:** TL.

### MD-65 · 🟡 · Làn góc nhìn không có trong bảng đợt 6

- **Tài liệu muốn:** làn góc nhìn là TL-06, Nâng cao (09 `:835`), và là bước 3 của Timeline (09 `:912`). Gói «Đa tuyến, Đa góc nhìn, Phi tuyến» bật `tl.multi` (`danh_muc_ma.toml:240`).
- **Hiện đang:** Kế hoạch đợt 5 và 6 (`:40`–`:46`) không có hàng nào của M4. Các phiếu Timeline đều để làn, kiểu xem Ngang ở ngoài miền. Lõi có bảng `tl_lanes`, chưa có hàm ghi.
- **Tác giả gặp gì:** người viết ba góc nhìn chọn đúng gói mang tên cách viết của mình, tính năng hiện là đã bật, mà Timeline không đổi gì.
- **Đề xuất nhỏ nhất:** thêm hàng «M4 bước 3» vào bảng đợt 6, như đã làm với M3 ở MD-55; tới lúc đó Bộ công cụ ghi «chưa có trong bản này».
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6; P-E04.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Gắn đoạn vừa viết vào một cảnh dự kiến có sẵn: để ở mức Cơ bản được không?** Chốt 22/12 xếp «Gắn văn bản vào cảnh» ở Nâng cao (A22 `:424`, 09 `:832`). Nhưng app nay đã cho **tạo** cảnh từ đoạn văn ở Cơ bản, nên người dùng mức này chỉ có lối tạo trùng (MD-58). **Đề xuất:** có, gắn một đoạn vào một cảnh dự kiến là Cơ bản. Chia một cảnh ra nhiều phần, nhiều Chương vẫn ở Nâng cao.
2. **Bản đầu có cần ghi «cảnh này xảy ra trước cảnh kia» mà không cần ngày giờ không?** Xem MD-62. **Đề xuất:** có. Với người không dùng lịch, đây là cách duy nhất để tách thứ tự kể với thứ tự xảy ra. Nếu để đợt 6 thì cảnh hồi tưởng không có giờ không nên bị tính là việc thiếu ở Cần xử lý.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: loại cảnh luôn ra «Hành động», sửa và xóa cảnh ở cột, đặt tên cảnh dự kiến ngay, đoạn chưa gắn cảnh (P-F14); mở Timeline từ cột (P-E49); giờ của cảnh và trục thế giới (P-E40); cảnh khi chia Chương (P-A99).
