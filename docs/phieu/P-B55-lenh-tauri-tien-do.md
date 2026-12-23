# P-B55 · Lệnh Tauri của Tiến độ và đăng kỳ

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Tiến độ (P-B49, dự kiến), `lenh_nen_v0.toml` (mười lệnh `pub_*` thêm 20/12), [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md), [P-M39](P-M39-tien-do-trung-gio-dang.md).
- **Bản sửa của** Không có. Tách từ dự kiến P-B44 (17/12, «Hành trình viết và Tiến độ») khi viết 20/12 theo lệnh chủ dự án 20:56: Tiến độ chờ codec M9 theo quy tắc «codec gói trước lệnh ghi» (`phieu-viec.md`), Hành trình viết thì không. Sửa 21/12 theo báo cáo định kì 06:30: Req của `pub_record_list`, nhiều đích để phiếu Nâng cao. Sửa 21/12 theo mô phỏng #508 (nhóm 2): ngoại lệ `progress_id` ở `n2_library/progress.rs`, kiểu Req/Res riêng. Sửa 21/12 theo mô phỏng #508 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: tra `progress_id = op_id` trước `confirm_progress`. Sửa 22/12 (TL): dòng lệnh 115–124 (lệch một dòng từ 21/12). Sửa 22/12 (TL) theo mô phỏng #589, chốt trên PR đó 20:25: trường so khi gửi lại, Req trải phẳng, ca 60/48/32 gieo hai mốc đầu qua lõi.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #589 đã duyệt 22/12 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M36](P-M36-codec-goi-tien-do-dang-ky.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (registry codec chung của adapter) ([P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md), [P-M39](P-M39-tien-do-trung-gio-dang.md) đã gộp); **Mở khóa** P-B49 (dự kiến, cùng P-B44)

## Mục lục đọc

**9 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B55`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 115–124 | 115–124 | 266 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/targets.rs` | dòng 15–100 | 15–100 | 339 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 20–225 | 20–225 | 703 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 100–145 | 100–145 | 151 |
| 5 | `src-tauri/src/library.rs` | dòng 1–60 | 1–60 | 145 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 12–53 | 12–53 | 184 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 16–33 | 16–33 | 85 |
| 8 | `src-tauri/src/backup.rs` | dòng 35–54 | 35–54 | 77 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 68–102 | 68–102 | 141 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả tạo đích «Wattpad» cho Truyện A (thành mặc định), xác nhận Chương 1 sẵn sàng ở revision r5, ghi lần đăng Chương 1 chưa gắn bản rồi gắn r5, xem kho Chương chờ đăng (ca 60/48/32 của P-M24) và danh sách lần đăng, qua mười lệnh Tauri sinh kiểu TS. Sao lưu rồi phục hồi qua adapter giữ đích, mức sẵn sàng và lần đăng (codec `m09_pub` đã đăng ký).

## Điểm nối

