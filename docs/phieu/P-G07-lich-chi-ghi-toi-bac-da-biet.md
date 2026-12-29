# P-G07 · Giờ của cảnh: chỉ biết ngày thì không coi là 0:00 (lõi)

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, giờ của cảnh, trục thế giới.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 2:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0214-lich.md), MD-66 (đỏ), MD-67, MD-68 phần 1, MD-69 phần nhãn. TL sửa và tách 30/12 theo mô phỏng [#1310](https://github.com/nguyenvanhoang0/Lilikan/pull/1310): phần nhãn sang P-G10.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Mô phỏng** #1310 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E39](P-E39-lenh-tauri-lich.md); **Mở khóa** [P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md), [P-E40](P-E40-noi-man-lich.md)

## Mục lục đọc

**8 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G07`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 273–325 | 273–325 | 173 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/marks.rs` | dòng 1–100 | 1–100 | 458 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 1–160 | 1–160 | 728 |
| 4 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 95–115 | 95–115 | 582 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 572–641 | 572–641 | 275 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/reader.rs` | dòng 183–220 | 183–220 | 111 |
| 7 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 98–116 | 98–116 | 136 |
| 8 | `crates/lilikan-core/src/modules/m05_cal/package/load.rs` | dòng 253–276 | 253–276 | 35 |

## Mục tiêu

Cảnh 4 lúc 4:40 ngày 278. Tác giả gắn cho cảnh 5 cùng ngày, chưa quyết giờ: trên trục cảnh 5 đứng sau cảnh 4, không cảnh nào đỏ, và kết quả đọc cho biết cảnh 5 chỉ có tới ngày. Nay app coi là 0:00, xếp cảnh 5 lên trước và báo cảnh 4 sai.

## Bất biến

1. **Bậc chưa nhập là chưa biết, không phải số đầu tiên.** Mốc trong kho giữ đúng các bậc đã nhập như nay. Cạnh mỗi mốc lưu thêm **độ dài của bậc nhỏ nhất đã nhập** (ngày 278 dài 1.440 phút; năm 812 dài trọn năm đó); trống là chính xác tới phút.
2. Mỗi mốc là một khoảng. A sớm hơn B khi A bắt đầu trước B **và** kết thúc không muộn hơn lúc B bắt đầu. Hai khoảng lồng nhau thì không bên nào sớm hơn: giữ thứ tự kể, không mở việc `scene_missing_time`.
3. Mốc đủ tới phút cho kết quả như nay, từng phút. Hàng cũ có cột mới trống: đọc như nay, không ghi lại.
4. So không đọc lịch, nên Truyện chỉ bật `tl.world` vẫn chạy với cảnh ghi theo lịch từ trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Thứ tự kể 4, 5, 6: cảnh 4 lúc 4:40, cảnh 5 cùng ngày không giờ, cảnh 6 cùng ngày 3:00 | 4 với 5, 5 với 6 không trái nhau; trục là 6, 4, 5. Chỉ xét hai cảnh kề nhau như nay |
| 3 | Đầu có giờ, cảnh kế chỉ biết cùng ngày; cảnh kế chỉ biết ngày hôm sau | giờ cuối trống, lý do mới `next_unclear`, không mở việc thiếu giờ; cuối lấy đầu ngày hôm sau, cùng độ chính xác |
| 4 | Ghi bằng «Thời gian thế giới» chỉ có ngày; nhập đúng 0:00 | nhớ là không nhập giờ; là 0:00 thật |
| 5 | Hai cảnh ghi hai cách: một theo lịch, một theo Thời gian thế giới | so được |
| 6 | Truyện chỉ bật `tl.world`, có cảnh ghi theo lịch từ trước | đọc, xét việc như nay, không `module.off` |
| 7 | Ghi chỉ có ngày, rồi đổi một ngày từ 24 thành 20 giờ | phút của các mốc và kết quả so theo đúng luật đổi lịch hiện có |
| 8 | Nhập năm và ngày, thiếu tháng | `input.invalid`; nay lõi tự điền tháng 1 |
| 9 | Sao lưu, phục hồi, nhập gói; gói cũ không có hai trường; Hoàn tác | giữ nguyên; coi là chính xác tới phút; về đúng giá trị cũ |
| 10 | 10.000 cảnh lẫn lộn mức chính xác | thứ tự ổn định, không phụ thuộc thứ tự đọc; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử, gồm phần gói (`package/records.rs`, `package/load.rs`) và hàng Hoàn tác của [P-E39](P-E39-lenh-tauri-lich.md); `contracts/calendar.rs`, `contracts/fixture.rs`, `docs/phat-trien/hop-dong/` (mô tả đọc, JSON Schema, bản giả của `lich.v1`, phiếu cho phép); **một** migration ở `docs/phat-trien/sqlite/workspace/m05_cal/`; tệp sinh. Không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Hai cột mới cho đầu và cuối, dùng chung cho mốc phút và mốc theo lịch; không đổi `moc.schema.json`. Cột phải đi đủ bốn nơi: kho, gói, Hoàn tác, hợp đồng đọc.
- **Xếp trên trục:** đi theo thứ tự kể; mốc chưa đủ bậc đứng ngay tại điểm của cảnh có giờ liền trước nếu điểm đó nằm trong khoảng của nó, không thì ở đầu khoảng. Lõi trả sẵn điểm xếp để màn không tính lại; phép so không bắc cầu nên không đưa thẳng vào `sort`.
- Kết quả đọc giờ của cảnh trả thêm bậc nhỏ nhất đã nhập, để màn vẽ «cả ngày» và [P-E40](P-E40-noi-man-lich.md) ghi đúng nhãn.
- Làm sau [P-E39](P-E39-lenh-tauri-lich.md) (#1297): phiếu đó đang đổi đúng các tệp này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; bốn mẫu lịch.
- **Ngoài miền:** chữ của nhãn ([P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md)); mốc của sự kiện (P-M90 chốt không nhớ cách nhập, chờ chủ dự án); «khoảng», «ước lượng», chữ tự do; «trước, sau cảnh khác» (chờ chủ dự án).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 4, 8 đỏ trước khi sửa.
- [ ] Bộ thử của P-M46, P-M89, P-M90, P-M97, P-M98, P-M99 đạt; chỉ đổi kỳ vọng ở ca coi bậc trống là 0, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E40](P-E40-noi-man-lich.md)).

## Bàn giao

Điền trước khi mở PR.
