# P-B55 · Lệnh Tauri của Tiến độ và đăng kỳ

- **Tạo lúc** 2026-12-20 21:05 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Tiến độ (P-B49, dự kiến), `lenh_nen_v0.toml` (mười lệnh `pub_*` thêm 20/12), [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md), [P-M39](P-M39-tien-do-trung-gio-dang.md).
- **Bản sửa của** Không có. Tách từ dự kiến P-B44 (17/12, «Hành trình viết và Tiến độ») khi viết 20/12 theo lệnh chủ dự án 20:56: Tiến độ chờ codec M9 theo quy tắc «codec gói trước lệnh ghi» (`phieu-viec.md`), Hành trình viết thì không. Sửa 21/12 theo báo cáo định kì 06:30: Req của `pub_record_list`, nhiều đích để phiếu Nâng cao. Sửa 21/12 theo mô phỏng #508 (nhóm 2): ngoại lệ `progress_id` ở `n2_library/progress.rs`, kiểu Req/Res riêng. Sửa 21/12 theo mô phỏng #508 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: tra `progress_id = op_id` trước `confirm_progress`. Sửa 22/12 (TL): dòng lệnh 115–124 (lệch một dòng từ 21/12). Sửa 22/12 (TL) theo mô phỏng #589, chốt trên PR đó 20:25: trường so khi gửi lại, Req trải phẳng, ca 60/48/32 gieo hai mốc đầu qua lõi. Sửa 24/12 (TL) theo mô phỏng #714, chủ dự án đồng ý 08:26: ngày đăng và liên kết của lần đăng, dùng lại `confirm_once`, đích đã đổi tên hoặc lần đăng đã gắn bản khi gửi lại.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #714 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M36](P-M36-codec-goi-tien-do-dang-ky.md) đã gộp 23/12 #546; [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md), registry codec chung của adapter; [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md), [P-M39](P-M39-tien-do-trung-gio-dang.md) đã gộp); **Mở khóa** P-B49 (dự kiến, cùng P-B44)

## Mục lục đọc

