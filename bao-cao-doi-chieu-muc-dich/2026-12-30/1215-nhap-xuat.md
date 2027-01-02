# Đối chiếu mục đích · Đưa truyện vào, mang truyện ra, đổi máy · 2026-12-30 12:15

- **Tạo lúc** 2026-12-30 12:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** dddb97275ede71d39c02cf6562123090d07c63ee · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: viết trên máy xách tay rồi mang gói Truyện về, Chương nào đã đặt lại tên hay đổi chỗ thì không nhận được, kể cả chữ mới. 0 🔴, 4 🟠, 2 🟡, 2 câu hỏi. MD-145 và MD-150 nên sửa trước khi có người nhận P-E28, P-A90. Việc lớn nhất vẫn chờ chủ dự án: chưa có đường đưa bản thảo Word vào (Câu hỏi 1).

**Cách kiểm.** Màn chạy thật trên `main`, Chromium 1440x900, bộ lệnh mẫu. MD-145, MD-146, MD-149 kiểm trên lõi thật (Linux) bằng bốn ca tạm nằm ngoài repo, đã xóa. Màn Nhập gói và nút xuất gói chưa nối (P-E28, P-A90), nên phần đó đọc phiếu và thử lõi.

**Chưa kiểm:** cửa sổ Tauri; Windows; dán thật từ Word và dán sang Word, Wattpad (chỉ xem đúng thứ nằm trong clipboard); phục hồi sang máy khác bằng tay.

