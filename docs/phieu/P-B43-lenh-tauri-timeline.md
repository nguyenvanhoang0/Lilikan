# P-B43 · Lệnh Tauri của Timeline (phần cảnh dự kiến và Arc)

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Timeline (P-B48, dự kiến), `lenh_nen_v0.toml` (mười một lệnh `tl_*` thêm 20/12), [P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-M21](P-M21-timeline-phan-canh-co-neo.md).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12) theo lệnh chủ dự án 20/12 20:56. Theo quy tắc «codec gói trước lệnh ghi» (`phieu-viec.md`) phiếu chờ [P-M35](P-M35-codec-goi-timeline.md). Phần cảnh, neo, Cần gắn lại và tách cảnh để phiếu lệnh sau (cần chọn vùng từ editor). Sửa 21/12 theo báo cáo định kì 04:30: `tl_arc_update` không có mốc mở, đóng. Sửa 21/12 theo mô phỏng #505: `tl_scene_update` chỉ sửa tiêu đề, tóm tắt, loại; `tl_view_get` chưa lọc theo Quyển. Sửa 21/12 theo mô phỏng #505 (nhóm 2): kiểu Req/Res riêng, `pub mod commands;`, sinh lại TS. Sửa 21/12 theo mô phỏng #505 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: `tl_scene_update` đặt được loại cảnh; Không làm chỉ còn danh mục loại cảnh. Sửa 21/12 theo lựa chọn C1 (chủ dự án 13:54): chờ P-M45, Timeline tắt trả `module.off`. Sửa 22/12 (TL) theo mục 🔴 của PR #532 đã đối chiếu với main `63741d6`.

- **Làn** B · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M45](P-M45-module-off-khi-tinh-nang-tat.md) (mã `module.off` khi tính năng tắt), [P-M35](P-M35-codec-goi-timeline.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (registry codec chung của adapter) ([P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-M21](P-M21-timeline-phan-canh-co-neo.md) đã gộp); **Mở khóa** P-B48 (dự kiến)

## Mục lục đọc

**4 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B43`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 89–99 | 89–99 | 297 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 30–130 | 30–130 | 340 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 100–145 | 100–145 | 151 |
| 4 | `src-tauri/src/library.rs` | dòng 1–60 | 1–60 | 145 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả mở Timeline của Truyện A khi chưa có Timeline, tạo cảnh dự kiến «Trả kiếm» trong Chưa phân bổ (Timeline chính tạo cùng lượt), dời cảnh vào Quyển 1, sửa tóm tắt, tạo Arc «Trả kiếm», thêm cảnh vào Arc, Lưu trữ rồi khôi phục cảnh, qua mười một lệnh Tauri sinh kiểu TS. Sao lưu rồi phục hồi qua adapter giữ cảnh và Arc (codec `m04_tl` đã đăng ký).

## Điểm nối

- Ca dùng sẵn có: `read_timeline` (`view.rs`); `list_timelines` (`timeline.rs`); `create_scene`, `create_story_scene`, `update_scene`, `move_scene`, `archive_scene`, `restore_scene` (`scene.rs`); `create_arc`, `update_arc`, `add_arc_member`, `remove_arc_member` (`arc.rs`).
- Khuôn lệnh: hàm lệnh nhận Req, trả Res ở lõi (`n2_library::lib_story_create`), adapter một dòng.
- Codec `m04_tl` của P-M35 → registry chung của adapter do P-B24 dựng.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M4, đăng ký lệnh và codec), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m04_tl/` chỉ thêm tệp `commands.rs` (hàm lệnh Req → Res gọi ca dùng sẵn có) (ngoại lệ làn D, ghi lý do trong PR). Không SQL, không nghiệp vụ ở adapter; không đổi ca dùng. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #505).

## Hợp đồng

- Mười một lệnh ở `lenh_nen_v0.toml` dòng 89–99; tên kiểu PascalCase. Mutation có `op_id`; Res không có dữ liệu là `{}`.
- `tl_scene_create`: Req `{ op_id, context_id, timeline_id?, timeline_name?, fields, position }`. Có `timeline_id` thì `create_scene`; không thì `create_story_scene` với `timeline_name` (chữ do giao diện dịch qua `t()`, bắt buộc khi thiếu `timeline_id`, thiếu thì `input.invalid`). `op_id` là ID cảnh; Res `{ scene_id }`.
- `tl_scene_update` đặt `type_code` qua `update_scene` (lõi kiểm loại có trong danh mục của Truyện); giao diện lấy danh sách loại từ `scene_types` của `tl_view_get`; `type_code` lạ trả lỗi đi nguyên từ lõi.
- `tl_arc_update`: Req `{ op_id, context_id, arc_id, title, color }`, thay cả tên và màu vì `update_arc` ghi đè cả hai; không có mốc mở, đóng.
- `tl_scene_update`, `tl_scene_move`, `tl_arc_update`: Req có `op_id`; lõi không lưu `op_id`, gửi lại cùng nội dung cho cùng kết quả (như P-B45).
- `tl_scene_archive`, `tl_scene_restore`: Req `{ op_id, context_id, scene_id }`.
- `tl_arc_member_add`, `tl_arc_member_remove`: đích theo `ArcTarget` gắn thẻ ngoài, chữ thường (`{scene: id}` hoặc `{chapter: id}`).
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `module.off` kèm `detail = "tl.lin"` khi Timeline tắt, sau P-M45).

