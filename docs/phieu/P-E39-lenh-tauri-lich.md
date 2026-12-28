# P-E39 · Lệnh Tauri của Lịch, giờ của cảnh và sự kiện

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Lịch, Timeline, Cần xử lý.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M99](P-M99-codec-goi-lich.md), [P-M97](P-M97-bo-lich-dang-dung.md) ([P-M46](P-M46-lich-hu-cau-co-ban.md) đã gộp); **Mở khóa** [P-E40](P-E40-noi-man-lich.md)

## Mục lục đọc

**4 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E39`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/timeline.rs` | dòng 1–118 | 1–118 | 272 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 18–110 | 18–110 | 276 |
| 3 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 86–101 | 86–101 | 456 |
| 4 | `docs/phieu/P-M90-su-kien-va-moc-goc-cua-truyen.md` | dòng 30–75 | 30–75 | 1.043 |

## Mục tiêu

Cửa sổ thật tạo lịch từ mẫu, đổi một ngày thành 20 giờ, gắn giờ cho một cảnh theo lịch đó, đọc lại trục thời gian, tạo một sự kiện.

## Phạm vi sửa

`src-tauri/src/calendar.rs` (mới), `main.rs`; `library.rs`, `timeline.rs`, `import_export.rs` và tệp chứa lệnh bật tắt công cụ: chỉ để nối điểm nối nêu ở Hợp đồng; bộ thử adapter; `crates/lilikan-core/src/modules/m05_cal/` thêm kiểu Req, Res, hàm đặt lại bản chụp lịch và `op_id` cho `create_calendar`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- `create_calendar` nay tự sinh ID: cho nhận `op_id` làm ID lịch, gửi lại thì trả lịch cũ, khác nội dung `conflict.state`.
- Lịch: `cal_list`, `cal_get`, `cal_template_list`, `cal_create`, `cal_update`, `cal_rebuild`, `cal_removal_preview`, `cal_remove`, `cal_restore`, `cal_convert`.
- Giờ của cảnh: `cal_scene_time_list`, `cal_scene_time_set`, `cal_scene_time_clear`, `cal_scene_time_preview` (theo `preview_scene_end` của P-M89, để màn nói trước giờ cuối).
- Sự kiện và mốc gốc: `cal_event_*`, `cal_origin_get`, `cal_origin_set`; TL ghi đủ tên theo hàm của [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) khi mở phiếu.
- `cal_rebuild` trả bản chụp mẫu, bậc, tên gọi trước đó; `cal_rebuild_undo` đặt lại đúng bản chụp trong một giao dịch, lịch đã đổi sau đó thì `conflict.state` (TL 29/12). Tên lịch, tên bậc trống: `input.invalid`, `required`.
- `cal_convert` nhận tối đa 500 mốc hai chiều, để màn không tự quy đổi.
- **Điểm nối của mô-đun:** đăng ký hai điểm nối và hàm xét lại giờ của [P-M89](P-M89-gio-cua-canh.md) ở mọi lệnh dời, Lưu trữ, khôi phục Chương, Quyển, cảnh; gọi hàm xét lại khi bật lại công tắc và sau khi nhập gói. Phiếu lệnh nào của M5, M6, M7 gộp trước thì dựng **một** danh sách điểm nối chung ở adapter, phiếu sau thêm vào đó.
- Lỗi nhập trả đúng trường và lý do của lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh.
- **Ngoài miền:** nhiều lịch, sự kiện lặp.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi lệnh một ca qua IPC thật; ca tính năng tắt theo hai công tắc `tl.world`, `tl.cal`.
- [ ] Gửi lại lượt tạo lịch: một lịch.
- [ ] Chỉnh số, dựng lại từ mẫu, hoàn tác: mọi bậc, tên gọi như trước.
- [ ] Dời, Lưu trữ một Chương qua IPC thật: việc thiếu giờ ở Cần xử lý đổi theo; tắt rồi bật lại Timeline cũng vậy.
- [ ] Số lẻ và số lớn đi qua JSON không đổi giá trị.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
