# P-F51 · Mục tiêu viết theo kỳ, tạm nghỉ được; tắt được việc ghi giờ viết

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết, thanh trạng thái.
- **Bản sửa của** Không có. Gộp P-F50 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu mục đích 30/12 7:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0713-muc-tieu-hanh-trinh.md), MD-112, MD-114. Phiếu «Mục tiêu theo kỳ» P-E07 nhắc là dự kiến. Mười một lệnh `jour_goal_*` và lõi P-M29, P-M75 đã đủ. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 6, 7, 14. TL sửa 30/12 theo [đối chiếu mục đích 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md). TL sửa 30/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md). TL sửa 31/12 theo [đối chiếu mục đích 8:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0813-muc-tieu-hanh-trinh.md). Chủ dự án chốt 31/12 08:53, câu 10, 11 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 1/1 theo mô phỏng [#1704](https://github.com/nguyenvanhoang0/Lilikan/pull/1704). Thêm ca 2c, 5e, 5f, 5g theo Quyết định TL 1/1 10:40 trên #1714. Quyết định TL 1/1 12:35 trên #1714: danh sách Mục tiêu chuyển sang [P-G93](P-G93-danh-sach-muc-tieu-viet.md); bỏ ca 3, phần còn lại của ca 2 và ca 4.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), UI/UX · **Mô phỏng** #1704 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) đã gộp #1413); **Mở khóa** [P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md), [P-G93](P-G93-danh-sach-muc-tieu-viet.md)

## Mục lục đọc

**17 mục · khoảng 9.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F51`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A27-Muc-tieu-theo-ky.md` | dòng 1–207 | 1–207 | 3.406 |
| 2 | `app/src/lib/features/journey/DailyGoal.svelte` | dòng 1–267 | 1–267 | 1.036 |
| 3 | `app/src/lib/features/journey/GoalDialog.svelte` | dòng 1–210 | 1–210 | 833 |
| 4 | `app/src/lib/features/journey/goals.ts` | dòng 1–76 | 1–76 | 412 |
| 5 | `docs/phieu/P-E07-noi-muc-tieu-viet.md` | dòng 24–70 | 24–70 | 908 |
| 6 | `src-tauri/src/journal.rs` | dòng 340–440 | 340–440 | 446 |
| 7 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 1–55 | 1–55 | 235 |
| 8 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 138–156 | 138–156 | 134 |
| 9 | `docs/phieu/P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md` | dòng 40–80 | 40–80 | 849 |
| 10 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 128–155 | 128–155 | 148 |
| 11 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 309–357 | 309–357 | 258 |
| 12 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 198–216 | 198–216 | 47 |
| 13 | `src-tauri/src/configuration.rs` | dòng 56–80 | 56–80 | 90 |
| 14 | `src-tauri/src/journal/worker.rs` | dòng 65–80 | 65–80 | 124 |
| 15 | `src-tauri/src/journal/worker.rs` | dòng 230–258 | 230–258 | 95 |
| 16 | `app/src/app/today-goal.ts` | dòng 1–56 | 1–56 | 282 |
| 17 | `app/src/app/StudioStatus.svelte` | dòng 150–185 | 150–185 | 125 |

## Mục tiêu

Chỉ viết hai buổi cuối tuần: đặt «3.000 tiếng mỗi tuần», năm ngày trong tuần không còn thấy «0 trên 800». Đang sửa bản thảo: đặt «10 giờ mỗi tuần». Đi vắng một tuần: bấm «Tạm dừng», quay lại bấm «Tiếp tục», tuần nghỉ không bị tính là hụt.

## Bất biến

1. Mục tiêu tác giả đã đặt không mất, không đổi số vì đổi màn hay đổi mức công cụ.
2. Kỳ đã qua giữ chỉ tiêu của lúc đó; kỳ tạm dừng không tính là hụt.
3. «Chưa đo» không bao giờ hiện thành 0.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đo theo tiếng, phút; kỳ ngày, tuần (phiên, Chương, tháng: P-G93) | đúng cách đo và kỳ của lõi; dòng mục tiêu và thanh trạng thái được cộng các ngày đã đo trong kỳ vì lõi chưa trả sẵn |
| 2b | Mục tiêu theo phút khi buổi viết còn đang mở | nay lõi chỉ tính phiên đã khép: màn ghi «Buổi đang viết được cộng sau khi kết thúc» |
| 2c | Chọn «Phút» (MD-346) | hộp và «Chi tiết cách đọc» của Sản lượng có câu «Tính lúc gõ và sửa. Ngừng tay quá một phút thì khoảng đó không tính.»; số phút lấy từ tham số `cap_thao_tac_tich_cuc` |
| 3 | (chuyển sang P-G93) | |
| 4 | Mục tiêu đặt bằng hộp, tự ghim (danh sách, xếp thứ tự, lấy lại: P-G93) | mục ghim đầu tiên hiện ở thanh trạng thái khi bật, **cả mục tiêu tuần**: «1.200 / 3.000 tiếng tuần này». A27 chỉ cho mục tiêu ngày: ghi Chỗ lệch |
| 5 | Đổi chỉ tiêu giữa kỳ | kỳ đã qua giữ chỉ tiêu cũ |
| 5e | Thứ Sáu 18/12 đặt 3.000 tiếng mỗi tuần; tuần có ngày tạm dừng (MD-347) | «Tuần này 300 trên 1.286 tiếng · tuần đầu, tính từ 18/12»; «đã trừ 3 ngày tạm dừng». Hộp, khi hôm nay không phải thứ Hai: «Tuần này tính từ hôm nay, 1.286 tiếng cho 3 ngày. Từ 21/12 là 3.000.» Cầu mẫu chia chỉ tiêu như lõi |
| 5f | Chữ dán không được tính (MD-348) | «0 là đã đo mà không gõ thêm; chữ dán hay nhập từ tệp không tính.»; hộp thêm «Chỉ tính chữ gõ trong app.» |
| 5g | Lõi im lặng khi đọc hay ghi ở `Journal.svelte`, `DailyGoal.svelte` | hết hạn chờ thì có «Thử lại» cùng `op_id`, nút không khóa mãi |
| 6 | Đặt xong, về viết | thông báo có «Hiện khi viết», bấm thì bật mục ở thanh trạng thái; mặc định vẫn tắt |
| 7 | Mức Cơ bản: hộp «Mục tiêu viết…» mở ra | chọn sẵn «tiếng», «mỗi ngày» như nay; đổi được sang phút và sang tuần ngay trong hộp. Phiên, Chương, kỳ tháng, nhiều mục tiêu cùng lúc: P-G93 |
| 8 | Tắt ghi nhật ký; ngày «Chưa đo» | nói rõ, không ghi hụt |
| 8b | Hành trình viết tắt ở Thư viện | thanh trạng thái không hiện mục tiêu; nút ở tab mở `#/p/toolset?scope=new-story`. `today-goal.ts` hỏi `jour.goal` ở Thư viện, như lõi |
| 8c | Tắt riêng ở một Truyện, Thư viện vẫn bật | tab và thanh cùng hiện như thường |
| 9 | Mất phản hồi, gửi lại; kho chỉ đọc | một mục tiêu; mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/features/resume/`, `app/src/app/today-goal.ts`, `app/src/app/pick-goal.ts`, `StudioStatus.svelte`, `App.svelte` (mục ở thanh trạng thái; ca 6 bật mục `today_goal` bằng đúng chỗ Cài đặt đang ghi), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/src/lib/features/settings-general/vi.json` (một câu ở Trợ giúp), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Phần 1 không Rust. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Không câu chê, không màu đỏ, không đếm chuỗi bị đứt.
- Ca 7 thay chốt 24/12 (A1.2 #118: Cơ bản chỉ có số tiếng mỗi ngày): ghi Chỗ lệch.
- Mục tiêu đang có của tác giả giữ nguyên, hiện như một mục tiêu theo ngày.
- Danh sách Phiên ở tab Hành trình viết đọc lại mỗi lần tab hiện ra, kể cả trong cùng ngày (câu hỏi 1 của #1413).
- Tên mục là «Hoạt động trên máy này» như A22. Thêm mục này thì đưa thanh tab của nhóm Dữ liệu về và sửa dòng phụ ở cột trái, vì P-F42 đã bỏ khi chỉ còn một tab.
- Tắt được nhật ký viết rồi thì câu ở «Dữ liệu của bạn» của [P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md) thêm «tắt được»; P-F70 chưa gộp thì để P-F70 viết.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** chuỗi ngày viết; nhắc nhở; xem theo năm.

## Phần 2 · Tắt được việc ghi giờ viết, và app nói rõ đang ghi hay không (từ P-F50 cũ)

### Mục tiêu

Không thích bị đếm giờ: Cài đặt › Dữ liệu › «Ghi hoạt động trên máy», tắt. Từ đó không phiên, không phút nào được ghi; chữ vẫn lưu như thường. Hành trình viết nói «Đang tắt ghi» kèm lối bật lại. Nay không có chỗ nào tắt, và tắt công cụ thì app vẫn ghi.

### Bất biến

1. Từ lúc tắt không thêm phiên, quãng hay phút nào vào nhật ký của phạm vi đã tắt.
2. Khoảng tắt đọc ra là «Chưa đo», không bao giờ là 0; khoảng có ghi không bao giờ thành «Chưa đo».
3. Tắt, bật không chạm chữ, lượt lưu và nhật ký đã có.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, đang mở một Chương để viết | phiên đang mở khép tại lúc tắt; gõ tiếp không ghi |
| 1b | Tắt ở Cài đặt rồi không mở Chương nào nữa | phiên vẫn khép tại lúc tắt, có khoảng «Chưa đo»; nay phiên mở tới khi rảnh 15 phút |
| 2 | Bật lại | ghi từ lúc bật; khoảng giữa là «Chưa đo» |
| 3 | Thư viện đang bật, **tắt** riêng cho một Truyện, một Quyển; rồi chọn lại «Theo Thư viện» | ghi theo thiết lập gần nhất; chọn lại thì khoảng tắt khép ngay lúc đó |
| 3b | Thư viện đang tắt | ô riêng ở Truyện, Quyển mờ, kèm «Bật ở Thư viện trước»: phần đọc của lõi coi khoảng tắt của Thư viện phủ mọi Truyện, nên bật riêng sẽ cho số sai |
| 4 | Tắt «Mục tiêu, phiên viết» ở Bộ công cụ | hộp nói «Nhật ký vẫn được ghi. Tắt ghi ở Cài đặt › Dữ liệu.» kèm lối tới đó |
| 5 | Đang tắt ghi mà có mục tiêu viết | mục tiêu nói vì sao số không chạy, không ghi 0 như chưa viết |
| 5b | Tắt ghi một phút buổi sáng, viết 200 tiếng trong ngày (MD-249): nay mục tiêu bỏ cả ngày | trả 200 tiếng kèm «đo một phần», như Sản lượng; tuần cũng cộng ngày đó |
| 5c | Tắt riêng Truyện «Nhật ký», mục tiêu «Mọi Truyện» 800 tiếng, viết 900 ở Truyện khác | 900 / 800 kèm dấu «đo một phần» như ca 5b, đủ chỉ tiêu thì tính là đạt; nay ngày nào cũng «chưa đo đủ» |
| 5d | Cả ngày tắt ghi ở chính phạm vi hoặc phạm vi cha, không có số nào | «Tạm dừng do tắt theo dõi», không tính vào chỉ tiêu tuần, tháng |
| 6 | Kho chỉ đọc; lưu thiết lập lỗi | mờ kèm lý do; ô về giá trị cũ, báo tại chỗ |

### Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/journey/`, `app/src/lib/features/toolset/` (một câu), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `src-tauri/src/configuration.rs`, `src-tauri/src/journal.rs` và bộ thử; `crates/lilikan-core/src/modules/m08_journey/` (`goal_progress.rs` cho ca 5b đến 5d, và hàm khép khoảng nếu thiếu). Không lệnh mới, không migration.

### Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Lưu `journal.enabled` xong thì adapter báo cho bộ ghi phiên, đúng phạm vi vừa đổi; nay bộ ghi chỉ biết khi có Chương được mở sau đó.
- Ca 5b đến 5d: mục tiêu dùng đúng luật «đo một phần» của Sản lượng (P-M95). Ca thử `marks_volume_gap_as_partial_for_story_and_all` đổi kỳ vọng. A27 dòng 69 và 70 ghi khác: ghi Chỗ lệch.
- Trả về: có số và có khoảng tắt thì `PartiallyUnmeasured` **kèm** số; không có số nào thì `RecordingOff` khi tắt ở chính phạm vi hay phạm vi cha, `PartiallyUnmeasured` khi tắt ở phạm vi con, cả hai không kèm số. `labels.ts`, `today-goal.ts` hiện số khi có số, không chỉ khi `measured`.
- Ca 1b, 3: `src-tauri/src/journal.rs` giữ phạm vi (Thư viện, Truyện, Quyển) của tài liệu đang viết; thiết lập vừa đổi phủ phạm vi đó thì khép phiên. Tắt riêng Truyện B khi đang viết Truyện A thì phiên của A không bị khép. Không sửa `n6_framework/`.
- Bản đầu không ghi ngày bắt đầu tắt: mỗi lần mở kho tạo một khoảng tắt mới, lấy khoảng cuối sẽ ra ngày mở app.
- **Bật riêng** khi Thư viện tắt: cần phiếu lõi sửa cách đọc khoảng tắt, để sau.
- Dùng lệnh đọc, ghi thiết lập sẵn có; công tắc theo [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md).
- Nhật ký nằm trên máy và đi theo bản sao lưu Toàn Thư viện, vì «Đưa nhật ký vào bản sao lưu kho» bật sẵn; không muốn vậy thì tắt mục đó ở Kho và sao lưu (Quyết định TL 1/1 20:08, MD-380; không đổi mặc định). Câu dưới công tắc và câu ở «Dữ liệu của bạn» nói đúng điều đó; câu dưới công tắc nói thêm app vẫn ghi giờ mở app cùng lỗi vào tệp báo lỗi (tự xóa sau 14 ngày, không có chữ của truyện), kèm lối tới «Dữ liệu của bạn» ở Trợ giúp (MD-180).
- **Xóa toàn bộ nhật ký** là việc của [P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md), nút đặt ngay dưới công tắc này. Xuất nhật ký để sau bản đầu.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** «Thống kê sử dụng».

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Phần 2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 5 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [x] Phần 2: Ca 1, 1b, 3 đỏ trước khi sửa, chạy qua lệnh thật.
- [x] Phần 2: Mọi ca của Bảng ca; ca 1, 2 qua lệnh thật.
- [ ] Phần 2: **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1714 đã duyệt Đạt.

## Không làm

Đổi cách đếm.

## Bàn giao

**Chờ duyệt vòng 2**, PR #1714. Đã đọc 17/17; đọc thêm `src-tauri/src/tests/idea/draft_moves.rs` để dùng lại cách so cầu mẫu với lõi. Danh sách Mục tiêu (phiên, Chương, tháng, phạm vi khác, nhiều mục tiêu, ghim, lấy lại) không nằm trong PR này, xem P-G93.

**Đã xong**

- Phần 2, đủ các ca: tắt, bật ghi ở Cài đặt › Dữ liệu cho Thư viện, Truyện, Quyển; phiên khép ngay lúc tắt; ngày tắt một phần vẫn giữ số.
- Hộp «Mục tiêu viết…»: tiếng hay phút, mỗi ngày hay mỗi tuần, tạm dừng, tiếp tục; Hoàn tác được. Mở thẳng từ ⋯ của Chương và Bảng lệnh.
- Dòng mục tiêu theo tuần kèm «đo một phần», «tuần đầu», số ngày tắt ghi, tạm dừng. Mục tiêu tuần đã ghim hiện ở thanh trạng thái.
- Góp ý HD-417, 418, 419, 421, 423; ca 2c, 5e, 5f, 5g (Quyết định TL 1/1 10:40).
- Cầu mẫu so với lõi thật qua IPC: `app/tests/fixtures/p-f51/goal-steps.json`, một dòng ở `tools/ci_scope.sh`.
- Duyệt vòng 1: bật lại ở Thư viện thì ô của Truyện, Quyển đọc lại ngay. Bỏ cuộc hay bị từ chối giữa lúc đổi cách đo thì còn đúng mục tiêu cũ. Tab hiện lại thì số của mục tiêu cũng đọc lại. Đọc lỗi thì hộp không tự bật về sau.
- Quyết định TL 1/1 20:08 (MD-380): câu dưới công tắc và câu ở «Dữ liệu của bạn» nói nhật ký đi theo bản sao lưu Toàn Thư viện, và chỗ tắt. Hai ca ở `recording-settings.spec.js`, `help.spec.js`, đỏ trên câu cũ. Không đổi mặc định.

**Điểm nối cho P-G93:** `simpleGoals`, `GoalChange` ở `goals.ts`; `periodCount` ở `period-count.ts`; `goalLineText`, `targetText` ở `labels.ts`. Các lệnh `jour_goal_pin_*` chưa có ở `bridge/commands.ts`.

**Kiểm đã chạy:** xem thân PR.

**Chỗ lệch bản sao**

- A27 chỉ cho mục tiêu ngày lên thanh trạng thái; mã cho cả mục tiêu tuần (ca 4).
- A27 dòng 69, 70: ngày có quãng tắt mà vẫn có số hiện số kèm «đo một phần» (ca 5b).
- Ca 7 thay chốt 24/12 (A1.2 #118). A27 đặt Tạm dừng ở ⋯ của thẻ; nay ở hộp vì chưa có thẻ.
- A22 có «Lịch sử phiên viết», «Xuất nhật ký»: để sau bản đầu.

**TL đã trả lời (1/1 12:35):** kỳ chỉ gồm ngày tắt ghi giữ nguyên chỉ tiêu; chữ gõ lúc tắt mà lượt lưu tới sau khi bật lại vài giây được tính. Nút bật ở ca 8b giữ như đang làm, P-F62 hàng 12d đổi sau.

**Người kiểm còn lại:** xem hình trên Windows; phần hình ở nợ hình `docs/phat-trien/no-hinh/P-F51.md`.

**Đóng phiếu (TL, 2/1):** PR #1714 đã gộp vào `main` qua PR ghép #1963. Mục tiêu viết theo Chương, tiếng, phút có thật; đổi mục tiêu hỏi trước khi bỏ mốc cũ. Nút «Thử lại» khi kho bận ở P-C53 hàng 7.
