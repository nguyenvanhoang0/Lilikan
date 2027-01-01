# P-G87 · Sửa lịch: tên từng tháng, thêm bớt tháng trong một lượt, và giữ được ngày đã ghi của cảnh (lõi và lệnh)

- **Tạo lúc** 2027-01-01 10:40 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, giờ của cảnh, sự kiện, hai mốc gốc.
- **Bản sửa của** Không có. Tách 1/1 từ [P-F31](P-F31-doi-ten-thang-them-bot-thang.md) theo mô phỏng [#1802](https://github.com/nguyenvanhoang0/Lilikan/pull/1802). MD-68, MD-69; chủ dự án chốt 31/12, câu 30. TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md). TL sửa 1/1 theo mô phỏng [#1830](https://github.com/nguyenvanhoang0/Lilikan/pull/1830). TL sửa 1/1 theo mô phỏng [#1843](https://github.com/nguyenvanhoang0/Lilikan/pull/1843). TL sửa 1/1 theo câu hỏi ở [#1835](https://github.com/nguyenvanhoang0/Lilikan/pull/1835) (P-G84). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md). TL sửa 2/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0230.md).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N5), Hợp đồng · **Mô phỏng** #1843 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md) đã gộp #1677) ([P-G84](P-G84-su-kien-chi-biet-nam.md) đã gộp #1835); **Mở khóa** [P-F31](P-F31-doi-ten-thang-them-bot-thang.md)

## Mục lục đọc

**12 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G87`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 1–219 | 1–219 | 880 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 20–95 | 20–95 | 236 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 155–165 | 155–165 | 28 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 310–340 | 310–340 | 70 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 200–220 | 200–220 | 110 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 265–370 | 265–370 | 450 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/commands/calendars.rs` | dòng 175–265 | 175–265 | 312 |
| 8 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 200–210 | 200–210 | 457 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 17–58 | 17–58 | 125 |
| 10 | `crates/lilikan-core/src/modules/m05_cal/event_time.rs` | dòng 60–174 | 60–174 | 396 |
| 11 | `crates/lilikan-core/src/modules/m05_cal/origins.rs` | dòng 1–121 | 1–121 | 499 |
| 12 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 1–120 | 1–120 | 656 |

## Mục tiêu

Lịch của truyện có 365 ngày, 40 cảnh đã ghi giờ. Đổi năm thành 360 ngày: app nói trước 31 cảnh sẽ đổi ngày, tác giả chọn «Giữ ngày đã ghi» thì cảnh ngày 15 tháng 8 vẫn là ngày 15 tháng 8. Một Hoàn tác trả đủ cả lịch lẫn giờ. Tháng nào cũng đặt tên riêng được.

## Bất biến

1. Sửa lịch và dời giờ nằm trong một giao dịch; Hoàn tác trả đúng từng phút và từng độ dài cũ.
2. Không cảnh nào mất giờ, không cảnh nào dời mà lượt xem trước chưa nói.
3. Chọn «giữ thời điểm» thì mọi phút trong kho giữ nguyên, như nay.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu, cả hai lựa chọn | giữa lượt ghi | như Mục tiêu; hoặc không có gì |
| 2 | Đặt tên từng tháng, thứ, mùa; để trống một tên | — | tên trống đọc bằng số, «tháng 5»; nay nhãn mất chữ |
| 3 | Can chi (`canchi`, `cannam`) | — | `input.invalid`: ngoài miền |
| 4 | Thêm hay bớt tháng kèm đổi độ dài năm | — | một lượt nhận nhiều thay đổi, một Hoàn tác |
| 5 | Bớt tháng cuối đang có tên rồi thêm lại | — | tên còn |
| 6 | Xem trước | — | số cảnh, số sự kiện đổi ngày; những mục không có ngày đó ở lịch mới, kể tối đa năm tên theo mạch kể **kèm ngày mới** («31 tháng 12 → 30 tháng 12»), và số còn lại; Timeline tắt thì theo giờ |
| 7 | «Giữ ngày đã ghi» mà lịch mới không có ngày đó | — | về **ngày cuối cùng còn có** của tháng đó; tháng không còn thì về ngày cuối năm. Giữ thời điểm cũ ở đây làm cảnh 31 tháng 12 nhảy qua mấy năm so với cảnh 30 tháng 12 |
| 8 | Cảnh ghi bằng Thời gian thế giới; cảnh, sự kiện chỉ ghi tới năm; hai mốc gốc | — | không đổi; tính lại cả độ dài; như cảnh |
| 9 | Cảnh ở Lưu trữ | — | tính như cảnh đang dùng, để lấy lại thì đúng ngày |
| 10 | Kho đổi sau khi xem trước | — | `conflict.stale`, không ghi |
| 11 | Hoàn tác khi một cảnh đã đổi giờ sau đó, hay lịch đã sửa tiếp | — | `conflict.state`, không ghi |
| 12 | «Dựng lại từ mẫu» (`cal_rebuild`) | — | giữ thời điểm như nay, không có lựa chọn; xem trước nêu được số mục đổi ngày |
| 12b | Đổi neo kèm «giữ ngày đã ghi» | — | `input.invalid`, khớp ca 3 của [P-F96](P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md) |
| 12c | Số tên thứ khác số ngày của tuần; lịch có tháng nhuận mà đặt quá 12 tên | — | nhận và trả cờ để hộp nhắc; `input.invalid`, vì năm nhuận sẽ mất chữ «nhuận» |
| 12d | Cảnh và sự kiện «Vỡ đê» cùng ghi ngày 15 tháng 8 | — | sau khi sửa lịch, chọn giữ ngày, vẫn cùng ngày |
| 13 | Lịch kiểu Gregory có ít nhất một tên tháng tự đặt | — | mọi dạng nhãn có tháng dùng tên: «Thứ Năm, ngày 11 Trăng Lúa năm 3», dạng ngắn «11 Trăng Lúa năm 3»; quyết định lúc đọc |
| 14 | Gửi lại cùng `op_id`; sao lưu, nhập gói; kho chỉ đọc | — | một kết quả; đủ tên; `vault.read_only` |
| 15 | 3.000 cảnh có giờ | — | ghi số đo |
| 16 | Đổi giờ một sự kiện nhập theo lịch, Hoàn tác, rồi sửa lịch | — | sự kiện vẫn được dời theo lịch mới; thử qua lệnh, vì màn Sự kiện chưa có phiếu |
| 17 | Lịch cũ ở Lưu trữ, Truyện có lịch mới; hay nhập gói đem về lịch thứ hai; sửa lịch mới, giữ ngày | — | chỉ mục nhập theo **đúng lịch đó** được dời. Nay cảnh nhớ mã lịch, còn sự kiện và hai mốc gốc chỉ nhớ «theo lịch» nên dời cả mục của lịch cũ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử; `src-tauri/src/calendar.rs`, `main.rs`, bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh mới, trường mới của `cal_update`, trường cách nhập của `cal_event_list`, `cal_event_time_set` và hai lệnh mốc gốc; phiếu cho phép); `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện nếu cần); `app/src/lib/bridge/` (chỉ tệp sinh; cầu mẫu cho Lịch là việc của [P-F31](P-F31-doi-ten-thang-them-bot-thang.md)); tệp sinh; **một** migration ở `docs/phat-trien/sqlite/workspace/m05_cal/`. Không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `cal_update` nhận thêm `changes` (**danh sách** thay đổi) và `keep_dates`; trường `change` cũ vẫn nhận, gửi cả hai hay không gửi gì thì `input.invalid`, vắng `keep_dates` thì như nay. Thêm một loại thay đổi: danh sách tên của một cách gọi. Kết quả thêm `weekday_count_mismatch` cho ca 12c.
- **Hai lệnh mới:** `cal_update_preview` (nhận `changes`, hoặc mã mẫu khi dựng lại từ mẫu; trả số mục, tên, dấu để so ở ca 10) và `cal_update_undo` (nhận `op_id` của chính lượt hoàn tác, `update_op_id` của lượt sửa, `calendar_id`). Cả hai và `cal_update` cần `TimelineReadProvider`: `src-tauri/src/calendar.rs` nay chưa truyền.
- **Ca 13:** dạng đầy đủ «{thu}, {ngay.ten} {ngay} {thangten} {nam.ten} {nam}», dạng ngắn «{ngay} {thangten}[ {nam.ten} {nam}]». «Tự đặt» là có ít nhất một tên khác danh sách của mẫu `greg`.
- **Mục nào phải dời:** chỉ mục được **nhập theo lịch**. Cảnh đã nhớ cách nhập; sự kiện và hai mốc gốc thì [P-G84](P-G84-su-kien-chi-biet-nam.md) ca 15 ghi thêm. Không rõ cách nhập thì coi là theo phút, giữ nguyên. Cách nhập (theo lịch hay theo phút) thêm vào `cal_event_list`, `cal_event_time_set` và hai lệnh mốc gốc: không có thì màn Hoàn tác một mốc nhập theo lịch sẽ ghi nó thành theo phút, và lần sửa lịch sau mốc đó không được dời.
- **Mã lịch cạnh cách nhập** ở sự kiện và hai mốc gốc (ba cột, trống được). Mục cũ chưa có mã: Truyện chỉ có một lịch thì nhận lịch đó, không thì coi là theo phút. Lệnh đặt giờ nhận và trả kèm mã lịch để Hoàn tác không làm mất.
- Dời xong thì xét lại các việc thiếu giờ **một** lần cho cả lượt.
- Hoàn tác phải nhớ giờ cũ của mọi mục đã dời. Dùng một sự kiện `core_events` loại mới `cal.calendar_edited` (khác `cal.calendar_changed`) mang `op_id`; sau khi dọn sự kiện hay dựng kho từ gói thì không hoàn tác được nữa: chấp nhận; cách nhớ và cỡ dữ liệu ở 3.000 cảnh nêu ở kế hoạch.
- Đổi ngày sang phút và ngược lại bằng đúng hàm sẵn có của lịch cũ, lịch mới; không viết phép thứ hai.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; bốn mẫu lịch; tối đa 100 tháng.
- **Ngoài miền:** can chi, luật nhuận tự đặt; giữ ngày khi dựng lại từ mẫu.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 13 đỏ trước khi sửa.
- [ ] Bộ thử của P-M46, P-E39 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hộp và ô nhập ([P-F31](P-F31-doi-ten-thang-them-bot-thang.md)).

## Bàn giao

Điền trước khi mở PR.
