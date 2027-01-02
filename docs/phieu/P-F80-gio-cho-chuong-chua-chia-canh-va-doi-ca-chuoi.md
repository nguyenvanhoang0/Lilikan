# P-F80 · Giờ cho Chương chưa chia cảnh; đổi giờ một cảnh thì dời được các cảnh sau

- **Tạo lúc** 2026-12-31 04:05 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, Timeline.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0310-lich.md), MD-225, MD-226. TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md). TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md). TL sửa 1/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1330.md).

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E40](P-E40-noi-man-lich.md) ([P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) đã gộp #1425); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F80`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 90–200 | 90–200 | 541 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/commands/scene_times.rs` | dòng 129–331 | 129–331 | 764 |
| 3 | `app/src/lib/features/world-time/TimeDialog.svelte` | dòng 1–206 | 1–206 | 550 |
| 4 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 30–110 | 30–110 | 1.936 |

## Mục tiêu

Truyện đăng kỳ, mỗi Chương một mạch, không chia cảnh. Ở Timeline, ⋯ của Chương 7 có «Gắn thời gian…»: ghi «năm 812, tháng Tám», Chương 7 lên trục. Sửa chuyến đò ở Chương 3 muộn hai ngày, chọn «Dời cả 12 cảnh sau thêm 2 ngày»: cả chuỗi đi theo, Ctrl+Z hay «Hoàn tác» trả về đủ. Nay Chương chưa chia cảnh không có chỗ ghi giờ, và dời một cảnh thì phải mở từng cảnh sau để cộng tay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | «Gắn thời gian…» ở Chương chưa chia cảnh, bằng chuột và chỉ bằng bàn phím | lưu thì có một cảnh ôm cả Chương, mang tên Chương, kèm giờ vừa ghi; Hoàn tác **một** lần thì không còn cảnh lẫn giờ |
| 2 | Hủy hộp; ghi lỗi | không có cảnh nào được tạo |
| 3 | Chương trống; Chương đã có cảnh | mục đó mờ kèm lý do; Chương đã có cảnh thì không có mục này, giờ ghi ở cảnh. Cảnh kéo sang từ Chương trước cũng là đã có cảnh ([P-K46](P-K46-canh-keo-sang-chuong-sau.md)) |
| 4 | Viết thêm vào cuối Chương sau khi gắn | theo luật neo cảnh sẵn có |
| 5 | Đổi giờ đầu của cảnh mà các cảnh kể sau đã có giờ | hộp có ô **không chọn sẵn** «Dời cả 12 cảnh sau thêm 2 ngày»; số cảnh, khoảng dời đúng theo giờ vừa gõ |
| 6 | Trong các cảnh sau có cảnh sớm hơn cảnh đang sửa (hồi tưởng), cảnh chưa có giờ, cảnh ghi theo lịch khác | để nguyên hai loại đầu; loại thứ ba dời đúng khoảng thật |
| 5b | Sự kiện «Vỡ đê» ghi cùng ngày với một cảnh trong chuỗi | không dời; hộp nêu trước khi lưu: «2 sự kiện trong khoảng này không dời.» |
| 6b | Chuyến đò từ ngày 10 thành ngày 12, cảnh kế ở ngày 11 | cảnh kế thành ngày 13: «sớm hơn» so với giờ đầu **cũ** của cảnh đang sửa, không so với giờ mới |
| 6c | Cảnh sau có giờ cuối đã ghi | dời cả đầu lẫn cuối |
| 6d | Chỉ đổi giờ đầu của cảnh đang sửa, cảnh đó có giờ cuối | hộp dời luôn giờ cuối cùng khoảng, hiện ra trước khi lưu |
| 6e | Cảnh đang sửa chưa từng có giờ | không có ô dời |
| 7 | Cảnh sau chỉ ghi tới ngày hay tới tháng, khoảng dời lẻ giờ | giữ đúng độ rõ của mốc: dời theo số trọn bậc, dưới một bậc thì để nguyên và nêu số cảnh không dời |
| 7b | Trong chuỗi có cảnh ghi theo lịch đang tắt, hoặc lịch đã bỏ | để nguyên, nêu trước khi lưu: «Dời 9 cảnh, 3 cảnh ghi theo lịch đang tắt để nguyên» |
| 8 | Hoàn tác khi một cảnh trong chuỗi đã sửa tiếp | `conflict.stale`, không đổi cảnh nào |
| 9 | Gửi lại cùng `op_id`; kho chỉ đọc; `tl.world` và `tl.cal` đều tắt | một kết quả; từ chối theo luật sẵn có; không có mục nào |
| 10 | 3.000 cảnh sau | một giao dịch, dưới 1 giây ở bản phát hành; Hoàn tác cũng vậy |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/`, một ca dùng ghép ở `src-tauri/src/` (tạo cảnh của Timeline rồi ghi giờ trong cùng giao dịch, Lịch không ghi bảng của Timeline) và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/features/` (`world-time/`, `timeline/`, `scene-forms/`), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- `cal_chapter_time_set` { `op_id`, `context_id`, `chapter_id`, `revision_id`, giờ như lệnh đặt giờ cảnh } tạo cảnh ôm cả Chương rồi ghi giờ, trả cảnh vừa tạo; `cal_chapter_time_undo` { `op_id`, `target_op_id` }.
- Lệnh đặt giờ của cảnh nhận thêm `shift_following`, mặc định sai, trả **danh sách** cảnh đã dời kèm hàng trước và sau. Hoàn tác bằng lệnh mới `cal_scene_times_restore`: nhận cả danh sách, khôi phục trong một giao dịch, một cảnh khác hàng «sau» thì từ chối cả lượt; theo khuôn P-E39, không cần bảng mới. Số cảnh sẽ dời đọc trước bằng lệnh xem trước sẵn có, thêm trường `following`.
- «Cảnh sau» là theo thứ tự kể, trong cùng Truyện.
- Mốc tương đối thật (giờ tự đi theo cảnh khác) chờ chủ dự án.
- Dời cả chuỗi: đọc mạch kể **một lần**, ghi hết các cảnh rồi xét việc thiếu giờ một lần, cả ở `cal_scene_times_restore`. Hàm ghi giờ hiện nay làm hai việc đó sau mỗi cảnh.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 3.000 cảnh.
- **Ngoài miền:** gắn giờ cho nhiều Chương một lượt; dời ngược các cảnh trước.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Lõi và lệnh
- [ ] Màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5 qua lệnh thật.
- [ ] Bộ thử của P-M89, P-E39, P-G39 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi cách tính giờ cuối ([P-G39](P-G39-thieu-gio-chi-tinh-tu-luc-bat.md)).

## Bàn giao

Điền trước khi mở PR.
