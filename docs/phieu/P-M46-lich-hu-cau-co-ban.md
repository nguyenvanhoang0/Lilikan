# P-M46 · Lịch hư cấu: lịch từ mẫu, chỉnh con số và quy đổi vị trí ↔ phút thế giới

- **Tạo lúc** 2026-12-21 16:45 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu sau của 8B (8B-2 gắn giờ cho cảnh, 8B-3 sự kiện, 8B-5 `lich.v1` thật, 8B-6 codec `m05_cal`), 9-4 (mốc thế giới của M7), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md) §1, §3 hàng 8B-1; DDL `m05_cal` (migration `0002`); [mien-ho-tro.md](../quy-trinh/mien-ho-tro.md) (dòng MHT của nhóm N5 phần Lịch, mục Cần chốt).
- **Bản sửa của** Không có. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): cách làm tròn khi quy ngược tính theo thời gian, không theo «1»; bậc `sub`; chỉ ngữ cảnh chính có dòng `main`. Phiếu 8B-1 của Kế hoạch đợt 4, viết 21/12 theo lệnh chủ dự án 16:37 («thực hiện viết các phiếu theo bạn đề xuất»). Phiếu đầu của nhóm ca biên N5 phần Lịch ([Nhóm ca biên](../phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md)). Sửa 23/12 (TL) theo mô phỏng #681, chủ dự án đồng ý 22:07: khóa JSON của bậc theo schema, ô dồn cộng thêm, đầu vào của ca 10, tên bộ tên gọi, giới hạn số. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: kiểm lại bảng khi đổi độ dài bậc cha; ô dồn không nhỏ hơn 1.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N5) · **Mô phỏng** #681 đã duyệt 23/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — (không phiếu); **Mở khóa** 8B-2, 8B-3 (Kế hoạch đợt 4), mẫu Lịch của [P-D07](P-D07-du-lieu-mau-dot-4.md)

