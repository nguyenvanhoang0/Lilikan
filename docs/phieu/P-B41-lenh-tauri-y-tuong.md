# P-B41 · Lệnh Tauri của Ý tưởng (phần ghi nhanh, thẻ, vòng đời)

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Ý tưởng (P-B46, dự kiến), `lenh_nen_v0.toml` (mười lệnh `idea_*` thêm 20/12), [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12) theo lệnh chủ dự án 20/12 20:56. Theo quy tắc «codec gói trước lệnh ghi» (`phieu-viec.md`) phiếu chờ [P-M32](P-M32-codec-y-tuong-trong-goi.md). Phần Dùng chung, sao chép, lượt dùng và đặt theo Quyển để phiếu lệnh sau (lối Dùng chung còn chờ [P-A37](P-A37-dau-nguon-va-tham-chieu-dung-chung-qua-goi.md)). Sửa 21/12 theo báo cáo định kì 04:30: `idea_update` theo revision, `idea_list` ở mục Lưu trữ. Sửa 21/12 theo mô phỏng #503 (nhóm 2): helper đọc một lượt cho `idea_get`, kiểu Req/Res riêng. Sửa 21/12 theo mô phỏng #503 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo lựa chọn C1 (chủ dự án 13:54): chờ P-M45, tính năng tắt trả `module.off`. Sửa 22/12 (TL) theo mô phỏng #585, chủ dự án đồng ý 20:03: nối nguồn tìm tách sang [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md), khuôn lệnh theo P-B42, danh sách lỗi theo lệnh.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M32](P-M32-codec-y-tuong-trong-goi.md) đã gộp 22/12 #394, codec; [P-M45](P-M45-module-off-khi-tinh-nang-tat.md) (mã `module.off` khi tính năng tắt), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (registry codec chung của adapter), [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) đã gộp); **Mở khóa** P-B46 (dự kiến)

## Mục lục đọc

**10 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B41`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 69–78 | 69–78 | 282 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 36–130 | 36–130 | 415 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 205–310 | 205–310 | 435 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 202–219 | 202–219 | 69 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/lifecycle.rs` | dòng 19–86 | 19–86 | 285 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 1–80 | 1–80 | 241 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 440–509 | 440–509 | 187 |
| 8 | `src-tauri/src/wiki.rs` | dòng 1–30 | 1–30 | 80 |
| 9 | `src-tauri/src/backup.rs` | dòng 35–54 | 35–54 | 77 |
| 10 | `src-tauri/src/tests/wiki.rs` | dòng 13–36 | 13–36 | 54 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả ghi nhanh một ý, sửa, gắn thẻ mới tạo, đổi vòng đời sang Giữ, tìm theo chữ, Lưu trữ rồi khôi phục, qua mười lệnh Tauri sinh kiểu TS. Sao lưu rồi phục hồi qua adapter giữ ý tưởng (codec `m01_idea` đã đăng ký).

## Điểm nối

