# P-E63 · Lệnh Tauri của Sự kiện và mốc gốc

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** màn Sự kiện, [P-T24](P-T24-thiet-ke-man-su-kien.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1173](https://github.com/nguyenvanhoang0/Lilikan/pull/1173). TL sửa 30/12 theo mô phỏng [#1480](https://github.com/nguyenvanhoang0/Lilikan/pull/1480). TL chốt 30/12 theo mô phỏng vòng 2 [#1490](https://github.com/nguyenvanhoang0/Lilikan/pull/1490).

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1490 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) đã gộp) ([P-E39](P-E39-lenh-tauri-lich.md) đã gộp #1297); **Mở khóa** nối màn Sự kiện (dự kiến)

## Mục lục đọc

**9 mục · khoảng 4.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E63`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/events.rs` | dòng 37–250 | 37–250 | 867 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/event_time.rs` | dòng 6–85 | 6–85 | 346 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/event_order.rs` | dòng 281–346 | 281–346 | 243 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/origins.rs` | dòng 7–96 | 7–96 | 373 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/event_list.rs` | dòng 7–190 | 7–190 | 807 |
| 6 | `docs/quy-trinh/mien-ho-tro.md` | dòng 29–34 | 29–34 | 988 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/commands/convert.rs` | dòng 1–144 | 1–144 | 525 |
| 8 | `src-tauri/src/calendar.rs` | dòng 1–156 | 1–156 | 344 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/event_order.rs` | dòng 6–15 | 6–15 | 45 |

## Mục tiêu

Cửa sổ thật tạo sự kiện «Đêm nước lớn», đặt giờ, nối với cảnh 20.4, xếp sau «Hạnh rời làng»; Lưu trữ, đóng app, mở lại rồi lấy lại được.

## Phạm vi sửa

`src-tauri/src/calendar.rs`, `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m05_cal/`: kiểu Req, Res và các hàm **đọc** nêu ở Hợp đồng (không đổi luật nào); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo**: gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Lệnh **đặt giá trị**: áp lại cùng giá trị là thành công, theo MHT-06 (không lệnh nào ở đây có `seen`); không dựng sổ biên nhận, màn giữ trạng thái đọc được trước khi ghi để Hoàn tác. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`. `set_event_time` gửi lại trả giờ **mới** chứ không phải giờ cũ, nên màn không lấy giá trị trả về để Hoàn tác.
- Sự kiện: `cal_event_list`, `cal_event_create`, `cal_event_update`, `cal_event_archive`, `cal_event_restore`, `cal_event_time_set`, `cal_event_order_set`, `cal_event_scene_link`, `cal_event_scene_unlink`, `cal_event_conflict_get`. Mốc gốc: `cal_origin_get`, `cal_origin_set`.
- Lõi thêm: hàm đọc mốc gốc và ngưỡng (nay chỉ có hàm ghi); `cal_event_list` { `context_id`, `archived`: bool }: `false` chỉ sự kiện đang dùng, `true` chỉ sự kiện ở Lưu trữ và không tính trái giờ (`relations`, `conflicts` rỗng, tổng 0).
- `cal_event_conflict_get` { `context_id`, `left_event_id`, `right_event_id` } trả { `conflict` } với `conflict` có thể `null`; cặp «cùng lúc» đọc được cả hai chiều. `cal_origin_get` { `story_id` } trả ba trường `null` khi chưa đặt. Cả ba lệnh đọc vẫn đọc được khi `tl.world` tắt, như Bất biến 8 của P-M90.
- Lưu trữ, lấy lại không có `reason` (lõi cố định). `cal_origin_set`, `cal_event_scene_link` nhận điểm đọc của Timeline.
- Danh sách trả **tổng số** cặp trái giờ kèm tối đa 200 cặp (hằng `MAX_CONFLICTS` cạnh lệnh, là trần cỡ gói tin như `500` ở `cal_convert`); đường đi của một cặp đọc riêng bằng `cal_event_conflict_get`. P-M90 đo được 280.875 cặp ở 1.000 sự kiện.
- Mốc vượt 2^53, cả số phút lẫn giá trị từng bậc của mốc theo lịch: `out_of_range` ở đúng trường. Kiểm ở `m05_cal/commands/` trước khi gọi lõi, dùng lại `whole`, `safe` của `convert.rs` (mở `pub(super)`, thêm tham số tên trường, giữ nguyên hành vi của `cal_convert`); không sửa `marks.rs`.

## Miền hỗ trợ

- Trong miền: MHT-01, MHT-02, MHT-05, MHT-06; 1.000 sự kiện.
- **Ngoài miền:** sự kiện lặp; người tham gia.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi lệnh một ca qua IPC thật; gửi lại; hai công tắc `tl.world`, `tl.cal`; kho chỉ đọc.
- [x] Đổi mốc gốc, ngưỡng, thứ tự, giờ rồi Hoàn tác bằng trạng thái đọc trước khi ghi. Lưu trữ, đóng app, lấy lại được.
- [x] 1.000 sự kiện ngược hẳn thứ tự: ghi cỡ JSON của danh sách.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1512 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 9/9. Đọc thêm: `marks.rs`, phần còn lại của `event_order.rs`, `commands/calendars.rs`, `commands/scene_times.rs` (khuôn lệnh và kiểm mốc), `n1_vault/archive.rs` dòng 61–139 (luật gửi lại), `tests/module_hooks.rs` (Truyện mẫu).
- **Đã xong:** 12 lệnh chạy trên kho thật; bảy ca IPC ở `src-tauri/src/tests/module_hooks/calendar/events.rs`, hai ca lõi ở `m05_cal/tests/events/commands.rs`, và ca vét cạn 200 đồ thị của P-M90 nay kiểm thêm đọc riêng từng cặp.
- **Lõi thêm hàm đọc:** `story_origins`, `list_archived_events`, `event_conflict`. Phép tìm cặp trái giờ tách thành một hàm dùng chung cho danh sách và đọc riêng. Không đổi luật nào, không sửa `marks.rs`.
- **Số đo:** 1.000 sự kiện ngược hẳn thứ tự, tên một chữ, không tóm tắt: gói tin 470.322 byte, 200 cặp kèm tổng 280.875.
- **Điểm nối cho màn Sự kiện:**
  - Hoàn tác giờ: lấy `start_world_min`, `end_world_min` ở danh sách đọc trước khi ghi, gửi lại dạng `["w", phút]`; `time` là `null` thì xóa giờ.
  - Hoàn tác thứ tự: lấy `relations` của sự kiện đang xem làm bên trái; không có thì `order` là `null`.
  - Hoàn tác mốc gốc: gửi lại nguyên ba trường của `cal_origin_get`.
  - `cal_event_conflict_get` trả `order` và `path` (có cả hai đầu). Cặp «trước» chỉ đọc theo chiều ghi ở danh sách, chiều kia trả `null`.
  - Khép vòng: `input.invalid` ở `right_event_id`, `cycle`, các ID ở `detail`.
- **Đã chọn:**
  - `cal_event_time_set` trả giờ **sau** lượt ghi, để màn hiện được phút của mốc theo lịch và lượt gửi lại trả y hệt.
  - `cal_event_conflict_get` với sự kiện lạ hoặc ở Lưu trữ trả `conflict` là `null`, không báo lỗi; ngữ cảnh lạ thì `notfound.object`.
  - `before_story` của sự kiện ở Lưu trữ chỉ tính từ giờ của chính nó.
  - `safe` của `convert.rs` nhận tên trường nhưng để riêng trong tệp, vì chỉ `whole` được dùng lại.
- **Kiểm:** `fmt`, `clippy`, `svelte-check`, `lint`, `format:check`, bộ kiểm SQLite, hợp đồng và mọi `tools/check_*.py` đạt. `cargo test`: `src-tauri` 570 ca đạt, lõi 3.768 ca đạt, tích hợp 329 ca đạt. Ba ca `p_c13_round_*` về chỉ mục chỉ đọc đỏ vì phiên chạy bằng root; chạy lại bằng tài khoản thường thì đạt. Chưa chạy Playwright: không đổi giao diện. Ô Nghiệm thu cuối chờ CI.
- **Còn mở:** không. Phiếu kế: nối màn Sự kiện.
- **Tiêu hao:** 1 phiên; không đo được hạn mức.

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 30/12):** PR #1512 đã gộp vào `main` qua PR ghép #1560. Tách tệp lệnh sự kiện và thứ tự cảnh sau Hoàn tác chuyển sang phiếu nối màn Sự kiện.
