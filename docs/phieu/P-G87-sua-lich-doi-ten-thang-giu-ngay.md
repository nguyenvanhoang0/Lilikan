# P-G87 · Sửa lịch: tên từng tháng, thêm bớt tháng trong một lượt, và giữ được ngày đã ghi của cảnh (lõi và lệnh)

- **Tạo lúc** 2027-01-01 10:40 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, giờ của cảnh, sự kiện, hai mốc gốc.
- **Bản sửa của** Không có. Tách 1/1 từ [P-F31](P-F31-doi-ten-thang-them-bot-thang.md) theo mô phỏng [#1802](https://github.com/nguyenvanhoang0/Lilikan/pull/1802). MD-68, MD-69; chủ dự án chốt 31/12, câu 30. TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N5), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G84](P-G84-su-kien-chi-biet-nam.md) ([P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md) đã gộp #1677); **Mở khóa** [P-F31](P-F31-doi-ten-thang-them-bot-thang.md)

## Mục lục đọc

**8 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G87`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 1–219 | 1–219 | 880 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 20–95 | 20–95 | 236 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 155–165 | 155–165 | 28 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 310–340 | 310–340 | 70 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 200–220 | 200–220 | 110 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 265–370 | 265–370 | 450 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/commands/calendars.rs` | dòng 175–265 | 175–265 | 312 |
| 8 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 200–210 | 200–210 | 371 |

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
| 13 | Lịch kiểu Gregory có ít nhất một tên tháng tự đặt | — | mọi dạng nhãn có tháng dùng tên, «ngày 11 Trăng Lúa năm 3»; quyết định lúc đọc |
| 14 | Gửi lại cùng `op_id`; sao lưu, nhập gói; kho chỉ đọc | — | một kết quả; đủ tên; `vault.read_only` |
| 15 | 3.000 cảnh có giờ | — | ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử; `src-tauri/src/calendar.rs`, `main.rs`, bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh mới, trường mới của `cal_update`, phiếu cho phép); `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện nếu cần); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `cal_update` nhận một **danh sách** thay đổi và lựa chọn giữ ngày; vắng thì như nay. Thêm một loại thay đổi: danh sách tên của một cách gọi. Lệnh mới: xem trước (trả kèm dấu để so ở ca 10), và Hoàn tác.
- **Mục nào phải dời:** chỉ mục được **nhập theo lịch**. Cảnh đã nhớ cách nhập; sự kiện và hai mốc gốc thì [P-G84](P-G84-su-kien-chi-biet-nam.md) ca 15 ghi thêm. Không rõ cách nhập thì coi là theo phút, giữ nguyên.
- Dời xong thì xét lại các việc thiếu giờ **một** lần cho cả lượt.
- Hoàn tác phải nhớ giờ cũ của mọi mục đã dời. Đề xuất một sự kiện `core_events` mang `op_id`; cách nhớ và cỡ dữ liệu ở 3.000 cảnh nêu ở kế hoạch.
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
