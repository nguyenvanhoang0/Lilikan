# P-B44 · Lệnh Tauri của Hành trình viết (phiên, ghi chú, cột mốc, ghim)

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Hành trình viết (P-B49, dự kiến), `lenh_nen_v0.toml` (mười bốn lệnh `jour_*` thêm 20/12), [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md), [P-M31](P-M31-so-ghi-chu-ben-theo-phien.md).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12) theo lệnh chủ dự án 20/12 20:56. Dự kiến cũ gộp Hành trình viết với Tiến độ; phần Tiến độ tách sang [P-B55](P-B55-lenh-tauri-tien-do.md) vì chờ codec M9, còn Hành trình viết ghi ở `journal.sqlite3` (đóng gói `tep_nhat_ky`) nên không chờ codec. Mục tiêu (P-M29) để phiếu lệnh sau. Sửa 21/12 theo báo cáo định kì 06:30: thứ tự ghim, lọc cột mốc theo phạm vi. Sửa 21/12 theo mô phỏng #495 (nhóm 2): chốt cột `op_id` cho ghi chú, hàm đọc `library_id` ở N2 và `state.rs`, kiểu Req/Res riêng. Sửa 21/12 theo mô phỏng #495 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: thêm P-M29 vào Cần có trước, về `cho`.

- **Làn** B · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) (migration Journal `m08_journey/0003`, để migration của phiếu này lấy số `0004` và không trùng `JOURNAL_MIGRATION_COUNT`) ([P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md), [P-M31](P-M31-so-ghi-chu-ben-theo-phien.md), [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) đã gộp); **Mở khóa** P-B49 (dự kiến, cùng P-B55)

## Mục lục đọc

**5 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B44`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 100–113 | 100–113 | 369 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/mod.rs` | dòng 1–60 | 1–60 | 201 |
| 3 | `crates/lilikan-core/src/modules/m08_journey/sessions.rs` | dòng 15–80 | 15–80 | 365 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/milestones.rs` | dòng 15–100 | 15–100 | 335 |
| 5 | `src-tauri/src/library.rs` | dòng 1–60 | 1–60 | 145 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả xem phiên viết tuần này của Truyện A, thêm ghi chú «viết ở quán» vào một phiên, sửa rồi xóa ghi chú, tạo cột mốc «Xong Quyển 1», đặt ngày đạt, ghim, đổi thứ tự ghim, qua mười bốn lệnh Tauri sinh kiểu TS. Gửi lại lượt thêm ghi chú hay tạo cột mốc cùng `op_id` không tạo bản thứ hai.

## Điểm nối

- Ca dùng sẵn có trên `Journey::new(vault, library_id)`: `list_sessions`, `list_session_notes`, `add_session_note`, `edit_session_note`, `delete_session_note` (`sessions.rs`); `list_milestones`, `create_milestone`, `rename_milestone`, `set_milestone_reached_day`, `set_milestone_hidden`, `pin_milestone`, `unpin_milestone`, `set_milestone_pin_sort`, `list_pinned_milestones` (`milestones.rs`).
- `library_id` lấy từ phiên kho đang mở của adapter, không nhận từ Req.
- Khuôn lệnh: hàm lệnh nhận Req, trả Res ở lõi (`n2_library::lib_story_create`), adapter một dòng.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M8, đăng ký lệnh), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m08_journey/` thêm `commands.rs` (hàm lệnh, kiểu kèm `TS`) và sửa nhỏ `create_milestone`, `add_session_note` để chống trùng theo `op_id`, `pin_milestone` để ghim mới đứng cuối (ngoại lệ làn D, ghi lý do trong PR). Migration journal `m08_journey` số kế tiếp sau migration `0003` của P-M29 (#475) thêm cột `op_id BLOB` (`UNIQUE` khi có giá trị) vào `journey_session_notes`; tăng `JOURNAL_MIGRATION_COUNT` trong `foundation/n1_vault/storage/tests.rs` (số bảng Journal không đổi). **`library_id` của kho** (sửa 21/12, mô phỏng #495): thêm một hàm đọc công khai ở `crates/lilikan-core/src/foundation/n2_library/` trả ID Thư viện của kho (ngoại lệ làn A, chỉ đọc), và `src-tauri/src/state.rs` giữ `library_id` trong `Session` khi mở kho; adapter không viết SQL. Không SQL, không nghiệp vụ ở adapter. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #495).

## Hợp đồng

- Mười bốn lệnh ở `lenh_nen_v0.toml` dòng 100–113; tên kiểu PascalCase. Mutation có `op_id`; Res không có dữ liệu là `{}`.
- **Chống trùng (MHT-06):** `jour_milestone_create` dùng `op_id` làm `milestone_id` (khuôn `create_profile`); gửi lại cùng `op_id` cùng nội dung trả cùng ID, khác nội dung trả `conflict.state`. `jour_note_add` gửi lại cùng `op_id` trả cùng số ghi chú; `op_id` giữ ở cột `journey_session_notes.op_id` (chốt 21/12); gửi lại trước khi ghi chú bị xóa trả cùng số, không cần nộp kế hoạch riêng cho điểm này.
- `jour_milestone_list`: Req `{ filter }` với `filter` gắn thẻ ngoài: `all`, `personal` hoặc `{story: id}`; lọc trong `commands.rs` theo `scope_kind`, `scope_id` của kết quả `list_milestones` (hoặc thêm tham số cho `list_milestones`, nêu trong kế hoạch). Res `{ milestones }`, gồm cả cột mốc ẩn.
- **Thứ tự ghim:** ghim mới nhận `sort = max(sort) + 1` (sửa nhỏ `pin_milestone`, cùng ngoại lệ làn D), để thứ tự theo lúc ghim. `jour_pin_sort` nhận `{ op_id, milestone_ids }` gồm đúng các ID đang hiện trong `jour_pin_list`. Chốt 21/12 trên #519 của chủ dự án: đọc toàn bộ ghim theo `(sort, target_id)`, giữ ô ghim ẩn, thay các ô đang hiện theo thứ tự mới rồi ghi lại toàn bộ vị trí liên tiếp từ 0 trong một giao dịch. Ví dụ [A, B, C] ẩn A, sắp [C, B], hiện A được [A, C, B]. ID ẩn, thiếu, thừa hoặc lặp trả `conflict.state`, không ghi.
- `jour_session_list`: Req `{ from_day, through_day, filter }` (`filter` gắn thẻ ngoài: `all`, `{story: id}`, `{standalone: doc_id}`); Res `{ sessions }`.
- Sửa, đổi tên, ẩn, ghim: lõi không lưu `op_id`, gửi lại cho cùng kết quả.
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `conflict.state` kèm `detail = "jour.goal"` khi Hành trình tắt).

