# P-M98 · Hợp đồng đọc Lịch `lich.v1` chạy trên dữ liệu thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Dữ kiện theo mốc, Timeline, Tìm kiếm.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 2, 12. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539). TL soát và mở 29/12 08:45: phiếu trước đã gộp, số dòng tính lại; chưa mô phỏng. TL sửa theo mô phỏng [#1118](https://github.com/nguyenvanhoang0/Lilikan/pull/1118). Vòng 2 [#1129](https://github.com/nguyenvanhoang0/Lilikan/pull/1129), [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md) mục 7, 8, [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1030.md) mục 9: TL chốt nốt.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1129 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M89](P-M89-gio-cua-canh.md) đã gộp #1031) ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) đã gộp); **Mở khóa** [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md) (phần Lịch), [P-K01](P-K01-du-kien-theo-moc-the-gioi.md)

## Mục lục đọc

**20 mục · khoảng 4.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M98`; không mở cả tệp. Đọc đủ 20/20 mục trước khi sửa, ghi "Đã đọc 20/20" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/lich.v1.toml` | dòng 1–34 | 1–34 | 247 |
| 2 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 1–191 | 1–191 | 882 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 1–120 | 1–120 | 320 |
| 4 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 90–101 | 90–101 | 459 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 168–175 | 168–175 | 25 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 169–215 | 169–215 | 140 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/event_list.rs` | dòng 61–125 | 61–125 | 255 |
| 8 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 268–284 | 268–284 | 84 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 230–278 | 230–278 | 133 |
| 10 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1540–1548 | 1540–1548 | 241 |
| 11 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1616–1626 | 1616–1626 | 270 |
| 12 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 199–245 | 199–245 | 353 |
| 13 | `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` | dòng 102–118 | 102–118 | 160 |
| 14 | `crates/lilikan-core/tests/facts_contract.rs` | dòng 1–80 | 1–80 | 248 |
| 15 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 34–51 | 34–51 | 106 |
| 16 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 78–89 | 78–89 | 77 |
| 17 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 116–149 | 116–149 | 145 |
| 18 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1538–1541 | 1538–1541 | 116 |
| 19 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1631–1632 | 1631–1632 | 63 |
| 20 | `crates/lilikan-core/src/modules/m05_cal/event_list.rs` | dòng 153–189 | 153–189 | 138 |

## Mục tiêu

Mô-đun khác hỏi giờ của ba cảnh, nhận đầu, cuối (cuối suy ra có `end_inferred = true`) và ID dòng chính đã giải; hỏi sự kiện trong một khoảng và nhãn của một phút theo lịch Âm dương.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (bên cung cấp), `contracts/calendar.rs`, `contracts/fixture.rs`, `docs/phat-trien/hop-dong/doc/lich.v1.toml` và schema khi phải chỉnh cho khớp dữ liệu thật, `hop-dong/gia/lich.v1.json`, `hop-dong/kiem_hop_dong.py`, `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` §6, lịch «Lịch bến» trong `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` (phiếu cho phép), bộ thử.

## Hợp đồng

- [P-M97](P-M97-bo-lich-dang-dung.md), [P-M99](P-M99-codec-goi-lich.md), [P-E39](P-E39-lenh-tauri-lich.md) cùng sửa `m05_cal/`: ai gộp sau lấy `main`.
- Khuôn [P-M59](P-M59-hop-dong-doc-moc-v1.md): bên thật và bản giả cùng đạt một bộ ca.
- `scene_times` dùng đúng luật suy cuối của [P-M89](P-M89-gio-cua-canh.md), không viết lần hai. Cảnh có giờ mà `line_id` trống trong kho thì trả ID dòng chính. Cảnh chưa có giờ: `line_id` trống, `calendar_link_hidden = false`. Truyện chưa có dòng chính: `line_id` trống, `lines` rỗng; bên đọc hiểu trống là dòng chính.
- **Viết lại câu suy cuối ở `lich.v1.toml`** và ở Hợp đồng giao tiếp v0 §6 theo P-M89: cuối trống lấy đầu của cảnh liền sau theo thứ tự kể, chỉ khi cảnh đó đã gắn đầu, cùng dòng, không sớm hơn và cách không quá `gap_threshold_min`; không thì `null`. Hai chỗ nay thiếu ca hồi tưởng và ca quá ngưỡng.
- `SceneTime` thêm trường tùy chọn `calendar_link_hidden`, vẫn là v1: bên đọc phân biệt lịch đã bỏ với cảnh chưa từng theo lịch nào. Lõi luôn trả trường này, schema để tùy chọn; không suy từ `calendar_id`, vì cả hai trường hợp đều trống.
- Giờ sự kiện và mốc gốc chỉ có phút ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md)). Lịch ở Lưu trữ: `format` trả `notfound.archived`.
- **Dựng nhãn** (lõi chưa có hàm nào: `from_world_min` chỉ trả số theo bậc). Hàm thuần nhận `Calendar` và phút, theo bản thử A16 (`X.render`, `goiName`):
  - `format` trả mẫu `day`, thiếu thì `ngan`. Cần mẫu khác thì phiếu sau thêm trường tùy chọn, vẫn là v1.
  - Số của bậc ngoài chuỗi chính (`tuan`, `mua`) và số đếm từ đầu lịch lấy từ hàm đếm theo bậc trong `conversion.rs` (nới phạm vi nhìn trong mô-đun): `from_world_min` không trả các số này. `parts` gồm mọi bậc mà `from_world_min` trả, đúng tên bậc.
  - `{bậc.g}` nhóm nghìn bằng dấu chấm, số âm dùng dấu «−»; `{bậc:N}` nhận mọi độ rộng một chữ số (`{nam:4}`); thẻ lạ giữ nguyên.
  - Thẻ `{bậc}` là số trong bậc cha; `{bậc:2}` thêm số không cho đủ độ rộng; `{bậc.g}` là số đếm từ đầu lịch; `{tên gọi}` lấy từ `cal_namings`, kiểu ghép thì nối hai danh sách (can chi).
  - Tháng nhuận: **chỉ ở năm có nhiều tháng hơn số tên trong danh sách**, tháng ngay sau tháng nhuận gốc lấy tên gốc thêm « nhuận», các tháng sau đó lùi một. Năm khác lấy tên theo thứ tự.
  - Dọn: gộp khoảng trắng, bỏ « · » thừa ở hai đầu.
- **Dòng chính cho Truyện chỉ bật `tl.world`:** `set_scene_time` tạo dòng chính như `set_event_time`. Dữ liệu nhập từ nơi khác chưa có dòng chính thì `line_id` trống.
- **Kho mẫu:** «Lịch bến» nay sai khuôn, `load_calendar` trả `internal.bug`; sửa thành khuôn lõi đọc được mà `format(4320)` vẫn ra «4/1»: đổi `template_code` (giữ `greg` thì chiều đổi ngược ra 0,05 phút), hai bậc `ngay`, `thang` đều 30 ngày, `ngay` có cha là `thang`.
- **Thêm `events_get`** `{ context_id, event_ids (1–500) }`: trả `{ events, missing }`; mỗi sự kiện có hai phút (trống được), `lifecycle`, chỉ lấy chỗ đặt `confirmed` trên dòng chính; ID trùng trả một lần; ID lạ trả ở `missing`. Thêm ít nhất một ca vào `gia/lich.v1.json`, vì bộ kiểm đòi mỗi phương thức một ca. [P-K01](P-K01-du-kien-theo-moc-the-gioi.md) dùng để hỏi giờ theo ID, không quét cả Truyện.
- `events_in_range` khớp khi hai khoảng chạm nhau, tính cả hai đầu, nên trả cả sự kiện bắt đầu trước khoảng hỏi; không trả sự kiện ở Lưu trữ, chưa có giờ hay đang đặt thử (`trial`); sửa bản tham chiếu Python cho khớp. Viết câu đọc riêng, không dùng `list_events` (hàm đó tính cả cặp trái thứ tự, miền 1.000 sự kiện). `told_in` chỉ gồm cảnh đang dùng, sửa bản tham chiếu Python theo lõi. `line_id` lạ: `notfound.object`; cận đầu lớn hơn cận cuối: `input.invalid`.
- `format` cần `tl.cal`: tắt thì `contract.provider_off`, không để lọt `module.off`. Tắt cả hai công tắc: mọi phương thức `contract.provider_off`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 500 cảnh mỗi lượt, 10.000 sự kiện.
- **Ngoài miền:** nhiều dòng thời gian; sự kiện lặp.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ba cảnh gắn phút, không lịch, không sự kiện, dòng chính bị gỡ trong bộ thử: `line_id` trống, `lines` rỗng, không ghi gì.
- [x] Nhãn Âm dương ở tháng thường, tháng nhuận, tháng ngay sau tháng nhuận; **tháng thứ năm và tháng cuối của một năm thường 12 tháng**; can chi; «Không năm» có tuần, mùa và `{ngay.g}` trên 1.000. Giá trị chuẩn lấy từ bản thử A16, ghi cố định.
- [x] Truyện chỉ bật `tl.world`, gắn phút cho một cảnh: `line_id` có giá trị.
- [x] Tắt cả hai công tắc mà gọi `scene_times`: `contract.provider_off`, dù hàm của M5 vẫn đọc được.
- [x] `scene_times`: cảnh sau là hồi tưởng, cảnh sau quá ngưỡng thì cuối `null`; cảnh theo lịch đã bỏ có `calendar_link_hidden`, cảnh chỉ gắn phút thì không.
- [x] `events_get` với sự kiện có giờ, chỉ có thứ tự, ở Lưu trữ, ID lạ; sự kiện kéo dài chạm khoảng hỏi; chỉ bật `tl.world` mà gọi `format`.
- [x] Ca ở Mục tiêu trên kho thật có Timeline.
- [x] 500 cảnh: số câu SQL không tăng theo số cảnh.
- [x] Bản giả khớp bên thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1168 đã duyệt Đạt.

## Không làm

Nối vào Tìm kiếm.

## Bàn giao

- **Đã đọc:** 20/20. Đọc thêm: phần còn lại của `conversion.rs`, `mod.rs`, `scene_times.rs`, `event_time.rs` (đang sửa hoặc nối vào), `edit.rs` hàm `validate` (miền của bậc), A16 dòng 1500–1640 và 1930–1944 (chạy bản thử lấy nhãn chuẩn), `facts_contract.rs` (khuôn nạp kho mẫu).
- **Đã xong:**
  - `CalendarReader { timeline }` ở `m05_cal/reader.rs` cài đủ năm phương thức, thêm `events_get`. `scene_times` gọi hàm của P-M89, không viết lại luật suy cuối.
  - `m05_cal/label.rs` dựng nhãn; `conversion.rs` thêm `count_at`, `place_in_parent` cho bậc ngoài chuỗi chính.
  - `set_scene_time` tạo dòng chính khi ghi giờ, không tạo khi xóa.
  - `SceneTimeRow`, `SceneTimeView` thêm `line_id` đọc từ kho và cờ `calendar_link_hidden`.
  - «Lịch bến», `lich.v1.toml`, schema, bản giả, bản tham chiếu Python, Hợp đồng giao tiếp §6 đã khớp lõi.
- **Kiểm:** fmt, clippy, các bộ kiểm Python và mọi bộ thử Rust đạt tại máy, trừ ba ca `rebuild_faults` về tệp chỉ đọc đỏ khi chạy bằng `root`; chạy cùng tệp thử bằng tài khoản thường thì xanh. Ca đỏ thật trên mã cũ: Truyện chỉ bật `tl.world` không có dòng chính; kho mẫu cũ làm `format` trả `internal.bug`. Phần còn lại là mã mới, chứng minh bằng đột biến: bỏ điều kiện năm nhuận, so khoảng chỉ bằng giờ đầu, suy cờ ẩn từ `calendar_id`, để lọt `module.off`, bỏ kiểm Lưu trữ; mỗi lỗi bị đúng ca của nó bắt.
- **Ngoài phạm vi ghi ở phiếu:** `contracts/mod.rs` đổi `MAX_SAFE_INTEGER` sang `pub(crate)` để không chép lại hằng.
- **Còn mở:** #1124 cùng sửa `m05_cal/mod.rs`, `scene_times.rs`; #1122 cùng sửa `contracts/fixture.rs`, `kiem_hop_dong.py`: bên gộp sau lấy `main`. Phiếu dùng tiếp: P-K01, P-T07.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp, không chặn):

1. `cal_namings.offset1`, `offset2` có trong DDL và A16 nhưng `load_calendar` không đọc; lịch tạo từ mẫu luôn là 0. Đề xuất: [P-M99](P-M99-codec-goi-lich.md) đọc và ghi khi nhận lịch từ gói.
2. A16 có thẻ `{bậc.ten}`, phiếu không nêu và không mẫu nào dùng. Hiện coi là thẻ lạ, giữ nguyên chữ.
3. Luật suy cuối của P-M89 không so dòng của hai cảnh. Chỉ khác kết quả khi có nhiều dòng thời gian, là ca ngoài miền.

**Đóng phiếu (TL, 29/12):** PR #1168 đã gộp vào `main` qua PR ghép #1185. TL trả lời: `offset1`, `offset2` do [P-M99](P-M99-codec-goi-lich.md) đọc và ghi; `{bậc.ten}` giữ nguyên chữ; câu 3 đúng, là ca ngoài miền.
