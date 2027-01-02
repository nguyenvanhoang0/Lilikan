# P-T24 · Thiết kế màn Sự kiện của thế giới truyện trên canvas

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** canvas; `docs/thiet-ke/`; phiếu làm màn Sự kiện (viết sau phiếu này).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 07:07: thiết kế trước, làm màn sau. Lõi đã có ở [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md), lệnh ở [P-E63](P-E63-lenh-tauri-su-kien-va-moc-goc.md), A25 mới có Bộ lịch và Sự kiện lặp. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 4. TL sửa 30/12 theo [đối chiếu mục đích 1:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0115-timeline.md), MD-64. TL sửa 30/12 theo [đối chiếu mục đích 2:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0214-lich.md), MD-66, MD-72. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 10. TL sửa 31/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0330.md). Chủ dự án chốt 31/12 07:59 (câu 31 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)). TL sửa 1/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0730.md). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md). [đối chiếu mục đích 2/1 6:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0617-lich.md), MD-403 đến MD-405. TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md).

- **Làn** TL · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** TL · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) (đã gộp #1030); **Mở khóa** phiếu làm màn Sự kiện (đợt 4, dự kiến)

## Mục lục đọc

**6 mục · khoảng 4.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T24`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M90-su-kien-va-moc-goc-cua-truyen.md` | dòng 30–110 | 30–110 | 1.767 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 154–202 | 154–202 | 679 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/event_list.rs` | dòng 8–58 | 8–58 | 279 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/origins.rs` | dòng 8–33 | 8–33 | 163 |
| 5 | `docs/quy-trinh/thiet-ke-man.md` | dòng 11–75 | 11–75 | 1.441 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/commands/events.rs` | dòng 1–120 | 1–120 | 449 |

## Mục tiêu

Có bảng thiết kế để tác giả làm được chuyện này: ghi «Cha Hạnh mất tích» là sự kiện xảy ra trước truyện, chưa rõ ngày; đặt nó **trước** «Hạnh rời bến», một sự kiện có ngày sớm hơn mốc «Truyện bắt đầu kể»; gắn cảnh 12.3 là nơi nhắc lại. Danh sách ghi «Trước truyện» cho cả hai.

## Phạm vi sửa

Canvas gốc và bản sao ở `docs/thiet-ke/` (thêm một mục vào A25, không lập bảng mới nếu vừa). Không mã.

## Hợp đồng

- **Nhãn [Vẽ mới]:** màn danh sách Sự kiện và hộp thêm, sửa. **[Luồng]:** đặt giờ dùng lại hộp Gắn thời gian của A25 mục 1; chọn cảnh, sự kiện dùng bộ chọn A12.
- **Lối vào** từ ⋯ của Timeline, tối đa ba thao tác. Nói rõ quan hệ với «Lịch…» và «Sự kiện lặp», để không có hai chỗ cùng tên Sự kiện.
- **Danh sách** đủ những gì lõi trả: có giờ xếp theo giờ; chưa có giờ để riêng; «Trước truyện», «Từ lúc truyện bắt đầu» hoặc «Chưa biết»; các cảnh kể lại; quan hệ trước, sau, đồng thời.
- **Trục thời gian thế giới có làn «Sự kiện»** dưới làn cảnh, cùng thang giờ: chấm hoặc thanh cho mỗi sự kiện có giờ, hai vạch cho «Thế giới bắt đầu», «Truyện bắt đầu kể». Chưa có cảnh mà đã có sự kiện thì trục vẫn hiện. A16 mục 4 nay chỉ vẽ cảnh. `cal_event_list` đã đủ dữ liệu.
- **Cảnh và giờ của sự kiện:** gắn cảnh chưa có giờ vào sự kiện đã có giờ thì hỏi tại chỗ «Cảnh này diễn ra lúc đó?»; hộp Gắn thời gian của cảnh có «Lấy giờ của «Trận chiến»». Đổi giờ sự kiện mà có cảnh kể đang trùng đúng giờ cũ thì nêu số cảnh, kèm ô **không chọn sẵn** để dời theo. Không tự chép, không tự dời.
- **Nhãn «Trước truyện»:** sự kiện có giờ cuối muộn hơn mốc thì ghi «Đang diễn ra khi truyện bắt đầu». Chưa đặt mốc thì một dòng ở đầu danh sách «Truyện bắt đầu lúc nào? Đặt mốc», gợi sẵn giờ của cảnh đầu tiên, không ghi «Chưa biết» ở từng dòng.
- **«Chưa biết»:** lõi chỉ suy ra «Trước truyện» khi sự kiện đứng trước hoặc đồng thời với một sự kiện sớm hơn mốc. Đặt trước một sự kiện nằm trong truyện thì vẫn chưa biết. Vẽ câu giải thích và lối ra: đặt giờ, đặt thứ tự với một sự kiện đã biết, hoặc ghi thêm tháng, ngày khi sự kiện mới chỉ biết năm ([P-G84](P-G84-su-kien-chi-biet-nam.md)).
- **Trái giờ và thứ tự:** hiện cặp nào trái, vì sao (đường nối qua các sự kiện khác), và ba lối ra: sửa giờ, bỏ thứ tự, để sau. Có khi rất nhiều cặp: vẽ cả trường hợp «hơn 200 cặp».
- **Cho phiếu nối màn:** lõi phải trả thêm trạng thái «đang diễn ra» (nay chỉ so giờ **đầu**; không so chắc được, như «năm 812» với mốc ở tháng Ba năm 812, thì là «Chưa biết»), màn không tự so; đổi giờ sự kiện kèm dời cảnh là một giao dịch, một Hoàn tác, nay chưa có lệnh. Hoàn tác giờ của sự kiện phải gửi kèm cách nhập (theo lịch hay theo phút) của [P-G87](P-G87-sua-lich-doi-ten-thang-giu-ngay.md).
- **Đặt thứ tự tạo vòng** bị từ chối: nêu vòng đi qua những sự kiện nào.
- **Mốc chỉ biết tới năm hay tháng**, và năm trước năm 1 của lịch: vẽ cách nhập và cách đọc («năm 812», «năm 300 trước mốc»), không bắt điền đủ ngày.
- **Mốc gốc:** «Thế giới bắt đầu», «Truyện bắt đầu kể» và ô quy ước nhảy thời gian. Đặt ở đâu, giải thích bằng ví dụ nào. Ô quy ước **để trống sẵn**, tác giả tự đặt số và đơn vị nào cũng được («30 phút», «2 ngày»); nghĩa của nhãn ở [P-G53](P-G53-khoang-nhay-thoi-gian.md).
- **Timeline độc lập** (lịch sử thế giới, không gắn Truyện): sự kiện có dùng được ở đó không, và mục ở đó gọi là gì; nay danh sách ghi «1 sự kiện» còn bên trong là «Cảnh dự kiến».
- [P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md) tạm gọi là «mục» ở Timeline độc lập: giữ chữ này, trừ khi sự kiện dùng được ở đó.
- **Lưu trữ** một sự kiện, và chỗ lấy lại sau khi hết Hoàn tác. Hàng ở Lưu trữ chỉ vẽ tên, tóm tắt, giờ nếu có và ngày cất: lệnh không trả quan hệ trước, sau, và nhãn «Trước truyện» ở đó có thể khác.
- **Tình huống:** lần đầu, đang tải, kho chỉ đọc, `tl.world` tắt, Lịch tắt (chỉ có phút), chưa có cảnh nào, 300 sự kiện.
- Cần tài khoản mở được canvas gốc.
- Phiếu nối màn viết sau thiết kế này nhận thêm hai việc từ duyệt #1512: tách `m05_cal/commands/events.rs` (539 dòng), và `told_in` đổi thứ tự khi Hoàn tác lượt gỡ cảnh.

## Miền hỗ trợ

- Trong miền: 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** tác giả tự đánh dấu «trước truyện» cho sự kiện chưa rõ ngày (lõi chưa có chỗ ghi); người tham gia sự kiện, góc nhìn từng lần kể, quan hệ nhân quả (lõi chưa có); sự kiện lặp (A25, đợt 6).

## Tiến độ

- [ ] Khung và luồng
- [ ] Các tình huống
- [ ] Đặc tả màn, bản sao, Bàn giao

## Nghiệm thu

- [ ] Mỗi trường và mỗi mã lỗi của các hàm sự kiện ở P-M90 có chỗ trên thiết kế.
- [ ] Mỗi màn đạt chỉ số đích ở `thiet-ke-man.md` §3; ghi số đo.
- [ ] Đặc tả đủ để AI khác dựng mà không cần mở canvas.
- [ ] **Người kiểm:** chủ dự án duyệt hình.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã giao diện.

## Bàn giao

Điền trước khi mở PR.
