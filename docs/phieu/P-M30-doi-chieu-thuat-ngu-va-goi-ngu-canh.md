# P-M30 · Đối chiếu bản dịch: thuật ngữ đã duyệt, tên Wiki theo ngôn ngữ và gói ngữ cảnh duyệt tay

- **Tạo lúc** 2026-12-18 11:20 (UTC+07:00)
- **Ảnh hưởng đến** `modules/m10_tr/`, lệnh Đối chiếu bản dịch (P-B45), giao diện (P-B50).
- **Bản sửa của** Không có. Dự kiến đợt 3 (7F bước 3), viết 18/12 sau khi P-M19 gộp. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#450](https://github.com/nguyenvanhoang0/Lilikan/pull/450), chủ dự án đồng ý 11:58 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo báo cáo định kì 02:30: cha của `tr_term`, `tr_context_package` khi nhập lại, thêm P-A46 vào Cần có trước. Sửa 21/12 theo mô phỏng #509: chọn tên dịch theo thứ tự `name_text`, vì `wiki_names` không có `position`. Sửa 21/12 theo mô phỏng #509 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo lựa chọn F1 (chủ dự án 13:54): tách mục của gói ngữ cảnh theo loại nguồn.

- **Làn** D · **Bước** Đợt 3 (7F) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md) codec `m10_tr` đã gộp 21/12 #478; [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md) đã gộp 21/12 #480, [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) đã gộp, [P-M33](P-M33-wiki-v1-ho-so-lien-ket-trong-doc.md), [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) đã gộp); **Mở khóa** P-B50 (dự kiến)

## Mục lục đọc

**3 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M30`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 4. Wiki đa ngôn ngữ và gói ngữ cảnh | 1271–1289 | 528 |
| 2 | `docs/phat-trien/sqlite/workspace/m10_tr/0001_khoi_tao.sql` | dòng 44–92 | 44–92 | 243 |
| 3 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 1–183 | 1–183 | 952 |

## Mục tiêu

Người dịch Truyện A (vi → en) có bảng thuật ngữ: «Kiếm Tâm» → «Heart Sword» đã duyệt, «Lão Lục» → «Old Six» đề xuất. Chuẩn bị Chương 3 kèm ngữ cảnh: chọn bảng tên và thuật ngữ gợi ý từ hồ sơ Wiki đã gắn, bỏ một mục ở bước xem trước, xuất gói Markdown UTF-8 chỉ chứa bản văn chọn và các mục đã duyệt đích danh, kèm ID revision nguồn và ngày xuất; mở lại gói cũ thấy đúng nội dung đã chốt.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` (tệp mới cho thuật ngữ và gói ngữ cảnh, bộ thử); mở rộng codec `m10_tr` (giữ `codec_version = 1`) mang `tr_terms` và `tr_context_packages` kèm `tr_context_items` lồng trong bản ghi gói (không thì sau phiếu này kho có thuật ngữ không sao lưu được); `foundation/n4_versions/` chỉ thêm một hàm đọc công khai nội dung theo (ngữ cảnh, Doc, revision) (ghi lý do trong PR); bỏ `tr_terms`, `tr_context_packages`, `tr_context_items` khỏi danh sách `unsupported_table` của P-M38 (sửa 20/12 19:26). Đọc Wiki chỉ qua `crate::contracts::wiki` (P-M19).

## Hợp đồng