**12 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B55`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 118–127 | 118–127 | 284 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/targets.rs` | dòng 15–100 | 15–100 | 339 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 21–227 | 21–227 | 705 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 100–145 | 100–145 | 151 |
| 5 | `src-tauri/src/library.rs` | dòng 1–60 | 1–60 | 153 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/progress_commands.rs` | dòng 109–151 | 109–151 | 112 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 16–33 | 16–33 | 85 |
| 8 | `src-tauri/src/backup.rs` | dòng 36–57 | 36–57 | 84 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 68–102 | 68–102 | 141 |
| 10 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 283–308 | 283–308 | 101 |
| 11 | `src-tauri/src/tests/b88.rs` | dòng 4–48 | 4–48 | 111 |
| 12 | `src-tauri/src/tests/b88.rs` | dòng 101–140 | 101–140 | 109 |

## Mục tiêu

Từ giao diện (hoặc bộ thử adapter), tác giả tạo đích «Wattpad» cho Truyện A (thành mặc định), xác nhận Chương 1 sẵn sàng ở revision r5, ghi lần đăng Chương 1 chưa gắn bản rồi gắn r5, xem kho Chương chờ đăng (ca 60/48/32 của P-M24) và danh sách lần đăng, qua mười lệnh Tauri sinh kiểu TS. Sao lưu rồi phục hồi qua adapter giữ đích, mức sẵn sàng và lần đăng (codec `m09_pub` đã đăng ký).

## Điểm nối

- Ca dùng sẵn có: `create_target`, `rename_target`, `default_target`, `set_default_target` (`targets.rs`); `confirm_readiness`, `revoke_readiness`, `record_publication`, `bind_publication` (`records.rs`); `list_publications`, `summarize_progress` (`summary.rs`).
- Khuôn lệnh: hàm lệnh nhận Req, trả Res ở lõi (`n2_library::lib_story_create`), adapter một dòng.
- `PubPackageCodec` (`lilikan_core::modules::m09_pub`, P-M36) → thêm một dòng `register(…, &PubPackageCodec)` vào `package_codecs()` ở `src-tauri/src/backup.rs`.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh mới cho M9, đăng ký lệnh và codec), kiểu TS sinh lại; `crates/lilikan-core/src/modules/m09_pub/` thêm `commands.rs` (hàm lệnh, kiểu kèm `TS`) và sửa nhỏ `create_target`, `confirm_readiness`, `record_publication` để chống trùng theo `op_id` (ngoại lệ làn D, ghi lý do trong PR). `ConfirmProgress.progress_id` đã có từ P-B88 (#629): `confirm_readiness` truyền `Some(op_id)`, không sửa `n2_library/`; N2 vẫn là chủ ghi `work_progress`. Kiểu Req/Res khai riêng trong `commands.rs` (kèm `Serialize`, `Deserialize`, `TS`), không thêm derive lên kiểu của ca dùng hay của `crate::contracts`; thêm `pub mod commands;` vào `mod.rs` của mô-đun; chạy `python3 tools/gen_ts.py` để sinh lại `app/src/lib/bridge/gen/commands.ts` (sửa 21/12, mô phỏng #508). Không SQL, không nghiệp vụ ở adapter.

## Hợp đồng

- Mười lệnh ở `lenh_nen_v0.toml` dòng 118–127; tên kiểu PascalCase. Mutation có `op_id`; Res không có dữ liệu là `{}`.
- **Chống trùng (MHT-06):** cả ba lệnh tra `op_id` **trước mọi phần kiểm và mọi ghi**; cùng nội dung thì trả ID cũ và không ghi, khác nội dung thì `conflict.state`. `pub_target_create`, `pub_record_add` dùng `op_id` làm ID mới (khuôn `create_profile`). `pub_readiness_confirm` dùng lại `confirm_once` của P-B88 (`n2_library/progress_commands.rs`, `pub(crate)`), đặt `require_writable` vào phần kiểm của nó, và so thêm đích ở `pub_readiness`: hàng `ready` khác đích, hoặc không có đích, là khác nội dung. Hàng đã bị một lần xác nhận sau thu hồi vẫn tính là đã có.
- **Trạng thái đã đổi giữa hai lần gửi:** so với hàng đang lưu. Đích đã đổi tên, hoặc lần đăng gửi trống mà nay đã gắn bản, thì gửi lại trả `conflict.state`; không lưu bản sao của yêu cầu cũ.
- **«Cùng nội dung» so dữ liệu của yêu cầu, không so trạng thái hiện hành:** `pub_target_create` so Truyện và tên; `pub_readiness_confirm` so ngữ cảnh, Chương, ngôn ngữ, đích và revision; `pub_record_add` so bốn trường phạm vi đó, ngày đăng, liên kết và danh sách (Doc, revision) theo thứ tự, danh sách trống nghĩa là chưa gắn bản. Ví dụ: xác nhận r5 rồi gửi lại cùng `op_id` với r6 → `conflict.state`.
- `pub_records` không có dòng `objects`: tra thẳng theo `publication_id = op_id` **trước mọi ghi**, kể cả trước khi xác nhận mốc Đã đăng; tra sau thì lượt gửi lại sinh mốc Đã đăng thứ hai.
- `pub_record_add`: Req `{ op_id, context_id, chapter_id, language_tag, target_id, revisions, published_utc_ms, published_link }`: ngày đăng và liên kết do tác giả nhập ([P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md) cần cả hai). `published_link` trống được; ngày sau thời điểm ghi thì `input.invalid` (`published_utc_ms`). `record_publication` nay luôn lấy giờ ghi, phải nhận thêm hai giá trị này; mốc Đã đăng của N2 vẫn lấy giờ ghi. `pub_readiness_confirm`: Req `{ op_id, context_id, chapter_id, language_tag, target_id, doc_id, revision_id }`. Hai Req này đều trải phẳng như `pub_record_list`. Sáu Req còn lại: `pub_target_create { op_id, story_id, name }`, `pub_target_rename { op_id, target_id, name }`, `pub_target_default_get { story_id }`, `pub_target_default_set { op_id, target_id }`, `pub_readiness_revoke { op_id, progress_id }`, `pub_record_bind { op_id, publication_id, revisions }`. `revisions` rỗng là lần đăng chưa gắn bản; `pub_record_bind` chỉ nhận lần đăng chưa gắn bản (lỗi theo lõi).
- `pub_record_list`: Req `{ context_id, chapter_id, language_tag, target_id }` theo `PublicationScope` (lần đăng của một Chương ở một đích); Res `{ publications }`, mỗi lần đăng có `published_utc_ms`, `published_link`. Lần đăng chưa gắn bản của cả Truyện đọc từ `unbound_publications` của `pub_progress_get`.
- `pub_progress_get`: Req `{ context_id, language_tag, target_id }`; Res `ProgressSummary` bọc object.
- Lỗi đi nguyên từ lõi (`input.invalid`, `notfound.object`, `conflict.state`; `module.off` khi tắt `lib.pub` chỉ áp cho bảy mutation, ba lệnh đọc vẫn trả dữ liệu). `pub_target_default_get` với Truyện lạ trả `{ target: null }` như lõi. Kiểu lồng trong `commands.rs` không mang đuôi `Req`, `Res` (`tools/check_generated_ts.py` chặn).

**Chốt 21/12** (mô phỏng #508, chủ dự án đồng ý 09:03):

- `pub_readiness_revoke`, `pub_record_bind`: Req có `op_id` theo quy ước, không lưu; gọi lại khi đã thu hồi hoặc đã gắn trả lỗi theo lõi. `pub_target_rename`, `pub_target_default_set` vốn cho cùng kết quả khi gọi lại.
- Tên trường Res: `{ target_id }` (`pub_target_create`), `{ target }` (`pub_target_default_get`, `null` khi chưa có), `{ progress_id }` (`pub_readiness_confirm`), `{ publication_id }` (`pub_record_add`), `{ publications }` (`pub_record_list`), `{ summary }` (`pub_progress_get`).
- Phiếu giữ Hạng Thường; cách chống trùng đã chốt ở Phạm vi sửa nên bỏ bước nộp kế hoạch phiên đầu.

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [x] Hàm lệnh và kiểu ở `commands.rs`, kiểu TS sinh
- [x] Mười lệnh ở adapter, đăng ký codec
- [x] Bộ thử adapter, Bàn giao

## Nghiệm thu

- [x] Xác nhận A (`op_id` 1), xác nhận B, gửi lại `op_id` 1: trả ID của A, không ghi, B vẫn hiện hành.
- [x] Ca ở Mục tiêu: `draft_done` và `edited` gieo qua ca dùng lõi của N2 (lệnh của N2 thuộc [P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md)); Sẵn sàng, Đã đăng và tổng hợp đi qua lệnh. `pub_progress_get` trả 60 / 48 / 32 và 16 trong kho, bằng `summarize_progress` gọi trực tiếp.
- [x] Mỗi lệnh có một ca thành công và một ca lỗi đi nguyên mã lõi, trừ `pub_target_default_get` (không có ca lỗi ở lõi).
- [x] Gửi lại ba lệnh tạo cùng `op_id`: không có bản thứ hai, kể cả mốc Đã đăng.
- [x] Gửi lại khi đích đã đổi tên, và khi lần đăng đã gắn bản: `conflict.state`, không ghi.
- [x] `op_id` đã dùng cho mốc `ready` không đích (`lib_progress_confirm`), hoặc cho đích khác: `conflict.state`.
- [x] Ghi lần đăng của hôm qua kèm liên kết, đọc lại đúng cả hai; ngày mai bị từ chối.
- [x] Sao lưu rồi phục hồi qua adapter giữ đích, mức sẵn sàng, lần đăng.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #741, duyệt vòng 2 Đạt; CI xanh, gộp `3eb20df` 25/12 17:10)

## Không làm

Edition, lịch đăng (chưa có ca dùng ghi); lưu múi giờ lúc ghi (A1.2 #107: cần thêm cột, để phiếu có migration); gỡ và đăng lại; nhiều đích (TD-03, Nâng cao): giao diện Cơ bản chỉ tạo đích khi Truyện chưa có và đổi tên đích đó, danh sách đích và đổi đích mặc định giữa nhiều đích là phiếu lệnh Nâng cao (`pub_target_default_set` giữ cho đích đầu tiên); lệnh xác nhận Xong nháp, Đã biên tập của N2 ([P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md), không chờ P-M36, đã gộp #629); giao diện (P-B49).

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm: `m09_pub/progress.rs`, `summary.rs` (thêm liên kết vào kết quả đọc), DDL `m09_pub/0001`, [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md) và mã đổi ngày ở #676 (đối chiếu giá trị ngày mà giao diện sẽ gửi).
- **Đã xong**
  - Mười lệnh `pub_*` chạy qua IPC trên kho thật: hàm và kiểu ở `m09_pub/commands.rs`, adapter ở `src-tauri/src/publishing.rs`, kiểu TS đã sinh. Codec `m09_pub` có ở cả đường chụp và đường nạp.
  - `create_target`, `confirm_readiness`, `record_publication` nhận `op_id` làm ID và tra trước mọi phần kiểm. Gửi lại đúng nội dung vẫn trả ID cũ khi Đăng kỳ đã tắt hoặc đích thôi mặc định.
  - Lần đăng giữ ngày và liên kết tác giả nhập; mốc Đã đăng của N2 lấy giờ ghi.
- **Kiểm** Bộ thử lõi ở `m09_pub/tests/b55.rs` (6 ca), adapter ở `src-tauri/src/tests/publishing.rs` (5 ca). Trả mã về hành vi cũ (ID ngẫu nhiên, ngày là giờ ghi) thì 6/6 ca lõi đỏ; bỏ riêng dòng đăng ký codec thì ca sao lưu đỏ với `missing_codec`. Kết quả bộ đầy đủ ở thân PR.
- **Lấy `main` 25/12** Xung đột ở `backup.rs`: giữ cả `TimelineCodec` và `PubPackageCodec`. Số dòng mười lệnh ở phiếu sửa thành 118–127 theo Quyết định TL 25/12.
- **Còn mở** P-B49 nối giao diện.
- **Tiêu hao** Một phiên theo lịch; không đo được hạn mức và ngữ cảnh.

**Câu hỏi cho TL:** hai lần đăng cùng Chương, cùng mili giây thì lần nào là mới nhất? Lõi phân định bằng ID, tức là ngẫu nhiên. Trước phiếu này gần như không gặp vì ngày đăng là giờ ghi. Nay #676 gửi 12 giờ trưa cho mọi ngày đã qua, nên ghi hai lần đăng của ngày hôm qua là trùng: mốc Đã đăng và «bản cập nhật chờ đăng» có thể theo lần ghi trước. Tôi giữ nguyên thứ tự của lõi vì phiếu không nêu; sửa cần một thứ tự ghi còn đúng sau sao lưu.