**Chốt 21/12** (mô phỏng #505, chủ dự án đồng ý 09:03):

- `tl_scene_restore` (sửa 22/12, TL): gửi `op_id` **mới** như mọi mutation. Lõi tự tìm lượt Lưu trữ của cảnh (`n1_vault/archive.rs` `restore` qua `archived_items`) rồi ghi một lượt `restore` cho `op_id` này; gửi lại cùng `op_id` cho cùng kết quả, không lỗi. Gửi `op_id` của lượt Lưu trữ thì lõi trả `conflict.state` vì `op_id` đó đã thuộc lượt khác. Giao diện không cần đọc ID lượt Lưu trữ.
- `tl_arc_member_remove`: Req có `op_id` theo quy ước lệnh, lõi không nhận nên không truyền xuống; gửi lại cho cùng kết quả.
- `tl_scene_create`: không có `timeline_id` mà `timeline_name` thiếu, rỗng hoặc chỉ khoảng trắng trả `input.invalid` (`timeline_name`). `tl_arc_create` trả `{ arc_id }`.
- `conflict.state` (không còn dùng cho Timeline tắt sau P-M45) có: `op_id` đã dùng cho Timeline khác, hết khe chèn, cảnh không còn ở lượt Lưu trữ cũ; giao diện xét `detail`.

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [ ] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [ ] Mười một lệnh ở adapter, đăng ký codec
- [ ] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu chạy qua lệnh, kết quả khớp ca dùng lõi.
- [ ] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi.
- [ ] `tl_scene_create` gửi lại cùng `op_id`: một cảnh, một Timeline chính.
- [ ] Lưu trữ cảnh rồi `tl_scene_restore` với `op_id` mới: cảnh hoạt động lại; gửi lại cùng `op_id`: không lỗi, không ghi thêm.
- [ ] Sao lưu rồi phục hồi qua adapter giữ cảnh, Arc, thành viên Arc.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Phần cảnh, neo, Cần gắn lại, tách cảnh, danh mục loại cảnh (tạo, sửa loại tự đặt), đổi tên Timeline: phiếu lệnh sau; mốc mở và đóng của Arc (09 «mốc mở/khép nếu có»): cần ca dùng mới, phiếu lệnh sau; đổi trạng thái và làn của cảnh, lọc bảng Timeline theo Quyển (`update_scene`, `read_timeline` chưa có): phiếu lệnh sau; giao diện (P-B48).

## Bàn giao