- Bảng `tr_terms`, `tr_context_packages`, `tr_context_items` có sẵn. Trạng thái thuật ngữ theo DDL (`approved`, `pending`, `rejected`). Gắn thuật ngữ vào hồ sơ qua `profile_id`, `profile_kind`.
- Gợi ý «hồ sơ Wiki đã gắn» của Chương đọc qua `wiki.v1.linked_profiles` (P-M33) trên Doc và revision đã chọn; `WikiProvider` hiện không có cách khác để hỏi điều này. Ở v0 chưa có mã ghi `wiki_text_links` (xác nhận liên kết ở đợt 5) nên gợi ý trên kho thật rỗng: tác giả tự chọn hồ sơ qua `profiles_list`. Bộ thử dựng liên kết bằng bản giả.
- Tên Wiki theo ngôn ngữ đọc qua `WikiProvider` (tên, bí danh); thiếu tên đã duyệt ở ngôn ngữ đích thì hiện tên gốc kèm dấu «chưa có tên đích». M10 không ghi bảng Wiki.
- Tên dịch có hai nguồn: thuật ngữ `approved` trong `tr_terms` gắn `profile_id` thắng; tên Wiki vai `translated` chỉ dùng khi chưa có thuật ngữ. Khi hai bên lệch, xem trước hiện cả hai. V0 không chép ngược tên về Wiki (TL 18/12).
- Thuật ngữ mới luôn tạo ở `pending`: ca dùng truyền `status` tường minh, không dựa vào `DEFAULT 'approved'` của DDL; chỉ ca dùng duyệt riêng mới đặt `approved`. Đổi DEFAULT để cho migration `m10_tr` kế tiếp, không thuộc phiếu này.
- Gói ngữ cảnh: chỉ bản văn đã chọn và mục tác giả duyệt đích danh (Dữ kiện theo mốc chưa có nên không có «Đã tiết lộ đến chương này»). Gói đã xuất cố định nội dung; xuất là Markdown UTF-8, ghi ID revision nguồn và ngày xuất. Ghi tệp đi qua adapter, M10 trả chuỗi và siêu dữ liệu.
- Mã mới (loại mục gói…) TL thêm vào danh mục khi kế hoạch cần; không tự đặt.

