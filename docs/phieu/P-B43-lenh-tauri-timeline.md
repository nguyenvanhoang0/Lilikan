# P-B43 · Lệnh Tauri của Timeline (phần cảnh dự kiến và Arc)

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** phiếu nối lệnh Timeline (P-B48, dự kiến; màn ở [P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md)), `lenh_nen_v0.toml` (mười một lệnh `tl_*` thêm 20/12), [P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-M21](P-M21-timeline-phan-canh-co-neo.md).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12) theo lệnh chủ dự án 20/12 20:56. Theo quy tắc «codec gói trước lệnh ghi» (`phieu-viec.md`) phiếu chờ [P-M35](P-M35-codec-goi-timeline.md). Phần cảnh, neo, Cần gắn lại và tách cảnh để phiếu lệnh sau (cần chọn vùng từ editor). Sửa 21/12 theo báo cáo định kì 04:30: `tl_arc_update` không có mốc mở, đóng. Sửa 21/12 theo mô phỏng #505: `tl_scene_update` chỉ sửa tiêu đề, tóm tắt, loại; `tl_view_get` chưa lọc theo Quyển. Sửa 21/12 theo mô phỏng #505 (nhóm 2): kiểu Req/Res riêng, `pub mod commands;`, sinh lại TS. Sửa 21/12 theo mô phỏng #505 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: `tl_scene_update` đặt được loại cảnh; Không làm chỉ còn danh mục loại cảnh. Sửa 21/12 theo lựa chọn C1 (chủ dự án 13:54): chờ P-M45, Timeline tắt trả `module.off`. Sửa 22/12 (TL) theo mục 🔴 của PR #532 đã đối chiếu với main `63741d6`. Sửa 22/12 (TL) theo mô phỏng #586, chủ dự án đồng ý 20:03: dòng lệnh 90–100, Res của hai lệnh đọc, `tl_scene_update` thay cả ba trường, khuôn lệnh theo P-B42.

- **Làn** B · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #586 đã duyệt 22/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** [P-M45](P-M45-module-off-khi-tinh-nang-tat.md) (mã `module.off` khi tính năng tắt), [P-M35](P-M35-codec-goi-timeline.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (registry codec chung của adapter) ([P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-M21](P-M21-timeline-phan-canh-co-neo.md) đã gộp); **Mở khóa** P-B48 (dự kiến)

## Mục lục đọc

**10 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B43`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 90–100 | 90–100 | 300 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 25–130 | 25–130 | 370 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 212–345 | 212–345 | 544 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 13–140 | 13–140 | 431 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 25–56 | 25–56 | 166 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 440–509 | 440–509 | 187 |
| 7 | `src-tauri/src/wiki.rs` | dòng 1–40 | 1–40 | 98 |
| 8 | `src-tauri/src/backup.rs` | dòng 35–55 | 35–55 | 81 |
| 9 | `src-tauri/src/tests/wiki.rs` | dòng 143–223 | 143–223 | 229 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/exchange/mod.rs` | dòng 46–95 | 46–95 | 159 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả mở Timeline của Truyện A khi chưa có Timeline, tạo cảnh dự kiến «Trả kiếm» trong Chưa phân bổ (Timeline chính tạo cùng lượt), dời cảnh vào Quyển 1, sửa tóm tắt, tạo Arc «Trả kiếm», thêm cảnh vào Arc, Lưu trữ rồi khôi phục cảnh, qua mười một lệnh Tauri sinh kiểu TS. Sao lưu rồi phục hồi qua adapter giữ cảnh và Arc (codec `m04_tl` đã đăng ký).

## Điểm nối