**Kiểu tác giả đã đi thử:** người đăng kỳ đã có 60 Chương trong Word; người viết theo mạch, viết ở hai máy, viết xong mới đặt tên Chương.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Có 60 Chương trong Word, muốn viết tiếp Chương 61 | Không có lối nhập. Tạo từng Chương rồi dán: 3 lần bấm mỗi Chương, chưa kể chép ở Word và gõ tên; cả bộ là 180 lần bấm và 60 lần gõ tên | Có (Câu hỏi 1) |
| Dán cả bộ một lượt (150.000 tiếng) vào một nháp | Vào trong 1 giây, không treo. Tên Chương ở Word (đề mục cấp 1) thành đoạn thường, `***` là chữ thường; Chia Chương (P-F05) không có ở bản thảo | Có (Câu hỏi 1) |
| Đang viết → ⋯ → «Sao chép Markdown» → dán ra ngoài | Clipboard chỉ có chữ thuần: `*nghe*`, `* * *` | Có (MD-147) |
| Xuất Quyển 1, rồi Quyển 2 vào cùng thư mục | Hai bộ tệp cùng bắt đầu từ `001-` | Có (MD-146) |
| Mang một Truyện sang máy xách tay, viết, mang về | Lõi nhận chữ, không nhận tên và chỗ đứng | Có (MD-145) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «09», «10», «13» là các tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu; «02/12» là `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dùng Word, Google Docs, đã có nhiều Chương, cần đưa một phần truyện thật vào và viết tiếp ngay, để không phải gõ lại hay chuyển hết một lần | LD `06:44`, `06:50`; 09 `:194`; 02/12 `:118` | **Thiếu**, chờ chủ dự án | Không phiếu nào nhận; Kế hoạch đợt 5 và 6, mục 4 câu 1. Câu hỏi 1 |
| 2 | Tác giả gửi biên tập hay đăng web cần mang Chương ra mà chữ nghiêng, chỗ ngắt cảnh còn đúng ở nơi nhận, để không phải sửa tay | LD `01:99`, `01:103`, `06:49`; 03 `:32` | **Đạt một phần** | Tệp `.md` đúng. Sao chép từ ⋯: MD-147. Word: MD-148 |
| 3 | Tác giả xuất cả Quyển hay Truyện cần nhận đúng Chương, đúng thứ tự, để gửi đi không nhầm | LD `01:103`; 17 `:582` | **Sai** ở số trên tên tệp | MD-146 |
| 4 | Tác giả đổi máy cần dựng lại đủ truyện từ bản sao lưu | 13 `:76`; 10 `:29`; 17 `:640` | **Chưa tới**, phần lõi có | P-E71 đã gộp; P-E75, P-C30 còn mở |
| 5 | Tác giả chuyển một Truyện qua lại giữa hai máy cần xem trước rồi chọn nhận thay đổi hay giữ, nhập lại không nhân đôi | 10 `:42`; 17 `:648`; HS `:317` (CFG-15) | **Đạt một phần** | Không nhân đôi, có xem trước. Tên, chỗ đứng: MD-145. Tên gói: MD-150 |
| 6 | Tác giả luôn cần đọc và xuất được tác phẩm, kể cả khi app không cho sửa | 13 `:233` | **Đạt một phần** | Đọc, sao chép được; xuất thì không: MD-149 |
| 7 | Tác giả nhận bản biên tập về cần đưa vào đúng Chương và thấy chỗ đổi | LD `01:103`, `06:58`; 13 `:204` | **Chưa tới** | P-G18 (MD-99), P-F48 (MD-101) |

«HS» là `Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`.

## Phát hiện

### MD-145 · 🟠 · Mang gói Truyện về máy chính: Chương đã đặt lại tên hay đổi chỗ thì không nhận được, kể cả chữ mới

- **Tài liệu muốn:** cùng ID mà khác thì «xem trước mốc và khác biệt để tác giả chọn» (10 `:42`); chọn «giữ SQLite, nhận thay đổi hợp lệ hoặc tạo bản sao» (17 `:648`).
- **Hiện đang:** bản xem trước chỉ cho «Nhận từ gói» khi Chương khác **chữ**. Khác tên hoặc khác chỗ thì khóa (`import/items.rs:245`, `:260`; P-A64, bất biến 5: «phép nhập chỉ lấy chữ»). P-E28 làm mờ nút và «mục bị chặn giữ nguyên» khi áp cho tất cả.
  - Ca tạm: máy xách tay viết thêm C1; viết thêm C2 rồi đổi tên; chỉ đổi tên C3; viết thêm C4 rồi đưa lên đầu; thêm C5. Mang về: chỉ C1 nhận được, C5 vào như Chương mới; C2, C3, C4 đều bị khóa.
  - Lõi thật ra lấy được chữ của C2 và C4 nếu vẫn gửi «Nhận»; chỉ tên và chỗ đứng là không. Bản xem trước chặt hơn phép nhập.
  - `ImportItem` trả lý do trống cho cả ba Chương, nên màn cũng không có gì để nói vì sao mờ.
- **Tác giả gặp gì:** Chương 14 bắt đầu ở nhà, chưa có tên. Tối viết nốt trên máy xách tay rồi đặt tên «Lá thư gấp tư». Về nhà nhập gói: đúng Chương vừa viết xong thì nút «Nhận từ gói» mờ. Còn lại là «Giữ» (bản dở) hoặc «Tạo bản sao», tức có hai Chương 14 và mọi liên kết Wiki, cảnh vẫn ở bản cũ. Viết xong mới đặt tên là cách làm bình thường, nên lần nào cũng dễ gặp.
- **Đề xuất nhỏ nhất:** (1) khác tên thì vẫn cho nhận, lấy cả chữ và tên; (2) khác chỗ thì nhận chữ và tên, giữ chỗ ở máy, màn ghi «Vị trí giữ như máy này»; (3) trả lý do cho mọi mục bị khóa. Nhận cả thứ tự Chương để sau.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi mới, cỡ S, sửa bất biến 5 của P-A64 và ca 3b của P-A25; làm trước P-E28. P-E28 thêm ca «viết rồi đặt tên ở máy kia».
- **Ai quyết:** TL.

### MD-146 · 🟠 · Tệp xuất đánh số lại từ 001 ở mỗi lượt, trong khi màn nói «đánh số theo thứ tự trong Truyện»

- **Tài liệu muốn:** xuất ra thì «nhận đúng chương và phiên bản» (LD `01:103`). Bảng B4 vẽ Quyển 2 ra `007-Cầu Bến Gió.md`, `008-…` (`van-ban/B4-Cai-dat.md:225`).
- **Hiện đang:** số là vị trí trong lượt xuất (`export/snapshot.rs:92`, `index + 1`; P-A19, bất biến 2: «trong phạm vi»). Câu trên màn nói khác (`transfer/vi.json:24`). Ca tạm trên lõi:
  - Quyển 1 rồi Quyển 2 vào một thư mục: `001-Bến Gió`, `001-Chương`, `002-Chương`, `002-Mưa đêm`, hai Quyển xen nhau.
  - Xuất riêng Chương nào cũng ra `001-`. Chương 3 và Chương 4 đều chưa có tên: lượt sau hỏi «Thay tệp cũ?», đồng ý thì tệp của Chương 3 mất, còn lại Chương 4.
  - Xuất cả Truyện 3 Chương, đưa một Chương lên đầu, xuất lại: thư mục có **6** tệp, mỗi Chương hai tệp với hai số, app báo xong mà không nhắc.
  - Chương chưa có tên thì dòng đầu tệp là một dấu `#` trống, trong tệp không có gì cho biết là Chương mấy.