**Chốt 20/12** (mô phỏng [#450](https://github.com/nguyenvanhoang0/Lilikan/pull/450), chủ dự án đồng ý 11:58):

- **Codec:** bỏ yêu cầu nâng `m10_tr` lên phiên bản 2 (sửa 19/12): N1 chặn cứng `codec_version != 1` (`rebuild/restore.rs:124-133`, `import/apply.rs:337-339`) và chưa có gói thật nào phát hành. Phiếu thêm loại bản ghi `tr_term` và `tr_context_package` (mảng `items` lồng trong, để mọi bản ghi có `"id"` UUID) vào codec v1; gói cũ thiếu các loại này vẫn đọc được.
- **Bản văn của gói:** đọc qua hàm đọc công khai mới ở N4 theo (`context_id`, `doc_id`, `revision_id`), đóng băng vào gói; không nhận chuỗi bản văn từ bên gọi.
- **Tính năng:** ghi và duyệt thuật ngữ kiểm `lang.term`; tạo, chốt gói ngữ cảnh kiểm `lang.pair`; đọc lại gói đã xuất không chặn khi tính năng tắt.
- **Lưu trên DDL hiện có (không migration):** siêu dữ liệu gói (`doc_id`, `revision_id`, `target_lang`, ghi chú phạm vi) ở `reveal_limit` JSON; trích đoạn bản văn dùng `item_kind = "excerpt"` (TL thêm vào danh mục 20/12), đoạn đã chốt ở `approved_snapshot`. Trường phụ của thuật ngữ (cách đọc, nghĩa, ví dụ) tạm ghi ở `note`.
- **Nguồn của từng loại mục** (sửa 20/12 19:26; `tr_context_items` có khóa ngoại `(source_id, source_kind)` tới `objects`): `profile` nguồn là hồ sơ (`source_kind = 'wiki_profile'`); `excerpt` nguồn là Doc, `approved_snapshot = {"text", "range"}`; `scene_note` nguồn là cảnh; `term`, `free` để `source_id`, `source_kind` là `NULL`, `term_id` (nếu có) ghi trong `approved_snapshot` (`tr_terms` không có dòng `objects`). Bản ghi `tr_context_package` trong gói **tách mục theo loại nguồn** thành bốn mảng `profile_items[]` (nguồn hồ sơ), `doc_items[]` (nguồn Doc), `scene_items[]` (nguồn cảnh), `other_items[]` (`term`, `free`, không nguồn); `reference_targets` khai ba cặp lồng `(profile_items[].source_id, wiki_profile)`, `(doc_items[].source_id, doc)`, `(scene_items[].source_id, tl_scene)` theo P-A46, để Copy đổi đúng ID; thứ tự mục giữ bằng trường `position` của từng mục (chủ dự án chốt 21/12, lựa chọn F1).
- **Cha khi nhập lại** (P-A45, sửa 21/12): bản ghi `tr_context_package` khai `import_parent` là Doc ghi trong `reveal_limit` (`doc_id`); bản ghi `tr_term` khai cha là Truyện của `scope_id`. Cha lấy bản gói thì gói ngữ cảnh, thuật ngữ chỉ có ở máy của cha đó được thay theo gói trong cùng giao dịch (`load_import`); giữ bản máy thì bỏ bản ghi của gói.
- **Wiki tắt, hồ sơ Lưu trữ:** gợi ý trả `[]` kèm cờ `wiki_off`, bỏ mục gắn hồ sơ, vẫn giữ thuật ngữ không gắn hồ sơ; gói đã xuất luôn đọc lại `approved_snapshot`. Hồ sơ có nhiều tên `translated` đã xác nhận cùng ngôn ngữ: lấy tên đầu theo thứ tự `ProfileCard.names` của `wiki.v1` (`name_text` tăng dần, như `wiki_reader.rs`), các tên còn lại hiện ở xem trước; `wiki_names` không có cột `position` (sửa 21/12, mô phỏng #509).

**Chốt 21/12** (mô phỏng #509, chủ dự án đồng ý 09:03):

- **Trường tham chiếu khai trong codec:** `tr_term` khai `scope_id`, `profile_id`; `tr_context_package` khai `context_id`. ID nằm trong JSON (`reveal_limit.doc_id`, `reveal_limit.revision_id`, `approved_snapshot.term_id`) không tự đổi khi Sao chép; ghi giới hạn này vào Bàn giao.
- **Hồ sơ Lưu trữ:** thuật ngữ `approved` gắn hồ sơ đã Lưu trữ bị loại khỏi gợi ý và gói, như khi Wiki tắt.
- **`source_kind`:** mục `scene_note` dùng `tl_scene`, mục `excerpt` dùng `doc` (theo `[kind]` của danh mục).
- **Hàm đọc N4:** kiểm revision thuộc đúng (`context_id`, `doc_id`), sai trả `notfound.object`.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Thuật ngữ: thêm, sửa, duyệt, từ chối, gắn hồ sơ
- [x] Gói ngữ cảnh: chọn, xem trước, chốt, xuất chuỗi, mở lại
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu: bảng thuật ngữ đúng trạng thái; gói chỉ chứa mục đã duyệt đích danh, không chứa mục đã bỏ.
- [x] Hồ sơ thiếu tên tiếng Anh: gói hiện tên gốc kèm dấu thiếu, không tự dịch.
- [x] Hồ sơ Wiki đã Lưu trữ hoặc Wiki tắt: không vào gợi ý, không vào gói.
- [x] Chương 3 có liên kết xác nhận tới Hạnh và Lão Lục, liên kết bị từ chối tới Hồ Tâm: gợi ý gồm Hạnh và Lão Lục, không có Hồ Tâm.
- [x] Hạnh có thuật ngữ đã duyệt «Hanh» và tên Wiki tiếng Anh «Hannah»: gói dùng «Hanh», xem trước hiện cả hai.
- [x] Thêm thuật ngữ không chọn trạng thái: đọc ra `pending`, không vào gói cho tới khi duyệt.
- [x] Sửa thuật ngữ sau khi xuất: mở lại gói cũ vẫn thấy cách dịch cũ.
- [x] Sao lưu rồi phục hồi kho có thuật ngữ và gói đã chốt: giữ ID, trạng thái thuật ngữ, `approved_snapshot` và `source_id` của từng mục.
- [x] Phục hồi gói không có bản ghi `tr_term`, `tr_context_package` (gói làm trước phiếu này): liên kết bản dịch đủ, không có thuật ngữ, không lỗi.
- [x] Nhập lại chính gói sao lưu của Truyện vào kho đang có, sau khi ở máy đã sửa một thuật ngữ: chọn «Lấy bản gói» cho Truyện thì thuật ngữ theo gói; «Giữ bản máy» thì giữ bản máy; không trùng ID, không vỡ chỉ mục.
- [x] `lang.term` tắt ở Truyện: thêm, sửa, duyệt thuật ngữ trả `module.off`; đọc vẫn được.
- [x] `lang.pair` tắt: tạo, chốt gói trả `module.off`; mở lại gói đã xuất vẫn đọc được `approved_snapshot`.
- [x] Hồ sơ có hai tên `translated` đã xác nhận cùng ngôn ngữ («Hanh», «Hạnh Nhi»): dùng tên đứng đầu theo `name_text`, xem trước hiện tên còn lại.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giới hạn tiết lộ theo mốc (M7, đợt 4); ánh xạ cảnh; chép tên dịch ngược về Wiki; đổi DEFAULT của `tr_terms.status`; lệnh Tauri (P-B45); giao diện (P-B50).

## Bàn giao

- **Đã đọc 12/12 mục bước + 3/3 mục phiếu**, Rust 1/1. Đọc thêm chữ ký cuối `contracts/wiki.rs` để gọi `linked_profiles`, `SO_HUU.toml` và các dòng danh mục để kiểm phạm vi, mã và lỗi. Đọc phần liên quan trong M10 (codec, kiểm tính năng, bộ thử), N4 `mod.rs` để dùng lại hàm đọc mốc, N1 `import/{parents,reconcile}.rs` để xác định trường cha và đường dẫn đổi ID. Dùng mẫu PR của repo.
- **Đã xong** Thêm, sửa về pending, duyệt và từ chối thuật ngữ. Xem trước tên và các lựa chọn khác, lọc hồ sơ lưu trữ hoặc Wiki tắt. N4 kiểm đúng ngữ cảnh, Doc và mốc. Chốt lại đúng nội dung đã xem, mở Markdown từ ảnh chụp. Codec v1 giữ bốn nhóm nguồn và thứ tự, nhập lại theo cha.
- **Kiểm** Đạt fmt, Clippy, cargo test (1.594 đạt, 3 bỏ qua, gồm 32 ca M10 đạt), kiểm SQLite, hợp đồng, mọi tools/check_*.py và pnpm check, lint, format:check. Ba ca codec đỏ trên mã cũ do chặn bảng. Ca gói cũ hồi quy xanh. Hai ca dùng API mới ban đầu chỉ đỏ biên dịch nên chưa chứng minh từng hành vi đỏ khi chạy trên mã cũ. Đã tự kiểm các quyết định, sửa ở khâu đọc nguồn, lọc, chốt và nhập theo cha. Không thấy hành vi đã chốt nào còn thiếu trong phạm vi phiếu.
- **Còn mở** CI Windows có 5 ca Tauri B17, B33 lỗi ngoài phạm vi (P-B52), xem kết quả mới trên PR. Sao chép không đổi ID trong JSON (`reveal_limit.doc_id`, `reveal_limit.revision_id`, `approved_snapshot.term_id`). Kho v0 chưa ghi liên kết xác nhận, bộ thử dùng Wiki giả. P-B45 nối lệnh, P-B50 làm giao diện.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Khoảng chọn đang tính theo ký tự Unicode, tính từ đầu đến trước chỉ số cuối, xuống dòng giữa đoạn. Khi có nhiều thuật ngữ duyệt cùng hồ sơ và ngôn ngữ đích, lấy mục đầu theo chữ nguồn rồi ID và hiện lựa chọn khác. Có cần đổi hai quy ước này trước P-B45 không?