**Đã chốt 23/12** (chủ dự án đồng ý 09:08): dòng [MHT-14](../quy-trinh/mien-ho-tro.md#mht-14) (miền số, âm lịch thật ngoài miền). (Mục `[m05.cal] template_code` đã thêm ở PR TL #534, gộp `bc80de5` 21/12.)

## Mục lục đọc

**10 mục · khoảng 4.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M46`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 3. Lịch hư cấu và gắn thời gian vào cảnh | 947–958 | 531 |
| 2 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 2.1. Sáu khối nền | 89–103 | 350 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 2.6. Lược đồ dữ liệu | 130–165 | 352 |
| 4 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 1–97 | 1–97 | 719 |
| 5 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 111–143 | 111–143 | 196 |
| 6 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1506–1559 | 1506–1559 | 1.185 |
| 7 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1929–1945 | 1929–1945 | 584 |
| 8 | `docs/phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md` | 8B · M5 Lịch và thời gian thế giới (bước 1: một dòng thế giới) | 78–92 | 361 |
| 9 | `crates/lilikan-core/src/modules/m09_pub/mod.rs` | dòng 17–34 | 17–34 | 43 |
| 10 | `docs/phat-trien/sqlite/json/lich.schema.json` | dòng 6–162 | 6–162 | 289 |

Mục 6 là bộ quy đổi của canvas A16 (`ENG`: `S`, `K`, `fromPos`, `toPos`); mục 7 là bốn mẫu (`TPL`, `TPLN`). Canvas là bản phác bằng JavaScript có sai số dấu phẩy động; phiếu này lấy **ý nghĩa** của nó, còn cách tính chính xác theo Bất biến 2–5. Mẫu dùng các mảng `K.MON_G`, `K.MON_GN`, `K.MON_V`, `K.DOW`, `K.CAN`, `K.CHI`, nằm ở dòng 1498 rất dài của tệp; lấy riêng bằng `grep -oE '"(MON_G|MON_GN|MON_V|DOW|CAN|CHI)": \[[^]]*\]' docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html`.

## Mục tiêu

Trong Truyện A, tác giả (qua ca dùng lõi) tạo được lịch từ một trong bốn mẫu của A16 (Gregory, Âm dương, Chỉ đếm ngày, Không năm), chỉnh con số ở chế độ Cơ bản (một bậc bằng bao nhiêu bậc dưới, độ dài các đoạn của bảng, quy tắc nhuận, tên, neo), và quy đổi hai chiều giữa vị trí theo lịch và phút thế giới. Ví dụ: lịch Gregory neo `t = 0`: «ngày 1 tháng 3 năm 4, 00:00:00» ↔ phút thế giới 1.663.200; năm 4 có ngày 29 tháng 2, năm 100 thì không. Lịch đầu tiên của Truyện tạo dòng thời gian chính của ngữ cảnh chính. Sửa lịch không đụng tới phút thế giới đã ghi ở bất kỳ bảng nào.

## Bất biến

Thuật ngữ: **«1»** là bậc `one` của lịch (đơn vị gốc). **Vị trí** là bộ giá trị theo các bậc của chuỗi chính (từ «1» đi lên theo `parent_level_id`), ví dụ `{nam: 4, thang: 3, ngay: 1, gio: 0, phut: 0, giay: 0}`. **x** là số «1» tính từ neo, số nguyên (có thể âm) cộng phần lẻ của bậc nhỏ hơn 1.

1. **Phút thế giới là nguồn, lịch chỉ quy đổi.** `w = anchor.t + x × world_min_per_unit` và ngược lại. Sửa con số, đổi tên, dựng lại từ mẫu hay đổi neo của lịch **không ghi** vào `cal_scene_times`, `cal_world_points`, `moc_*`, `rel_spans` hay bất kỳ cột `*_world_min` nào; chỉ phát một sự kiện `cal.calendar_changed` (đã có ở `danh_muc_ma.toml`) mỗi lượt sửa có đổi dữ liệu. Ví dụ: hàng `cal_scene_times` dựng sẵn có `start_world_min = 1.663.200`, `start_mark = ["at", <lịch>, {nam:4, thang:3, ngay:1}]`; đổi tháng 2 thành 30 ngày (tháng 12 còn 29 và nhận ô dồn, ca 10) → hàng giữ nguyên cả hai cột, quy đổi lại `1.663.200` giờ ra «ngày 30 tháng 2 năm 4».
2. **Bậc gom đều (`even`) tính bằng số nguyên chính xác.** `n` có tối đa 6 chữ số thập phân, đọc thành `n_u = round(n × 10^6)`. Đầu đơn vị thứ k (k nguyên, có thể âm) tính theo đơn vị của bậc `from`: `S(k) = ⌊k × n_u / 10^6⌋ + Σ c × (đếm(Y0 + k) − đếm(Y0)) + phase`, với mỗi quy tắc nhuận `[m, l, c]`, `đếm(Y) = ⌊(Y − 1 − l) / m⌋ + 1` (số y < Y có y ≡ l mod m), `Y0 = count_from`. Chia làm tròn xuống cả khi âm. Không dùng phép so có sai số. Ví dụ Âm dương: tháng `n = 29,530589` ngày → tháng 2 bắt đầu ngày 29, tháng 3 bắt đầu ngày ⌊59,061178⌋ = 59 (tháng 2 dài 30 ngày); năm `n = 12,368267` tháng → năm 2 bắt đầu tháng 12, năm 3 tháng 24, năm 4 tháng 37 (năm 3 có 13 tháng). Gregory: năm 1→năm 101 là 36.524 ngày, 400 năm là 146.097 ngày, năm 0 có 366 ngày.
3. **Bậc bảng (`table`)** chia mỗi đơn vị của bậc `within` thành các đoạn theo `lengths` (đơn vị của `from`); phần còn lại `R = độ dài đơn vị cha − Σ mọi đoạn số` (gồm cả ô `remainder`) **cộng thêm** vào ô `"*"`, không có `"*"` thì cộng thêm vào ô `remainder`, không có cả hai thì vào đoạn cuối, như `parInfo` của A16. Ví dụ Gregory: tháng 2 là ô dồn, ghi 28 → năm 4 dư 1, tháng 2 có 29 ngày; năm 100 có 28. Ô dồn là ô co giãn: muốn một tháng dài cố định thì phải chuyển ô dồn sang tháng khác. Ghi bảng có Σ mọi đoạn số lớn hơn phần nguyên độ dài trung bình của bậc cha (`n + Σ c/m`, Gregory 365,2425 → 365) bị từ chối `input.invalid`, `fields[]` `levels.<id>.lengths`, `reason_key = "exceeds_parent"`. `set_even_n`, `set_leap` và `rebuild_from_template` **cũng kiểm lại** mọi bậc `table` có `within` là bậc vừa đổi: vượt thì từ chối như trên với `<id>` là bậc bảng, lịch không đổi. Qua phép kiểm mà một năm vẫn có `R < 0` (do `n` lẻ hoặc nhuận âm) thì ô dồn không nhỏ hơn 1 đơn vị.
4. **Bậc nhỏ hơn 1 (`sub`)** chia «1» thành `divide` phần; nhập được khi `input = true`: `x += (v − count_from) / divide`. Ví dụ mẫu Chỉ đếm ngày (1 = ngày, `world_min_per_unit = 1440`, giờ chia 24): «ngày 3, 6 giờ» → x = 2,25 → w = 3.240.
5. **Quy đổi ngược có ngưỡng.** Theo quyết định TL 25/12, coi `w` và `anchor.t` là đúng các số nhị phân `f64` đã lưu, độ dài đơn vị là phân số đúng (Gregory 1/60 phút). Các công thức dưới đây hiểu theo số hữu tỉ. Bậc nguyên, bậc `sub` và phép tìm chỉ số lớn nhất dùng chung phép so `ranh giới − w ≤ 1/60.000` phút. Không thay ngưỡng bằng hằng `f64` hay để làm tròn trung gian đổi kết quả. Giữ nguyên mốc đã lưu và miền số. Ngưỡng tính theo **thời gian**, không theo «1»: `ε = 1/60.000` phút thế giới (một phần nghìn giây). `n₁ = ⌊(w − anchor.t + ε) / world_min_per_unit⌋` là số «1» nguyên. Phần dư `r = (w − anchor.t) − n₁ × world_min_per_unit`; bậc `sub` lấy `⌊(r + ε) × divide / world_min_per_unit⌋`, kẹp trong `0…divide − 1`. Nhờ vậy lỗi dấu phẩy động của `1/60` không làm lùi một giây, mà «1» dài một ngày cũng không nhảy sớm: Chỉ đếm ngày `w = 4.319` → «ngày 3, 23 giờ», `w = 4.320` → «ngày 4, 0 giờ». Vị trí từng bậc là đơn vị lớn nhất có `S(k) ≤ n₁`. Khứ hồi: mọi vị trí nguyên trong miền quy sang `w` rồi quy lại đúng vị trí đó; vị trí có bậc `sub` thì đúng khi `|w| ≤ 10^10` phút (khoảng ±19.000 năm). Ví dụ Gregory: `w = 1.663.200 − 1/120` (nửa giây trước) → «23:59:59 ngày 29 tháng 2 năm 4»; `w = 1.663.200 − 1/100.000` → «00:00:00 ngày 1 tháng 3 năm 4».
6. **Miền số.** `|x| ≤ 10^12` «1» (Gregory 1 = giây: khoảng ±31.000 năm; Âm dương 1 = phút: khoảng ±1,9 triệu năm). Vị trí hoặc `w` ngoài miền bị từ chối `input.invalid`, `reason_key = "out_of_range"`; `n ≤ 10^6`, `n > 0`, `1 ≤ divide ≤ 10^6`, `|anchor.t| ≤ 10^10` phút, độ dài đoạn bảng nguyên dương ≤ 10^9, bảng có ít nhất một đoạn và nhiều nhất một `"*"`, `remainder` là chỉ số có trong bảng; ngoài các mức này cũng là `out_of_range`; `n` hơn 6 chữ số thập phân bị từ chối `reason_key = "precision"` (`n` nhận `f64`; coi là đủ chính xác khi `|n × 10^6 − n_u| ≤ 10^-3`).
7. **Dòng chính.** Lịch đầu tiên của một Truyện tạo trong cùng giao dịch một hàng `cal_world_lines` (`line_kind = 'main'`, `line_id` mới, `name` là `NULL`) cho ngữ cảnh chính của Truyện nếu chưa có. Ở bước này chỉ ngữ cảnh chính có dòng `main`; giờ của cảnh ở nhánh thuộc 8B-2. Migration `0002` thêm chỉ mục duy nhất `(context_id) WHERE line_kind = 'main'`. Lịch thứ hai không tạo thêm. `line_id` trống ở `cal_scene_times` và M7 nghĩa là dòng này (09 M5 §3).
8. **Một lịch là một đối tượng.** Tạo lịch ghi `objects` (`kind = 'cal_calendar'`, `owner_scope_id` = phạm vi Truyện) qua `create_object`, rồi `cal_calendars` (`edit_mode = 'basic'`, `unit_kind = 'flow'`, `template_code`, `anchor = {"t": <phút>}`, `display` = năm mẫu hiển thị của mẫu), `cal_levels`, `cal_namings` và một hàng `cal_regions` (`region_label = '*'`, `start_mark = ["w", t]`), tất cả một giao dịch. Phạm vi không phải Truyện, Truyện không có, hay tính năng `tl.cal` tắt ở Truyện → không ghi gì, lỗi theo Hợp đồng.
9. **Dựng lại từ mẫu** thay toàn bộ `cal_levels`, `cal_namings`, `world_min_per_unit` và `display` theo mẫu chọn; giữ `calendar_id`, `name`, `anchor`, `cal_regions`. Bất biến 1 vẫn đúng.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Tạo lịch Gregory ở Truyện A (chưa có lịch), neo `t = 0` | 1 `objects`, 1 `cal_calendars` (`world_min_per_unit = 1/60`), 7 `cal_levels`, 2 `cal_namings`, 1 `cal_regions`, 1 `cal_world_lines` `main`; 1 sự kiện `cal.calendar_changed` |
| 2 | Tạo lịch Âm dương ở Truyện A sau ca 1 | không thêm dòng `main`; `tên tháng` có `leap_after = 3` |
| 3 | Chèn tay dòng `main` thứ hai cho cùng ngữ cảnh | SQLite từ chối (chỉ mục duy nhất) |
| 4 | Gregory «1/1/năm 1 00:00:00» và «1/3/năm 4 00:00:00» | 0 và 1.663.200; quy ngược ra đúng hai vị trí |
| 5 | Gregory: số ngày tháng 2 năm 4, năm 100, năm 400; năm 1→101; năm 0 | 29, 28, 29; 36.524 ngày; 366 ngày |
| 6 | Gregory `w = 1.663.200 − 1/120` và `1.663.200 − 1/100.000` | «23:59:59 29/2/năm 4» và «00:00:00 1/3/năm 4» |
| 7 | Âm dương: «ngày 1 tháng 2 năm 1»; độ dài tháng 2; số tháng của năm 3 | `w = 41.760`; 30 ngày; 13 tháng |
| 8 | Chỉ đếm ngày «ngày 3, 6 giờ» | `w = 3.240`; quy ngược ra «ngày 3, 6 giờ» |
| 9 | Khứ hồi 10.000 vị trí ngẫu nhiên (hạt giống cố định) trong miền, bốn mẫu | đều khớp |
| 10 | Sửa bảng tháng Gregory thành `[31,30,31,30,31,30,31,31,30,31,30,29]`, `remainder = 11` (tháng 12), khi có hàng `cal_scene_times` dựng sẵn | hàng không đổi; quy đổi `1.663.200` ra «30/2/năm 4»; tháng 12 năm 4 dài 30 ngày; 1 sự kiện |
| 11 | Sửa bảng tháng Gregory có Σ cố định 366 | `input.invalid`, `levels.thang.lengths`, `exceeds_parent`; lịch không đổi |
| 12 | `n = 29,5305891` (7 chữ số lẻ); năm `10^13` của Gregory | `precision`; `out_of_range` |
| 13 | Dựng lại lịch Âm dương từ mẫu Gregory | `calendar_id`, tên, neo, `cal_regions` giữ; bậc, tên gọi, quy đổi theo Gregory; hàng `cal_scene_times` không đổi |
| 14 | `tl.cal` tắt ở Truyện A; phạm vi là Thư viện; Truyện không có | `module.off` (`detail = "tl.cal"`); `input.invalid` (`reason_key = "scope_not_story"`); `notfound.object`; không ghi gì |
| 15 | Kho có hàng `m05_cal` trước migration `0002` | hàng giữ nguyên; `cal_namings.leap_after`, `name` trống |
| 16 | Chỉ đếm ngày: `w = 4.319`; `4.320 − 1/100.000`; `4.320`; `−1` | «ngày 3, 23 giờ»; «ngày 4, 0 giờ» hai ca sau; «ngày 0, 23 giờ» |
| 17 | Khứ hồi 10.000 vị trí ngẫu nhiên có giờ của Chỉ đếm ngày, trị tuyệt đối của `w` tới 10^10 | đều khớp |
| 18 | Gregory, `set_even_n` năm thành 300 | `input.invalid`, `levels.thang.lengths`, `exceeds_parent`; lịch không đổi |

## Phạm vi sửa

- Migration `docs/phat-trien/sqlite/workspace/m05_cal/0002_*.sql`: chỉ mục duy nhất của Bất biến 7, cột `cal_namings.leap_after INTEGER` (vị trí tháng sau đó có tháng nhuận cùng tên, mẫu Âm dương `nhuanSau`) và cột `cal_namings.name TEXT` (tên bộ tên gọi, `ten` của `TPL`, ví dụ «tên tháng»). Mục sổ chủ sinh bằng `kiem_tra.py --tao-so`. Bộ thử kho tự đếm migration từ đĩa, không có số phải sửa.
- `crates/lilikan-core/src/modules/m05_cal/` (mã mới: mẫu, ghi, quy đổi, bộ thử; bộ thử migration theo khuôn `m03_rel/tests/migration.rs`).
- Không chạm `src-tauri/`, `app/`, mô-đun khác, `contracts/`, `danh_muc_ma.toml` (`[m05.cal] template_code` đã có, PR TL #534).

## Hợp đồng

- **Ca dùng lõi** (không có lệnh Tauri ở phiếu này), ở `m05_cal`, nhận `&Transaction` hoặc `&Vault` theo khuôn M9:
  - `create_calendar(scope_id: Uuid, template_code, name, anchor_t, now) -> calendar_id`; `scope_id` chưa chắc là Truyện nên không nhận `StoryId` (ca 14)
  - `rebuild_from_template(calendar_id, template_code, now)`
  - `edit_basic(calendar_id, BasicEdit, now)` với `BasicEdit` một trong: `rename { name }`, `rename_level { level_id, name }`, `set_even_n { level_id, n }`, `set_table { level_id, lengths, remainder }`, `set_leap { level_id, rules }` (`rules` là enum ba biến thể, không nhận mảng tùy ý: không nhuận; `[[4,0,1]]`; `[[4,0,1],[100,0,-1],[400,0,1]]`), `set_anchor { t }`.
  - `to_world_min(calendar_id, position) -> f64` và `from_world_min(calendar_id, w) -> position` (hàm thuần trên mô hình đã đọc, để 8B-2, 8B-5 dùng lại).
- **JSON của `cal_levels.spec`** theo `level_spec` của `docs/phat-trien/sqlite/json/lich.schema.json` (TL đã đổi schema và dữ liệu mẫu sang khóa tiếng Anh 23/12, phiếu sau giữ nguyên): `one` → `{"unit": "flow"}`; `even` → `{"from": <level_id>, "n": <số>, "leap": [[m, l, c]...], "phase": <nguyên>}`; `table` → `{"from": <level_id>, "within": <level_id>, "lengths": [<nguyên> | "*"...], "remainder": <chỉ số> | null}`; `sub` → `{"divide": <nguyên>, "input": <bool>}`. Cột: `parent_level_id` ← `cha` (bậc `sub` để `NULL`, nằm ngoài chuỗi chính), `count_from` ← `dem0`, `astro_length` ← `thuc`, `sort` theo thứ tự trong mẫu. `event` (bậc theo sự kiện) chưa ghi ở phiếu này.
- **Bốn mẫu** chép đúng `TPL` của A16 (mục lục 7): `level_id`, tên bậc, `n`, bảng `MON_G` (Gregory, ô dồn là tháng 2), quy tắc nhuận, `count_from`, tên gọi (`list`/`combo`, `global`/`parent`, `offset`), mẫu hiển thị (`day`, `ngan`, `ngay`, `gio`, `moc`) và `world_min_per_unit` (`quy`: Gregory 1/60, Âm dương 1, Chỉ đếm ngày và Không năm 1440). `level_id` và danh sách tên là dữ liệu của lịch (tác giả sửa được), không phải mã danh mục.
- **Lỗi:** `module.off` (`detail = "tl.cal"`), `input.invalid` với `fields[]` và `reason_key` theo Bất biến 3, 6, 8 (`exceeds_parent`, `out_of_range`, `precision`, `scope_not_story`, `unknown_template`, `unknown_level`), `notfound.object`. Không thêm mã lỗi.
- **Sự kiện:** `cal.calendar_changed` qua `append_core_event`, `payload` `{calendar_id}`.
- Không đổi lệnh, không đổi hợp đồng đọc `lich.v1` (8B-5 làm).

## Điểm nối

- Kiểm tính năng: khuôn `require_enabled` ở `m09_pub/mod.rs` (mục lục 9) với `read_scope_features` của N6, khóa `tl.cal`. `read_scope_features` nhận phạm vi sai loại thì trả lỗi ở trường `target`, không có `scope_not_story`: tự kiểm `scopes.scope_kind = 'story'` trước khi gọi.
- Tạo đối tượng: `create_object` ở `foundation/n1_vault/object_registry.rs`.
- Sự kiện: `append_core_event` ở `foundation/n1_vault/core_events.rs`.
- Ngữ cảnh chính của Truyện: truy vấn `contexts.context_kind = 'main'` như `n2_library/empty_items.rs` dòng 29.

## Dữ liệu

Migration `m05_cal/0002` chạy trên kho có hoặc không có hàng `m05_cal`; không đổi dữ liệu cũ. Bộ thử dựng kho tạm bằng hạ tầng thử của lõi; hàng `cal_scene_times` ở ca 10, 13 chèn thẳng bằng SQL trong bộ thử (ca dùng ghi giờ cảnh thuộc 8B-2).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; bốn mẫu và mọi chỉnh sửa Cơ bản ở Hợp đồng; vị trí và phút thế giới trong miền số ở Bất biến 6; Truyện có vài lịch.
- **MHT-14** (chốt 23/12): «Lịch hư cấu là mô hình số học theo sáu khối của đặc tả 30/11 §2.1. Quy đổi chính xác khi `n` có tối đa 6 chữ số thập phân và vị trí trong ±10^12 «1»; ngoài khoảng bị từ chối, không cần đúng. Mẫu Âm dương là lịch trung bình (tháng 29,530589 ngày), **không** khớp âm lịch Việt Nam thật theo thiên văn; khớp ngày âm thật ngoài miền. Phút thế giới đã ghi không bao giờ tính lại khi sửa lịch.»
- Ngoài miền: âm lịch thật theo thiên văn; năm có độ dài thực ngắn hơn Σ đoạn cố định của bảng do `n` có phần lẻ hoặc quy tắc nhuận âm: quy đổi vẫn dừng và ô dồn ít nhất 1 đơn vị, khứ hồi ở năm đó không bảo đảm (trình kiểm tra của 8B sau báo); bậc theo sự kiện, «1» là dấu đếm, tốc độ theo khúc, mượn lịch, bộ đếm, trạng thái chủ lịch, nhiều khu vực (Nâng cao, `tl.calx`, `tl.warp`); nhãn hiển thị (8B-5).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch: nói lại Bất biến 2–5 bằng ví dụ số của mình, danh sách ca đỏ ứng với Bảng ca)
- [x] Ca đỏ theo Bảng ca
- [x] Migration `0002`, mô hình và bốn mẫu
- [x] Quy đổi hai chiều, sửa Cơ bản, dòng chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười tám ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri và giao diện Lịch (8B-7, 8B-8); gắn giờ cho cảnh và cuối suy ra (8B-2); sự kiện, mốc gốc của Truyện (8B-3); bỏ lịch đang dùng (8B-4); `lich.v1` thật và nhãn hiển thị (8B-5); codec gói (8B-6); Nâng cao (sáu bước, `tl.calx`, `tl.warp`); trình kiểm tra lịch.

## Bàn giao
- **Đã đọc 6/6 mục bước + 10/10 mục phiếu** (sửa góp ý). Bắt đầu 12/12, Rust 1/1, tiếp tục 5/5. Đọc thêm n1_vault/storage/mod.rs dòng 847–872 để đối chiếu lỗi trigger. Đọc thêm A16 dòng 1498 lấy hằng K của TPL, đăng ký JSON và schema để kiểm dữ liệu lưu, chữ ký N1/N2/N6 và bộ thử M9 để dựng kho, điều kiện sự kiện N1 để kiểm payload, mẫu PR để bàn giao.
- **Đã xong** Bốn mẫu Cơ bản, ghi và sửa trong giao dịch, dòng chính, migration 0002 và quy đổi hai chiều. Không ghi lại mốc đã lưu. Sổ chủ sinh lại không thay đổi.
- **Kiểm** 18/18 ô trong 30 ca M5. Ba điều kiện xác nhận kế hoạch đã kiểm.
  1. Kiểm tháng −1, đầu bậc trùng, trước nửa đêm 2 ms và 0,6 ms. Sinh độc lập 10.000 vị trí mỗi mẫu và 10.000 vị trí kèm giờ, hai dấu và biên. Tách lỗi độ chính xác và vượt miền.
  2. Đọc lại dữ liệu sau sửa, thử ba cách chọn ô dồn, cha ngắn, đổi cha, sự kiện, lượt không đổi và giữ hàng giờ cảnh.
  3. Chạy từ 0001, so hàng cũ sau nâng cấp, ép lỗi sau khi tạo đối tượng và kiểm hoàn tác.
  - Quy đổi giữ chỉ số i128, khứ hồi với neo lẻ và kiểm đúng lỗi trigger khi hoàn tác.
  - `cargo test -p lilikan-core --lib review_gregorian_` đỏ 2/2 trước sửa, cả hai trả giây 4 thay vì 5. Sau sửa `cargo test -p lilikan-core --lib m05_cal` xanh 30/30. Gregory tính bằng giây, khử phần nguyên trước khi so ngưỡng 1 ms. Hai lịch đọc lại với mốc sớm 1,10 / 0,98 / 0,60 ms cho giây 4 / 5 / 5. Đã kiểm hai dấu neo, phút lớn và điểm kề.
  - Cargo fmt, clippy, test (2.244 đạt, 4 bỏ qua), SQLite, hợp đồng, mọi tools/check_*.py và ba lệnh pnpm đạt.
- **Còn mở** Duyệt vòng 3. CI xem trên PR #730. IPC và hợp đồng đọc thuộc phiếu sau.
- **Tiêu hao** 4 phiên. Không có số đo % hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn.
