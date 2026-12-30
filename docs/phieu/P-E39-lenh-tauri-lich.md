# P-E39 · Lệnh Tauri của Lịch và giờ của cảnh

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Lịch, Timeline, Cần xử lý.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Điểm nối chuyển sang [P-A84](P-A84-diem-noi-chung-cua-lenh.md) 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 7. Chặn lịch thứ hai theo mô phỏng [#1091](https://github.com/nguyenvanhoang0/Lilikan/pull/1091), câu 2. Hai lịch sau khi nhập gói theo mô phỏng [#1108](https://github.com/nguyenvanhoang0/Lilikan/pull/1108). TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 8. TL sửa theo mô phỏng [#1173](https://github.com/nguyenvanhoang0/Lilikan/pull/1173) 29/12. TL sửa theo mô phỏng [#1189](https://github.com/nguyenvanhoang0/Lilikan/pull/1189) 29/12.

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1189 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M46](P-M46-lich-hu-cau-co-ban.md) đã gộp) ([P-M97](P-M97-bo-lich-dang-dung.md) đã gộp #1124) ([P-M99](P-M99-codec-goi-lich.md) đã gộp #1198) ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp #1226); **Mở khóa** [P-E40](P-E40-noi-man-lich.md), [P-E63](P-E63-lenh-tauri-su-kien-va-moc-goc.md)

## Mục lục đọc

**11 mục · khoảng 4.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E39`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/timeline.rs` | dòng 1–142 | 1–142 | 327 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 18–112 | 18–112 | 290 |
| 3 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 86–101 | 86–101 | 537 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 191–303 | 191–303 | 439 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 74–166 | 74–166 | 415 |
| 6 | `docs/quy-trinh/mien-ho-tro.md` | dòng 30–36 | 30–36 | 1.143 |
| 7 | `docs/phieu/P-E41-lenh-tauri-menh-de.md` | dòng 43–62 | 43–62 | 422 |
| 8 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 101–159 | 101–159 | 332 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 338–391 | 338–391 | 243 |
| 10 | `crates/lilikan-core/src/modules/m05_cal/removal.rs` | dòng 87–103 | 87–103 | 68 |
| 11 | `docs/phieu/P-E41-lenh-tauri-menh-de.md` | dòng 34–42 | 34–42 | 396 |

## Mục tiêu

Cửa sổ thật tạo lịch từ mẫu **Âm dương**, đổi một ngày thành 20 giờ, gắn giờ cho một cảnh theo lịch đó, đọc lại giờ của cảnh.

## Phạm vi sửa

`src-tauri/src/calendar.rs` (mới), `main.rs`; tệp điểm nối chung của P-A84; bộ thử adapter; `crates/lilikan-core/src/modules/m05_cal/` thêm kiểu Req, Res, hàm liệt kê lịch và mẫu, hàm đặt lại bản chụp lịch, hàm đặt lại nguyên hàng giờ của cảnh, `op_id` cho `create_calendar`, kiểm tên trống ở `create_calendar`, `edit_basic` (phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo**: gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Lệnh **đặt giá trị**: áp lại cùng giá trị là thành công, xét **trước** `seen`, theo MHT-06; không dựng sổ biên nhận, màn giữ trạng thái đọc được trước khi ghi để Hoàn tác. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- `cal_list` trả mọi lịch của Truyện kèm tên, mẫu, giờ tạo và **đang dùng hay ở Lưu trữ** (P-E40 vẽ «Lịch đã bỏ · Khôi phục»); đọc được cả khi `tl.cal` tắt. Chi tiết bậc, tên gọi ở `cal_get`, theo lõi thì `module.off` khi tắt.
- Nhập gói có thể để lại hai lịch đang dùng ở một Truyện: `cal_list` trả đủ cả hai. `cal_create` từ chối `conflict.state` kèm ID khi Truyện đang có lịch (mỗi Truyện một lịch đang dùng, P-M97). `create_calendar` nay tự sinh ID: cho nhận `op_id` làm ID lịch, gửi lại thì trả lịch cũ, khác nội dung `conflict.state`. **Nhận ra `op_id` cũ trước,** rồi mới xét Truyện đang có lịch. `detail` có ID lịch khi Truyện đang có lịch, để trống khi cùng `op_id` mà khác nội dung.
- Lịch: `cal_list`, `cal_get`, `cal_template_list`, `cal_create`, `cal_update`, `cal_rebuild`, `cal_rebuild_undo`, `cal_removal_preview`, `cal_remove`, `cal_restore`, `cal_convert`.
- Giờ của cảnh: `cal_scene_time_list`, `cal_scene_time_set`, `cal_scene_time_clear`, `cal_scene_time_restore`, `cal_scene_time_preview` (theo `preview_scene_end` của P-M89, để màn nói trước giờ cuối).
- **Hoàn tác giờ của cảnh** qua `cal_scene_time_restore { previous, seen }`, khuôn `prop_closing_restore` của [P-E41](P-E41-lenh-tauri-menh-de.md): `previous` là nguyên hàng cũ (mốc, phút, lịch hiện, cờ ẩn) hoặc trống; ghi đúng như thế, **không quy đổi lại**. Hiện trạng đã bằng `previous` thì xong; khác `seen` thì `conflict.stale`. Lịch của hàng cũ đang ở Lưu trữ thì vẫn ghi được, liên kết ẩn. Lý do: `cal_scene_time_set` với mốc cũ quy đổi theo lịch **hiện tại**, nên lịch đã sửa thì cảnh về sai phút hoặc bị từ chối `out_of_range`.
- `seen` chỉ có ở `cal_remove` và `cal_scene_time_restore`.
- **Bản chụp trước khi dựng lại do màn đọc bằng `cal_get`;** `cal_rebuild` không trả bản chụp, vì lượt gửi lại sẽ chụp nhầm trạng thái mới. `cal_get` trả đủ mọi trường của bậc và tên gọi, gồm `phase`, `leap_after`, thứ tự. `cal_rebuild_undo` nhận bản chụp kèm mã mẫu vừa dựng, kiểm lại bằng `validate`. Hiện tại đã bằng bản chụp thì thành công, xét trước; còn lại chỉ ghi khi **bậc và tên gọi hiện tại còn đúng bằng mẫu đó**, khác thì `conflict.state`; đổi tên lịch hay dời neo sau đó không chặn, giữ giá trị hiện tại. Tên lịch, tên bậc: cắt khoảng trắng hai đầu, trống thì `input.invalid`, `required`, kiểm ở lõi.
- `cal_convert` nhận tối đa 500 mốc hai chiều, để màn không tự quy đổi; chiều phút sang mốc trả số từng bậc **và chữ**, dùng `Calendar::label` của [P-M98](P-M98-lich-v1-tren-du-lieu-that.md). **Mỗi mốc một kết quả hoặc một lý do lỗi,** một mốc sai không làm hỏng cả lượt. Số vượt 2^53: mốc đó `out_of_range`, vì JavaScript sẽ làm tròn.
- **Điểm nối của mô-đun:** [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã nối `SceneTimeReviews`. Phiếu này chỉ thêm ca thử qua IPC. Không sửa N2, M4.
- Sự kiện và mốc gốc ở [P-E63](P-E63-lenh-tauri-su-kien-va-moc-goc.md).
- Lỗi nhập trả đúng trường và lý do của lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh.
- **Ngoài miền:** nhiều lịch; xét lại khi bật công cụ ([P-E04](P-E04-noi-bo-cong-cu.md)).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Gắn giờ, sửa ngày thành 20 giờ, đổi (hay xóa) giờ cảnh rồi Hoàn tác: cảnh 10 giờ về đúng phút 15.000; cảnh 22 giờ về được, không `out_of_range`.
- [x] Gửi lại `cal_rebuild` rồi hoàn tác: số đã chỉnh trở lại. Gửi lại `cal_rebuild_undo` đã xong: thành công. Dựng lại, đổi tên lịch, hoàn tác: giữ tên mới.
- [x] Mỗi lệnh một ca qua IPC thật; ca tính năng tắt theo hai công tắc `tl.world`, `tl.cal`.
- [x] Gửi lại lượt tạo lịch: thành công, cùng ID, một lịch.
- [x] Chỉnh số, dựng lại từ mẫu, hoàn tác: mọi bậc, tên gọi như trước.
- [x] Dời, Lưu trữ một Chương qua IPC thật: việc thiếu giờ ở Cần xử lý đổi theo.
- [x] Số lẻ đi qua JSON không đổi giá trị; năm vượt 2^53 báo `out_of_range`; 500 mốc có một mốc sai: 499 kết quả đúng.
- [x] Dựng lại, sửa một số, rồi hoàn tác: `conflict.state`, số vừa sửa còn. Mọi lệnh đọc ở kho chỉ đọc.
- [x] Truyện có hai lịch sau nhập gói: `cal_create` trả `conflict.state`, không phải lỗi SQL.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1297 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 11/11. Đọc thêm: `scene_times.rs`, `conversion.rs`, `label.rs`, `marks.rs`, `removal.rs` (sửa và gọi trực tiếp), `package/load.rs` (luật cờ ẩn), bộ thử của P-A84 (dùng lại Truyện mẫu).
- **Đã xong:** 16 lệnh `cal_*` chạy trên kho thật; chín ca IPC ở `src-tauri/src/tests/module_hooks/calendar.rs` phủ mọi dòng Nghiệm thu.
- **Lõi đổi:** `create_calendar` nhận `op_id`, nhận ra lượt gửi lại trước, rồi mới từ chối khi Truyện đang có lịch. Thêm `undo_rebuild` và `restore_scene_time`. Tên lịch, tên bậc cắt khoảng trắng, trống thì `required`.
- **Điểm nối cho P-E40:**
  - `parts` của `cal_get` là bản chụp cho `cal_rebuild_undo`.
  - `saved` của `cal_scene_time_list` là `previous`; `saved` của `cal_scene_time_set` là `seen`; sau `cal_scene_time_clear` thì `seen` là `null`.
  - `cal_convert` trả mỗi mốc `world`, `position` kèm `label`, hoặc `error` kèm `reason_key`.
  - `cal_scene_time_preview` nhận phút thế giới; mốc theo lịch thì đổi bằng `cal_convert` trước.
  - Lỗi từng mốc của `cal_convert`: dựa vào `reason_key`. Phút thế giới ngoài khoảng được báo với `field` là `position`.
- **Đã chọn:**
  - Cờ ẩn khi Hoàn tác giờ lấy theo trạng thái hiện tại của lịch, như lượt nhập gói. Lịch bị bỏ hay khôi phục giữa chừng không làm Hoàn tác báo `conflict.stale`.
  - `cal_template_list` trả trọn từng mẫu; tên mẫu là chữ giao diện theo `template_code`.
- **Kiểm:** `fmt`, `clippy`, `svelte-check`, `lint`, `format:check`, bộ kiểm SQLite, hợp đồng và mọi `tools/check_*.py` đạt. `cargo test`: `src-tauri` 449 ca đạt, lõi 3.430 ca đạt, tích hợp 250 ca đạt. Ba ca `p_c13_round_*` về chỉ mục chỉ đọc đỏ vì phiên chạy bằng root; chạy lại bằng tài khoản thường thì đạt. Chưa chạy Playwright: không đổi giao diện.
- **Sửa sau duyệt vòng 1:** commit đầu thiếu dòng `import` của `JsonValue` ở hai tệp sinh `CalSceneTimeRow.ts`, `CalSceneTimeSetReq.ts`, nên `svelte-check` lúc đó đỏ 4 lỗi, trái với dòng Kiểm. Đã sinh lại: 0 lỗi, `cargo test` xong cây vẫn sạch. Chạy lại đủ bộ kiểm, số ca như trên. Không đổi mã Rust.
- **Còn mở:** `place_id` của cảnh chưa nằm trong hàng Hoàn tác, vì chưa lệnh nào ghi nó. TL đồng ý 29/12: phiếu nào bắt đầu ghi nơi của cảnh thì thêm trường này vào `CalSceneTimeRow`. Phiếu kế: P-E40, P-E63.
- **Tiêu hao:** 1 phiên; không đo được hạn mức.

**Câu hỏi cho TL:** không còn. Câu về `place_id` đã trả lời 29/12, ghi ở «Còn mở».

**Đóng phiếu (TL, 30/12):** PR #1297 đã gộp vào `main` qua PR ghép #1355. TL trả lời: không còn câu nào.