- **Tác giả gặp gì:** xuất Quyển 2 gửi biên tập, người nhận thấy `001` đến `025` và gọi là Chương 1, Chương 25, trong khi trong truyện là 26 đến 50. Tháng sau xuất lại vào thư mục cũ thì gửi nhầm cả bản cũ. Chữ trong kho không mất.
- **Đề xuất nhỏ nhất:** số ở tên tệp là số Chương đang hiện trong Truyện, ba chữ số; tên trống thì dùng «Chương 26» ở cả tên tệp và dòng đầu. Xuất lại vào thư mục đã có tệp do lượt trước ghi mà nay thừa thì nêu tên các tệp đó, không tự xóa.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S, sửa bất biến 2 của P-A19. Làm trước P-A94: phiếu đó hẹn `12 Cầu Bến Gió.md` nhưng lại «theo luật đặt tên của Xuất Markdown». Ngoại truyện lấy số theo P-F13.
- **Ai quyết:** TL.

### MD-147 · 🟠 · «Sao chép» cả Chương từ ⋯ thì hoặc có dấu sao, hoặc mất chữ nghiêng

- **Tài liệu muốn:** xuất ra nơi khác thì so «hiển thị ở đích» (LD `01:99`); Lilikan cần giao tiếp tốt với «DOCX và định dạng đăng chương» (LD `06:49`); đích cần dạng khác thì «báo trước» (09 `:351`).
- **Hiện đang:** cả hai lệnh dùng `writeText` (`StudioPage.svelte:1322`), clipboard chỉ có `text/plain`. «Sao chép Markdown · giữ đoạn và nhấn mạnh» cho ra `Hạnh *nghe* tiếng…`, `* * *`; «văn bản thuần» thì bỏ nghiêng. Ctrl+A rồi Ctrl+C lại có đủ `text/html` với chữ nghiêng, nhưng không lệnh nào trong ⋯ nói điều đó.
- **Tác giả gặp gì:** đăng Chương mới lên web truyện, bấm mục ghi «giữ nhấn mạnh» rồi dán vào ô soạn của web. Độc giả thấy dấu sao quanh lời nghĩ của nhân vật. Lần sau chọn «văn bản thuần» thì cả Chương hết nghiêng, phải bôi lại từng chỗ. Người đăng kỳ làm việc này mỗi tuần.
- **Đề xuất nhỏ nhất:** thêm «Sao chép cả Chương» đứng đầu nhóm «Mang ra ngoài», ghi cả `text/html` và `text/plain` như Ctrl+C. Đổi chú thích mục Markdown thành «cho nơi đọc được Markdown».
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F05 (đang sửa đúng menu này) hoặc phiếu cỡ XS; menu ⋯ của A0.
- **Ai quyết:** TL. Người kiểm dán thử sang Word và một trang đăng truyện trên Windows.

### MD-148 · 🟠 · Xuất Word đã chốt cho «đợt phát hành» mà không phiếu, không bảng đợt nào nhận

