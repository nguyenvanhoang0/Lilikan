# P-E34 · Sản lượng của Hành trình viết trên kho thật: ngày «Chưa đo», hai cách xem

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. Gộp P-K15, P-E54 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Hai cách xem tách sang [P-E34](P-E34-noi-san-luong.md) (chủ dự án chốt 29/12 07:07). TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 8. TL sửa theo mô phỏng [#1170](https://github.com/nguyenvanhoang0/Lilikan/pull/1170) 29/12. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 3. Chủ dự án chốt 29/12 16:04: ngày tắt ghi mà không có số là «Chưa đo», lõi làm ở [P-E34](P-E34-noi-san-luong.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1253 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md) đã gộp #1236); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 4.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E34`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/journey/OutputView.svelte` | dòng 1–90 | 1–90 | 364 |
| 2 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 85–336 | 85–336 | 701 |
| 3 | `app/src/lib/features/journey/Journal.svelte` | dòng 26–138 | 26–138 | 401 |
| 4 | `app/src/lib/features/journey/journey.ts` | dòng 143–272 | 143–272 | 564 |
| 5 | `app/src/lib/features/journey/Stats.svelte` | dòng 1–19 | 1–19 | 64 |
| 6 | `docs/phieu/P-M95-so-tieng-theo-ngay.md` | dòng 28–70 | 28–70 | 697 |
| 7 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 59–72 | 59–72 | 117 |
| 8 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 127–219 | 127–219 | 290 |
| 9 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 457–545 | 457–545 | 399 |
| 10 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 1–80 | 1–80 | 277 |
| 11 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 421–456 | 421–456 | 234 |
| 12 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 547–569 | 547–569 | 68 |
| 13 | `crates/lilikan-core/src/modules/m08_journey/output_tests.rs` | dòng 273–295 | 273–295 | 93 |
| 14 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 309–331 | 309–331 | 460 |

## Mục tiêu

Tác giả mở Hành trình viết › Sản lượng, chọn tuần này: 1.250 tiếng, 95 phút, 4 phiên và bảy hàng ngày. Hai ngày tắt ghi hiện «Chưa đo».

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/bridge/`, `app/tests/journey.spec.js`, `app/tests/live-journey.spec.js` (ca đang đòi đúng 2 mục thành 3). Không sửa lõi. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Màn đã đăng ký từ [P-B49](P-B49-noi-hanh-trinh-viet.md): phiếu này **mở mục Sản lượng ở màn thật** (nay bị cắt ở `JourneyPage.svelte`); Tiến độ vẫn ẩn. Mục này chỉ đọc.
- Sản lượng có **lượt đọc riêng**, mã lượt riêng; đang tải, lỗi có Thử lại nằm trong mục, mục Phiên không bị ảnh hưởng.
- Cả kỳ chưa đo: tiếng và phiên ghi «Chưa đo», phút «Chưa có dữ liệu», ẩn câu «Thói quen viết». «Đo một phần» là dòng phụ nhỏ dưới số (Chỗ lệch).
- Mỗi ngày một hàng bấm được, kể cả các ngày chưa đo liền nhau. Nút «Tùy chọn nhật ký…» ẩn ở màn thật vì chưa có nơi mở (Chỗ lệch).
- Đọc `jour_output_get` ([P-M95](P-M95-so-tieng-theo-ngay.md)); tổng lấy từ lõi, không cộng ở giao diện.
- Bốn nghĩa tách nhau: 0, «Chưa đo», «Đo một phần» (vẫn hiện số đã đo, kể cả 0), và **ngày chưa tới**: giữ hàng, để trống, không ghi «Chưa đo», không vào câu kể ngày tắt ghi. Số phút trống ở **mọi** phạm vi đều hiện «Chưa có dữ liệu», không hiện 0; phút làm tròn khi hiện.
- Phần giải thích thêm: «Số phiên tính mọi phiên có gõ ở phạm vi này, nên có thể khác số hàng ở mục Phiên.»
- Đổi phạm vi, kỳ, và cả sau lỗi rồi Thử lại, thì giữ mục đang mở. Bấm một ngày mở mục Phiên lọc đúng ngày đó, có dòng «Đang xem 20/11» kèm nút «Xem cả kỳ»; đổi kỳ hoặc phạm vi thì tự bỏ lọc. Danh sách trống mà ngày có tiếng: «Chữ của ngày này thuộc phiên bắt đầu ở ngày hoặc nơi khác.»; ngày không có tiếng: «Ngày này không có phiên viết.»

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** xuất số liệu; so hai kỳ. Nên làm Phần 2 (lõi) trước.

## Phần 2 · Ngày tắt ghi nhật ký mà không có số nào là «Chưa đo» (từ P-K15 cũ)

### Mục tiêu

Tác giả tắt ghi nhật ký cả ngày 19/11, tối chỉ mở app từ 21 đến 22 giờ. Sản lượng ghi ngày đó «Chưa đo». Nay ra «Đo một phần, 0 tiếng», vì khoảng tắt được khép lúc đóng kho nên không phủ hết ngày.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | chưa đo, mọi số trống |
| 2 | Tắt ghi một phần ngày, trước đó đã gõ 300 tiếng | đo một phần, 300 tiếng |
| 3 | Tắt ghi một phần ngày; không gõ nhưng có bản ghi tay 20 phút | đo một phần, 20 phút |
| 4 | Không tắt ghi, không viết | đo đủ, 0 |
| 5 | Chỉ một phạm vi **con** tắt ghi (Quyển 2), đang xem cả Truyện, không có số | đo một phần, 0 |
| 6 | Hôm nay, tắt ghi từ 9 giờ, chưa có số | chưa đo |
| 7 | Tổng của bảy ngày có ngày ca 1 | bỏ qua ngày đó, tổng không trống vì nó |
| 8 | Tắt ghi **trọn** ngày, ghi tay 60 phút | đo một phần, 60 phút, tổng có cộng |
| 9 | Ngày có khoảng tắt, chỉ dán chữ | chưa đo |
| 10 | Xem Quyển, ngày có khoảng tắt, không gõ | chưa đo |

### Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/output.rs` và bộ thử; mô tả của `jour_output_get` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` nếu có nói về trạng thái ngày (phiếu cho phép). Không migration, không lệnh mới.

### Hợp đồng

- Ngày có khoảng tắt ở phạm vi đang đọc hoặc phạm vi cha **và** không có số nào: `Unmeasured`, mọi số trống. Có số: `PartiallyMeasured`, tiếng và phiên không có thì là 0.
- **«Có số»** là tiếng, phút hoặc phiên **lớn hơn 0**, hoặc phút thiếu căn cứ (trừ khi xem **Quyển**: phút ở đó luôn trống, không phải thiếu căn cứ). Phiên chỉ dán chữ có dòng phút bằng 0: không phải có số. Xét theo số mà phạm vi đang xem trả về: xem Quyển thì bản ghi tay không tính, như nay. Khi xem gồm cả Wiki thì số Wiki cũng tính.
- Hệ quả đã nhận: tắt ghi một phút rồi bật lại, cả ngày không viết, cũng là «Chưa đo».
- Câu này **thay** câu của P-M95 «chỉ ngày tắt trọn mới là chưa đo và số rỗng»: ngày tắt trọn mà có bản ghi tay thì vẫn là đo một phần.
- Mục tiêu viết không đổi (`tracking_status` giữ nguyên).

### Miền hỗ trợ

- Trong miền: MHT-02; 366 ngày.
- **Ngoài miền:** đổi cách ghi khoảng tắt ở N6; ngày đang tắt ghi mà **cả ngày không mở app** vẫn ghi 0 tiếng (chủ dự án chốt 29/12 22:00).

## Phần 3 · Sản lượng xem hai cách: Truyện, hoặc Truyện và Wiki (từ P-E54 cũ)

### Mục tiêu

Tác giả mở Sản lượng tuần này: 5.200 tiếng, 210 phút. Bấm «Truyện và Wiki»: 6.100 tiếng, 260 phút, kèm dòng «Trong đó 900 tiếng, 50 phút ở hồ sơ Wiki». Bấm «Truyện» thì về số cũ.

### Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/journey.spec.js`. Không sửa lõi.

### Hợp đồng

- Phần giải thích ghi thêm: phiên viết ở Wiki đang mở thì phút của nó được cộng sau khi khép.
- Nút đoạn hai mục **«Truyện»** (mặc định) và **«Truyện và Wiki»**, cùng hàng với Kỳ, chỉ ở mục Sản lượng. Dùng nút đoạn sẵn có của Kỳ. A26 chưa vẽ nút này: ghi Chỗ lệch.
- Số lấy từ `jour_output_get` với `include_wiki`; giao diện không tự cộng.
- Dòng «Trong đó … ở hồ sơ Wiki» chỉ hiện ở cách thứ hai; bằng 0 thì ghi «Chưa viết ở hồ sơ Wiki trong kỳ này».
- Số phiên giống nhau ở hai cách, có một câu ở phần giải thích: «Số phiên chỉ tính phiên viết Truyện.»
- Bấm một ngày mà mục Phiên trống, xét **trước** câu «Chưa có phiên được ghi.»: phần Truyện (`words` trừ `wiki_words`) lớn hơn 0 thì «Chữ của ngày này thuộc phiên bắt đầu ở ngày hoặc nơi khác.»; còn lại mà có tiếng ở hồ sơ thì «Ngày này chỉ viết ở hồ sơ Wiki, không có phiên viết Truyện.»; còn lại «Ngày này không có phiên viết.» Ở cách «Truyện» app không biết có chữ ở hồ sơ nên dùng câu cuối.
- Phạm vi Quyển, Bản thảo độc lập: ẩn nút đoạn và **không gửi** `include_wiki` (lõi trả `input.invalid`), vì hồ sơ không thuộc hai phạm vi đó. Đổi lại phạm vi Truyện thì về lựa chọn trước.
- Nhớ lựa chọn trong lần mở app. Wiki tắt mà vẫn có số cũ thì vẫn xem được.
- Ở phạm vi một Truyện, phần giải thích có câu «Hồ sơ Dùng chung chỉ tính ở Tất cả».

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xem riêng Wiki; mục tiêu viết theo Wiki.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Số ở màn khớp lệnh ở ba phạm vi.
- [x] Đổi kỳ rồi đổi phạm vi nhanh nhiều lần: chỉ kết quả của lần cuối hiện.
- [x] Phiên 23:30 tới 0:30, bấm ngày sau: có câu báo. Quyển có tiếng, phút trống: không hiện 0. «Đo một phần» có số và bằng 0.
- [x] Sản lượng đọc lỗi: mục Phiên vẫn đọc được; Thử lại vẫn ở Sản lượng.
- [x] Phần 2: Ca 8 đỏ trước khi sửa: mã hiện xóa mọi số của ngày tắt trọn.
- [x] Phần 2: Mọi ca của Bảng ca đạt; ca 1, 6, 8 đỏ trước khi sửa; ca 7 là hồi quy.
- [x] Phần 2: Bộ thử của P-M95 đạt; chỉ sửa `adjoining_gaps_cover_the_whole_day`: hai khoảng nối nhau hay hở một phút, không có số thì đều «Chưa đo».
- [x] Phần 3: Ngày có 300 tiếng ở hồ sơ và không có phiên: bấm hàng, thấy câu trên.
- [x] Phần 3: Đi hết Mục tiêu bằng chuột và bằng bàn phím.
- [x] Phần 3: Đổi cách xem nhanh khi lệnh trước chưa về: chỉ kết quả của lần cuối hiện.
- [x] Phần 3: «Chưa đo», «Đo một phần» giữ nguyên nghĩa ở cả hai cách; cùng một ngày có thể là «Chưa đo» ở Truyện và «Đo một phần» ở cách kia.
- [x] Phần 3: Đổi Truyện sang Quyển rồi quay lại.
- [ ] Phần 3: **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (Tại máy: xem Bàn giao; chờ CI.)
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1295 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Mục Tiến độ của Hành trình viết.

## Bàn giao

- **Đã đọc** 14/14 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, 1/1 TypeScript, mô phỏng #1253. Ngoài mục lục: `journal.ts`, `labels.ts`, `SessionList.svelte`, `sample.ts`, `sample-commands.ts` (đều là chỗ sửa), hai tệp bộ thử `journey`.
- **Phần 2** `Coverage::status` chỉ còn hỏi có khoảng tắt hay không; `has_amount` xét số của phạm vi đang xem. Không cần gộp khoảng tắt nữa nên bỏ phần đó. Mô tả `jour_output_get` không nói về trạng thái ngày, giữ nguyên.
- **Phần 1, 3** `OutputView` tự đọc qua `readOutput`, mã lượt riêng. Màn mẫu trả cùng kiểu `JourOutputGetRes`, nên cũng có đủ bảy hàng. Mục đang mở, phạm vi, kỳ giữ ở `Journal.svelte` để qua được lỗi rồi Thử lại. Cách xem nhớ ở cấp mô-đun của `JourneyPage`.
- **Bộ thử cũ đổi** `adjoining_gaps…` (phiếu cho phép; đổi tên vì không còn «phủ trọn ngày»). `journey.spec.js`: ngày 19 và 20/11 thành hai hàng, thêm hàng 0. `live-journey.spec.js`: ba mục. `journey.test.js`: theo kiểu của lõi, phiên thiếu phút làm trống tổng phút.
- **Kiểm** Bảng ca và kết quả ở PR. Playwright tại máy chỉ chạy tám tệp chạm Hành trình viết hoặc quét mọi màn; cả bộ chờ CI.

**Chỗ lệch bản sao** (A26)

- Mỗi ngày một hàng, không gộp «19–20/11»; hàng là nút.
- «Đo một phần» là dòng phụ dưới số. Nút đoạn «Cách xem» và dòng «Trong đó…» chưa vẽ.
- «Tùy chọn nhật ký…» ẩn ở màn thật. Vẫn còn tiêu đề lớn và nút quay lại, chờ [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md).

**Câu hỏi cho TL**

1. Chữ tôi thêm, phiếu chưa cho: nhãn «Cách xem», «Không đọc được sản lượng.», câu giải thích «Đo một phần», và «Trong đó 900 tiếng ở hồ sơ Wiki. Số phút ở đó chưa có dữ liệu.» khi lõi thiếu `wiki_minutes`. Giữ không?
2. Ngày chưa tới vẫn bấm được, mở ra «Ngày này không có phiên viết.» Chỉ gặp khi đồng hồ máy lệch. Giữ không?

- **Tiêu hao** Một phiên tự động, không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1295 đã gộp vào `main` qua PR ghép #1377. (1) giữ các chữ đã thêm; (2) giữ, ngày chưa tới vẫn bấm được.
