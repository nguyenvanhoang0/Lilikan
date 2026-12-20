# P-M29 · Hành trình viết: mục tiêu theo kỳ, tạm dừng và đổi chỉ tiêu giữ kỳ cũ

- **Tạo lúc** 2026-12-18 11:20 (UTC+07:00)
- **Ảnh hưởng đến** `modules/m08_journey/`, lệnh Hành trình (P-B44), trang Hành trình (P-B49).
- **Bản sửa của** Không có. Dự kiến đợt 3 (7D bước 3), viết 18/12 sau khi P-M23 gộp. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#449](https://github.com/nguyenvanhoang0/Lilikan/pull/449), chủ dự án đồng ý 10:55 (mục Chốt 20/12).

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** — ([P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) đã gộp 20/12, #461); **Mở khóa** P-B44, P-B49 (dự kiến)

## Mục lục đọc

**8 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M29`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 3. Chức năng và mức | 1110–1139 | 808 |
| 2 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 13–33 | 13–33 | 123 |
| 3 | `docs/phieu/P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md` | Hợp đồng | 32–41 | 258 |
| 4 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 59–68 | 59–68 | 48 |
| 5 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 26–95 | 26–95 | 400 |
| 6 | `crates/lilikan-core/src/modules/m08_journey/mod.rs` | dòng 24–55 | 24–55 | 126 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 1–40 | 1–40 | 165 |
| 8 | `docs/phat-trien/sqlite/journal/nen/0002_n6_khoang_chua_do.sql` | dòng 1–24 | 1–24 | 251 |

## Mục tiêu

Tác giả đặt mục tiêu 500 chữ mỗi ngày cho Truyện A từ 01/12; ngày 05/12 đổi thành 800 và chọn hiệu lực từ hôm đó thì 01–04/12 vẫn đọc theo 500, từ 05/12 theo 800 (không chọn thì hiệu lực từ đầu kỳ kế tiếp, tức 06/12); tạm dừng 10–12/12 thì ba ngày đó hiện «Tạm dừng», không tính là trượt. Đo theo chữ, phút, số phiên hoặc số Chương đã xác nhận mốc trong kỳ.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` (tệp mới cho mục tiêu, bộ thử).

## Hợp đồng

- Bảng `journey_goals`, `journey_goal_periods` có sẵn. Hai chữ khác nhau: **kỳ** là chu kỳ đo theo `period_kind` (ngày, tuần, tháng, tùy chọn); mỗi dòng `journey_goal_periods` là một **đoạn chỉ tiêu**. Đổi chỉ tiêu hay tạm dừng đóng đoạn đang mở (`end_day`) và mở đoạn mới số kế tiếp; không sửa đoạn cũ.
- Đổi chỉ tiêu có hiệu lực từ đầu kỳ kế tiếp (mặc định) hoặc từ ngày tác giả chọn. Kỳ bị cắt bởi đổi chỉ tiêu hay tạm dừng: chỉ tiêu của kỳ tính theo từng đoạn, theo tỷ lệ số ngày không tạm dừng của đoạn trong kỳ.
- **Đoạn đang mở** là đoạn chứa hôm nay. Tối đa một đoạn chờ ở tương lai; đổi lần nữa thì thay đoạn chờ đó. Tạm dừng cắt đoạn đang mở tại hôm nay và giữ đoạn chờ. Ngày hiệu lực chọn tay không được trước `start_day` của đoạn đang mở (sai thì `input.invalid`). Mỗi ý một ca ở Nghiệm thu.
- v0 chưa có `period_kind = 'custom'` (ẩn ở giao diện, ca dùng trả `input.invalid`). Tuần bắt đầu Thứ Hai. Chỉ tiêu theo tỷ lệ làm tròn lên số nguyên (ví dụ 1.000 × 3/7 = 429).
- Tạm dừng và tiếp tục là đoạn có `paused = 1`. `state = 'paused'` khi và chỉ khi đoạn đang mở có `paused = 1`; hai giá trị đổi trong cùng giao dịch; đọc tiến độ theo đoạn. `state` theo DDL (`active`, `paused`, `done`, `archived`).
- Đo: `words` từ số đếm của bộ ghi phiên N6 theo ngày của phần quãng (N6 chia ở nửa đêm); `minutes` từ tổng phiên đã chốt của P-C17 (rỗng là chưa có dữ liệu, không tính 0) cộng bản ghi thủ công `journey_manual_entries` cùng ngày và cùng phạm vi (mục tiêu Truyện nhận bản ghi `story` của Truyện đó và `volume` thuộc Truyện đó; mục tiêu `all` nhận mọi bản ghi; ngày chỉ có bản ghi thủ công thì vẫn có số); `sessions` đếm phiên đã khép; `chapters` đếm Chương xác nhận mốc trong kỳ qua tiến độ N2 (P-A31), mỗi Chương một lần mỗi kỳ.
- Ngày theo múi giờ lúc bắt đầu phiên (17 §6.6). Phiên qua nửa đêm: `sessions` đếm cho ngày bắt đầu; `words`, `minutes` theo ngày của phần quãng, chia ở nửa đêm như N6 (`session_recorder` `add_interval`), giữ một ID phiên (09 RS-12, sửa 19/12).
- Khi theo dõi tắt ở phạm vi: không tạo phiên mới; mục tiêu đo `words`, `minutes`, `sessions` hiện «Tạm dừng do tắt theo dõi», không tính trượt. Mục tiêu đo `chapters` vẫn đếm vì lấy từ tiến độ N2, không phụ thuộc bộ ghi phiên.

**Chốt 19/12** (theo [mô phỏng #412](https://github.com/nguyenvanhoang0/Lilikan/pull/412), chủ dự án đồng ý 14:04):

- Mục tiêu theo Quyển (`scope_kind = 'volume'`) ở v0 chỉ nhận `measure = 'chapters'`; cách đo khác trả `input.invalid` (bảng N6 không lưu Quyển).
- «Theo dõi tắt» đọc từ `act_unmeasured` (`reason_code = 'recording_off'`, `nen/0002_n6_khoang_chua_do.sql`) của phạm vi mục tiêu hoặc phạm vi cha: ngày nằm trong quãng tắt hiện «Tạm dừng do tắt theo dõi» cho `words`, `minutes`, `sessions`, không tính trượt, kể cả sau khi bật lại (sửa 19/12, thay câu cũ dựa trên cờ `act_prefs.recording_enabled`).
- `chapters`: đếm Chương có mốc `draft_done` chưa thu hồi (`revoked_utc_ms IS NULL`) ở ngữ cảnh chính, mỗi Chương một lần mỗi kỳ; ngày quy theo múi giờ của máy lúc đọc (`work_progress` chỉ lưu UTC). Khác `words`, `minutes`, `sessions`: đổi múi giờ máy có thể dời ngày của Chương đã xác nhận; v0 chấp nhận và khóa bằng ca thử.
- `journey_manual_entries`: P-M29 chỉ đọc (bộ thử chèn bằng SQL); ca dùng ghi thuộc phiếu khác.
- `words`: `SUM(added)` mọi loại giao tác, như `act_daily_totals.words_added`.

**Chốt 20/12** (mô phỏng [#449](https://github.com/nguyenvanhoang0/Lilikan/pull/449), báo cáo định kì 23:30, chủ dự án đồng ý 08:15 và 10:55):

- `sessions`: đếm `act_sessions` loại `writing` đã khép (`ended_utc_ms IS NOT NULL`) theo ngày bắt đầu; ngày đã dọn chi tiết thì đọc `act_daily_totals.sessions`.
- `chapters`: mỗi Chương đếm một lần mỗi kỳ, gộp mọi ngôn ngữ; lấy lần xác nhận `draft_done` chưa thu hồi sớm nhất rơi vào kỳ.
- `minutes`: đọc bảng tổng theo (phiên, ngày) của P-C17 (đã gộp #461); hàng `active_ms` rỗng → ngày đó «Chưa có dữ liệu»; ngày trước migration không có hàng → `act_daily_totals.active_min`. Cộng ghi thủ công như Hợp đồng.
- Ghi thủ công gắn Quyển cộng vào mục tiêu của Truyện chứa Quyển đó (tra `volumes.story_id`).
- Tắt theo dõi: ngày có quãng tắt bất kỳ (quy ngày theo `tz_offset_min` của quãng) ở phạm vi mục tiêu hoặc phạm vi cha là tạm dừng cho `words`, `minutes`, `sessions`; quãng tắt ở phạm vi con (Quyển trong Truyện, Truyện trong mục tiêu `all`) làm ngày đó hiện «Một phần chưa đo», không tính trượt.

## Miền hỗ trợ

MHT-02, MHT-04 (đồng hồ, múi giờ).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Tạo, sửa, tạm dừng, đổi chỉ tiêu
- [x] Đọc tiến độ theo kỳ cho bốn cách đo
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu: đoạn 1 (01–04/12, 500), đoạn 2 (từ 05/12, 800), tạm dừng 10–12/12 đọc đúng từng ngày.
- [x] Phiên bắt đầu 23:50 ngày 03/12, kết thúc 00:20 ngày 04/12: một phiên cho 03/12; chữ và phút trước 00:00 vào 03/12, sau 00:00 vào 04/12.
- [x] Quyển 2 của Truyện A tắt theo dõi ngày 15/12: mục tiêu Truyện A hiện «Một phần chưa đo» ngày đó, không trượt; mục tiêu `all` cũng vậy.
- [x] Chương 5 xác nhận `draft_done` ở `vi` và `en` trong cùng kỳ: đếm 1.
- [x] Tắt theo dõi ở Truyện A ngày 10/12, bật lại 12/12: 10, 11/12 không tính trượt cho mục tiêu Truyện A (đọc sau khi đã bật lại); mục tiêu Truyện B vẫn tính.
- [x] Chương xác nhận lúc 23:30, đọc lại sau khi đổi múi giờ máy: ngày của Chương dời theo múi giờ mới (hành vi v0).
- [x] Phiên thiếu căn cứ (tổng P-C17 rỗng): mục tiêu theo phút hiện «Chưa có dữ liệu» cho ngày đó, không tính 0.
- [x] Một Chương xác nhận mốc hai lần trong cùng kỳ: đếm 1.
- [x] Tắt theo dõi rồi bật lại: lịch sử đoạn giữ nguyên. Trong lúc tắt, mục tiêu `chapters` vẫn đếm Chương xác nhận mốc; mục tiêu `words` hiện «Tạm dừng do tắt theo dõi».
- [x] Mục tiêu tuần 3.500 chữ (Thứ Hai–Chủ Nhật): thứ Tư đổi thành 7.000 mặc định → tuần này vẫn 3.500, tuần sau 7.000. Tạm dừng thứ Năm–Thứ Bảy (3 ngày) tuần sau → chỉ tiêu tuần đó 7.000 × 4/7 = 4.000.
- [x] Tạm dừng rồi tiếp tục: sau mỗi lệnh, `state = 'paused'` đúng khi đoạn đang mở có `paused = 1`.
- [x] Ngày có 30 phút ghi thủ công cho Truyện A, không có phiên: mục tiêu phút của Truyện A đọc 30; mục tiêu của Truyện B không đổi.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chuỗi ngày (`journey.streak`); ghim mục tiêu lên Thư viện; lệnh Tauri (P-B44); giao diện (P-B49).

## Bàn giao

- **Đã đọc** 12/12 mục bước, 8/8 mục phiếu, 1/1 mục Rust. Đọc thêm nghiệp vụ phiếu, #412, #449, Bàn giao P-C17 và DDL N2/N6 để kiểm nguồn dữ liệu. Tra `session_recorder/storage.rs` (cộng và dọn số gộp), `n1_vault/storage/mod.rs` (giao dịch đọc/ghi), `m08_journey/tests.rs` và `milestones.rs` (fixture, kiểm ngày). Đối chiếu danh mục mã/tham số/lỗi/lệnh, SO_HUU, khung Bàn giao, danh sách tự duyệt và mẫu PR.
- **Đã xong** Tạo, đổi chỉ tiêu, tạm dừng và tiếp tục theo kỳ, giữ các ngày trước mốc cắt. Chỉ tiêu kỳ làm tròn sau khi cộng tỷ lệ các đoạn. Đọc chữ, phút, phiên và Chương theo kỳ từ dữ liệu hiện hành và số gộp cũ. Trạng thái tạm dừng và đoạn hiện hành được ghi cùng giao dịch. [83d3a9e](https://github.com/nguyenvanhoang0/Lilikan/commit/83d3a9e)
- **Kiểm** 17 ca mới đỏ trước khi sửa hành vi tương ứng, 34/34 ca M8 xanh. `quick_check.py` đạt 6/6. Cargo fmt, clippy, test, bộ kiểm SQLite và hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt. CI commit mã đạt 5/5 sau hai lượt chạy lại Rust Windows. [CI #1458](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50607631330/attempts/3)
- **Còn mở** Điểm nối lệnh P-B44 và trang Hành trình P-B49.
- **Tiêu hao** 1 phiên. Phiên không cung cấp số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- **Đoạn chờ khi tạm dừng.** Mục tiêu ngày 500 chữ từ 01/12, hẹn 800 từ 06/12 vào ngày 04/12, rồi tạm dừng vào 05/12. Ngày 06/12 mã đọc 800 chữ và vẫn tạm dừng cho tới khi tác giả tiếp tục. Hợp đồng yêu cầu “giữ đoạn chờ” nhưng chưa quy định cờ `paused` của đoạn đó. Khi tới hẹn, giữ tạm dừng hay tự tiếp tục với 800?
- **Đồng hồ lùi qua một đoạn.** Mục tiêu 500 chữ từ 01/12, đổi thành 800 từ 05/12 và đã đọc theo 800 ngày đó. Đồng hồ lùi về 04/12, tác giả hẹn 600 từ 06/12. Theo quy tắc đoạn chứa hôm nay và một đoạn chờ, mã coi 05/12 là đoạn chờ, nên 05/12 trở lại 500. Bảng thiếu dấu hiệu đoạn đã từng có hiệu lực. Giữ cách này hay từ chối lượt đổi để giữ 800 cho 05/12?