- Ca dùng sẵn có: `create_idea`, `edit_idea`, `read_idea`, `list_ideas`, `search_ideas` (`ideas.rs`, `search.rs`); `set_idea_lifecycle`, `archive_idea`, `restore_idea` (`lifecycle.rs`); `list_tags`, `create_tag`, `link_tag`, `tags_for_idea` (`tags.rs`); `summarize_idea_uses` (`uses.rs`).
- Khuôn lệnh theo [P-B42](P-B42-lenh-tauri-wiki.md): Req/Res và hàm lệnh ở `m02_wiki/commands.rs`, adapter một dòng ở `src-tauri/src/wiki.rs`, bộ thử IPC ở `src-tauri/src/tests/wiki.rs`.
- Codec: `IdeaPackageCodec` (`lilikan_core::modules::m01_idea`) → `package_codecs()` ở `src-tauri/src/backup.rs`.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M1, đăng ký lệnh và codec), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m01_idea/` thêm tệp `commands.rs` (hàm lệnh Req → Res gọi ca dùng sẵn có) (ngoại lệ làn D, ghi lý do trong PR). Để `idea_get` đọc trong một lượt đọc (sửa 21/12, mô phỏng #503): dùng `read_record` của `ideas.rs` (đã `pub(super)` từ P-M26) và tách phần thân của `summarize_idea_uses` (`uses.rs`) thành hàm `pub(super)` nhận `&Connection`; hành vi ca dùng không đổi. `IdeaGetRes` không lặp `tags` bên trong `idea`. Không SQL, không nghiệp vụ ở adapter. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; kiểu phụ đặt tên có tiền tố `Idea` (`IdeaTag`, không `Tag`) và không kết thúc bằng `Req` hay `Res`, vì kiểu TS sinh ra nằm chung một thư mục và `tools/check_generated_ts.py` chặn hai đuôi này; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #503).

## Hợp đồng

- Mười lệnh ở `lenh_nen_v0.toml` dòng 69–78; tên kiểu là tên lệnh PascalCase (`IdeaCreateReq`, `IdeaCreateRes`…). Mutation có `op_id`; Res không có dữ liệu là object rỗng `{}`.
- `idea_create`: Req theo `CreateIdea` (phạm vi, tiêu đề tùy chọn, nội dung), `op_id` là ID ý; Res `{ idea_id }`. Gửi lại cùng `op_id` trả cùng ID (khuôn `create_idea`).
- `idea_update`: Req `{ op_id, idea_id, expected_rev, expected_title, title?, body }` theo `EditIdea`; Res `{ revision_id }` là revision vừa ghi, giao diện dùng làm `expected_rev` cho lần lưu kế. Revision đã cũ trả `conflict.stale`; tiêu đề trong kho khác `expected_title` hoặc ý không có Doc nội dung trả `conflict.state` (lõi).
- `idea_get`: Res `{ idea, tags, use_summary }` đọc trong một lượt đọc của hàm lệnh; `idea` gồm `revision_id` hiện hành và tiêu đề đã lưu (hai giá trị kỳ vọng cho `idea_update`; không lấy tên hiển thị của danh sách). `revision_id` trống khi ý cũ không có Doc nội dung.
- `idea_list`: Req theo `ListIdeas` thêm `text?`; có `text` khác rỗng thì gọi `search_ideas`, không thì `list_ideas`; Res `{ items: IdeaSummary[] }`. `archived = true` kèm `text` trả danh sách rỗng như `search_ideas` (Lưu trữ dùng lối liệt kê riêng); giao diện ẩn ô tìm ở mục Lưu trữ.
- `idea_archive`, `idea_restore`: Req `{ op_id, idea_id, reason? }` dựng `ArchiveOperation`.
- `idea_tag_link`: Req `{ op_id, idea_id, tag_id, linked }`.
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `conflict.stale` của `idea_update`, `module.off` kèm `detail` là `idea.quick` hoặc `idea.review` khi tính năng tắt, sau P-M45).
- **Lỗi theo lệnh:** ba lệnh đọc (`idea_get`, `idea_list`, `idea_tag_list`) không trả `module.off`. `idea_create` trả `conflict.state` khi `op_id` đã dùng cho nội dung khác. `idea_tag_link` trả `conflict.state` khi thẻ khác phạm vi. `idea_lifecycle_set` trên ý đã Lưu trữ trả `conflict.state`, khác `notfound.archived` của sửa và gắn thẻ: giữ nguyên lõi, giao diện P-B46 ẩn nút vòng đời ở mục Lưu trữ.
- Đăng ký codec bằng một dòng `register(&mut capture, &mut restore, &IdeaPackageCodec)?;` trong `package_codecs()` (`src-tauri/src/backup.rs`).

**Chốt 21/12** (mô phỏng #503, chủ dự án đồng ý 09:03):

- Res: `IdeaTagListRes { tags }`, `IdeaTagCreateRes { tag }`; `IdeaListReq.limit` kiểu `u32`, bằng 0 trả `input.invalid`.
- Lỗi đi nguyên còn gồm `notfound.archived` (sửa hoặc gắn thẻ ý đã Lưu trữ).

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [x] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [x] Mười lệnh ở adapter, đăng ký codec
- [x] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu chạy qua lệnh, kết quả khớp ca dùng lõi.
- [x] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi. Bộ thử bật `m01_idea` mức `Adv`, vì đổi vòng đời cần `idea.review`.
- [x] Tìm theo tiêu đề và theo thẻ ra đúng ý, trong bộ thử IPC chốt sổ có `IdeaSearchProjector`.
- [x] Ý có tiêu đề toàn khoảng trắng: `idea_get` rồi `idea_update` bằng giá trị vừa đọc thì đạt.
- [x] `idea_create` gửi lại cùng `op_id`: một ý.
- [x] `idea_update` hai lần liền, lần sau dùng `revision_id` vừa trả: đạt; dùng revision cũ: `conflict.stale`.
- [x] `idea_list` với `archived = true` và `text`: danh sách rỗng, không lỗi.
- [x] Sao lưu rồi phục hồi qua adapter giữ ý, thẻ, vòng đời.
- [x] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh. (PR #594, duyệt Đạt vòng 1, CI 5/5, gộp `2a07e77` 23/12)

## Không làm

Dùng chung, sao chép, lượt dùng theo đích, đặt theo Quyển, đổi tên và xóa hẳn thẻ (`rename_tag`, `remove_tag`), duyệt thẻ (P-M26): phiếu lệnh sau; đăng ký `IdeaSearchProjector` vào app đang chạy ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md)); giao diện (P-B46).

## Bàn giao

- **Đã đọc 12/12 mục bước + 10/10 mục phiếu**, Rust 1/1, TypeScript 1/1. Đọc thêm phạm vi trong SO_HUU, mẫu PR, tên và lỗi trong danh mục, cấu hình ts-rs để kiểm kiểu số. Xem M1 `mod.rs` (lỗi phạm vi), `tags.rs`, `search.rs` (chữ ký và nhánh chữ trống), N5 `index.rs` (chốt sổ một lần), bộ thử M1 và `tests/wiki.rs` (dựng kho, tìm và phục hồi). Xem phần cài đặt và lệnh kiểm của công cụ vì máy thiếu sudo và Cargo.
- **Đã xong** mười lệnh, kiểu TS và đăng ký codec cả hai chiều. Chi tiết, thẻ và số đích dùng chung một lượt đọc. Sửa dùng tiêu đề lưu và revision. Lệnh ghi giữ lỗi và cách gửi lại của M1.
- **Kiểm** 14 ca IPC đỏ trước, xanh sau. Bộ Rust đầy đủ đạt 1.848 ca, bỏ qua 4 ca theo cấu hình. Đạt fmt, Clippy, kiểm SQLite, hợp đồng, mọi check_*.py, pnpm check, lint, format:check và Node. Lượt nhanh quá 900 giây ở cargo test, lượt đầy đủ chạy riêng đạt.
- **Tự kiểm** Đã đọc các quyết định trên phiếu và PR. Ca đỏ chạm IPC thiếu lệnh và bản ghi gói bị thiếu. Đã sửa tại đăng ký lệnh, codec và điểm đọc chung. Không thấy hành vi đã chốt còn thiếu trong phạm vi.
- **Còn mở** P-B87 đăng ký nguồn tìm khi chạy ứng dụng. Mục Nên sửa của vòng 1 (ca lọc thẻ kèm phân trang qua IPC) để phiếu dọn dẹp. P-B46 nối giao diện.
- **Tiêu hao** 1 phiên. Hệ thống không hiển thị % hạn mức 5 giờ trước → sau hoặc mức ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không có.
