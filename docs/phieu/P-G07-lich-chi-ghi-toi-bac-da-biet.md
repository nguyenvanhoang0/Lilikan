# P-G07 · Lịch: chỉ ghi tới bậc tác giả đã biết, nhãn đúng năm và đúng tên bậc (lõi)

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, giờ của cảnh, trục thế giới.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 2:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0214-lich.md), MD-66 (đỏ), MD-67, MD-68 phần 1, MD-69 phần nhãn.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E40](P-E40-noi-man-lich.md)

## Mục lục đọc

**7 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G07`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 273–325 | 273–325 | 173 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 1–125 | 1–125 | 564 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/marks.rs` | dòng 1–100 | 1–100 | 458 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 1–160 | 1–160 | 728 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/reader.rs` | dòng 1–120 | 1–120 | 434 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/templates.json` | dòng 320–335 | 320–335 | 37 |
| 7 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 95–115 | 95–115 | 582 |

## Mục tiêu

Cảnh 4 lúc 4:40 ngày 278. Tác giả gắn cho cảnh 5 cùng ngày, chưa quyết giờ: cảnh 5 vẫn đứng sau cảnh 4, nhãn ghi «ngày 278», không cảnh nào đỏ. Ghi «năm 812» cho một mốc thì đọc lại là «năm 812». Nay app coi là 0:00, xếp cảnh 5 lên trước và báo cảnh 4 sai.

## Bất biến

1. **Bậc chưa nhập là chưa biết, không phải số đầu tiên.** Mốc trong kho giữ đúng các bậc đã nhập như nay; phút thế giới chỉ là điểm đại diện để đặt lên trục.
2. So hai mốc ở **bậc chung nhỏ nhất** cả hai cùng có. Bằng nhau ở bậc đó thì không bên nào sớm hơn: giữ thứ tự kể, không tạo việc «trái nhau».
3. Mốc đủ bậc cho kết quả như nay, từng phút.
4. Không dữ liệu nào đã ghi bị đổi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu | như Mục tiêu |
| 2 | Cảnh 5 cùng ngày, không giờ; cảnh 6 cùng ngày, 3:00; cảnh 4 lúc 4:40 | 4 với 5, 5 với 6 không trái nhau; 4 với 6 vẫn trái nhau như nay |
| 3 | Đầu chỉ có ngày, giờ cuối suy ra; thời lượng; ngưỡng nhảy | không suy ra giờ giả; cuối ghi tới cùng bậc hoặc để «chưa rõ» |
| 4 | Ghi bằng «Thời gian thế giới» chỉ có ngày | nhớ là không nhập giờ; nhãn «ngày 278» |
| 5 | Âm dương: 15 tháng Tám năm 1, năm 61, năm 121 | «ngày 15 tháng Tám năm 61 (Giáp Tý)»; can chi của ngày chỉ ở dạng đầy đủ |
| 6 | Đổi tên bậc «tháng» thành «trăng», «năm» thành «mùa lúa» | nhãn dùng tên mới ở mọi nơi |
| 7 | Âm dương đổi thành 13 tháng một năm (số nguyên) | không có «tháng nhuận»; tháng 13 đọc «tháng 13» |
| 8 | Năm có nhuận thật (12 rồi 13 tháng theo luật) | như nay |
| 9 | Năm âm | «năm 300 trước mốc» |
| 10 | Lịch đã tạo trong kho và trong gói cũ, mang mẫu nhãn cũ | đọc ra nhãn mới, không ghi lại kho |
| 11 | 10.000 cảnh lẫn lộn mức chính xác | thứ tự ổn định, không phụ thuộc thứ tự đọc; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` và bộ thử, gồm phần gói; JSON Schema và mẫu của `cal.v1` nếu nhãn đổi (phiếu cho phép); đặc tả 30/11 §2 (một câu). Không lệnh mới. Cần cột hay cờ mới để nhớ «không nhập giờ» ở mốc phút thì được thêm **một** migration, nêu ở kế hoạch.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** phép so ở bậc chung không bắc cầu (ca 2), nên nêu rõ dùng ở đâu: xét trái nhau giữa hai cảnh kề, còn xếp trên trục thì theo điểm đại diện rồi thứ tự kể.
- Kết quả đọc giờ của cảnh trả thêm bậc nhỏ nhất đã nhập, để màn vẽ «cả ngày» thay cho một chấm lúc 0 giờ.
- Tên bậc trong nhãn lấy từ tên hiện hành của bậc, không lấy chữ cứng của mẫu.
- [P-E39](P-E39-lenh-tauri-lich.md) (#1297) đang thêm lệnh trên các hàm này: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; bốn mẫu lịch.
- **Ngoài miền:** «khoảng», «ước lượng», chữ tự do; «trước, sau cảnh khác» (chờ chủ dự án); sửa danh sách tên tháng, mùa ([P-F31](P-F31-doi-ten-thang-them-bot-thang.md)).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 5, 6, 7 đỏ trước khi sửa.
- [ ] Bộ thử của P-M46, P-M89, P-M90, P-M97, P-M99 đạt; chỉ đổi kỳ vọng ở ca coi bậc trống là 0 và ở chữ của nhãn, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E40](P-E40-noi-man-lich.md)).

## Bàn giao

Điền trước khi mở PR.
