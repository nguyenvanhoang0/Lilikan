# P-M29 · Hành trình viết: mục tiêu theo kỳ, tạm dừng và đổi chỉ tiêu giữ kỳ cũ

- **Tạo lúc** 2026-12-18 11:20 (UTC+07:00)
- **Ảnh hưởng đến** `modules/m08_journey/`, lệnh Hành trình (P-B44), trang Hành trình (P-B49).
- **Bản sửa của** Không có. Dự kiến đợt 3 (7D bước 3), viết 18/12 sau khi P-M23 gộp. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Đã mô phỏng: #412 (19/12).

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) (đo theo phút); **Mở khóa** P-B44, P-B49 (dự kiến)

## Mục lục đọc

**7 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M29`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 3. Chức năng và mức | 1110–1139 | 808 |
| 2 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 13–33 | 13–33 | 123 |
| 3 | `docs/phieu/P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md` | Hợp đồng | 32–41 | 258 |
| 4 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 59–68 | 59–68 | 48 |
| 5 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 26–95 | 26–95 | 400 |
| 6 | `crates/lilikan-core/src/modules/m08_journey/mod.rs` | dòng 24–55 | 24–55 | 126 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 1–40 | 1–40 | 165 |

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
- Đo: `words` từ số đếm của bộ ghi phiên N6 theo ngày bắt đầu phiên; `minutes` từ tổng phiên đã chốt của P-C17 (rỗng là chưa có dữ liệu, không tính 0) cộng bản ghi thủ công `journey_manual_entries` cùng ngày và cùng phạm vi (mục tiêu Truyện nhận bản ghi `story` của Truyện đó và `volume` thuộc Truyện đó; mục tiêu `all` nhận mọi bản ghi; ngày chỉ có bản ghi thủ công thì vẫn có số); `sessions` đếm phiên đã khép; `chapters` đếm Chương xác nhận mốc trong kỳ qua tiến độ N2 (P-A31), mỗi Chương một lần mỗi kỳ.
- Ngày theo múi giờ lúc bắt đầu phiên (17 §6.6); phiên qua nửa đêm tính cho ngày bắt đầu.
- Khi theo dõi tắt ở phạm vi: không tạo phiên mới; mục tiêu đo `words`, `minutes`, `sessions` hiện «Tạm dừng do tắt theo dõi», không tính trượt. Mục tiêu đo `chapters` vẫn đếm vì lấy từ tiến độ N2, không phụ thuộc bộ ghi phiên.

**Chốt 19/12** (theo [mô phỏng #412](https://github.com/nguyenvanhoang0/Lilikan/pull/412), chủ dự án đồng ý 14:04):

- Mục tiêu theo Quyển (`scope_kind = 'volume'`) ở v0 chỉ nhận `measure = 'chapters'`; cách đo khác trả `input.invalid` (bảng N6 không lưu Quyển).
- «Theo dõi tắt» là `act_prefs.recording_enabled = 0` (cờ toàn cục của N6), chỉ áp cho lúc đang tắt; v0 không lưu lịch sử quãng tắt nên ngày đã qua đọc theo số liệu có.
- `chapters`: đếm Chương có mốc `draft_done` chưa thu hồi (`revoked_utc_ms IS NULL`) ở ngữ cảnh chính, mỗi Chương một lần mỗi kỳ; ngày quy theo múi giờ của máy lúc đọc (`work_progress` chỉ lưu UTC).
- `journey_manual_entries`: P-M29 chỉ đọc (bộ thử chèn bằng SQL); ca dùng ghi thuộc phiếu khác.
- `words`: `SUM(added)` mọi loại giao tác, như `act_daily_totals.words_added`.

## Miền hỗ trợ

MHT-02, MHT-04 (đồng hồ, múi giờ).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Tạo, sửa, tạm dừng, đổi chỉ tiêu
- [ ] Đọc tiến độ theo kỳ cho bốn cách đo
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu: đoạn 1 (01–04/12, 500), đoạn 2 (từ 05/12, 800), tạm dừng 10–12/12 đọc đúng từng ngày.
- [ ] Phiên bắt đầu 23:50 ngày 03/12, kết thúc 00:20 ngày 04/12: chữ và phút tính cho 03/12.
- [ ] Phiên thiếu căn cứ (tổng P-C17 rỗng): mục tiêu theo phút hiện «Chưa có dữ liệu» cho ngày đó, không tính 0.
- [ ] Một Chương xác nhận mốc hai lần trong cùng kỳ: đếm 1.
- [ ] Tắt theo dõi rồi bật lại: lịch sử đoạn giữ nguyên. Trong lúc tắt, mục tiêu `chapters` vẫn đếm Chương xác nhận mốc; mục tiêu `words` hiện «Tạm dừng do tắt theo dõi».
- [ ] Mục tiêu tuần 3.500 chữ (Thứ Hai–Chủ Nhật): thứ Tư đổi thành 7.000 mặc định → tuần này vẫn 3.500, tuần sau 7.000. Tạm dừng thứ Năm–Thứ Bảy (3 ngày) tuần sau → chỉ tiêu tuần đó 7.000 × 4/7 = 4.000.
- [ ] Tạm dừng rồi tiếp tục: sau mỗi lệnh, `state = 'paused'` đúng khi đoạn đang mở có `paused = 1`.
- [ ] Ngày có 30 phút ghi thủ công cho Truyện A, không có phiên: mục tiêu phút của Truyện A đọc 30; mục tiêu của Truyện B không đổi.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chuỗi ngày (`journey.streak`); ghim mục tiêu lên Thư viện; lệnh Tauri (P-B44); giao diện (P-B49).

## Bàn giao
