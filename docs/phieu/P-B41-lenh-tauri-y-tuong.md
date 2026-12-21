# P-B41 · Lệnh Tauri của Ý tưởng (phần ghi nhanh, thẻ, vòng đời)

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Ý tưởng (P-B46, dự kiến), `lenh_nen_v0.toml` (mười lệnh `idea_*` thêm 20/12), [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12) theo lệnh chủ dự án 20/12 20:56. Theo quy tắc «codec gói trước lệnh ghi» (`phieu-viec.md`) phiếu chờ [P-M32](P-M32-codec-y-tuong-trong-goi.md). Phần Dùng chung, sao chép, lượt dùng và đặt theo Quyển để phiếu lệnh sau (lối Dùng chung còn chờ [P-A37](P-A37-dau-nguon-va-tham-chieu-dung-chung-qua-goi.md)). Sửa 21/12 theo báo cáo định kì 04:30: `idea_update` theo revision, `idea_list` ở mục Lưu trữ. Sửa 21/12 theo mô phỏng #503 (nhóm 2): helper đọc một lượt cho `idea_get`, kiểu Req/Res riêng. Sửa 21/12 theo mô phỏng #503 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo lựa chọn C1 (chủ dự án 13:54): chờ P-M45, tính năng tắt trả `module.off`.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M45](P-M45-module-off-khi-tinh-nang-tat.md) (mã `module.off` khi tính năng tắt), [P-M32](P-M32-codec-y-tuong-trong-goi.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (registry codec chung của adapter) ([P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) đã gộp); **Mở khóa** P-B46 (dự kiến)

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B41`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 69–78 | 69–78 | 282 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 36–130 | 36–130 | 415 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 100–145 | 100–145 | 151 |
| 4 | `src-tauri/src/library.rs` | dòng 1–60 | 1–60 | 145 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả ghi nhanh một ý, sửa, gắn thẻ mới tạo, đổi vòng đời sang Giữ, tìm theo chữ, Lưu trữ rồi khôi phục, qua mười lệnh Tauri sinh kiểu TS. Sao lưu rồi phục hồi qua adapter giữ ý tưởng (codec `m01_idea` đã đăng ký).

## Điểm nối

- Ca dùng sẵn có: `create_idea`, `edit_idea`, `read_idea`, `list_ideas`, `search_ideas` (`ideas.rs`, `search.rs`); `set_idea_lifecycle`, `archive_idea`, `restore_idea` (`lifecycle.rs`); `list_tags`, `create_tag`, `link_tag`, `tags_for_idea` (`tags.rs`); `summarize_idea_uses` (`uses.rs`).
- Khuôn lệnh: hàm lệnh nhận Req, trả Res ở lõi (`n2_library::lib_story_create`), adapter một dòng (`src-tauri/src/library.rs`).
- Codec `m01_idea` của P-M32 → registry chung của adapter do P-B24 dựng.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M1, đăng ký lệnh và codec), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m01_idea/` thêm tệp `commands.rs` (hàm lệnh Req → Res gọi ca dùng sẵn có) (ngoại lệ làn D, ghi lý do trong PR). Để `idea_get` đọc trong một lượt đọc (sửa 21/12, mô phỏng #503): được mở `read_record` của `ideas.rs` thành `pub(super)` và tách phần thân của `summarize_idea_uses` (`uses.rs`) thành hàm `pub(super)` nhận `&Connection`; hành vi ca dùng không đổi. `IdeaGetRes` không lặp `tags` bên trong `idea`. Không SQL, không nghiệp vụ ở adapter. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #503).

## Hợp đồng

- Mười lệnh ở `lenh_nen_v0.toml` dòng 69–78; tên kiểu là tên lệnh PascalCase (`IdeaCreateReq`, `IdeaCreateRes`…). Mutation có `op_id`; Res không có dữ liệu là object rỗng `{}`.
- `idea_create`: Req theo `CreateIdea` (phạm vi, tiêu đề tùy chọn, nội dung), `op_id` là ID ý; Res `{ idea_id }`. Gửi lại cùng `op_id` trả cùng ID (khuôn `create_idea`).
- `idea_update`: Req `{ op_id, idea_id, expected_rev, expected_title, title?, body }` theo `EditIdea`; Res `{ revision_id }` là revision vừa ghi, giao diện dùng làm `expected_rev` cho lần lưu kế. Revision đã cũ trả `conflict.stale`; tiêu đề trong kho khác `expected_title` hoặc ý không có Doc nội dung trả `conflict.state` (lõi).
- `idea_get`: Res `{ idea, tags, use_summary }` đọc trong một lượt đọc của hàm lệnh; `idea` gồm `revision_id` hiện hành và tiêu đề đã lưu (hai giá trị kỳ vọng cho `idea_update`).
- `idea_list`: Req theo `ListIdeas` thêm `text?`; có `text` khác rỗng thì gọi `search_ideas`, không thì `list_ideas`; Res `{ items: IdeaSummary[] }`. `archived = true` kèm `text` trả danh sách rỗng như `search_ideas` (Lưu trữ dùng lối liệt kê riêng); giao diện ẩn ô tìm ở mục Lưu trữ.
- `idea_archive`, `idea_restore`: Req `{ op_id, idea_id, reason? }` dựng `ArchiveOperation`.
- `idea_tag_link`: Req `{ op_id, idea_id, tag_id, linked }`.
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `conflict.stale` của `idea_update`, `module.off` kèm `detail` là `idea.quick` hoặc `idea.review` khi tính năng tắt, sau P-M45).
- Đăng ký `m01_idea` vào `CodecRegistry` và `RestoreCodecRegistry` chung (một dòng mỗi bên).

**Chốt 21/12** (mô phỏng #503, chủ dự án đồng ý 09:03):

- Res: `IdeaTagListRes { tags }`, `IdeaTagCreateRes { tag }`; `IdeaListReq.limit` kiểu `u32`, bằng 0 trả `input.invalid`.
- Lỗi đi nguyên còn gồm `notfound.archived` (sửa hoặc gắn thẻ ý đã Lưu trữ).

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [ ] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [ ] Mười lệnh ở adapter, đăng ký codec
- [ ] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu chạy qua lệnh, kết quả khớp ca dùng lõi.
- [ ] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi.
- [ ] `idea_create` gửi lại cùng `op_id`: một ý.
- [ ] `idea_update` hai lần liền, lần sau dùng `revision_id` vừa trả: đạt; dùng revision cũ: `conflict.stale`.
- [ ] `idea_list` với `archived = true` và `text`: danh sách rỗng, không lỗi.
- [ ] Sao lưu rồi phục hồi qua adapter giữ ý, thẻ, vòng đời.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dùng chung, sao chép, lượt dùng theo đích, đặt theo Quyển, đổi tên và gỡ thẻ, duyệt thẻ (P-M26): phiếu lệnh sau; giao diện (P-B46).

## Bàn giao
