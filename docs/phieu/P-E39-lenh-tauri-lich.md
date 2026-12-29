# P-E39 · Lệnh Tauri của Lịch, giờ của cảnh và sự kiện

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Lịch, Timeline, Cần xử lý.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Điểm nối chuyển sang [P-A84](P-A84-diem-noi-chung-cua-lenh.md) 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 7. Chặn lịch thứ hai theo mô phỏng [#1091](https://github.com/nguyenvanhoang0/Lilikan/pull/1091), câu 2. Hai lịch sau khi nhập gói theo mô phỏng [#1108](https://github.com/nguyenvanhoang0/Lilikan/pull/1108). TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 8.

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A84](P-A84-diem-noi-chung-cua-lenh.md), [P-M99](P-M99-codec-goi-lich.md), [P-M97](P-M97-bo-lich-dang-dung.md) ([P-M46](P-M46-lich-hu-cau-co-ban.md) đã gộp); **Mở khóa** [P-E40](P-E40-noi-man-lich.md)

## Mục lục đọc

**4 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E39`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/timeline.rs` | dòng 1–118 | 1–118 | 272 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 18–110 | 18–110 | 275 |
| 3 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 86–101 | 86–101 | 537 |
| 4 | `docs/phieu/P-M90-su-kien-va-moc-goc-cua-truyen.md` | dòng 30–75 | 30–75 | 1.043 |

## Mục tiêu

Cửa sổ thật tạo lịch từ mẫu, đổi một ngày thành 20 giờ, gắn giờ cho một cảnh theo lịch đó, đọc lại trục thời gian, tạo một sự kiện.

## Phạm vi sửa

`src-tauri/src/calendar.rs` (mới), `main.rs`; tệp điểm nối chung của P-A84; bộ thử adapter; `crates/lilikan-core/src/modules/m05_cal/` thêm kiểu Req, Res, hàm đặt lại bản chụp lịch, `op_id` cho `create_calendar`, và phần đọc, giá trị cũ của sự kiện, mốc gốc nêu ở Hợp đồng (không đổi luật nào); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Nhập gói có thể để lại hai lịch đang dùng ở một Truyện: `cal_list` trả đủ cả hai. `cal_create` từ chối `conflict.state` kèm ID khi Truyện đang có lịch (mỗi Truyện một lịch đang dùng, P-M97). `create_calendar` nay tự sinh ID: cho nhận `op_id` làm ID lịch, gửi lại thì trả lịch cũ, khác nội dung `conflict.state`. **Nhận ra `op_id` cũ trước,** rồi mới xét Truyện đang có lịch.
- Lịch: `cal_list`, `cal_get`, `cal_template_list`, `cal_create`, `cal_update`, `cal_rebuild`, `cal_removal_preview`, `cal_remove`, `cal_restore`, `cal_convert`.
- Giờ của cảnh: `cal_scene_time_list`, `cal_scene_time_set`, `cal_scene_time_clear`, `cal_scene_time_preview` (theo `preview_scene_end` của P-M89, để màn nói trước giờ cuối).
- Sự kiện, theo hàm của [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md): `cal_event_list`, `cal_event_create`, `cal_event_update`, `cal_event_archive`, `cal_event_restore`, `cal_event_time_set`, `cal_event_order_set`, `cal_event_scene_link`, `cal_event_scene_unlink`. Mốc gốc: `cal_origin_get`, `cal_origin_set`. Lõi còn thiếu, phiếu này thêm:
  - hàm đọc mốc gốc và ngưỡng (nay chỉ có hàm ghi);
  - `set_story_origins`, `update_event`, `set_event_order`, `set_event_time` trả giá trị cũ, để màn Hoàn tác được;
  - `cal_event_list { archived }` liệt kê được sự kiện ở Lưu trữ, vì hết Hoàn tác thì chưa có chỗ nào khác để lấy lại;
  - danh sách trả **tổng số** cặp trái giờ kèm tối đa 200 cặp; đường đi của một cặp đọc riêng bằng `cal_event_conflict_get`. P-M90 đo được 280.875 cặp ở 1.000 sự kiện.
- `cal_rebuild` trả bản chụp mẫu, bậc, tên gọi trước đó; `cal_rebuild_undo` đặt lại đúng bản chụp trong một giao dịch, lịch đã đổi sau đó thì `conflict.state` (TL 29/12). Tên lịch, tên bậc trống: `input.invalid`, `required`.
- `cal_convert` nhận tối đa 500 mốc hai chiều, để màn không tự quy đổi.
- **Điểm nối của mô-đun:** thêm hai điểm nối và hàm xét lại giờ của [P-M89](P-M89-gio-cua-canh.md) vào danh sách chung của [P-A84](P-A84-diem-noi-chung-cua-lenh.md), nếu ở đó chưa có. Không sửa N2, M4.
- Lỗi nhập trả đúng trường và lý do của lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh.
- **Ngoài miền:** nhiều lịch, sự kiện lặp.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đổi mốc gốc, ngưỡng, thứ tự, giờ sự kiện rồi Hoàn tác bằng giá trị cũ trả về. Lưu trữ một sự kiện, đóng app, lấy lại được.
- [ ] 1.000 sự kiện ngược hẳn thứ tự: ghi cỡ JSON của danh sách.
- [ ] Mỗi lệnh một ca qua IPC thật; ca tính năng tắt theo hai công tắc `tl.world`, `tl.cal`.
- [ ] Gửi lại lượt tạo lịch: thành công, cùng ID, một lịch.
- [ ] Chỉnh số, dựng lại từ mẫu, hoàn tác: mọi bậc, tên gọi như trước.
- [ ] Dời, Lưu trữ một Chương qua IPC thật: việc thiếu giờ ở Cần xử lý đổi theo; tắt rồi bật lại Timeline cũng vậy.
- [ ] Số lẻ và số lớn đi qua JSON không đổi giá trị.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
