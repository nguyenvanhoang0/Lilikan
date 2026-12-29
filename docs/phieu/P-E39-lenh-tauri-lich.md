# P-E39 · Lệnh Tauri của Lịch và giờ của cảnh

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Lịch, Timeline, Cần xử lý.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Điểm nối chuyển sang [P-A84](P-A84-diem-noi-chung-cua-lenh.md) 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 7. Chặn lịch thứ hai theo mô phỏng [#1091](https://github.com/nguyenvanhoang0/Lilikan/pull/1091), câu 2. Hai lịch sau khi nhập gói theo mô phỏng [#1108](https://github.com/nguyenvanhoang0/Lilikan/pull/1108). TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 8. TL sửa theo mô phỏng [#1173](https://github.com/nguyenvanhoang0/Lilikan/pull/1173) 29/12.

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1173 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A84](P-A84-diem-noi-chung-cua-lenh.md), [P-M99](P-M99-codec-goi-lich.md) ([P-M46](P-M46-lich-hu-cau-co-ban.md) đã gộp) ([P-M97](P-M97-bo-lich-dang-dung.md) đã gộp #1124); **Mở khóa** [P-E40](P-E40-noi-man-lich.md), [P-E63](P-E63-lenh-tauri-su-kien-va-moc-goc.md)

## Mục lục đọc

**7 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E39`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/timeline.rs` | dòng 1–119 | 1–119 | 278 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 18–112 | 18–112 | 290 |
| 3 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 86–101 | 86–101 | 537 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 191–302 | 191–302 | 351 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 74–166 | 74–166 | 360 |
| 6 | `docs/quy-trinh/mien-ho-tro.md` | dòng 30–36 | 30–36 | 1.143 |
| 7 | `docs/phieu/P-E41-lenh-tauri-menh-de.md` | dòng 43–62 | 43–62 | 357 |

## Mục tiêu

Cửa sổ thật tạo lịch từ mẫu, đổi một ngày thành 20 giờ, gắn giờ cho một cảnh theo lịch đó, đọc lại trục thời gian.

## Phạm vi sửa

`src-tauri/src/calendar.rs` (mới), `main.rs`; tệp điểm nối chung của P-A84; bộ thử adapter; `crates/lilikan-core/src/modules/m05_cal/` thêm kiểu Req, Res, hàm liệt kê lịch và mẫu, hàm đặt lại bản chụp lịch, `op_id` cho `create_calendar`, kiểm tên trống ở `create_calendar`, `edit_basic` (phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo**: gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Lệnh **đặt giá trị**: áp lại cùng giá trị là thành công, xét **trước** `seen`, theo MHT-06; không dựng sổ biên nhận, màn giữ trạng thái đọc được trước khi ghi để Hoàn tác. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- `cal_list` trả mọi lịch của Truyện kèm tên, mẫu, giờ tạo và **đang dùng hay ở Lưu trữ** (P-E40 vẽ «Lịch đã bỏ · Khôi phục»); đọc được cả khi `tl.cal` tắt. Chi tiết bậc, tên gọi ở `cal_get`, theo lõi thì `module.off` khi tắt.
- Nhập gói có thể để lại hai lịch đang dùng ở một Truyện: `cal_list` trả đủ cả hai. `cal_create` từ chối `conflict.state` kèm ID khi Truyện đang có lịch (mỗi Truyện một lịch đang dùng, P-M97). `create_calendar` nay tự sinh ID: cho nhận `op_id` làm ID lịch, gửi lại thì trả lịch cũ, khác nội dung `conflict.state`. **Nhận ra `op_id` cũ trước,** rồi mới xét Truyện đang có lịch.
- Lịch: `cal_list`, `cal_get`, `cal_template_list`, `cal_create`, `cal_update`, `cal_rebuild`, `cal_rebuild_undo`, `cal_removal_preview`, `cal_remove`, `cal_restore`, `cal_convert`.
- Giờ của cảnh: `cal_scene_time_list`, `cal_scene_time_set`, `cal_scene_time_clear`, `cal_scene_time_preview` (theo `preview_scene_end` của P-M89, để màn nói trước giờ cuối).
- `cal_rebuild` trả bản chụp mẫu, bậc, tên gọi trước đó; màn giữ bản chụp. `cal_rebuild_undo` nhận bản chụp kèm mã mẫu vừa dựng, kiểm lại bằng `validate`, chỉ ghi khi **bậc và tên gọi hiện tại còn đúng bằng mẫu đó**, khác thì `conflict.state`; đổi tên lịch hay dời neo sau đó không chặn, giữ giá trị hiện tại. Tên lịch, tên bậc: cắt khoảng trắng hai đầu, trống thì `input.invalid`, `required`, kiểm ở lõi.
- `cal_convert` nhận tối đa 500 mốc hai chiều, để màn không tự quy đổi. **Mỗi mốc một kết quả hoặc một lý do lỗi,** một mốc sai không làm hỏng cả lượt. Số vượt 2^53: mốc đó `out_of_range`, vì JavaScript sẽ làm tròn.
- **Điểm nối của mô-đun:** [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã nối `SceneTimeReviews`. Phiếu này chỉ thêm ca thử qua IPC. Không sửa N2, M4.
- Sự kiện và mốc gốc ở [P-E63](P-E63-lenh-tauri-su-kien-va-moc-goc.md).
- Lỗi nhập trả đúng trường và lý do của lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh.
- **Ngoài miền:** nhiều lịch; xét lại khi bật công cụ ([P-E04](P-E04-noi-bo-cong-cu.md)).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi lệnh một ca qua IPC thật; ca tính năng tắt theo hai công tắc `tl.world`, `tl.cal`.
- [ ] Gửi lại lượt tạo lịch: thành công, cùng ID, một lịch.
- [ ] Chỉnh số, dựng lại từ mẫu, hoàn tác: mọi bậc, tên gọi như trước.
- [ ] Dời, Lưu trữ một Chương qua IPC thật: việc thiếu giờ ở Cần xử lý đổi theo.
- [ ] Số lẻ đi qua JSON không đổi giá trị; năm vượt 2^53 báo `out_of_range`; 500 mốc có một mốc sai: 499 kết quả đúng.
- [ ] Dựng lại, sửa một số, rồi hoàn tác: `conflict.state`, số vừa sửa còn. Mọi lệnh đọc ở kho chỉ đọc.
- [ ] Truyện có hai lịch sau nhập gói: `cal_create` trả `conflict.state`, không phải lỗi SQL.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
