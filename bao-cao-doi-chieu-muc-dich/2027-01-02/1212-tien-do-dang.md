# Đối chiếu mục đích · Đăng kỳ, tiến độ từng Chương, bản nào đã đăng ở đâu · 2027-01-02 12:12

- **Tạo lúc** 2027-01-02 12:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 10:10](../2027-01-01/1010-tien-do-dang.md).
- **Main** 6124f41ffdc374cb27245d660bc6dbeee54f19ee · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Kho giữ đúng bản đã xác nhận, nhưng không lệnh nào chép được chữ của bản đó ra để đăng: ⋯ › Sao chép lấy bản đang viết, Ctrl+A lấy cả cửa sổ. 0 🔴, 3 🟠, 1 🟡, không có câu hỏi mới.

**Cách kiểm.** App chạy trên Chromium 1440x900 với bộ lệnh mẫu, ở `main` và ở mã của PR [#1725](https://github.com/nguyenvanhoang0/Lilikan/pull/1725) (P-F57, `eb6eccfb`, đang xin duyệt vòng 2), để không báo điều PR đó đã sửa. MD-431 thử thêm ở lõi bằng lệnh thật, với một ca thử tạm không đưa lên nhánh nào. Các chỗ dẫn `record-choice.ts`, `RecordDialog.svelte`, `RecordManyDialog.svelte` là ở nhánh #1725.

**Chưa kiểm:** cửa sổ Tauri (WebView2) với kho thật; dán vào một trang đăng truyện thật; cửa sổ dưới 1440 px; nhiều nơi đăng cùng lúc (P-G64) và ghi đăng lại cả lượt (P-G96), vì chưa có mã; #1947 (số Chương lúc đăng) chưa chạy thử. Số lần bấm cho 16 Chương là nhân từ một hoặc hai Chương.

**Hai kiểu tác giả đã đi thử** («LD» là Lilikan-doc `nghien-cuu/`, «HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`): người đăng kỳ giữ kho Chương dự trữ (LD `01:69`, `:75`); người viết theo mạch, xác nhận xong vẫn sửa tiếp (HS `:270`). Người dựng thế giới trước chưa có gì để đăng nên không đi.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Xác nhận sẵn sàng, viết thêm một câu, hôm sau mở Kho › «Mở bản đã lưu» để lấy chữ đem đăng (`main` và #1725) | bản đã xác nhận mở đúng ở khung Phụ, nhưng hai cách chép quen tay đều không ra chữ của nó | Có (MD-428) |
| Chép bản đang viết đem đăng, rồi ghi lần đăng (#1725) | hộp chọn sẵn bản cũ đã xác nhận, không nói có bản mới hơn | Có (MD-429) |
| Xác nhận sẵn sàng cho một Chương | 4 lần bấm; không có lệnh cho nhiều Chương | Có, khi có 16 Chương (MD-430) |
| Sửa Chương trong kho rồi «Xác nhận lại bản mới» (#1725) | 2 lần bấm mỗi Chương | Như trên |
| Sửa Chương đã đăng, lọc «Đã sửa sau khi đăng», ghi bản cập nhật (#1725) | lọc đúng Chương; hộp ghi «Đã đăng v1 ngày 01/12. Ghi tiếp là bản cập nhật.» | Không |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng. Thêm mong muốn 8. «09» là `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`; «TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đăng kỳ vừa đăng xong cần ghi đúng bản nào đã đăng ở đâu, để sau này mở lại được đúng chữ đó | LD `01:103`, `01:107`; TH `:155-158`; 09 `:1202` | **Đạt một phần** | Mở lại đúng bản đã có trên `main` (P-F46). Chọn bản theo giờ, sửa, bỏ lần ghi nhầm: ở #1725. Chọn sẵn nhầm bản: MD-429 |
| 2 | Tác giả giữa hai kỳ, hoặc lúc tạm nghỉ, cần biết kho còn bao nhiêu Chương đăng được ngay, để giữ lịch | LD `01:69`, `01:75`, `01:105`; 09 `:1204` | **Đạt một phần** ở #1725 | Kho tách Chương mới với bản cập nhật, báo «Đã sửa sau khi xác nhận». Dựng kho phải làm từng Chương: MD-430 |
| 3 | Tác giả truyện dài cần thấy ba tiến độ viết, biên tập, đăng tách nhau, để biết tác phẩm đang ở đâu | LD `01:103`; 09 `:1095`, `:1198-1204` | **Đạt một phần** ở #1725 | Dòng đếm, nhãn ở trang Truyện và Tiến độ khớp nhau (đã thử). Đặt nhãn nhiều Chương: P-E91 |
| 4 | Tác giả sửa Chương đã đăng, có khi nhiều Chương cùng lúc, cần biết Chương nào nay khác bản trên mạng, để đăng lại đủ | LD `01:71`, `01:103`; HS `:66`, `:69`, `:123`; 09 `:1095` | **Đạt một phần** ở #1725 | Dấu và bộ lọc đã có. Ghi lại cả lượt: P-G96 |
| 5 | Tác giả đăng nhiều nơi hoặc đổi nền tảng cần theo dõi riêng từng nơi mà không mất lịch sử | LD `01:75`; 09 `:1192`, `:1206` | **Chưa tới** | P-G64. Đổi tên, đổi nơi mặc định đã có ở #1725 |
| 6 | Tác giả có lịch cần thấy ngày tới hạn, và app không tự coi là đã đăng | LD `01:72`; HS `:99`; 09 `:1206` | **Chưa tới** | Kế hoạch đợt 6, «M9 bước 2» |
| 7 | Tác giả đã đăng nhiều Chương trước khi dùng Lilikan cần ghi lại việc đó, kể cả khi không còn đúng bản | LD `06:7`; 09 `:1202`; HS `:272` | **Đạt một phần** ở #1725 | Ghi một lượt và «Chưa rõ bản» đã có. Chữ vừa nhập là chữ đã đăng: P-G96. Chia Chương chưa gắn bản: MD-431 |
| 8 | Tác giả đem một Chương lên web cần mang đúng chữ của bản đã chọn, để độc giả không đọc phải bản đang sửa dở | LD `01:103` («Khi xuất DOCX, đăng web… cần nhận đúng chương và phiên bản») | **Thiếu** | MD-428 |

## Phát hiện

### MD-428 · 🟠 · Không lệnh nào chép được chữ của bản đã xác nhận; cách quen tay thì ra nhầm bản

- **Tài liệu muốn:** «Khi xuất DOCX, đăng web, làm EPUB, in hoặc nhận lại bản biên tập, cần nhận đúng chương và phiên bản» (LD `01:103`).
- **Hiện đang:** thử ở `main` và #1725, kết quả như nhau. Xác nhận «Đoạn một. Đoạn hai.», viết thêm «Câu thêm.», rồi Kho › «Mở bản đã lưu». Bản đang viết ở khung Chính, bản đã xác nhận ở khung Phụ.
  - Bấm vào khung Phụ, ⋯ › «Sao chép văn bản thuần»: ra «…Đoạn hai. Câu thêm.», tức **bản đang viết**. Không câu nào nói. Lệnh luôn lấy khung có tài liệu đang viết nếu tab có khung như vậy (`app/src/app/StudioPage.svelte:1542-1552`).
  - Bấm vào khung Phụ, Ctrl+A rồi Ctrl+C: chọn **cả cửa sổ**. Chữ chép ra gồm tên nút, menu, cả hai bản của Chương. Khung này là một vùng đọc thường, không giữ Ctrl+A cho riêng nó (`features/versions/VersionPane.svelte:81-90`). Ở khung viết thì Ctrl+A đúng. Kho chỉ đọc cũng bị như vậy ở chính khung viết.
  - Cách duy nhất ra đúng chữ khi hai khung cùng mở là kéo chuột từ đầu tới cuối Chương.
  - P-G52 ca 3 cho xuất tệp `.md` từ «khung chỉ đọc hiện bản cũ», và Hợp đồng nói Sao chép đi theo «khung mà dải khung đang ghi». Với hai khung như ở đây, dải khung ghi khung Chính, nên làm đúng phiếu thì vẫn ra bản đang viết. P-F05 ca 8 («Sao chép cả Chương», còn chữ nghiêng) cũng chưa nói tới khung bản cũ.
- **Tác giả gặp gì:** kho có Chương 41 đã soát kỹ, tác giả đang viết lại đoạn cuối và mới được nửa. Tới ngày đăng, mở bản đã xác nhận, bấm ⋯ › Sao chép, dán lên trang truyện. Độc giả đọc bản dở dang. Về Lilikan ghi lần đăng, hộp chọn sẵn bản đã xác nhận, nên lịch sử cũng ghi sai: app nói đã đăng bản mà không ai từng thấy.
- **Đề xuất nhỏ nhất:** hai việc.
  1. Khung bản cũ có nút «Sao chép cả bản» cạnh «So sánh với bản đang viết», dùng chung hàm chép có kiểu chữ của P-F05 ca 8; thông báo nêu tên bản, ví dụ «Đã chép v1 · đã xác nhận sẵn sàng».
  2. Ctrl+A khi con trỏ ở một khung đọc thì chỉ chọn chữ của khung đó.
- **Phiếu hoặc bảng phải đổi:** P-G52 (chưa có người nhận, đã sửa đúng hàm chép này): thêm ca «hai khung cùng mở, con trỏ ở khung bản cũ» và ca Ctrl+A. P-F05 ca 8 dẫn sang.
- **Ai quyết:** TL.

### MD-429 · 🟠 · Đăng bản vừa sửa thì hộp ghi vẫn chọn sẵn bản cũ đã xác nhận, và không nói có bản mới hơn

- **Tài liệu muốn:** «cần nhận đúng chương và phiên bản» (LD `01:103`); «Chapter 8/v2 đã đăng, tạo/sửa v3: v3 không tự nhận nhãn đã đăng của v2» (TH `:213`), tức là lần đăng phải đúng bản thật.
- **Hiện đang:** hai phiếu đặt hai luật khác nhau. P-F57 ca 2b: chọn sẵn bản đã xác nhận. P-F05 ca 1b: mở từ Soạn thảo thì chọn sẵn «bản vừa lưu». Hộp ở #1725 chỉ biết luật đầu, và luật đó thắng mọi bản mới hơn (`record-choice.ts:83`).
  - Thử: xác nhận, viết thêm một câu, ghi lần đăng. Ô bản chọn sẵn «v1 · đã xác nhận sẵn sàng». Hộp có câu nhắc khi bản sửa **sau** ngày đăng và khi Chương đã đăng rồi, nhưng không có câu nào cho trường hợp này. Hàng ở Kho thì có ghi «Đã sửa sau khi xác nhận».
  - «Ghi nhiều Chương đã đăng…» dùng cùng luật (`RecordManyDialog.svelte:82`). Ba Chương đã sửa sau khi xác nhận, cả ba chọn sẵn bản cũ, không dấu gì.
- **Tác giả gặp gì:** xác nhận Chương 41 tối thứ Hai, thứ Tư sửa lại lời thoại, chép thẳng từ Soạn thảo đem đăng. Ghi lần đăng theo đà thì app giữ bản thứ Hai. Từ đó Chương 41 mang dấu «đã sửa sau khi đăng» dù trên mạng đúng là bản mới nhất, và «Mở bản v1» mở ra lời thoại chưa từng đăng.
- **Đề xuất nhỏ nhất:** giữ nguyên bản chọn sẵn khi mở từ Kho. Thêm hai điều:
  1. Chọn bản đã xác nhận mà có bản mới hơn trước ngày đăng thì hộp ghi một câu «Bạn đã sửa tiếp sau bản này, lần cuối 05/12 09:10.» kèm «Chọn bản mới nhất». Ở hộp ghi nhiều Chương, hàng đó có dấu «Đã sửa sau khi xác nhận».
  2. Hộp nhận thêm một bản điền sẵn từ nơi gọi, để P-F05 ca 1b làm được mà không phải đổi luật chung.
- **Phiếu hoặc bảng phải đổi:** P-F57 ca 2, 2b (#1725), hoặc P-F05 ca 1b nếu muốn #1725 xong sớm. P-G96 dùng lại hộp ghi nhiều Chương nên hưởng theo.
- **Ai quyết:** TL.

### MD-430 · 🟠 · Dựng kho 16 Chương, hay sửa một cái tên trong kho, phải xác nhận từng Chương

- **Tài liệu muốn:** tác giả «có thể tạm ngừng đăng để tạo kho chương» (LD `01:75`); «16 Chương trong kho là 16 Chương khác được xác nhận Sẵn sàng đăng» (LD `01:105`, 09 `:1204`); truyện dài hay gặp «sửa một chi tiết chạm nhiều chương» (LD `01:71`).
- **Hiện đang:** lệnh xác nhận chỉ nhận một Chương. Đã đếm ở #1725: 4 lần bấm (hàng, ⋯, «Xác nhận sẵn sàng đăng…», «Xác nhận»), nên 16 Chương là 64 lần. «Xác nhận lại bản mới» là 2 lần mỗi Chương. Danh sách chỉ chọn được một hàng (thử Shift+bấm).
  - Các lượt nhiều Chương đã có chỗ nhận: đặt nhãn (P-E91 ca 7), ghi đã đăng (#1725), ghi đăng lại (P-G96). Riêng xác nhận sẵn sàng thì P-G61 `:73` ghi «Ngoài miền», P-E91 chỉ đặt bốn nhãn viết, và mình không thấy phiếu hay đợt nào nhận.
- **Tác giả gặp gì:** chuyển sang Lilikan với 32 Chương đã đăng và 16 Chương chờ đăng. Phần đã đăng ghi một lượt, 16 Chương kia phải bấm 64 lần, bỏ qua thì đầu trang không có số trong kho. Tuần sau đổi «Ông Sáu» thành «Ông Tám» bằng lệnh của P-F21 (#1966): cả 16 Chương thành «Đã sửa sau khi xác nhận», thêm 32 lần bấm. Không bấm thì gặp MD-429 ở từng Chương.
- **Đề xuất nhỏ nhất:** ở Kho, khi có từ hai Chương «Đã sửa sau khi xác nhận», một lệnh «Xác nhận lại {N} Chương…»: xem trước danh sách, bỏ ra được từng Chương, một Hoàn tác. Cùng hộp đó, mở từ Theo Chương, cho xác nhận lần đầu từ Chương đến Chương như «Ghi nhiều Chương đã đăng…»; Chương chưa có chữ hay đã xác nhận đúng bản thì bỏ ra và nêu tên.
- **Phiếu hoặc bảng phải đổi:** lõi và màn nên vào P-G96 (cùng hộp, cùng kiểu lượt, chưa có người nhận). P-G64 thêm mã lượt cho xác nhận nhiều **nơi**: hai phiếu nên dùng một mã lượt chung.
- **Ai quyết:** TL.

### MD-431 · 🟡 · Chia Chương đã đăng mà chưa gắn bản thì lượt xem trước nói là chưa từng đăng

- **Tài liệu muốn:** lần đăng thiếu mốc vẫn là lần đăng đã xác nhận, và app «báo riêng các trường hợp chưa gắn bản» (09 `:1202`). P-F84 ca 4: chia Chương đã đăng thì hộp nêu điều đó.
- **Hiện đang:** số lần đăng ở lượt xem trước đếm theo nhãn trong `work_progress` (`n2_library/chapter_split.rs:281-283`), mà lần đăng «Chưa rõ bản» không ghi nhãn đó (`m09_pub/records.rs:223`). Thử ở lõi bằng lệnh thật, cùng một Chương: gắn bản thì `published_staying` là 1, chưa gắn là 0.
- **Tác giả gặp gì:** đưa 32 Chương đã đăng vào, ghi «Chưa rõ bản» cả loạt, rồi chia đôi Chương 12 vì quá dài. Hộp không nhắc gì. Nửa sau thành Chương 13 «chưa đăng», các Chương sau lệch số với trên mạng, tác giả chỉ biết khi so lại.
- **Đề xuất nhỏ nhất:** đếm cả lần đăng chưa gắn bản. N2 không đọc bảng của M9, nên thêm vào phần khảo sát mà các mô-đun đã trả ở lượt xem trước.
- **Phiếu hoặc bảng phải đổi:** P-F84 (đang chờ P-K46), thêm một ca và một dòng ở Phạm vi cho lõi.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

«Đã có ở #1725» nghĩa là đã có mã trên nhánh, chưa vào `main`.

| Mã | Nay |
|---|---|
| MD-100 | **Đã sửa 02/01** (P-F46): đã thử mở bản đã lưu trên `main`. Lấy chữ từ đó: MD-428 |
| MD-116, MD-117, MD-119, MD-120, MD-121 | **Đã có ở #1725**. Lượt này thấy lại hai nhóm của Kho, hộp ghi nhiều Chương, hộp «Nơi đăng»; phần còn lại theo lượt trước |
| MD-118 | **Đã có ở #1725**. `main` vẫn «0 Xong nháp · 0 Đã biên tập» khi có Chương đã biên tập |
| MD-122 | **Đã có ở #1725**: trang Truyện ghi «Đã biên tập» kèm dấu «Đã đăng» như Tiến độ (đã thử). Trang Quyển chưa thử |
| MD-123 | **Đã có ở #1725** theo thân PR, chưa thử |
| MD-124 | **Còn**, P-F05 ca 1b, chờ P-C44 (#1923). Luật chọn bản: MD-429 |
| MD-125 | Lịch đăng: Kế hoạch đợt 6 |
| MD-250 | **Đã có ở #1725**: bản đã xác nhận được chọn sẵn, Kho ghi «Đã sửa sau khi xác nhận» (đã thử). Còn thiếu một câu ở hộp: MD-429 |
| MD-251 | **Đã có ở #1725**: dấu và bộ lọc «Đã sửa sau khi đăng» (đã thử); lõi P-G61 đã vào `main` |
| MD-252 | **Còn**, P-E91 Phần 3 ca 7, chờ P-K43 (#1981), P-E82, P-T25. Lõi đã có |
| MD-349, MD-350 | **Còn**, chuyển sang P-G96, chờ P-F57 |
| MD-351 | **Đã có ở #1725**: «Đã đăng v1 ngày 01/12. Ghi tiếp là bản cập nhật.» (đã thử) |

Số Chương lúc đăng, lượt trước nhắc lại: đã có phiếu P-G88, PR #1947 đang chờ duyệt.