- Ca dùng sẵn có: `read_timeline` (`view.rs`); `list_timelines` (`timeline.rs`); `create_scene`, `create_story_scene`, `update_scene`, `move_scene`, `archive_scene`, `restore_scene` (`scene.rs`); `create_arc`, `update_arc`, `add_arc_member`, `remove_arc_member` (`arc.rs`).
- Khuôn lệnh theo [P-B42](P-B42-lenh-tauri-wiki.md): Req/Res và hàm lệnh ở `m02_wiki/commands.rs`, adapter một dòng ở `src-tauri/src/wiki.rs`, bộ thử IPC ở `src-tauri/src/tests/wiki.rs`.
- Codec `m04_tl` của P-M35 → registry chung của adapter do P-B24 dựng.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M4, đăng ký lệnh và codec), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m04_tl/` chỉ thêm tệp `commands.rs` (hàm lệnh Req → Res gọi ca dùng sẵn có) (ngoại lệ làn D, ghi lý do trong PR). Không SQL, không nghiệp vụ ở adapter; không đổi ca dùng. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `cargo test` (sinh kiểu) **rồi** `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts`; kiểu phụ không đặt tên kết thúc bằng `Req` hay `Res` (`tools/check_generated_ts.py` chặn) (sửa 21/12, mô phỏng #505).

## Hợp đồng

- Mười một lệnh ở `lenh_nen_v0.toml` dòng 90–100; tên kiểu PascalCase. Mutation có `op_id`; Res không có dữ liệu là `{}`.
- `tl_scene_create`: Req `{ op_id, context_id, timeline_id?, timeline_name?, fields, position }`. Có `timeline_id` thì `create_scene`; không thì `create_story_scene` với `timeline_name` (chữ do giao diện dịch qua `t()`, bắt buộc khi thiếu `timeline_id`, thiếu thì `input.invalid`). `op_id` là ID cảnh; Res `{ scene_id }`.
- **Res của `tl_view_get`, `tl_timeline_list`:** chiếu đủ các trường của lõi, trải `TimelineKey` thành `context_id` và `timeline_id`, `kind` là `"story"` hoặc `"standalone"`. Bỏ `plan_sort_key`: danh sách đã xếp sẵn, `tl_scene_move` dùng `before_scene_id`.
- `tl_scene_update`: Req `{ op_id, context_id, scene_id, title, summary, type_code }`, thay **cả ba** trường vì `update_scene` ghi đè cả ba. `summary`, `type_code` phải có mặt; `null` là xóa. Giao diện sửa một trường thì gửi lại hai trường kia. Lệnh đặt `type_code` qua `update_scene` (lõi kiểm loại có trong danh mục của Truyện); giao diện lấy danh sách loại từ `scene_types` của `tl_view_get`; `type_code` lạ trả lỗi đi nguyên từ lõi.
- `tl_arc_update`: Req `{ op_id, context_id, arc_id, title, color }`, thay cả tên và màu vì `update_arc` ghi đè cả hai; không có mốc mở, đóng.
- `tl_scene_update`, `tl_scene_move`, `tl_arc_update`: Req có `op_id`; lõi không lưu `op_id`, gửi lại cùng nội dung cho cùng kết quả (như P-B45).
- `tl_scene_archive`, `tl_scene_restore`: Req `{ op_id, context_id, scene_id }`.
- `tl_arc_member_add` truyền `op_id` xuống làm `member_id`. `tl_arc_member_add`, `tl_arc_member_remove`: đích theo `ArcTarget` gắn thẻ ngoài, chữ thường (`{scene: id}` hoặc `{chapter: id}`).
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `module.off` kèm `detail = "tl.lin"` khi Timeline tắt, sau P-M45).

**Chốt 21/12** (mô phỏng #505, chủ dự án đồng ý 09:03):

- `tl_scene_restore` (sửa 22/12, TL): gửi `op_id` **mới** như mọi mutation. Lõi tự tìm lượt Lưu trữ của cảnh (`n1_vault/archive.rs` `restore` qua `archived_items`) rồi ghi một lượt `restore` cho `op_id` này; gửi lại cùng `op_id` cho cùng kết quả, không lỗi. Gửi `op_id` của lượt Lưu trữ thì lõi trả `conflict.state` vì `op_id` đó đã thuộc lượt khác. Giao diện không cần đọc ID lượt Lưu trữ.
- `tl_arc_member_remove`: Req có `op_id` theo quy ước lệnh, lõi không nhận nên không truyền xuống; gửi lại cho cùng kết quả.
- `tl_scene_create`: không có `timeline_id` mà `timeline_name` thiếu, rỗng hoặc chỉ khoảng trắng trả `input.invalid` (`timeline_name`). Có cả `timeline_id` lẫn `timeline_name` thì bỏ qua `timeline_name`. `tl_arc_create` trả `{ arc_id }`.
- `conflict.state` (không còn dùng cho Timeline tắt sau P-M45) có: `op_id` đã dùng cho Timeline khác, hết khe chèn, cảnh không còn ở lượt Lưu trữ cũ; giao diện xét `detail`.

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [x] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [x] Mười một lệnh ở adapter
- [x] Đăng ký codec `m04_tl` và ca sao lưu, phục hồi (phần duy nhất cần P-M35)
- [x] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu chạy qua lệnh, kết quả khớp ca dùng lõi.
- [x] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi. Hai lệnh đọc chạy cả khi Timeline tắt nên ca lỗi là `notfound.object`; `tl_arc_member_remove` dùng Arc không tồn tại, vì gỡ một cặp không có vẫn đạt.
- [x] `tl_scene_update` với `type_code` là `null`: loại bị xóa; gửi thiếu hẳn `summary`: lỗi, cảnh không đổi.
- [x] `tl_scene_create` gửi lại cùng `op_id`: một cảnh, một Timeline chính.
- [x] Lưu trữ cảnh rồi `tl_scene_restore` với `op_id` mới: cảnh hoạt động lại; gửi lại cùng `op_id`: không lỗi, không ghi thêm.
- [x] Sao lưu rồi phục hồi qua adapter giữ cảnh, Arc, thành viên Arc.
- [x] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh. (PR #765, duyệt vòng 1 Đạt, CI xanh, gộp `bfe134b` 24/12)

## Không làm

Phần cảnh, neo, Cần gắn lại, tách cảnh, danh mục loại cảnh (tạo, sửa loại tự đặt), đổi tên Timeline: phiếu lệnh sau; mốc mở và đóng của Arc (09 «mốc mở/khép nếu có»): cần ca dùng mới, phiếu lệnh sau; đổi trạng thái và làn của cảnh, lọc bảng Timeline theo Quyển (`update_scene`, `read_timeline` chưa có): phiếu lệnh sau; nối giao diện (P-B48).

## Bàn giao

- **Đã đọc** 12/12 mục bước `bat-dau`, 1/1 `ma-rust`, 10/10 mục phiếu, báo cáo mô phỏng #586. Đọc thêm: phần đầu `m04_tl/mod.rs`, `timeline.rs` và `read_timeline` (chữ ký, kiểu cần chiếu); `src-tauri/src/translation.rs` (cách xử lý lỗi giải mã đã có).
- **Đã xong** mười một lệnh `tl_*` ở `m04_tl/commands.rs`, adapter một dòng ở `src-tauri/src/timeline.rs`, codec `m04_tl` ở registry chung, kiểu TS sinh lại. Không đổi ca dùng, hợp đồng hay DDL.
- **Kiểm** 18 ca IPC ở `src-tauri/src/tests/timeline.rs`: đỏ cả 18 khi chưa có lệnh. Nối lệnh nhưng chưa đăng ký codec thì ca sao lưu vẫn đỏ (`missing_codec`), đăng ký xong thì xanh. Kết quả bộ kiểm đầy đủ ghi ở PR.
- **Chọn hẹp nhất khi phiếu không nói rõ**
  - `color` của `tl_arc_update`, và `volume_id`, `before_scene_id` của `position`, phải có mặt (`null` được), như `summary` và `type_code`. Thiếu trường thì báo lỗi, không xóa màu hay dời cảnh về Chưa phân bổ ngoài ý muốn.
  - Khi tạo, `summary`, `type_code` và `color` bỏ trống được.
  - Thiếu hẳn một trường bắt buộc: Tauri trả lỗi giải mã dạng chuỗi, không phải `AppError`, như các lệnh khác viết theo khuôn P-B42. Cảnh không đổi.
- **Còn mở** nối giao diện (P-B48); các việc ở mục Không làm.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ hay ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không có.
