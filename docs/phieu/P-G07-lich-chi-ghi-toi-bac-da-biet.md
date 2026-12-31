# P-G07 · Giờ của cảnh: chỉ biết ngày thì không coi là 0:00 (lõi)

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, giờ của cảnh, trục thế giới.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 2:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0214-lich.md), MD-66 (đỏ), MD-67, MD-68 phần 1, MD-69 phần nhãn. TL sửa và tách 30/12 theo mô phỏng [#1310](https://github.com/nguyenvanhoang0/Lilikan/pull/1310): phần nhãn sang P-G10. Vòng 2 [#1319](https://github.com/nguyenvanhoang0/Lilikan/pull/1319): TL chốt nốt; dời số dòng khi P-E39 gộp. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 1 đến 4. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 4 đến 6.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Mô phỏng** #1319 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E39](P-E39-lenh-tauri-lich.md) đã gộp #1297); **Mở khóa** [P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md), [P-E40](P-E40-noi-man-lich.md)

## Mục lục đọc

**9 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G07`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 273–325 | 273–325 | 281 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/marks.rs` | dòng 1–100 | 1–100 | 459 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 1–273 | 1–273 | 1.285 |
| 4 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 95–115 | 95–115 | 582 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 686–755 | 686–755 | 197 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/reader.rs` | dòng 50–80 | 50–80 | 83 |
| 7 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 98–116 | 98–116 | 144 |
| 8 | `crates/lilikan-core/src/modules/m05_cal/package/load.rs` | dòng 449–476 | 449–476 | 55 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 452–548 | 452–548 | 313 |

## Mục tiêu

Cảnh 4 lúc 4:40 ngày 278. Tác giả gắn cho cảnh 5 cùng ngày, chưa quyết giờ: trên trục cảnh 5 đứng sau cảnh 4, không cảnh nào đỏ, và kết quả đọc cho biết cảnh 5 chỉ có tới ngày. Nay app coi là 0:00, xếp cảnh 5 lên trước và báo cảnh 4 sai.

## Bất biến

1. **Bậc chưa nhập là chưa biết, không phải số đầu tiên.** Mốc trong kho giữ đúng các bậc đã nhập như nay. Cạnh mỗi mốc lưu thêm **độ dài của bậc nhỏ nhất đã nhập** (ngày 278 dài 1.440 phút; năm 812 dài trọn năm đó); trống là chính xác tới phút.
2. Mỗi mốc là một khoảng. A sớm hơn B khi A bắt đầu trước B **và** kết thúc không muộn hơn lúc B bắt đầu. Hai khoảng chồng nhau **và ít nhất một mốc chưa đủ phút** thì không bên nào sớm hơn: giữ thứ tự kể, không mở việc `scene_missing_time`.
3. Mốc đủ tới phút cho kết quả như nay, từng phút. Hàng cũ có cột mới trống: đọc như nay, không ghi lại.
4. So không đọc lịch, nên Truyện chỉ bật `tl.world` vẫn chạy với cảnh ghi theo lịch từ trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Thứ tự kể 4, 5, 6: cảnh 4 lúc 4:40, cảnh 5 cùng ngày không giờ, cảnh 6 cùng ngày 3:00 | 4 với 5, 5 với 6 không trái nhau; trục là 6, 4, 5. Chỉ xét hai cảnh kề nhau như nay |
| 2b | Giữa cảnh 4 (4:40 ngày 278) và cảnh 5 (chỉ ngày 278) có một cảnh hồi tưởng ở ngày 10 | trục: hồi tưởng, 4, 5 |
| 3 | Đầu có giờ, cảnh kế chỉ biết cùng ngày; cảnh kế chỉ biết ngày hôm sau | giờ cuối trống, lý do mới `next_unclear`, không mở việc thiếu giờ; cuối lấy đầu ngày hôm sau, cùng độ chính xác |
| 4 | Ghi bằng «Thời gian thế giới» chỉ có ngày; nhập đúng 0:00 | nhớ là không nhập giờ; là 0:00 thật |
| 5 | Hai cảnh ghi hai cách: một theo lịch, một theo Thời gian thế giới | so được |
| 6 | Truyện chỉ bật `tl.world`, có cảnh ghi theo lịch từ trước | đọc, xét việc như nay, không `module.off` |
| 7 | Ghi chỉ có ngày, rồi đổi một ngày từ 24 thành 20 giờ | phút và độ dài đã ghi đều giữ nguyên; gửi lại cùng mốc cũng giữ |
| 8 | Nhập năm và ngày, thiếu tháng; chỉ ngày 15; chỉ tháng 3 | `input.invalid`, các bậc phải liền nhau từ bậc lớn nhất; nay lõi tự điền tháng 1 |
| 8b | Đầu 4:40, cuối ghi cùng ngày không giờ | nhận, không báo «cuối sớm hơn đầu» |
| 8c | Ngưỡng nhảy thời gian | đo từ **cuối** khoảng của cảnh trước tới đầu cảnh sau; hai mốc đủ phút như nay |
| 8d | Hai cảnh cùng ghi «ngày 278»; cảnh trước chỉ có ngày, cảnh sau có giờ; hai cảnh cùng 4:40 đủ phút | hai ca đầu `next_unclear`; ca cuối giờ cuối là 4:40 như nay |
| 8e | Hàng cũ đã ghi năm 812, cột trống, gửi lại đúng mốc đó | giữ phút, điền độ dài nếu `tl.cal` đang bật |
| 8f | Ghi ngày 278 bằng Thời gian thế giới, rồi ghi đúng 0:00 của ngày đó | lượt sau được ghi, không coi là không đổi |
| 9 | Sao lưu, phục hồi, nhập gói; gói cũ không có hai trường; Hoàn tác | giữ nguyên; coi là chính xác tới phút; về đúng giá trị cũ |
| 10 | 10.000 cảnh lẫn lộn mức chính xác | thứ tự ổn định, không phụ thuộc thứ tự đọc; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử, gồm phần gói (`package/records.rs`, `package/load.rs`) và hàng Hoàn tác của [P-E39](P-E39-lenh-tauri-lich.md); `contracts/calendar.rs`, `contracts/fixture.rs`, `docs/phat-trien/hop-dong/` (mô tả đọc, JSON Schema, bản giả của `lich.v1`, phiếu cho phép); **một** migration ở `docs/phat-trien/sqlite/workspace/m05_cal/`; `package/storage.rs`; `src-tauri/src/calendar.rs` và bộ thử, `src-tauri/src/tests/module_hooks.rs`, `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `cal_scene_time_set`, `_preview`, lệnh đọc và Hoàn tác); được đổi các `Req`, `Res` đó của P-E39; tệp sinh. Không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Hai cột mới cho đầu và cuối, dùng chung cho mốc phút và mốc theo lịch; không đổi `moc.schema.json`. Cột phải đi đủ bốn nơi: kho, gói, Hoàn tác, hợp đồng đọc.
- **Xếp trên trục:** đi theo thứ tự kể; mốc chưa đủ bậc đứng ngay sau cảnh **gần nhất đã kể trước nó** mà điểm nằm trong khoảng của nó; không có cảnh nào như vậy mới ở đầu khoảng. Lõi trả sẵn điểm xếp để màn không tính lại; phép so không bắc cầu nên không đưa thẳng vào `sort`.
- **Đường gửi vào:** `SceneTimeInput`, `CalSceneTimeSetReq` và `CalSceneTimePreviewReq` thêm trường tùy chọn: độ dài của đầu, của cuối. Mốc `w` thì màn gửi (một ngày là 1.440 phút; phải dương, không vượt trần phút). Mốc theo lịch thì lõi tự tính, gửi kèm là `input.invalid`.
- **Kết quả đọc** trả độ dài của đầu, của cuối và điểm xếp trên trục; không trả tên bậc, vì suy ra bậc phải đọc lịch. Màn đã có mốc gốc nên tự biết bậc.
- Đã nhập tới bậc nhỏ nhất của lịch (mẫu không có phút thì là giờ), hoặc từ phút trở xuống: coi là chính xác, độ dài trống.
- Phép kiểm bậc liền nhau đặt ở chỗ ghi giờ của cảnh, không đặt trong `to_world_min`: sự kiện và `cal_convert` giữ như nay.
- `same_time` phải so cả độ dài; phép «cuối sớm hơn đầu» dùng cùng phép so khoảng.
- Màn ghi lý do `next_unclear` là «Cảnh sau chỉ ghi tới ngày nên chưa lấy được giờ cuối» ([P-E40](P-E40-noi-man-lich.md)).
- Làm sau [P-E39](P-E39-lenh-tauri-lich.md) (#1297): phiếu đó đang đổi đúng các tệp này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; bốn mẫu lịch.
- **Ngoài miền:** chữ của nhãn ([P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md)); mốc của sự kiện (P-M90 chốt không nhớ cách nhập, chờ chủ dự án); «khoảng», «ước lượng», chữ tự do; «trước, sau cảnh khác» (chờ chủ dự án).

## Tiến độ

- [x] Kế hoạch (bỏ qua theo lam-tu-dong.md mục 4.5; bảng ca → bộ thử ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3, 4, 8 đỏ trước khi sửa.
- [x] Bộ thử của P-M46, P-M89, P-M90, P-M97, P-M98, P-M99 đạt; chỉ đổi kỳ vọng ở ca coi bậc trống là 0, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1411 đã duyệt Đạt.

## Không làm

Màn ([P-E40](P-E40-noi-man-lich.md)).

## Bàn giao

- **Đã đọc** 9/9. Đọc thêm: phần lệnh, gói và bộ thử của M5 (phải sửa), báo cáo mô phỏng #1319.
- **Đã xong:** cảnh chỉ ghi ngày không còn bị coi là 0:00. Migration `0003_do_dai_moc.sql` thêm `start_length_min`, `end_length_min` (REAL, trống là chính xác tới phút), đi đủ kho, gói, Hoàn tác, `lich.v1`. Phép so khoảng và điểm xếp ở `m05_cal/extent.rs`.
- **Điểm nối cho P-E40, P-G10:**
  - `cal_scene_time_set` nhận hai độ dài cho mốc `w`; mốc theo lịch gửi kèm là `input.invalid`.
  - `cal_scene_time_list` trả `axis_world_min`: màn xếp theo điểm này rồi theo thứ tự kể, không tự so hai khoảng.
  - Lý do mới `next_unclear`, không mở việc thiếu giờ.
- **Đã chọn:**
  - `cal_scene_time_preview` chỉ thêm độ dài của đầu. Lệnh này trả lời «để trống giờ cuối thì sao» nên không có mốc cuối để gắn độ dài.
  - Độ dài gửi lên từ 1 phút trở xuống lưu là trống.
  - Mốc cũ thiếu bậc giữa (chỉ tháng 3) gửi lại y nguyên vẫn nhận, giữ phút, độ dài trống.
  - Cảnh chưa có bản văn, hoặc Timeline tắt: điểm xếp ở đầu khoảng.
  - Neo lẻ (ví dụ 0,1): độ dài có thể lệch vài phần tỷ phút so với 1.440, để hai ngày liền nhau không chồng nhau. Màn so độ dài nên làm tròn.
- **Kiểm:** `fmt`, `clippy`, kiểm SQLite, hợp đồng, mọi `tools/check_*.py`, `svelte-check`, `lint`, `format:check` đạt. `cargo test`: lõi 3.934 ca, tích hợp 348 ca, `src-tauri` 606 ca đạt. Ba ca `p_c13_round_*` chỉ đạt khi chạy lại bằng tài khoản thường (root thì đỏ). `node --test` trong `app/`: 643 ca đạt. Playwright: 106 ca của `calendar`, `world-time`, `live-review` đạt; đủ bộ do CI chạy
- **Sửa sau duyệt vòng 1 (B1):** 7 hàng `cal_scene_times` trong `app/src/lib/samples/workspace.json` thêm hai cột mới, để trống vì cả 7 đều ghi đủ giờ, phút. Tệp ngoài Phạm vi sửa: ca P-D07 đòi mẫu đủ cột sau mọi migration (như P-K03).
- **Số đo:** 10.000 cảnh lẫn lộn, đọc đủ bằng 20 lượt 500 cảnh: 0,73 giây (bản debug, Linux).
- **Bộ thử cũ đã đổi:** `ends_and_hidden_calendar_links` (P-M98), `either_switch_allows_world_minutes` (P-M89): đầu vào chỉ có `ngay` nay thêm năm, tháng. Ca xem trước của P-E39: thêm `end_length_min` vào kết quả so.
- **Phiếu kế:** P-G10, P-E40. **Tiêu hao:** 1 phiên; không đo được hạn mức.

**Câu hỏi cho TL:** xem trước với mốc theo lịch thì màn lấy độ dài ở đâu? `cal_scene_time_preview` chỉ nhận phút, còn `cal_convert` phải giữ như nay. Ghi «năm 812» rồi xem trước mà không gửi độ dài thì hộp báo khác kết quả lưu. Đề xuất: P-G10 (đang sửa `cal_convert`) trả thêm độ dài cho mỗi mốc; lõi đã có `mark_extent` để dùng.

**Đóng phiếu (TL, 30/12):** PR #1411 đã gộp vào `main` qua PR ghép #1589. Không còn mục nào.
