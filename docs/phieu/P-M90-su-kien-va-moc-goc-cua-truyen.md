# P-M90 · Sự kiện của thế giới truyện, thứ tự trước sau và mốc gốc của Truyện

- **Tạo lúc** 2026-12-28 14:31 (UTC+07:00)
- **Ảnh hưởng đến** `lich.v1` thật 8B-5, codec 8B-6, lệnh Lịch 8B-7, mốc theo sự kiện 9-4 (dự kiến); [P-M89](P-M89-gio-cua-canh.md) (ngưỡng nhảy thời gian).
- **Bản sửa của** Không có. Hàng 8B-3 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md). Viết theo lệnh chủ dự án 28/12 14:26.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M46](P-M46-lich-hu-cau-co-ban.md) (lịch, dòng chính) #730, [P-M66](P-M66-timeline-bao-canh-doi-cho.md) đã gộp); **Mở khóa** 8B-5, 8B-6 (Kế hoạch đợt 4)

## Mục lục đọc

**12 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M90`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md` | dòng 103–103 | 103–103 | 26 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 943–946 | 943–946 | 212 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 934–936 | 934–936 | 77 |
| 4 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 6–13 | 6–13 | 55 |
| 5 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 122–215 | 122–215 | 514 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 99–164 | 99–164 | 199 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/conversion.rs` | dòng 208–284 | 208–284 | 283 |
| 8 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 36–48 | 36–48 | 67 |
| 9 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 104–137 | 104–137 | 182 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 112–212 | 112–212 | 374 |
| 11 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 99–104 | 99–104 | 96 |
| 12 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 204–208 | 204–208 | 108 |

## Mục tiêu

Tác giả «Mùa gió chướng» ghi ba sự kiện: «Vỡ đê» (năm 1, trước truyện), «Cha rời bến» (chỉ biết xảy ra sau Vỡ đê) và «Lũ về» (năm 12, tháng 9). «Cha rời bến» được kể ở hai cảnh, Chương 4 và Chương 12, nhưng vẫn là một sự kiện. Đặt mốc «truyện bắt đầu» ở năm 12, tháng 1: danh sách ghi Vỡ đê xảy ra trước truyện, Lũ về trong truyện, còn Cha rời bến thì chưa biết. Đặt thêm «Lũ về trước Vỡ đê»: ghi được nhưng báo trái với giờ. Đặt tiếp «Cha rời bến trước Lũ về»: bị từ chối, vì ba sự kiện thành một vòng.

## Bất biến

1. **Một sự kiện, nhiều lần kể.** Kể ở mấy cảnh cũng chỉ một hàng `cal_events`. Gắn cảnh không đổi giờ của cảnh, đổi giờ sự kiện không đổi giờ cảnh.
2. **Phút thế giới là gốc.** Giờ của sự kiện, mốc gốc nhập theo lịch thì quy đổi một lần rồi lưu phút. Sửa lịch không làm chúng dời. `cal_story_origins` không có cột phút nên **luôn** lưu dạng `["w", <phút>]`.
3. **Chưa biết giờ vẫn ghi được.** Sự kiện không giờ có thể chỉ có quan hệ trước, sau, đồng thời. Không bịa giờ từ thứ tự.
4. **Thứ tự không được tự chọi.** «Trước» và «đồng thời» hợp lại không tạo vòng. Lượt ghi làm khép vòng bị từ chối và nêu các sự kiện trong vòng.
5. **Giờ trái với thứ tự thì vẫn ghi**, chỉ báo khi đọc: tác giả có thể đang sửa dở một bên.
6. **Một giờ đang dùng cho mỗi sự kiện.** Đổi giờ là sửa hàng `confirmed`, không để lại điểm mồ côi ở `cal_world_points`. Mốc đang thử (`trial`) để phiếu khác.
7. **Lưu trữ thay cho xóa.** Sự kiện là đối tượng trong sổ; Lưu trữ thì ẩn khỏi danh sách, giữ giờ, thứ tự và cảnh kể; khôi phục trả đủ. Ràng buộc với sự kiện ở Lưu trữ không tính khi xét vòng.
8. **Tắt `tl.world`:** ghi trả `module.off`, đọc vẫn được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Tạo sự kiện gửi lại cùng `op_id`; cùng `op_id` khác tên | một sự kiện; `conflict.state` |
| 3 | Tên trống, tên 201 ký tự; tóm tắt trống | `input.invalid`; ghi được |
| 4 | Đặt giờ khi Truyện chưa có lịch nào, mốc `w` | ghi được; dòng chính được tạo một lần |
| 5 | Đặt giờ theo lịch rồi sửa lịch | phút không đổi |
| 6 | Đổi giờ ba lần, rồi xóa giờ | một hàng `confirmed`; sau xóa thì không còn hàng, không còn điểm |
| 7 | Có đầu và cuối; cuối trước đầu; có cuối mà không có đầu | ghi được; hai ca sau `input.invalid` |
| 8 | A trước B, B trước C, rồi C trước A | lượt thứ ba `input.invalid`, `cycle`, nêu ba ID |
| 9 | A đồng thời B, rồi A trước B | như ca 8 |
| 10 | «B sau A» rồi «A trước B»; đồng thời theo hai chiều | một hàng mỗi cặp |
| 11 | Đổi quan hệ của một cặp từ trước sang đồng thời | thay hàng cũ, xét vòng theo trạng thái mới |
| 12 | A trước B mà giờ A sau giờ B; A trước X trước B với X không giờ | báo trái thứ tự ở cả hai ca, nêu đường đi |
| 13 | A kéo dài qua đầu của B, có «A trước B» | không báo; «trước» chỉ so đầu |
| 14 | «Đồng thời» với hai khoảng không chạm nhau; chạm nhau | báo; không báo |
| 15 | Kể ở hai cảnh; gắn lại cảnh đã gắn; gỡ một cảnh | hai hàng; không thêm; còn một |
| 16 | Cảnh ở ngữ cảnh khác, cảnh đã xóa; cảnh ở Lưu trữ | `notfound.object`; `notfound.archived` |
| 17 | Lưu trữ sự kiện, khôi phục; trong lúc đó thêm quan hệ làm khôi phục sẽ khép vòng | trả đủ; khôi phục bị từ chối, nêu vòng |
| 18 | Đặt, đổi, xóa hai mốc gốc và ngưỡng; ngưỡng 0, âm, vô hạn | đúng từng cột; `input.invalid` |
| 19 | Danh sách có sự kiện có giờ và không giờ | có giờ xếp theo phút; không giờ thành nhóm riêng, kèm quan hệ trực tiếp |
| 20 | `tl.world` tắt | ghi `module.off`; đọc đủ |
| 21 | 1.000 sự kiện, 2.000 quan hệ | số câu SQL khi đọc danh sách không tăng theo số sự kiện; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (tệp mới, ví dụ `events.rs`, `origins.rs`) và bộ thử. Không migration, không lệnh Tauri, không đổi `contracts/`, không sửa mô-đun khác.

[P-M89](P-M89-gio-cua-canh.md) cũng thêm tệp ở thư mục này: bên gộp sau lấy `main`. Đọc và quy đổi mốc `w`, `at` dùng **một** hàm chung; bên gộp sau dùng hàm đã có.

## Hợp đồng

- **Sự kiện:** `create_event(tx, op_id, context_id, title, summary, now) -> Uuid` (`op_id` là ID), `update_event`, `archive_event`, `restore_event` theo khuôn Arc (`kind` là `cal_event`). Tên tối đa theo `ten_toi_da`.
- **Giờ:** `set_event_time(tx, context_id, event_id, Option<EventTime>, now) -> Result<Option<EventTime>, AppError>`, trả giờ cũ. `EventTime { start: Mark, end: Option<Mark> }`, `Mark` là `w` hoặc `at`; mốc `at` cần thêm `tl.cal`. Ghi `cal_world_points` (`coordinate_kind` là `world_min` hoặc `calendar`, luôn có `world_min`) và một hàng `cal_event_placements` mã `confirmed`, trên dòng `main` của ngữ cảnh. Chưa có dòng `main` thì tạo, dùng chung câu lệnh của `create_calendar`.
- **Thứ tự:** `set_event_order(tx, context_id, left, right, Option<EventOrder>, now)` với `EventOrder` là `Before`, `After`, `Same`; `None` là gỡ. `After` lưu thành `before` đảo chiều; `Same` lưu với ID nhỏ ở bên trái. Mỗi cặp nhiều nhất một hàng. `causes` chưa ghi ở phiếu này.
- **Xét vòng:** gộp các sự kiện đồng thời thành một nhóm, rồi tìm vòng của «trước» giữa các nhóm; trong một nhóm mà có «trước» cũng là vòng. Lỗi `input.invalid`, `fields[]` là `right_event_id`, `reason_key` `cycle`, các ID ở `detail`.
- **Kể lại:** `link_event_scene`, `unlink_event_scene`. Mỗi cặp sự kiện, cảnh một hàng `cal_tellings`; `scene_part_id`, `pov_id` để trống.
- **Mốc gốc:** `set_story_origins(tx, story_id, StoryOrigins { world_start, narrator, gap_threshold_min }, now)`, thay cả hàng; mọi trường trống thì xóa hàng. Ngưỡng là số phút hữu hạn, lớn hơn 0. Có [P-M89](P-M89-gio-cua-canh.md) trên `main` thì gọi `refresh_scene_time_reviews` trong cùng giao dịch khi ngưỡng đổi; chưa có thì P-M89 nối.
- **Đọc:** `list_events(tx, context_id) -> EventList { timed, untimed, conflicts }`. Mỗi sự kiện có `event_id`, `title`, `summary`, hai phút, `told_in`, quan hệ trực tiếp, và `before_story` (`true`, `false`, hoặc trống khi chưa biết). `before_story` là `true` khi giờ đầu sớm hơn mốc `narrator`, **hoặc**, chỉ với sự kiện không có giờ, khi có thứ tự bắc cầu «trước» một sự kiện như vậy. Sự kiện có giờ luôn theo giờ của chính nó. `conflicts` là các cặp có giờ trái với thứ tự bắc cầu, theo ca 12 đến 14.
- **Sự kiện nền:** `cal.time_changed` khi giờ sự kiện hay mốc gốc đổi. Tên, thứ tự, cảnh kể không phát.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-14; ngữ cảnh chính của Truyện; 1.000 sự kiện, 2.000 quan hệ, mỗi sự kiện tới 50 cảnh.
- Ngoài miền: nhánh phụ; nhiều dòng thời gian; mốc đang thử; người tham gia sự kiện; góc nhìn của từng lần kể; quan hệ nhân quả; khoảng cách giữa hai sự kiện không giờ; sự kiện lặp.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch: cách xét vòng, bảng tay ca 8, 9, 12, 17)
- [ ] Ca đỏ theo Bảng ca
- [ ] Sự kiện, giờ, cảnh kể
- [ ] Thứ tự, mốc gốc, danh sách
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Hai mươi mốt ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Phép xét vòng khớp với cách tính vét cạn trên 200 đồ thị ngẫu nhiên nhỏ, hạt giống cố định.
- [ ] Bộ thử của P-M46 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

`lich.v1` thật (8B-5); sao lưu (8B-6, phải gộp trước mọi lệnh ghi); lệnh Tauri và giao diện; xóa vĩnh viễn sự kiện; phép kiểm `cal.event_constraint` ở trình kiểm tra; dữ kiện theo sự kiện (9-4).

## Bàn giao

Điền trước khi mở PR.
