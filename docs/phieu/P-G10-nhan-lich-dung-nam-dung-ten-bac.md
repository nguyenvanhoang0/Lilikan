# P-G10 · Nhãn lịch: chỉ tới bậc đã biết, đúng năm và đúng tên bậc (lõi)

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, giờ của cảnh.
- **Bản sửa của** Không có. Tách 30/12 từ [P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md) theo mô phỏng [#1310](https://github.com/nguyenvanhoang0/Lilikan/pull/1310). Nguồn: [đối chiếu mục đích 2:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0214-lich.md), MD-67, MD-68 phần 1, MD-69 phần nhãn. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 5, 7. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 6, 12. TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md). TL sửa 31/12 theo mô phỏng [#1632](https://github.com/nguyenvanhoang0/Lilikan/pull/1632). TL sửa 31/12 theo mô phỏng [#1643](https://github.com/nguyenvanhoang0/Lilikan/pull/1643).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5), Hợp đồng · **Mô phỏng** #1643 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md) đã gộp #1411); **Mở khóa** [P-E40](P-E40-noi-man-lich.md), [P-F31](P-F31-doi-ten-thang-them-bot-thang.md)

## Mục lục đọc

**13 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G10`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/reader.rs` | dòng 186–223 | 186–223 | 111 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 74–142 | 74–142 | 271 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 95–115 | 95–115 | 618 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 1–143 | 1–143 | 617 |
| 5 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 55–68 | 55–68 | 61 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/templates.json` | dòng 140–260 | 140–260 | 227 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/templates.json` | dòng 325–444 | 325–444 | 244 |
| 8 | `crates/lilikan-core/src/modules/m05_cal/commands/convert.rs` | dòng 1–157 | 1–157 | 586 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 260–295 | 260–295 | 222 |
| 10 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 45–99 | 45–99 | 124 |
| 11 | `crates/lilikan-core/src/modules/m05_cal/tests/label.rs` | dòng 1–146 | 1–146 | 670 |
| 12 | `docs/phat-trien/hop-dong/doc/lich.v1.toml` | dòng 36–40 | 36–40 | 71 |
| 13 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 290–340 | 290–340 | 148 |

## Mục tiêu

Tác giả ghi cảnh ở «năm 812» thì đọc lại đúng «năm 812», không phải «Chủ nhật, 01/01/0812 · 00:00». Đổi tên bậc «tháng» thành «trăng» thì mọi nhãn đọc «trăng Tám». Rằm tháng Tám của năm 1 và năm 61 không còn chung một nhãn.

## Bất biến

1. Nhãn chỉ nói bậc tác giả đã nhập; bậc trống không hiện số 0 hay số 1.
2. Hai mốc khác nhau về năm thì nhãn khác nhau, trừ mốc bên gọi cho phép bỏ năm (dạng ngắn).
3. Tên bậc lấy từ tên hiện hành, không lấy chữ cứng của mẫu.
4. Không ghi lại kho: lịch cũ mang mẫu nhãn cũ vẫn đọc ra nhãn mới.
5. Bên gọi không gửi bậc nhỏ nhất thì nhãn như nay, trừ các sửa ở Bảng ca.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Gregory, chỉ năm; năm và tháng; đủ ngày, không giờ | «năm 812»; «tháng 3 năm 812»; ngày, không có giờ |
| 2 | Lịch «Chỉ đếm ngày», chỉ có ngày 278 | «ngày 278» |
| 2b | Biết tới giờ, chưa biết phút; mẫu có mùa, tuần mà chưa biết ngày | «ngày 278 · 4 giờ»; không ghi mùa, tuần |
| 2c | Mốc ghi bằng Thời gian thế giới, dài một ngày, hiện theo Âm dương | ra ngày, không có giờ |
| 2d | «năm 812» của Gregory hiện theo Âm dương | chỉ ra năm |
| 2e | Dạng ngắn, ba mốc liền nhau: năm 1, năm 1, năm 61 | mốc đầu và mốc ba có năm, mốc hai bỏ năm |
| 3 | Âm dương: 15 tháng Tám năm 1, năm 61, năm 121 | «ngày 15 tháng Tám năm 61 (Giáp Tý)»; can chi của ngày chỉ ở dạng đầy đủ |
| 4 | Đổi tên bậc «tháng» thành «trăng», «năm» thành «mùa lúa» | tên **còn đúng bằng tên của mẫu** ở vị trí đó thì thay phần đầu: «trăng Tám»; tên tác giả tự đặt («tháng Cô Hồn») giữ nguyên |
| 5 | Âm dương đổi thành 13, rồi 16 tháng một năm (số nguyên) | không có «tháng nhuận»; «tháng 13», «tháng 14» |
| 6 | Năm nhuận thật (12 rồi 13 tháng theo luật) | như nay |
| 7 | Năm 0; năm −299; khứ hồi cho năm 1 và năm 300 trước mốc | «năm 1 trước mốc»; «năm 300 trước mốc»; nhập lại ra đúng số. Năm n trước mốc là số 1 − n; không bao giờ hiện «năm 0» |
| 8 | Lịch đã tạo trong kho và trong gói cũ | nhãn mới, kho không đổi byte nào |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (`label`, `reader`, `mod.rs`, `templates.json`, `commands/convert.rs`) và bộ thử; `crates/lilikan-core/tests/calendar_package.rs`, `crates/lilikan-core/tests/scene_times.rs` (chỗ dựng yêu cầu, một kỳ vọng nhãn); `src-tauri/src/calendar.rs`, `src-tauri/src/tests/module_hooks/calendar.rs`; mô tả `cal_convert` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); `contracts/calendar.rs`, `contracts/fixture.rs`; mô tả đọc, JSON Schema, bản giả của `lich.v1` ở `docs/phat-trien/hop-dong/` (phiếu cho phép); đặc tả 30/11 §2 (một câu); tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- `FormatRequest` thêm ba trường tùy chọn: `min_level` (bậc nhỏ nhất cần hiện), `length_min` (độ dài của mốc, phút), `style` (đầy đủ, ngắn). Gửi cả `min_level` lẫn `length_min` thì `input.invalid`. Thiếu cả ba thì như nay.
- Nút «Trước năm 1» của [P-E40](P-E40-noi-man-lich.md) dùng cùng phép đổi số năm ở ca 7: để thành một hàm.
- Nhãn tới màn qua `cal_convert` của [P-E39](P-E39-lenh-tauri-lich.md) (không có lệnh riêng): lệnh đó nhận bậc nhỏ nhất và dạng cho từng mốc. Cho phép sửa `src-tauri/src/calendar.rs`, bộ thử của nó và mô tả ở `lenh_nen_v0.toml`.
- Gửi độ dài thì lõi chọn bậc nhỏ nhất của lịch đang hiện mà dài ít nhất bằng độ dài đó; dài hơn mọi bậc thì chỉ hiện bậc lớn nhất. Màn chỉ biết bậc khi cảnh ghi bằng chính lịch đang hiện.
- **Dạng ngắn:** luôn có năm; `FormatRequest` chỉ có một mốc, nên cờ `omit_same_year` nằm ở từng mục của lô `cal_convert`: cùng năm với mục **đổi ra nhãn được** liền trước trong lô thì bỏ năm (bỏ qua mục lỗi và mục chiều kia), mục đầu luôn giữ. Bỏ thứ và can chi: «15 tháng Tám», «ngày 278 · 4 giờ». Kế hoạch nêu dạng ngắn cho từng mẫu lịch.
- `cal_convert` chiều đổi sang Thời gian thế giới trả thêm `length_min` (tùy chọn), tính bằng `entered_length` sẵn có, để màn xem trước giờ theo lịch gọi được `cal_scene_time_preview` (câu hỏi của #1411).
- **Ca 4:** chỉ thay khi lịch còn mang mã một trong bốn mẫu; mã trống thì giữ mọi tên. Chữ cứng trong mẫu nhãn («ngày», «năm», «tuần», «giờ») đứng **kề** thẻ, hay kề danh sách tên, của bậc nào thì lấy tên hiện hành của bậc đó: «ngày {ngay} · {gio} giờ» có chữ «giờ» đứng sau thẻ. Cột mã mẫu trống được, `load_calendar` đọc trống thành chuỗi rỗng. Chữ hoa, thường giữ như tên mẫu («Mùa Khô» thành «Vụ Khô»).
- **Ca 5:** năm có tháng nhuận khi số bậc con không nguyên hoặc lịch có luật nhuận. Không nhuận mà nhiều hơn danh sách tên: các tháng trong danh sách giữ tên, tháng thêm ra ghi số («tháng 13»).
- **Ca 7** chỉ áp cho bậc năm; «ngày −1.234» của lịch chỉ đếm ngày giữ như nay. «Dài ít nhất bằng» là đúng chữ: tháng 1 Gregory (31 ngày) xem ở Âm dương (29,5 ngày) thì chỉ ra năm, để nhãn không nói chính xác hơn điều tác giả đã ghi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; bốn mẫu lịch.
- **Ngoài miền:** sửa danh sách tên tháng, mùa ([P-F31](P-F31-doi-ten-thang-them-bot-thang.md)); nhãn của sự kiện chỉ biết tới năm (chờ chủ dự án).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đến 5, 7 đỏ trước khi sửa.
- [x] Bộ thử nhãn của P-M98 đổi kỳ vọng theo Bảng ca, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1677 đã duyệt Đạt.

## Không làm

Màn ([P-E40](P-E40-noi-man-lich.md)).

## Bàn giao

- **Đã đọc** 13/13. Đọc thêm: phần còn lại của `m05_cal` (phép đo độ dài nằm ở đó) và bộ thử, mô phỏng #1643.
- **Đã xong:** nhãn dừng ở bậc đã ghi, có số năm, theo tên bậc hiện hành. Chữ của bốn mẫu ở bảng `DATES` (`label.rs`), chọn lúc đọc; `templates.json` không đổi, chuỗi trong kho chỉ để nhận ra mẫu.
- **Điểm nối cho P-E40, P-F31:**
  - `cal_convert`, chiều sang chữ: từng mục nhận `min_level` hoặc `length_min`, `style` (`full`, `short`), `omit_same_year`. Chiều sang phút trả `length_min`, trống khi chính xác hoặc khi thiếu bậc giữa.
  - Nút «Trước năm 1»: số năm = 1 − n (`year_before_anchor`, áp hai lần ra số cũ).
- **Dạng ngắn:** Gregory «03/09/1999 · 4 giờ», Âm dương «15 tháng Tám năm 61», hai lịch đếm ngày «ngày 278 · 4 giờ». Bỏ năm: «03/09», «15 tháng Tám». Chỉ biết năm thì giữ năm, nếu không nhãn trống.
- **Đã chọn:**
  - Độ dài so với độ dài thật của đơn vị chứa mốc (tháng 28 đến 31 ngày), bỏ qua lệch dưới 1 ms do neo lẻ.
  - `parts` vẫn đủ mọi bậc, chỉ chữ dừng.
  - Tháng nhuận chỉ ở năm dài hơn năm thường: 13,5 tháng thì năm 13 tháng không nhuận, năm 14 tháng có.
  - Mẫu hiển thị riêng (như kho mẫu): gọi không kèm gì thì như nay, có bậc hay dạng thì ghi «ngày 3 tháng 2 năm 5».
- **Kiểm:** `fmt`, `clippy`, SQLite, hợp đồng, mọi `tools/check_*.py`, `svelte-check`, `lint`, `format:check` đạt. `cargo test`: `src-tauri` 757 ca, lõi 4.508 ca, tích hợp 400 ca đạt; ba ca `p_c13_round_*` đỏ khi chạy bằng root, đạt khi chạy bằng tài khoản thường. `node --test`: 606 ca. Playwright để CI chạy.
- **Bộ thử cũ đổi kỳ vọng:** `lunar_months_shift_only_in_long_years`, `gregorian_and_plain_day_labels` (P-M98); nhãn Âm dương ở `tests/scene_times.rs`; `conversion_reports_each_mark_on_its_own` (P-E39) thêm `length_min`; bản giả `lich.v1` thêm một ca.
- **Ngoài ngoặc ở Phạm vi sửa:** `m05_cal/conversion.rs`, tách phép đo độ dài để dùng chung.
- **Tiêu hao:** 1 phiên; không đo được hạn mức.

**Câu hỏi cho TL:**
1. Mốc dài hơn một ngày xem ở lịch chỉ đếm ngày: theo đúng chữ «chỉ hiện bậc lớn nhất» thì «năm 812» ra «ngày 296.212». Có cần chữ khác, ví dụ «khoảng ngày…»?
2. «Không năm», biết tới giờ, dạng đầy đủ: đang ghi «ngày 278 · Mùa Lặng · tuần 40 · 4 giờ», vì đã biết ngày. Đúng ý ca 2b không?

**Đóng phiếu (TL, 1/1):** PR #1677 đã gộp vào `main` qua PR ghép #1680. Nhãn lịch đúng năm, đúng tên bậc. Tên bậc viết hoa bị hạ chữ đầu: P-F31 quyết khi cho sửa tên.