- **Tài liệu muốn:** «để tới đợt phát hành, làm theo thứ tự DOCX, EPUB, PDF» (A1.2 `:116`, #106, chốt 22/12). «DOCX đi cùng luồng Word của biên tập viên» (03 `:32`).
- **Hiện đang:** đợt phát hành trong Kế hoạch đợt 5 và 6 chỉ có P-C29 và P-C30, không nhắc Word. «Định dạng bổ sung» nằm ở Bước 11, sau cả đợt 6, «chưa ước lượng» (`:54`). Đặc tả 13 `:107` thì để ngỏ: chọn DOCX «nếu trở ngại lặp lại». Ba nơi nói ba mốc khác nhau.
- **Tác giả gặp gì:** biên tập viên nhận Word và sửa bằng theo dõi thay đổi. Tác giả chỉ gửi được 25 tệp `.md` cho Quyển 2, mỗi Chương một tệp; người nhận mở bằng Notepad, thấy dấu sao và `\`. Muốn gửi một tệp Word thì phải chép tay 25 lần sang Word.
- **Đề xuất nhỏ nhất:** ghi Word vào đúng một đợt trong Kế hoạch để ba nơi nói giống nhau. Nếu vào bản đầu: một tệp `.docx` cho Chương, Quyển hoặc cả Truyện, chỉ những định dạng editor đang có, bìa và mục lục để sau.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6; phiếu mới khi có câu trả lời.
- **Ai quyết:** chủ dự án (Câu hỏi 2).

### MD-149 · 🟡 · Kho chỉ đọc thì không xuất Markdown được

- **Tài liệu muốn:** «Giữ đường đọc, sao lưu và xuất tác phẩm» khi app không cho dùng đủ (13 `:233`). P-A90, bất biến 5 cũng ghi kho chỉ đọc là «lúc tác giả cần mang truyện đi nhất».
- **Hiện đang:** lõi ghi một hàng việc nền vào kho trước khi xuất (`export/mod.rs:69`) nên trả `vault.read_only`; đã thử trên lõi với kho có khả năng của bản app mới hơn. Màn vẫn cho chọn Truyện, thư mục, bấm Xuất rồi mới báo «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.» P-B97 để ngỏ ca này; P-A90 chỉ sửa cho gói.
- **Tác giả gặp gì:** cài lại bản app cũ, kho mở chỉ đọc, muốn lấy truyện ra để viết tạm ở Word. App nói «chưa sửa được» trong khi tác giả không sửa gì. Gói của P-A90 thì chỉ Lilikan mở được. Hiếm gặp, và còn lối sao chép từng Chương.
- **Đề xuất nhỏ nhất:** Xuất Markdown dùng chung cách giữ tiến độ trong bộ nhớ mà P-A90 sẽ làm.
- **Phiếu hoặc bảng phải đổi:** P-A90 thêm một ca.
- **Ai quyết:** TL.

### MD-150 · 🟡 · Tệp gói tên `.zip`, không có ngày, trái chốt «Tên Truyện · ngày.lilikan»

- **Tài liệu muốn:** tên gợi ý «Tên Truyện · ngày.lilikan» (A1.2 `:112`, #102, chốt 22/12). A19 `:145` đã tính cả việc bấm đúp gói `.lilikan` để mở.
- **Hiện đang:** P-A90 xuất `Mua-gio-chuong.zip` (`:28`), P-E28 chỉ có nút «Chọn tệp .zip…». Hai phiếu đều `san_sang`, chưa ai nhận, và không nhắc chốt #102.
- **Tác giả gặp gì:** xuất tối thứ hai và tối thứ tư ra cùng một tên, chép qua USB thì không biết bản nào mới, dễ nhập bản cũ. Bấm đúp thì Windows mở ra một thư mục toàn mã và JSON, dễ tưởng truyện hỏng.
- **Đề xuất nhỏ nhất:** tên gợi ý theo #102, ruột vẫn là ZIP; hộp chọn khi nhập nhận cả `.lilikan` và `.zip`. Bấm đúp để mở thì để sau.
- **Phiếu hoặc bảng phải đổi:** P-A90, P-E28, sửa trước khi có người nhận.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Bản đầu có nhập được bản thảo từ Word không?** Câu này đã chờ từ 28/12 (Kế hoạch, mục 4 câu 1), nay có thêm số đo: người có 60 Chương phải bấm khoảng 180 lần, gõ lại 60 tên và chép 60 lần ở Word trước khi viết được Chương 61. Đó cũng là người dùng thử đầu tiên mà hồ sơ thị trường nhắm tới, «đã có nhiều chương» (LD `06:7`). *Đề xuất:* có, bản nhỏ nhất. Nhận `.docx`, `.md`, `.txt`; tách Chương theo đề mục cấp 1 hoặc dòng bắt đầu bằng «Chương N»; `***` thành dấu ngắt cảnh; xem danh sách Chương rồi mới tạo; luôn vào một Truyện mới. Ghép vào Truyện có sẵn, ảnh, chú thích và so trùng để sau.
2. **Xuất Word làm ở đợt nào?** Ngày 22/12 bạn chốt «đợt phát hành», còn kế hoạch hiện để sau đợt 6. *Đề xuất:* sau bản beta và trước bản bán đầu, một tệp cho cả Quyển hoặc Truyện. Trong bản beta thì sửa «Sao chép» (MD-147) để dán sang Word vẫn giữ chữ nghiêng.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: mở thư mục kho ở máy khác (MD-02, P-E71); thư mục kho là nơi sao lưu (MD-01, P-E75); thiết lập máy mất khi phục hồi (MD-139, P-G11); bản Markdown trong nơi sao lưu (MD-15, P-A94); lối Xuất từ trang Truyện, Quyển (P-E82, P-E91); gạch chân, liên kết khi dán và xuất (P-F07); so bản dán về (MD-99, P-G18); xuất theo bản dịch (câu hỏi 30/12 0914); tìm «xuất», «nhập» trong Cài đặt không ra (P-F33).

Cập nhật ở sổ: MD-139 đến MD-144 ghi `TL nhận` theo phiếu và Kế hoạch đang có trên `main`, vì TL chưa bình luận ở PR này về lượt 11:12.
