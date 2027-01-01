# P-F31 · Lịch: đổi tên từng tháng, mùa, thứ; thêm bớt tháng

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** Bộ lịch.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 2:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0214-lich.md), MD-68 phần 2, MD-69 phần hai nút. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 6, 7. Chủ dự án chốt 31/12 08:03, câu 30 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2230.md). TL sửa 31/12 theo mô phỏng [#1802](https://github.com/nguyenvanhoang0/Lilikan/pull/1802). TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1802 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G87](P-G87-sua-lich-doi-ten-thang-giu-ngay.md), [P-E40](P-E40-noi-man-lich.md) ([P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md) đã gộp #1677); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F31`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A16-Lich-hu-cau.md` | dòng 40–80 | 40–80 | 282 |
| 2 | `docs/phieu/P-E22-man-bo-lich.md` | dòng 25–60 | 25–60 | 969 |
| 3 | `docs/phieu/P-G87-sua-lich-doi-ten-thang-giu-ngay.md` | dòng 30–70 | 30–70 | 781 |

## Mục tiêu

Tác giả dựng thế giới có mười ba trăng, đặt tên «Trăng Gió», «Trăng Lúa»… cho từng trăng. Timeline ghi «ngày 11 Trăng Lúa năm 3». Nay chỉ đổi được chữ «tháng», còn «tháng Tám» thì giữ của mẫu.

## Bất biến

1. Sửa lịch và dời giờ nằm trong một giao dịch; Hoàn tác trả đúng từng phút cũ.
2. Không cảnh nào mất giờ, và không cảnh nào dời mà hộp chưa nói trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Để trống một tên | đọc bằng số, «tháng 5» |
| 3 | Tên mùa, tên thứ | sửa được như tên tháng; mẫu «Không năm» đổi được bốn mùa |
| 4 | «Thêm tháng» ở lịch kiểu Gregory (12 tháng đã đủ 365 ngày) | hỏi «Năm dài thêm» hay «Chia lại ngày cho đủ năm» (13 tháng 28 ngày, dư 1); ghi độ dài năm và bảng tháng trong **một** việc sửa, Hoàn tác một lần |
| 4b | «Bớt tháng» | hỏi «Năm ngắn đi» (chọn sẵn) hay «Chia lại ngày»; tháng bị bớt đang nhận phần dư thì chuyển phần dư sang tháng cuối |
| 4c | Trước khi đồng ý ở hai ca trên | hộp hiện số ngày từng tháng và số cảnh đổi ngày; cảnh theo lựa chọn ở ca 9, chọn sẵn «Giữ thời điểm» |
| 4e | Bớt một tháng khi đã ghi giờ cho 40 cảnh | **một** hộp: phần trên là cách chia ngày, phần dưới là cách giữ cảnh; đổi ô nào thì số cảnh tính lại ngay. Chưa cảnh nào có giờ thì ẩn phần dưới |
| 4d | Lịch kiểu Gregory có tên tháng tự đặt | nhãn đổi sang dạng chữ, «ngày 11 Trăng Lúa năm 3», quyết định lúc đọc, không ghi lại kho |
| 5 | Bớt tháng cuối đang có tên | tên giữ để thêm lại thì có |
| 6 | Hoàn tác từng việc sửa | như bảy việc sẵn có |
| 7 | Tên dài, trùng nhau, có dấu, Telex | nhận; trùng thì nhắc, không chặn |
| 8 | Sao lưu, nhập gói; kho chỉ đọc | giữ nguyên; mờ kèm lý do |
| 9 | Đã ghi giờ cho 40 cảnh, rồi đổi năm từ 365 thành 360 ngày, hay bớt một tháng | hộp nêu số cảnh đổi ngày và hai lựa chọn: «Giữ thời điểm» (chọn sẵn, như nay: cảnh không dời, con số đổi) và «Giữ ngày đã ghi» (con số giữ, cảnh dời trên trục). Một Hoàn tác |
| 9b | «Giữ ngày đã ghi» mà lịch mới không có ngày đó | về ngày cuối cùng còn có của tháng đó; hộp kể tên kèm ngày mới trước khi bấm («Vỡ đê: 31 tháng 12 → 30 tháng 12»), tối đa năm tên rồi «và n cảnh khác» |
| 9c | Cảnh ghi bằng Thời gian thế giới; cảnh chỉ ghi tới năm; sự kiện; hai mốc gốc | không đổi; tính lại cả độ dài của [P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md); như cảnh; như cảnh |

## Phạm vi sửa

`app/src/lib/features/calendar/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: phần lõi và lệnh tách sang [P-G87](P-G87-sua-lich-doi-ten-thang-giu-ngay.md) 1/1, theo mô phỏng #1802.

## Hợp đồng

- Mỗi tên một ô, Enter sang ô kế, dán nhiều dòng thì điền lần lượt.
- Ca 9 áp cho mọi việc sửa làm đổi con số. Riêng «Dựng lại từ mẫu» chỉ nêu số mục đổi ngày, không có lựa chọn giữ ngày.
- Số cảnh, tên kể ra ở ca 4c, 4e, 9, 9b lấy từ lượt xem trước của P-G87, không tính ở màn. Ít nhất một ca so cầu mẫu với lõi thật.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Tối đa 100 tháng.
- **Ngoài miền:** can chi tự đặt; tháng nhuận tự đặt luật.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] **Người kiểm:** dựng lịch mười ba trăng trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nhiều lịch theo khu vực (đợt 6).

## Bàn giao

Điền trước khi mở PR.
