# P-E63 · Lệnh Tauri của Sự kiện và mốc gốc

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** màn Sự kiện, [P-T24](P-T24-thiet-ke-man-su-kien.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1173](https://github.com/nguyenvanhoang0/Lilikan/pull/1173).

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) đã gộp) ([P-E39](P-E39-lenh-tauri-lich.md) đã gộp #1297); **Mở khóa** nối màn Sự kiện (dự kiến)

## Mục lục đọc

**6 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E63`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/events.rs` | dòng 74–191 | 74–191 | 480 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/event_time.rs` | dòng 46–82 | 46–82 | 201 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/event_order.rs` | dòng 245–340 | 245–340 | 374 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/origins.rs` | dòng 18–96 | 18–96 | 303 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/event_list.rs` | dòng 7–111 | 7–111 | 508 |
| 6 | `docs/quy-trinh/mien-ho-tro.md` | dòng 30–36 | 30–36 | 1.143 |

## Mục tiêu

Cửa sổ thật tạo sự kiện «Đêm nước lớn», đặt giờ, nối với cảnh 20.4, xếp sau «Hạnh rời làng»; Lưu trữ, đóng app, mở lại rồi lấy lại được.

## Phạm vi sửa

`src-tauri/src/calendar.rs`, `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m05_cal/`: kiểu Req, Res và các hàm **đọc** nêu ở Hợp đồng (không đổi luật nào); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo**: gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Lệnh **đặt giá trị**: áp lại cùng giá trị là thành công, xét **trước** `seen`, theo MHT-06; không dựng sổ biên nhận, màn giữ trạng thái đọc được trước khi ghi để Hoàn tác. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`. `set_event_time` gửi lại trả giờ **mới** chứ không phải giờ cũ, nên màn không lấy giá trị trả về để Hoàn tác.
- Sự kiện: `cal_event_list`, `cal_event_create`, `cal_event_update`, `cal_event_archive`, `cal_event_restore`, `cal_event_time_set`, `cal_event_order_set`, `cal_event_scene_link`, `cal_event_scene_unlink`, `cal_event_conflict_get`. Mốc gốc: `cal_origin_get`, `cal_origin_set`.
- Lõi thêm: hàm đọc mốc gốc và ngưỡng (nay chỉ có hàm ghi); `cal_event_list { archived }` liệt kê sự kiện ở Lưu trữ.
- Danh sách trả **tổng số** cặp trái giờ kèm tối đa 200 cặp; đường đi của một cặp đọc riêng bằng `cal_event_conflict_get`. P-M90 đo được 280.875 cặp ở 1.000 sự kiện.
- Mốc vượt 2^53: `out_of_range` ở đúng trường.

## Miền hỗ trợ

- Trong miền: MHT-01, MHT-02, MHT-05, MHT-06; 1.000 sự kiện.
- **Ngoài miền:** sự kiện lặp; người tham gia.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi lệnh một ca qua IPC thật; gửi lại; hai công tắc `tl.world`, `tl.cal`; kho chỉ đọc.
- [ ] Đổi mốc gốc, ngưỡng, thứ tự, giờ rồi Hoàn tác bằng trạng thái đọc trước khi ghi. Lưu trữ, đóng app, lấy lại được.
- [ ] 1.000 sự kiện ngược hẳn thứ tự: ghi cỡ JSON của danh sách.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
