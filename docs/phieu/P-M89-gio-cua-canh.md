# P-M89 · Giờ đầu, giờ cuối của cảnh và việc Cần xử lý khi thiếu giờ

- **Tạo lúc** 2026-12-28 14:31 (UTC+07:00)
- **Ảnh hưởng đến** phiếu bỏ lịch đang dùng 8B-4, `lich.v1` thật 8B-5, codec 8B-6, lệnh Lịch 8B-7 (dự kiến); màn Cần xử lý (loại việc `scene_missing_time` lần đầu có nguồn).
- **Bản sửa của** Không có. Hàng 8B-2 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), kèm các chốt 28/12 08:38 ở hàng đó. Viết theo lệnh chủ dự án 28/12 14:26. Sửa 28/12 (TL) theo mô phỏng #995, chủ dự án đồng ý 16:34: công tắc (một trong hai: thời gian thế giới, lịch), trần phút, khi Timeline tắt, khóa payload, mẫu.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Mô phỏng** #995 đã duyệt 28/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-M46](P-M46-lich-hu-cau-co-ban.md) (lịch, quy đổi) #730, [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md), [P-M66](P-M66-timeline-bao-canh-doi-cho.md), [P-M78](P-M78-bao-canh-chi-doc-chuong-bi-dong-toi.md), [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đã gộp); **Mở khóa** 8B-4, 8B-5 (Kế hoạch đợt 4)

## Mục lục đọc

**17 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M89`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md` | dòng 101–102 | 101–102 | 383 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 949–966 | 949–966 | 685 |
| 3 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 104–141 | 104–141 | 232 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 124–164 | 124–164 | 131 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 170–205 | 170–205 | 155 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 208–284 | 208–284 | 283 |
| 7 | `crates/lilikan-core/src/contracts/scene_change.rs` | dòng 14–66 | 14–66 | 308 |
| 8 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 149–174 | 149–174 | 149 |
| 9 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 87–104 | 87–104 | 124 |
| 10 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 1–130 | 1–130 | 421 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 346–421 | 346–421 | 301 |
| 12 | `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` | dòng 104–118 | 104–118 | 140 |
| 13 | `docs/phat-trien/sqlite/json/moc.schema.json` | dòng 1–40 | 1–40 | 91 |
| 14 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 136–156 | 136–156 | 75 |
| 15 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 285–312 | 285–312 | 162 |
| 16 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 117–142 | 117–142 | 148 |
| 17 | `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` | dòng 151–155 | 151–155 | 36 |

## Mục tiêu

«Mùa gió chướng» dùng lịch Âm dương, có năm cảnh đã viết theo thứ tự kể: A, B, C, D, E. Tác giả gắn đầu cho B (ngày 3), C (ngày 5), E (ngày 2, hồi tưởng).

- Cuối của B tự lấy đầu của C. Cuối của C để trống vì D chưa có giờ.
- Cần xử lý có đúng hai việc: C (thiếu cuối) và D (thiếu đầu). A đứng trước cảnh đầu tiên có giờ nên không bị nhắc. E là cảnh cuối nên không đòi giờ cuối.
- Gắn đầu cho D (ngày 6): cuối của C thành ngày 6 và việc của C tự đóng. Việc của D chuyển sang thiếu cuối, vì cảnh sau nó (E) sớm hơn nên không suy được. Gắn cuối cho D thì hết việc.

## Bất biến