**Chốt 21/12** (mô phỏng #495, chủ dự án đồng ý 09:03):

- `jour_session_list` kiểm `from_day`, `through_day` đúng dạng `YYYY-MM-DD`, sai trả `input.invalid`. `sort`, `note_no` vượt `MAX_SAFE_INTEGER` (MHT-01) trả `input.invalid`.
- Ca lỗi của `jour_milestone_list`, `jour_pin_list`, `jour_pin_remove`: kho chưa mở (lỗi phiên của adapter) hoặc ID lạ (`notfound.object`).

## Miền hỗ trợ

MHT-01 (số IPC), MHT-02, MHT-04 (ngày theo múi giờ), MHT-06 (gửi lại).

## Tiến độ

- [x] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [x] Mười bốn lệnh ở adapter
- [x] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu chạy qua lệnh, kết quả khớp ca dùng lõi.
- [x] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi.
- [x] Gửi lại `jour_note_add`, `jour_milestone_create` cùng `op_id`: một ghi chú, một cột mốc.
- [x] Hành trình tắt: lệnh ghi trả `conflict.state`, lệnh đọc vẫn chạy.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #519, Hà Đạt vòng 2 duyệt hạn chế, CI 5/5, gộp `ad5fb54` 21/12).

## Không làm

Mục tiêu theo kỳ (P-M29): phiếu lệnh sau khi P-M29 gộp; cột mốc của bản thảo độc lập (chưa có trong `MilestoneScope`); tổng theo phạm vi (P-C20); Tiến độ (P-B55); giao diện (P-B49).

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu**, ma-rust và ma-ts mỗi phần 1/1, sửa góp ý 6/6. Đọc thêm #495, SO_HUU và danh mục để kiểm phạm vi, mã, lệnh. Tra mã M8 sessions, milestones, goals và tests để kiểm ngày, giao dịch và thứ tự ghim. Tra storage N1/N2, state, library và tests/{journal,activity} để lần lỗi qua kho thật. Tra bộ sinh TS, kiểm phiếu, mẫu PR và khung Bàn giao để nộp đúng mẫu. Đối chiếu báo cáo vòng 1, các quyết định trên #519 và migration #475.
- **Đã xong** · Mã đến `fc0f1682`. 14 lệnh và kiểu TS, chống ghi trùng, kiểm ngày và số IPC. Giữ ô ghim ẩn theo thứ tự đầy đủ, sắp ghim hiện trong cùng giao dịch. Journal có 9 migration gồm 0003 của P-M29 và 0004 của P-B44. Mẫu ghi rõ bốn cột theo xác nhận của chủ dự án.
- **Kiểm** · `cargo test -p lilikan --bin lilikan journey_ipc` đỏ 4 ca ngày, số ghi chú, số thứ tự và ghim ẩn trên mã trước sửa, sau sửa 7/7 đạt. Lỗi đọc phiên thiếu và hai truy vấn gặp lỗi Journal là hồi quy xanh từ đầu. `cargo test -p lilikan-core --lib journey_safe` đỏ 2 ca cấp số và ghim mới vượt miền, sau sửa toàn bộ 87 ca M8 đạt. fmt, Clippy và kiểm hợp đồng đạt. Kết quả toàn kho và CI xem #519.
- **Còn mở** · Kiểm CI Windows trên đúng đầu nhánh, không áp ngoại lệ B52 vì có đổi đường mở kho. Đổi mã tắt tính năng thuộc P-M45. Giao diện thuộc P-B49.
- **Tiêu hao** · Hạn mức 5 giờ không hiển thị → không hiển thị, 2 phiên, không có số đo ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án** · Không còn. Quy tắc ghim ẩn đã ghi trong Hợp đồng.