- Ca dùng sẵn có: `create_target`, `rename_target`, `default_target`, `set_default_target` (`targets.rs`); `confirm_readiness`, `revoke_readiness`, `record_publication`, `bind_publication` (`records.rs`); `list_publications`, `summarize_progress` (`summary.rs`).
- Khuôn lệnh: hàm lệnh nhận Req, trả Res ở lõi (`n2_library::lib_story_create`), adapter một dòng.
- Codec `m09_pub` của P-M36 → registry chung của adapter do P-B24 dựng.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M9, đăng ký lệnh và codec), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m09_pub/` thêm `commands.rs` (hàm lệnh, kiểu kèm `TS`) và sửa nhỏ `create_target`, `confirm_readiness`, `record_publication` để chống trùng theo `op_id` (ngoại lệ làn D, ghi lý do trong PR). Ngoại lệ làn A (sửa 21/12, mô phỏng #508): trong `crates/lilikan-core/src/foundation/n2_library/progress.rs` chỉ thêm trường `progress_id: Option<Uuid>` vào `ConfirmProgress` (trống thì sinh ID mới như hiện tại); sửa các chỗ dựng `ConfirmProgress` trong `n2_library/progress/tests.rs` và `m09_pub/tests.rs`, để `pub_readiness_confirm` dùng `op_id` làm `progress_id`; N2 vẫn là chủ ghi `work_progress`. Phiếu chạm hai phần: ghi lý do trong PR. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #508). Không SQL, không nghiệp vụ ở adapter.

## Hợp đồng

- Mười lệnh ở `lenh_nen_v0.toml` dòng 115–124; tên kiểu PascalCase. Mutation có `op_id`; Res không có dữ liệu là `{}`.
- **Chống trùng (MHT-06):** `pub_target_create`, `pub_record_add` dùng `op_id` làm ID mới (khuôn `create_profile`); `pub_readiness_confirm` gửi lại cùng `op_id` trả cùng `progress_id` (mức sẵn sàng là hàng `work_progress` của N2): `confirm_readiness` tra `work_progress` theo `progress_id = op_id` **trước** khi gọi `confirm_progress`; có hàng cùng nội dung thì trả ID đó và không ghi, kể cả khi hàng đã bị một lần xác nhận sau thu hồi (vì `replace_progress` thu hồi rồi chèn, gọi lại sẽ trùng khóa chính); khác nội dung thì `conflict.state`. Gửi lại cùng `op_id` khác nội dung trả `conflict.state`.
- **«Cùng nội dung» so dữ liệu của yêu cầu, không so trạng thái hiện hành:** `pub_target_create` so Truyện và tên; `pub_readiness_confirm` so ngữ cảnh, Chương, ngôn ngữ, đích và revision; `pub_record_add` so bốn trường phạm vi đó và danh sách (Doc, revision) theo thứ tự, danh sách trống nghĩa là chưa gắn bản. Ví dụ: xác nhận r5 rồi gửi lại cùng `op_id` với r6 → `conflict.state`.
- `pub_records` không có dòng `objects`: tra thẳng theo `publication_id = op_id` **trước mọi ghi**, kể cả trước khi xác nhận mốc Đã đăng; tra sau thì lượt gửi lại sinh mốc Đã đăng thứ hai.
- `pub_record_add`: Req `{ op_id, context_id, chapter_id, language_tag, target_id, revisions }`, `pub_readiness_confirm`: Req `{ op_id, context_id, chapter_id, language_tag, target_id, doc_id, revision_id }`, đều trải phẳng như `pub_record_list`. Người làm ghi đủ Req của mười lệnh vào mục này trước khi sinh kiểu. `revisions` rỗng là lần đăng chưa gắn bản; `pub_record_bind` chỉ nhận lần đăng chưa gắn bản (lỗi theo lõi).
- `pub_record_list`: Req `{ context_id, chapter_id, language_tag, target_id }` theo `PublicationScope` (lần đăng của một Chương ở một đích); Res `{ publications }`. Lần đăng chưa gắn bản của cả Truyện đọc từ `unbound_publications` của `pub_progress_get`.
- `pub_progress_get`: Req `{ context_id, language_tag, target_id }`; Res `ProgressSummary` bọc object.
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `conflict.state`; `module.off` khi tắt `lib.pub` chỉ áp cho bảy mutation, ba lệnh đọc vẫn trả dữ liệu). `pub_target_default_get` với Truyện lạ trả `{ target: null }` như lõi. Kiểu lồng trong `commands.rs` không mang đuôi `Req`, `Res` (`tools/check_generated_ts.py` chặn).

**Chốt 21/12** (mô phỏng #508, chủ dự án đồng ý 09:03):

- `pub_readiness_revoke`, `pub_record_bind`: Req có `op_id` theo quy ước, không lưu; gọi lại khi đã thu hồi hoặc đã gắn trả lỗi theo lõi. `pub_target_rename`, `pub_target_default_set` vốn cho cùng kết quả khi gọi lại.
- Tên trường Res: `{ target_id }` (`pub_target_create`), `{ target }` (`pub_target_default_get`, `null` khi chưa có), `{ progress_id }` (`pub_readiness_confirm`), `{ publication_id }` (`pub_record_add`), `{ publications }` (`pub_record_list`), `{ summary }` (`pub_progress_get`).
- Phiếu giữ Hạng Thường; cách chống trùng đã chốt ở Phạm vi sửa nên bỏ bước nộp kế hoạch phiên đầu.

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [ ] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [ ] Mười lệnh ở adapter, đăng ký codec
- [ ] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [ ] Xác nhận A (`op_id` 1), xác nhận B, gửi lại `op_id` 1: trả ID của A, không ghi, B vẫn hiện hành.
- [ ] Ca ở Mục tiêu: `draft_done` và `edited` gieo qua ca dùng lõi của N2 (lệnh của N2 thuộc [P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md)); Sẵn sàng, Đã đăng và tổng hợp đi qua lệnh. `pub_progress_get` trả 60 / 48 / 32 và 16 trong kho, bằng `summarize_progress` gọi trực tiếp.
- [ ] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi, trừ `pub_target_default_get` (không có ca lỗi ở lõi).
- [ ] Gửi lại ba lệnh tạo cùng `op_id`: không có bản thứ hai.
- [ ] Sao lưu rồi phục hồi qua adapter giữ đích, mức sẵn sàng, lần đăng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Edition, lịch đăng (chưa có ca dùng ghi); gỡ và đăng lại; nhiều đích (TD-03, Nâng cao): giao diện Cơ bản chỉ tạo đích khi Truyện chưa có và đổi tên đích đó, danh sách đích và đổi đích mặc định giữa nhiều đích là phiếu lệnh Nâng cao (`pub_target_default_set` giữ cho đích đầu tiên); lệnh xác nhận Xong nháp, Đã biên tập của N2 ([P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md), không chờ P-M36; nếu P-B88 gộp trước thì dùng lại trường `progress_id` đã có); giao diện (P-B49).

## Bàn giao