1. **Phút thế giới là gốc.** Nhập theo lịch thì quy đổi một lần lúc ghi; `*_mark` chỉ nhớ cách nhập. Sửa hay đổi lịch sau đó không đổi `*_world_min`, không ghi lại `*_mark`.
2. **Cuối suy ra không ghi vào kho.** `end_world_min` chỉ có giá trị khi tác giả gắn cuối. Dời cảnh thì cuối suy ra đổi theo ở lần đọc kế.
3. **Luật suy cuối.** Cuối trống thì xét **cảnh kế**: cảnh đã có bản văn đứng ngay sau theo `narrative_units`; bỏ qua cảnh chưa có bản văn và Chương chưa chia cảnh, vì hai loại này không có chỗ ghi giờ hoặc chưa có vị trí. «Đã có bản văn» là phần tử có cả `chapter_id` lẫn `scene_id`; cảnh mất neo mà còn thuộc một Chương thì vẫn tính. Lấy đầu của cảnh kế, **trừ khi** cảnh kế chưa có đầu, sớm hơn đầu của cảnh này, hoặc cách xa hơn ngưỡng của Truyện. Bằng nhau thì lấy (cảnh dài 0 phút). Không nhảy qua cảnh kế để tìm cảnh xa hơn.
4. **Ngưỡng** đọc từ `cal_story_origins.gap_threshold_min`. Không có hàng hoặc trống thì không áp ngưỡng. Phiếu này không ghi bảng đó ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md)).
5. **Khi nào có việc `scene_missing_time`:** cảnh đang dùng, đã có bản văn, và một trong hai: (a) đứng sau cảnh **đầu tiên có giờ** mà chưa có đầu; (b) có đầu, chưa có cuối, có cảnh kế, mà không suy được cuối. Truyện chưa gắn giờ nào thì không có việc nào. Cảnh cuối cùng không bị đòi giờ cuối.
6. **Một việc cho mỗi cảnh**, `dedupe_key` là `scene:<id>`, payload là `{"missing":"start"}` hoặc `{"missing":"end"}`. Tự đóng khi đủ. Việc tác giả đã bỏ qua chỉ mở lại khi phần thiếu đổi, như `sync_turn_review`.
7. **Cùng một giao dịch.** Giờ, sự kiện và hàng Cần xử lý cùng ghi hoặc cùng không. Mô-đun khác báo dời Chương, dời cảnh thì xét lại trong giao dịch của họ; lỗi làm quay lui cả thao tác.
8. **Không dùng thì không tốn.** Ngữ cảnh chưa có hàng `cal_scene_times` nào thì điểm nối trả về ngay, không đọc mạch kể.
9. **Hai công tắc** (chủ dự án chốt 28/12 16:34). Giờ của cảnh dùng được khi Truyện bật `tl.world` **hoặc** `tl.cal`. Phút thế giới (mốc `w`) là cách mặc định và dùng được với cả hai; mốc theo lịch (`at`) cần `tl.cal`. Tắt cả hai: ghi trả `module.off`, giờ đã có vẫn đọc được, điểm nối trả về ngay, không mở, không đóng, không sửa payload của việc. **Không** chép nhánh lúc tắt của `sync_turn_review`: nhánh đó đóng và sửa việc.
10. **Dòng chính để trống.** `line_id` luôn là `NULL` ở phiếu này.
11. **Mốc không đổi thì giữ nguyên.** Đầu hoặc cuối gửi lên đúng như mốc đang lưu thì giữ cả phút cũ, không quy đổi lại, và không đòi `tl.cal`. Nhờ vậy sửa riêng giờ cuối không làm giờ đầu dời theo lịch đã sửa.
12. **Timeline tắt** (`tl.lin`): ghi trả `contract.provider_off` như `scene_get`; điểm nối không mở, không đóng việc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Gắn đầu «ngày 3 tháng 2» rồi rút ngắn tháng 1 của lịch | phút không đổi; `start_mark` không đổi |
| 3 | 3.1 trống cuối, dời 3.2 ra sau 3.3 | cuối của 3.1 lấy đầu của 3.3 |
| 4 | Cảnh kế cùng phút; cảnh kế sớm hơn một phút | cuối bằng đầu; trống và có việc |
| 5 | Giữa hai cảnh có giờ là một cảnh dự kiến; một Chương chưa chia cảnh | bỏ qua, vẫn suy được |
| 6 | Chèn sẵn ngưỡng 1.440 phút; hai cảnh cách 1.440, 1.441 phút | suy được; trống và có việc |
| 7 | Truyện 300 Chương, chưa gắn giờ nào; gắn giờ cho cảnh thứ 200 | không việc nào; cảnh 200 thiếu cuối, các cảnh từ 201 trở đi thiếu đầu, cảnh trước 200 không có việc |
| 8 | Xóa giờ của cảnh đầu tiên có giờ | cảnh đầu tiên có giờ nay là cảnh khác; việc của các cảnh đứng trước nó tự đóng |
| 9 | Bỏ qua việc của D (thiếu đầu), rồi gắn đầu mà vẫn không suy được cuối | việc mở lại với phần thiếu là cuối |
| 10 | Lưu trữ cảnh, Lưu trữ Chương có cảnh đang có việc; khôi phục | việc đóng; mở lại. Giờ của cảnh còn nguyên |
| 11 | Dời Chương, dời nhiều Chương làm đổi thứ tự kể | việc và cuối suy ra theo thứ tự mới, trong cùng giao dịch |
| 12 | Điểm nối gặp lỗi đọc | lượt dời quay lui |
| 13 | Có cuối mà không có đầu (`start` là `None`) | `input.invalid`, trường `start`, `required` |
| 14 | Cuối trước đầu | ghi được; hàm đọc trả cờ `end_before_start` |
| 15 | Lịch của Truyện khác, lịch lạ, bậc lạ, ngày 31 của tháng 30 ngày | `notfound.object`; `input.invalid` với khóa sẵn có của P-M46; không ghi |
| 16 | Dạng mốc `rel`, `est`, `span`, `order`, `free`, `unk` | `input.invalid`, `mode_not_supported` |
| 17 | Cảnh của ngữ cảnh khác, cảnh đã xóa vĩnh viễn; cảnh ở Lưu trữ | `notfound.object`; `notfound.archived` |
| 18 | Ghi lại đúng giờ đang có, kể cả đổi thứ tự khóa trong mốc `at` | không ghi, không sự kiện |
| 19 | Tắt cả `tl.world` và `tl.cal`: ghi, đọc, dời Chương; bật lại một cái rồi gọi hàm xét lại | `module.off`; đọc đủ; việc cũ đứng yên; việc khớp hiện trạng |
| 20 | Timeline tắt: đọc giờ; ghi giờ; dời Chương | giờ đã gắn trả đủ, không suy cuối; `contract.provider_off`; việc cũ đứng yên |
| 21 | 3.000 cảnh, 2.900 cảnh có giờ | một lượt ghi đọc mạch kể một lần; số câu SQL không tăng theo số cảnh, trừ hàng Cần xử lý thật sự đổi. Ghi số đo |
| 22 | Chỉ bật `tl.world`; chỉ bật `tl.cal`; bật cả hai: ghi mốc `w`, mốc `at` | `w` ghi được, `at` trả `module.off`; hai trường hợp sau ghi được cả hai. Có việc thiếu giờ ở cả ba |
| 23 | Đầu là mốc `at`, sửa lịch, tắt `tl.cal` (còn `tl.world`), gắn cuối bằng mốc `w` | ghi được; phút và mốc của đầu không đổi |
| 24 | Cảnh đã bỏ (`cut`); ngữ cảnh nhánh phụ | `input.invalid` trường `scene_id`; trường `context_id` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (tệp mới, ví dụ `scene_times.rs`) và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs`: một hàm đồng bộ việc `scene_missing_time` theo khuôn `sync_turn_review` (ngoài làn, phiếu cho phép); `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql`: bỏ ID dòng chính ở `cal_scene_times`, bỏ tên của dòng chính (giữ hàng `cal_world_lines`, bảng khác còn trỏ tới), và bỏ hàng `review_queue` `scene:26`: mẫu chỉ có một cảnh, đã có giờ đầu, nên lõi không bao giờ sinh việc đó. Không migration, không lệnh Tauri, không đổi `contracts/`.

## Hợp đồng

- **Ghi:** `set_scene_time(tx, timeline, context_id, scene_id, Option<SceneTimeInput>, now) -> Result<Option<SceneTimeRow>, AppError>`, trả hàng cũ để phiếu lệnh làm Hoàn tác. `None` là xóa giờ. `SceneTimeInput { start: Option<Mark>, end: Option<Mark>, shown_calendar_id: Option<Uuid> }`; thay cả hàng, trừ `place_id` giữ như cũ; `calendar_link_hidden` về 0. Cảnh kiểm như `m06_prop/turns.rs`: trạng thái ở sổ đối tượng, rồi `scene_get`.
- **`Mark`** nhận hai dạng của `moc.schema.json`: `["w", <phút>]` và `["at", <calendar_id>, {<level_id>: <số>}]`. `at` quy đổi bằng `to_world_min`; bậc thiếu lấy giá trị đầu của bậc, và giữ nguyên việc thiếu trong `start_mark` để giao diện biết độ chính xác. Bậc trong mốc là số nguyên như `Position`; rỗng, số lẻ, chuỗi thì `input.invalid`. Phút phải hữu hạn, trong ±(2^53 − 1) (MHT-01) cho cả hai dạng; miền ±10^12 «1» của MHT-14 do `to_world_min` kiểm (với lịch Âm dương, 10^12 ngày đã là 1,44×10^15 phút).
- `shown_calendar_id` trống thì lấy lịch của mốc `at`; mốc `w` thì để trống.
- **Đọc:** `scene_times(tx, timeline, context_id, scene_ids) -> Vec<SceneTimeView>`, 1 đến 500 ID, giữ thứ tự hỏi, cảnh không có giờ vẫn có hàng trống. Trường khớp `SceneTime` của `contracts/calendar.rs` (8B-5 nối thẳng), thêm `start_mark`, `end_mark`, `end_before_start`, `next_scene_id` và `end_reason` (`set`, `inferred`, `next_missing`, `next_earlier`, `next_too_far`, `no_next`, `not_written`; trống khi cảnh chưa có đầu), để màn nói được vì sao mà không viết lại luật suy cuối (TL 29/12). `line_id` trả trống; 8B-5 giải ra dòng chính.
- **Xem trước giờ cuối** (Quyết định TL 29/12 trên #1031, từ mô phỏng #1029 của P-E23): `preview_scene_end(tx, timeline, context_id, scene_id, start_world_min) -> { end_world_min, next_scene_id, end_reason }`, chỉ đọc, dùng chung hàm suy cuối với `scene_times`; bỏ qua giờ đang lưu của chính cảnh, vẫn đọc giờ đã lưu của cảnh kế. Cảnh chưa có bản văn: hai trường đầu trống, `end_reason` là `not_written` (dùng cho cả `scene_times`). Tắt cả hai công tắc hoặc Timeline: lỗi như đường ghi.
- **Xét lại:** `SceneTimeReviews<'a>(&'a dyn TimelineProvider)` cài `SceneChangeHook` và `NarrativeChangeHook`, theo khuôn `FactsShift`; và `refresh_scene_time_reviews(tx, timeline, context_id, now)` cho lúc bật lại công tắc, khi [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) đổi ngưỡng. Mọi lối dùng chung một hàm tính tập việc đúng từ mạch kể và bảng giờ, rồi chỉ ghi phần chênh.
- Đăng ký điểm nối ở adapter để phiếu lệnh 8B-7, như `FactsShift`: trước đó app chưa có chỗ ghi giờ.
- Màn Cần xử lý ([P-E10](P-E10-noi-man-can-xu-ly.md)) hiện loại việc này khi một trong hai công tắc bật (Quyết định TL trên #971).
- **Sự kiện:** `cal.time_changed`, `object_id` là cảnh, một lần mỗi lượt có đổi. Lỗi dùng mã sẵn có.
- Kiểm tính năng theo Bất biến 9: `require` trong `mod.rs` chỉ kiểm `tl.cal`, thêm hàm cho «một trong hai», giữ phép kiểm Truyện của nó. Phạm vi Thư viện (Timeline độc lập): `input.invalid`, `scope_not_story`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-14; 3.000 Chương, 3.000 cảnh; ngữ cảnh chính của Truyện.
- Ngoài miền: nhánh phụ; nhiều dòng thời gian, mạch tự sinh; mốc tương đối, ước lượng, khoảng, chữ tự do; nơi của cảnh (`place_id`); Timeline độc lập; giờ cho Chương chưa chia cảnh (bảng chỉ nhận cảnh).

## Tiến độ

- [x] Kế hoạch: bỏ qua theo `lam-tu-dong.md` mục 4.5, bảng ca → bộ thử ở thân PR (phiên đầu chỉ nộp kế hoạch: bảng tay của ca 1, 7, 8, 9, 22, 23)
- [x] Ca đỏ theo Bảng ca
- [x] Ghi, đọc, suy cuối
- [x] Việc Cần xử lý, hai điểm nối
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi giá trị của `end_reason` có một ca.
- [x] Hai mươi bốn ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa. Ca 2 có thể xanh ngay khi có đường ghi.
- [x] Một ca so tập việc sau 200 thao tác ngẫu nhiên (hạt giống cố định: gắn, xóa giờ, dời, Lưu trữ, khôi phục) với tập tính lại từ đầu.
- [x] Bộ thử của P-M46, P-M66, P-M70, P-A60 đạt, không sửa kỳ vọng; `kiem_tra.py` đạt với mẫu đã sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sự kiện, mốc gốc và chỗ đặt ngưỡng ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md)); bỏ lịch đang dùng (8B-4); nhãn hiển thị (8B-5); sao lưu giờ của cảnh (8B-6, phải gộp trước mọi lệnh ghi); lệnh Tauri, giao diện; phép kiểm `cal.scene_time_order` ở trình kiểm tra.

## Bàn giao

- **Đã đọc 17/17 mục phiếu**, bước Bắt đầu 12/12, Rust 1/1.
- **Đã xong** `marks.rs` (đọc, quy đổi mốc, [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) dùng chung được), `scene_times.rs` (ghi, đọc, xem trước giờ cuối, xét lại, hai điểm nối), `sync_scene_time_reviews` ở N2. Luật suy cuối chỉ có một chỗ (`Ends::preview`). Quyết định TL 29/12 trên #1031 đã làm và chép vào Hợp đồng.
- **Ngoài phạm vi, bắt buộc theo sau mẫu mới:** `kiem_hop_dong.py` giải `line_id` trống ra dòng chính (8B-2 mục c), `gia/lich.v1.json` tên dòng chính trống, `app/src/lib/samples/workspace.test.js` thôi đòi hàng `review_queue` có trong mẫu SQLite.
- **Kiểm** 27 ca với Timeline giả (`m05_cal/tests/scene_times.rs`), 7 ca với Timeline và Thư viện thật (`tests/scene_times.rs`). Trên bản rỗng 31 ca của lượt đầu đỏ; ca «chưa có giờ thì không đọc mạch kể» xanh sẵn. `cargo test` 3.261 đạt; 3 ca `n5_search` `p_c13_round_*` về tệp chỉ đọc đỏ vì máy chạy quyền root, chạy lại bằng người dùng thường thì đạt. Fmt, clippy, SQLite, hợp đồng, `tools/check_*.py`, ba lệnh pnpm đạt.
- **Số đo ca 21** (3.000 cảnh, 2.900 có giờ, bản debug, Timeline giả): ghi 19 câu SQL, 8,1 ms; đọc lô 500 cảnh 5 câu, 6,6 ms; xét lại 14 câu, 6,8 ms; mỗi lượt đọc mạch kể một lần. Truyện 129 cảnh cho đúng số câu đó.
- **Còn mở** CI (ô Nghiệm thu cuối). Chưa đăng ký điểm nối ở adapter (8B-7). Bên gộp sau giữa phiếu này và #1030 lấy `main`; `set_story_origins` gọi `refresh_scene_time_reviews`.
- **Câu hỏi cho TL** Không còn. Quyết định TL 29/12 02:37 trên #1031: giữ ba cách đang làm (Timeline tắt thì `end_reason` trống; cảnh, Chương ở Lưu trữ trả `no_next`; nhận `shown_calendar_id` khi tắt `tl.cal`), sửa trường báo lỗi của vị trí sai.
- **Sửa theo góp ý vòng 1** (báo cáo 29/12 03:45 trên #1031)
  - Chặn, `marks.rs`: vị trí sai nay báo `start` hoặc `end` đúng ô đã nhập, giữ `reason_key`; hàm quy đổi của [P-M46](P-M46-lich-hu-cau-co-ban.md) vẫn báo `position`. Ca `impossible_dates_name_the_wrong_input` (`cargo test -p lilikan-core --lib m05_cal`) đỏ trên mã cũ, được `position` thay vì `start`.
  - Nên sửa: thêm `setting_the_start_keeps_the_saved_end`, chiều ngược của ca 23. Mã vốn đúng nên ca xanh sẵn; bỏ phần đọc giờ cuối đã lưu thì ca đỏ với `module.off`.
- **Câu hỏi cho chủ dự án** Không có.
- **Tiêu hao** 1 phiên; không có số đo hạn mức.
