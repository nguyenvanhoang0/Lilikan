# Đối chiếu mục đích · Đăng kỳ, tiến độ từng Chương, bản nào đã đăng ở đâu · 2026-12-30 08:15

- **Tạo lúc** 2026-12-30 08:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 8206a3730144d897b456a3f6a005ffa70d581cf3 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: đăng xong, sửa vài chữ rồi mới ghi lần đăng thì app giữ chữ vừa sửa và gọi đó là bản đã đăng. 1 🔴, 8 🟠, 1 🟡, 2 câu hỏi.

**Cách kiểm.** Màn thật trên `main` với bộ lệnh mẫu, Chromium 1440x900. Ca 60/48/32 bơm dữ liệu vào lượt đọc của màn. MD-116, MD-122, MD-123 chạy thêm trên lõi thật (Linux) bằng ba ca tạm ngoài repo.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; cửa sổ dưới 1440 px; Đăng kỳ tắt; nhiều ngôn ngữ; phần của các phiếu chưa gộp (P-F05, P-F18, P-F46, P-E33) chỉ đọc phiếu.

**Kiểu tác giả đã đi thử** («HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`): người vừa viết vừa đăng (HS `:99`), và người viết theo mạch đã có nhiều Chương đăng từ trước (HS `:270`; tệp thử đầu tiên ở Lilikan-doc `06:7`). Người dựng thế giới trước khi viết chưa có gì để đăng nên không đi.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Thêm nơi đăng đầu tiên, ghi Chương 1 đã đăng ngày 01/12 kèm liên kết | xong, có Hoàn tác 8 giây | Có: gõ sai tên nơi đăng thì không sửa được (MD-121) |
| Đang viết Chương 1, vừa dán lên web, muốn ghi lại | 7 lần bấm | Có (MD-124) |
| Đăng xong, sửa tiếp, hôm sau mới ghi | ghi được, ghim nhầm chữ | Không, và đó là chỗ hại (MD-116) |
| Ghi nhầm Chương, nhận ra sau 8 giây | không có nút nào để sửa | Có (MD-117) |
| Xem còn bao nhiêu Chương để dành | mở Kho sẵn sàng, tự trừ bản cập nhật | Có (MD-119) |
| Ghi 32 Chương đã đăng từ trước | mỗi Chương 3 lần bấm và gõ ngày | Có (MD-120) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09» là `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`; «TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đăng kỳ vừa đăng xong cần ghi đúng bản nào đã đăng ở đâu, để sau này sửa tiếp hay đảo Chương vẫn mở lại được đúng chữ đó | LD `01:103`, `01:107`; TH `:155-158`; 09 `:1202`; HS `:123`, `:167` | **Đạt một phần** | Ghi ngay thì đúng, viết tiếp vẫn giữ đúng bản. Ghi muộn thì sai: MD-116. Sửa lần ghi nhầm: MD-117. Mở lại bản: **Chưa tới**, P-F46 |
| 2 | Tác giả đăng kỳ, giữa hai kỳ hoặc lúc tạm nghỉ, cần biết kho còn bao nhiêu Chương để giữ lịch | LD `01:69`, `01:75`; 09 `:1095`, `:1204` | **Đạt một phần** | Có Kho sẵn sàng, nhưng trộn bản cập nhật: MD-119 |
| 3 | Tác giả truyện dài cần thấy ba tiến độ viết, biên tập, đăng tách nhau, ngay ở Truyện, Quyển, Soạn thảo, để biết tác phẩm đang ở đâu | LD `01:103`; TH `:177-180`; 09 `:1198-1204` | **Sai** ở tổng số | MD-118, MD-122. Không phụ thuộc Hành trình viết: đạt |
| 4 | Tác giả sửa một Chương đã đăng cần biết Chương nào còn bản cập nhật chờ đăng | LD `01:103`; 09 `:1202`; HS `:123` | **Thiếu** | Lõi có tính, màn không nói: MD-119 |
| 5 | Tác giả đăng nhiều nơi hoặc đổi nền tảng cần theo dõi riêng từng nơi, gỡ và đăng lại mà không mất lịch sử | LD `01:75`; 09 `:1192`, `:1206` | **Thiếu** | MD-121, MD-125 |
| 6 | Tác giả có lịch cần thấy ngày tới hạn, và app không tự coi là đã đăng | LD `01:72`; HS `:99`; 09 `:1206` | **Thiếu** | Mức Nâng cao, không có trong đợt nào: MD-125 |
| 7 | Tác giả đã đăng nhiều Chương trước khi dùng Lilikan cần ghi lại việc đó, kể cả khi không còn đúng bản | LD `06:7`; 09 `:1202`; HS `:272` | **Đạt một phần** | MD-120, câu hỏi 1 |

## Phát hiện

### MD-116 · 🔴 · Ghi lần đăng sau khi đã sửa tiếp thì app giữ nhầm chữ vừa sửa làm «bản đã đăng»

- **Tài liệu muốn:** «kiểm thử khả năng xác định chính xác bản đã đăng từ dữ liệu của chính tác giả» (LD `01:107`). «Bản đã đăng» mở «đúng mốc nội dung đã ghim» (09 `:270`).
- **Hiện đang:** hộp Ghi lần đăng cho chọn ngày đã qua, nhưng ô «Bản đã lưu» chỉ có bản mới nhất của mỗi phiên bản, đúng Hợp đồng của P-E09 (`:58`, `:68`; `snapshot.rs`, hàm `revisions`; `RecordDialog.svelte`, `revisions`). Ô ghi «Bản v1», không có giờ. Ca tạm trên lõi: lưu chữ A, rồi lưu chữ B trong cùng v1; lượt đọc của màn chỉ còn trả B, dù A vẫn trong kho. Ghi xong, hàng ở Lần đăng nói «Mở bản v1 để đọc lại đúng chữ đã công bố».
- **Tác giả gặp gì:** tối 01/12 đăng Chương 12. Ngày 03 viết lại đoạn cuối, vẫn ở v1. Ngày 05 nhớ ra, ghi lần đăng ngày 01/12, bản v1. Một tháng sau độc giả báo câu sai: mở «bản đã đăng» thì thấy đoạn viết lại, không phải chữ trên blog. App không báo gì, và sau 8 giây thì không sửa được (MD-117). P-F46 sẽ làm sai này lộ rõ, vì màn mở đúng `revision_id` đã ghim.
- **Đề xuất nhỏ nhất:** ô bản kê thêm các mốc cuối phiên, mỗi mốc có giờ: «v1 · mới nhất, 05/12 20:10», «v1 · 01/12 21:40». Đổi ngày đăng thì app chọn sẵn mốc gần nhất trước hết ngày đó. Tối thiểu: khi bản mới nhất được sửa sau ngày đăng, hộp nói «Bản này đã sửa sau ngày 01/12» và cho chọn «Chưa rõ bản».
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ M (lượt đọc của M9 trả thêm mốc và giờ, hộp chọn), nên xong trước P-F46.
- **Ai quyết:** TL. «Chưa rõ bản» là câu hỏi 1.

### MD-117 · 🟠 · Ghi nhầm lần đăng, quá 8 giây thì không sửa, không gỡ được

- **Tài liệu muốn:** «Tác giả xác nhận hoặc thu hồi» tiến độ (09 `:1200`). «Khi có gỡ hoặc đăng lại, ghi sự kiện mới ở đúng đích và giữ lần đã công bố» (09 `:1206`).
- **Hiện đang:** thử: ghi Chương 1, chờ 9 giây. ⋯ của Chương có «Xác nhận sẵn sàng đăng…» và «Thu hồi sẵn sàng đăng», cả hai mờ. Hàng ở Lần đăng chỉ có «Mở bản v1». Không đổi được Chương, ngày, liên kết. P-B73 `:45` ghi «sửa nhầm bằng ghi lần gỡ (lõi chưa có lệnh)», và chưa phiếu nào nhận lệnh đó.
- **Tác giả gặp gì:** chọn nhầm Chương 13 thay vì 12. Chương 13 thành «Đã đăng», rời kho để dành, và không xác nhận sẵn sàng lại được với bản đó (`progress.ts:235-246`). Từ đó số đã đăng luôn thừa một. Liên kết quên dán cũng không thêm sau được.
- **Đề xuất nhỏ nhất:** ⋯ ở hàng Lần đăng có «Sửa ngày, liên kết…» và «Bỏ lần ghi nhầm…» (hỏi lại, giữ dấu trong lịch sử). Đây là sửa ghi chép, khác với «đã gỡ bài khỏi web» của mức Nâng cao.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S (hai lệnh ở M9, đi qua gói sao lưu) và phiếu nối cỡ S; A26 mục 4.
- **Ai quyết:** TL.

### MD-118 · 🟠 · 60 Chương xong nháp, 48 đã biên tập thì màn ghi «12 Xong nháp · 0 Đã biên tập»

- **Tài liệu muốn:** «Hiện **60 Xong nháp · 48 Đã biên tập · 32 Đã đăng · 16 trong kho**» (09 `:1204`); đây cũng là ca nghiệm thu của bước 7E (`Lilikan-15:120`).
- **Hiện đang:** bơm đúng ca đó, đầu trang ghi «60 Chương · 0 Dự kiến · 0 Đang viết · 12 Xong nháp · 0 Đã biên tập · 16 Sẵn sàng đăng · 32 Đã đăng». Màn đếm theo nhãn đang hiện (`progress.ts`, `stageCounts`). Lõi đếm đúng từ P-M37 (`summary.rs`, `summarize_progress`), nhưng không màn nào gọi `pub_progress_get`.
- **Tác giả gặp gì:** đã biên tập 48 Chương, mở Tiến độ thấy «0 Đã biên tập». Tưởng nhãn đã đặt bị mất, hoặc đi đặt lại.
- **Đề xuất nhỏ nhất:** đếm theo mức đã đạt: «60 xong nháp · 48 đã biên tập · 32 đã đăng · 16 trong kho». Nhãn có số 0 thì bỏ.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S sau P-F18 (cùng tệp), chung với MD-119. Bộ lọc Nhãn vẫn lọc theo nhãn đang hiện, nên số cạnh nó cần câu riêng.
- **Ai quyết:** TL.

### MD-119 · 🟠 · Kho sẵn sàng trộn Chương mới với bản cập nhật của Chương đã đăng, và không nói Chương nào chờ cập nhật

- **Tài liệu muốn:** «Kho đếm… một lần mỗi Chapter. Bản cập nhật của chương đã đăng có lối đọc riêng» (09 `:1204`). Nhãn «Có bản cập nhật chờ đăng» khi bản mới sẵn sàng ở đích (09 `:1202`).
- **Hiện đang:** ca trên thêm bản v2 sẵn sàng cho Chương 1 đến 5: Kho ghi «21 mục», năm bản cập nhật đứng đầu, chữ y như Chương mới. Ở Theo Chương, năm Chương đó vẫn chỉ ghi «Đã đăng bản v1». Lõi tách sẵn `backlog` và `pending_updates`, nhưng lượt đọc của trang gộp lại (`snapshot.rs:156-159`). P-B73 `:53` để nhãn này ở ngoài; chưa phiếu nào nhận.
- **Tác giả gặp gì:** định nghỉ hai tuần, mỗi ngày đăng một Chương, thấy kho 21 thì yên tâm. Thật ra chỉ có 16 Chương mới. Và lần sửa Chương 3 vẫn nằm chờ vì không chỗ nào nhắc.
- **Đề xuất nhỏ nhất:** Kho chia hai nhóm có số: «Chưa đăng · 16», «Bản cập nhật · 5». Ở Theo Chương, dòng phụ ghi «Đã đăng v1 · v2 chờ đăng».
- **Phiếu hoặc bảng phải đổi:** chung phiếu với MD-118; lượt đọc trả thêm một cờ.
- **Ai quyết:** TL.

### MD-120 · 🟠 · Truyện đã đăng nhiều Chương từ trước phải ghi từng Chương một

- **Tài liệu muốn:** tệp thử đầu tiên là người «đang viết truyện dài đăng kỳ, đã có nhiều chương» (LD `06:7`). «Quyển 1 đã đăng, Quyển 2 đang viết» (HS `:272`).
- **Hiện đang:** hộp chỉ nhận một Chương. Nhanh nhất là «Mở tiến độ», «Ghi lần đăng…», gõ ngày, «Ghi lần đăng»: 3 lần bấm và một ngày cho mỗi Chương. Ở trang Quyển, «Đã đăng» mờ khi Đăng kỳ bật. P-E11 `:118` để «đặt nhãn cho nhiều Chương một lượt» ra ngoài; chưa phiếu nào nhận, cả cho Xong nháp và Đã biên tập.
- **Tác giả gặp gì:** đưa 32 Chương đã đăng vào Lilikan, muốn trang Tiến độ dùng được thì bấm gần 100 lần và gõ 32 ngày. Bỏ dở thì mọi con số ở đây sai, kho và lịch cũng sai theo.
- **Đề xuất nhỏ nhất:** «Ghi nhiều Chương đã đăng…»: chọn từ Chương đến Chương, một nơi đăng, một ngày chung hoặc ngày đầu và nhịp đăng, xem trước rồi ghi một lượt, Hoàn tác cả lượt.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S (một lượt nhiều lần đăng) và phiếu nối cỡ M; A26 mục 4 thêm hộp.
- **Ai quyết:** TL; bản nào được ghim ở câu hỏi 1.

### MD-121 · 🟠 · Nơi đăng chỉ thêm được một lần, gõ sai tên không sửa được, đổi nền tảng thì không ghi được nơi mới

- **Tài liệu muốn:** «một đích mặc định đặt tên ở Truyện», mức Cơ bản (09 `:1190`). Tác giả có thể «đổi chỗ đăng» (LD `01:75`).
- **Hiện đang:** nút «Thêm nơi đăng» chỉ hiện khi Truyện chưa có nơi nào (`ProgressPage.svelte:704`). Thử: gõ «Blog cá nhan», bấm Thêm; nút biến mất và không có chỗ sửa. `pub_target_rename`, `pub_target_default_set` có đủ ở lõi và cầu lệnh, không màn nào gọi. P-E09 `:116` để ra ngoài; chưa phiếu nào nhận.
- **Tác giả gặp gì:** sau 40 Chương, chuyển từ một trang truyện sang blog riêng. Mọi lần đăng mới vẫn phải ghi vào trang cũ, nên câu hỏi «Chương này đã có ở đâu» luôn trả lời sai.
- **Đề xuất nhỏ nhất:** «Nơi đăng…» ở đầu trang Tiến độ: đổi tên, thêm nơi mới, đặt làm mặc định. Lần cũ giữ nguyên nơi cũ.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S, dùng lệnh sẵn có. Ghi song song nhiều nơi: câu hỏi 2.
- **Ai quyết:** TL cho đổi tên và đổi nơi; chủ dự án cho nhiều nơi cùng lúc.

### MD-122 · 🟠 · Cùng một Chương, trang Quyển và trang Tiến độ ghi hai nhãn khác nhau

- **Tài liệu muốn:** «Danh sách Chương có sáu nhãn», một tập nhãn chung cho Tiến độ, kho và danh sách (09 `:1198`). Tổng quan Chương nói được «có phiên bản đã đăng» (TH `:158`).
- **Hiện đang:** trang Truyện, trang Quyển lấy nhãn đặt **gần nhất**, chưa đặt thì ghi «Dự kiến» (`structure/stages.ts`, `currentMark`, `currentStage`). Tiến độ lấy mức **cao nhất**, chưa đặt thì ghi «Chưa có nhãn». Thử: «Cầu Bến Gió» đã có chữ, trang Quyển ghi «Dự kiến», Tiến độ ghi «Chưa có nhãn». Ca tạm trên lõi: Đã biên tập rồi đặt lại Đang viết thì Tiến độ vẫn trả `edited`, còn nhãn gần nhất là `writing`.
- **Tác giả gặp gì:** quyết định viết lại Chương 20, đặt về «Đang viết». Sang Tiến độ vẫn «Đã biên tập», và Chương này vẫn được tính là xong. Chương đã đăng mà đặt «Xong nháp» cho bản v2 thì trang Quyển không còn dấu nào cho biết nó đã lên mạng.
- **Đề xuất nhỏ nhất:** một quy tắc cho cả ba trang: nhãn là việc đặt gần nhất, cộng dấu riêng «Đã đăng» khi có lần đăng còn hiệu lực. Chương có chữ mà chưa đặt nhãn thì ghi «Đang viết» ở cả hai.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S (lượt đọc của M9 và `stages.ts`); quy tắc «mốc gần nhất» của P-B79 giữ nguyên. MD-118 cần tính lại theo quy tắc này.
- **Ai quyết:** TL.

### MD-123 · 🟠 · Lưu trữ Quyển hay Chương đã đăng thì lần đăng của nó biến mất khỏi Tiến độ

- **Tài liệu muốn:** «Chương bị lưu trữ hoặc xóa: bản ghi lần đăng giữ, số đã đăng giữ» (09 `:1210`).
- **Hiện đang:** lõi giữ đúng: ca tạm lưu trữ Quyển có Chương đã đăng, tổng hợp vẫn ra 1 đã đăng, lượt đọc của trang vẫn trả 1 lần đăng. Nhưng màn bỏ mọi lần đăng của Chương không còn trong danh sách (`ProgressPage.svelte:387-391`), và số «Đã đăng» cũng chỉ đếm Chương còn trong mạch. Thử với 33 lần đăng, một thuộc Chương đã cất: Lần đăng ghi «32 mục».
- **Tác giả gặp gì:** cất Quyển 1 cũ đã đăng để viết lại. Bản cũ vẫn đang ở trên mạng, nhưng Tiến độ không còn dòng nào về nó: không ngày, không liên kết, để đi gỡ hay thay.
- **Đề xuất nhỏ nhất:** Lần đăng vẫn hiện hàng đó, thêm dấu «Đang ở Lưu trữ»; đầu trang ghi «33 đã đăng, 1 ở Lưu trữ».
- **Phiếu hoặc bảng phải đổi:** chung phiếu với MD-118; lượt đọc trả thêm tên Chương đã cất. Nên có trước khi P-E33 cho lưu trữ từ trang Truyện (#1247).
- **Ai quyết:** TL.

### MD-124 · 🟠 · Đăng xong từ Soạn thảo, muốn ghi lại phải đi 7 lần bấm và chọn lại Chương đang mở

- **Tài liệu muốn:** Tiến độ có lối ngay ở nơi viết: xác nhận «tại… P04 **Phiên bản và tiến độ**» (09 `:1200`). A26 `:393`: từ ⋯ tài liệu là 2 lần bấm.
- **Hiện đang:** Thư viện (hay «← Quyển»), Truyện, Tiến độ, «Ghi lần đăng…», ô Chương, chọn Chương, «Ghi lần đăng». Hộp đã nhận Chương điền sẵn, nhưng P-E09 `:116` để việc mở từ Soạn thảo ra ngoài. P-F05 chỉ nhận mục «Tiến độ Chương…», không nhắc «Ghi lần đăng…» mà A26 `:174-175` vẽ cạnh nhau.
- **Tác giả gặp gì:** 23 giờ dán xong Chương lên web, đường ghi dài nên để mai. Mai sửa tiếp rồi mới ghi, và rơi đúng vào MD-116.
- **Đề xuất nhỏ nhất:** P-F05 thêm mục «Ghi lần đăng…» mở hộp với Chương đang viết; lưu chữ xong mới mở.
- **Phiếu hoặc bảng phải đổi:** P-F05 (đang chờ), một hàng ở Bảng ca. Hai mô-đun không import nhau, nên hộp mở qua đường chung của app.
- **Ai quyết:** TL.

### MD-125 · 🟡 · Lịch đăng, gỡ và đăng lại không có trong đợt nào, mà hộp đã nhắc tới lịch

- **Tài liệu muốn:** TD-03, mức Nâng cao (09 `:1192`, `:1206`). Lịch theo từng đích đã chốt (A1.2 #108); mức Cơ bản không có lịch.
- **Hiện đang:** Kế hoạch đợt 5 và 6 không có dòng nào cho Tiến độ và đăng kỳ. Danh mục vẫn có `jour.sched` «Lịch đăng» trong gói «Đăng kỳ, Web novel» (`danh_muc_ma.toml:112`, `:243`), nên khi P-E04 xong sẽ có một công tắc không mở ra gì. Hộp Ghi lần đăng ghi «Ngày lịch đến hạn không tự thành Đã đăng.» trong khi app chưa có lịch.
- **Tác giả gặp gì:** bật gói Đăng kỳ, đọc câu nhắc trong hộp rồi đi tìm chỗ đặt lịch, không có.
- **Đề xuất nhỏ nhất:** thêm dòng «M9 bước 2» vào bảng đợt 6: lịch đăng, gỡ và đăng lại; tới lúc đó Bộ công cụ ghi «chưa có trong bản này» như các mô-đun khác. Bỏ câu về ngày lịch trong hộp.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6, mục 3; P-E04; câu trong hộp gộp vào phiếu của MD-117.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Chương đã đăng từ trước mà không còn đúng bản thì có cho ghi «Chưa rõ bản» không?** Chốt 22/12 (A1.2 #107) bắt buộc chọn bản đã lưu, nên người mới dùng Lilikan buộc phải nhận chữ hôm nay là chữ đã đăng (MD-116, MD-120). Đặc tả đã có sẵn trạng thái «Có lần đăng đã xác nhận · Chưa gắn bản» (09 `:1202`), và lõi ghi được. **Đề xuất:** có, là một lựa chọn trong ô bản; mặc định vẫn chọn sẵn một bản.
2. **Bản đầu có ghi được nhiều nơi đăng cùng lúc không?** Nay mức Cơ bản chỉ có một nơi mặc định (09 `:1190`), nhiều nơi là Nâng cao. Người đăng cùng Chương ở hai trang không ghi được trang thứ hai. **Đề xuất:** có cho thêm nơi đăng và chọn nơi lúc ghi; lịch đăng, gỡ và đăng lại vẫn để sau.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: «Mở bản v1» không mở bản nào (MD-100, P-F46); đã gửi bản nào cho ai (MD-101, P-F48); số Chương lúc đăng khi thêm ngoại truyện (P-F13, và #409 · 29/12 23:30 mục 7); Tiến độ thành tab của trang Truyện và trang Quyển (P-F18, P-E91); cột Phiên bản đọc lần đăng từ đâu (#409 · 30/12 07:30 mục 6).
