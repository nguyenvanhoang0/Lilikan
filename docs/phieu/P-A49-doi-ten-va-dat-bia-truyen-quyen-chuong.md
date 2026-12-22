# P-A49 · Đổi tên Truyện, Quyển, Chương, Bản thảo và đặt ảnh bìa (lõi)

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** [P-B57](P-B57-doi-ten-tai-cho.md), [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md), chỉ mục Tìm kiếm (tên Doc), `lenh_nen_v0.toml` (bốn lệnh thêm 22/12).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-01, UX-13 của PR #532 (rà soát app 21/12 20:44, #521).

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A03](P-A03-cau-truc-thu-vien.md), [P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md) đã gộp); **Mở khóa** [P-B57](P-B57-doi-ten-tai-cho.md), [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md), [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md)

## Mục lục đọc

**5 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A49`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 30–80 | 30–80 | 204 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/structure.rs` | toàn tệp | 1–124 | 326 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 1–100 | 1–100 | 423 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/doc.rs` | dòng 20–60 | 20–60 | 81 |
| 5 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 12–67 | 12–67 | 328 |

## Mục tiêu

Truyện vừa tạo có tên trống. Đổi tên thành «Mùa gió chướng», Quyển 1 thành «Mùa nước nổi», Chương 1 thành «Cầu Bến Gió», bản thảo thành «Cảnh đoàn tụ»: đọc lại qua `lib_story_get`, `lib_chapter_list` và `lib_doc_place_get` ra đúng tên, mọi ID giữ nguyên. Đặt bìa Quyển 1 bằng một ảnh của kho rồi bỏ bìa: `cover_asset_id` có rồi trống.

## Điểm nối

- Bảng đã có đủ cột: `stories.title`, `description`, `cover_asset_id`; `volumes.title`, `cover_asset_id`; `chapters.title`; `docs.title`. Không migration.
- Hiện không ca dùng nào ghi các cột này sau khi tạo; `UPDATE chapters SET title` chỉ có trong bộ thử xuất Markdown.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (ca dùng đổi tên, đặt bìa, đọc chỗ chứa của Doc), `crates/lilikan-core/src/foundation/n3_editor/` (đổi tên Doc), `crates/lilikan-core/src/foundation/n5_search/doc.rs` (ngoại lệ làn C theo [quyết định TL vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/554#issuecomment-7943741914): thêm `"doc.renamed"` vào `event_kinds` và xử lý riêng sự kiện này trong `DocProjector::targets`, dùng chung truy vấn `doc_heads` với khôi phục Doc để cập nhật mọi ngữ cảnh có Doc từ một sự kiện), bộ thử, kiểu TS sinh lại.

## Hợp đồng

- **`lib_story_update`**: Req `{ op_id, story_id, title?, description?, cover? }`. **`lib_volume_update`**: Req `{ op_id, story_id, volume_id, title?, cover? }`. **`lib_chapter_update`**: Req `{ op_id, story_id, chapter_id, title? }`. **`ed_doc_rename`**: Req `{ op_id, context_id, doc_id, title }`. Trường vắng là giữ nguyên. Res trả bản ghi sau khi ghi (`Story`, `Volume`, `Chapter`; `ed_doc_rename` trả `{ title }`).
- `cover` gắn thẻ ngoài: `{ "set": { "asset_id": … } }` hoặc `"clear"`; vắng là giữ nguyên. Không dùng `null` với hai nghĩa.
- **Tên:** bỏ khoảng trắng hai đầu, giữ nguyên byte còn lại (MHT-12, không đổi NFC). Tên trống được nhận: mục về «chưa đặt tên». Ký tự điều khiển hoặc xuống dòng, hoặc dài quá `[thu_vien] ten_toi_da`, trả `input.invalid` (`title`).
- **Hai chỗ giữ tên:** tên Chương ở `chapters.title`; Doc chính của Chương giữ `docs.title` trống như khi tạo. `ed_doc_rename` chỉ nhận Bản thảo; Doc đang là nội dung Chương thì trả `input.invalid` (`doc_id`), bên gọi dùng `lib_chapter_update`.
- **Bìa:** `asset_id` phải là mục Ảnh còn hoạt động, thuộc phạm vi Thư viện hoặc chính Truyện đó; sai thì `input.invalid` (`cover`). Bỏ bìa không xóa ảnh.
- **`lib_doc_place_get`** (query): Req `{ context_id, doc_id }`; Res gắn thẻ theo `kind`: `chapter` (`story_id`, `story_title`, `volume_id?`, `volume_title?`, `chapter_id`, `title`) hoặc `draft` (`story_id?`, `story_title?`, `volume_id?`, `volume_title?`, `title`). Studio cần để hiện và đổi đúng tên.
- **Sự kiện** cùng giao dịch: đổi Truyện, Quyển, Chương phát `structure.updated`; đổi Bản thảo phát `doc.renamed` (hai mã TL thêm 22/12). Giá trị mới trùng giá trị cũ thì không ghi, không phát sự kiện; nhờ vậy gửi lại cùng `op_id` (MHT-06) cho cùng kết quả.
- Mục đã Lưu trữ hoặc không có trả `notfound.*`; Quyển, Chương không thuộc `story_id` trả `input.invalid`.
- Mục đã có tên thì không còn «trống» theo 17 §6.10: bấm Thêm tạo mục mới, không mở lại mục này (`empty_items.rs` đã xét `title`).

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06, MHT-12.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Ca dùng N2, N3 và sự kiện
- [x] Chỉ mục Tìm kiếm nhận `doc.renamed`
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, gồm mở lại kho rồi đọc.
- [x] Đổi tên bản thảo rồi chạy lượt cập nhật chỉ mục: tìm tên mới ra bản thảo, tìm tên cũ không ra.
- [x] Gửi lại cùng yêu cầu: một sự kiện, `commit_seq` không tăng ở lượt sau.
- [x] Tên «  Cầu  » lưu «Cầu»; tên có dấu tổ hợp NFD giữ nguyên byte; tên có xuống dòng và tên dài hơn trần bị từ chối, không ghi.
- [x] Bìa trỏ ảnh của Truyện khác, ảnh đã Lưu trữ: `input.invalid` (`cover`), không ghi.
- [x] `ed_doc_rename` với Doc của Chương: `input.invalid` (`doc_id`).
- [x] Đổi tên Truyện trống rồi tạo Truyện: ra Truyện mới (`reused: false`).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thể loại (chưa có cột); hoàn tác đổi tên; nhập và đọc ảnh ([P-A50](P-A50-kho-anh-nhap-liet-ke-doc.md)); lệnh Tauri và giao diện ([P-B57](P-B57-doi-ten-tai-cho.md), [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md)).

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu**, ma-rust 1/1, ma-ts 1/1, sửa góp ý 6/6 (kế thừa các mục trùng). Ngoài mục lục đã tra SO_HUU, bốn danh mục, DDL 0005, mẫu PR và gen_ts.py để kiểm phạm vi, mã, ảnh, liên kết và kiểu. Đọc các đoạn N1 storage, N2 storage/story/volume/chapter/draft_placement, N3 mod và bộ thử N2/N5 để kiểm giao dịch, vị trí, sự kiện. Đọc thêm n4_versions/tests/resume.rs dòng 124–158 để dựng nhánh thừa hưởng và n5_search/doc.rs phần targets để sửa B1.
- **Đã xong** bốn lệnh ghi, truy vấn chỗ chứa Doc, kiểu TS. Tên Chương tách khỏi Doc chính. Bìa dùng ảnh hoạt động của Thư viện hoặc cùng Truyện. N5 cập nhật mọi ngữ cảnh có đầu Doc khi đổi tên Bản thảo, giữ một giao dịch và một sự kiện.
- **Kiểm** `cargo test -p lilikan-core --lib n2_library::tests::updates` trên 6abb2d08 với ca B1 mới đỏ ở mạch chính khi tìm “đoàn”, sau sửa đạt 11/11. Đã kiểm 1–3 ngữ cảnh, cập nhật tăng dần và gửi lại. Gửi lại bìa Quyển và tên Chương là ca hồi quy, xanh trên mã cũ. Đạt fmt, Clippy, cargo test, SQLite, hợp đồng, mọi check_*.py và ba lệnh pnpm.
- **Tự kiểm §4** Đã đọc mọi quyết định trên phiếu và PR. Ca đỏ chạy đúng thứ tự. Sửa gốc ở cách chọn đích theo phạm vi tên dùng chung. Không thấy hành vi đã chốt còn thiếu.
- **Còn mở** PR #554 Hà Đạt vòng 2, CI 5/5, gộp `ed61d32` 22/12. P-A50 nhập và đọc ảnh, P-B57/P-B58 nối Tauri và giao diện.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn. TL chốt giữ nguyên mô tả khi vắng, lưu nguyên chuỗi kể cả chuỗi rỗng, trả vị trí và số Chương theo mạch chính.
