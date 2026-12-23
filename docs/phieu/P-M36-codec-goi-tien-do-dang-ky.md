# P-M36 · Tiến độ và đăng kỳ đi qua sao lưu và phục hồi: codec gói của M9

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có đích đăng, lệnh Tiến độ ([P-B55](P-B55-lenh-tauri-tien-do.md), chờ phiếu này), [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md).
- **Bản sửa của** Không có. Tách từ Chặn B4 của PR #332 (P-M24, dừng vá vòng 3) theo quyết định TL 18/12. Sửa 20/12 theo mô phỏng [#437](https://github.com/nguyenvanhoang0/Lilikan/pull/437), chủ dự án đồng ý 08:37 (mục Chốt 20/12) Nâng cỡ S → M, chờ P-A42, làm đủ đường nhập. Sửa 20/12: chờ thêm P-A45 (mô phỏng #438, chủ dự án đồng ý 08:46). Sửa 20/12 theo báo cáo định kì 09:30–11:30 (#409), chủ dự án đồng ý 18:51 (mục Chốt 20/12 tối). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo báo cáo định kì 02:30: nạp đích với `is_default = 0` rồi đặt mặc định ở câu lệnh cuối. Sửa 21/12 theo mô phỏng #500 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo lựa chọn E2 (chủ dự án 13:54): chờ P-A48 thay cho dòng Cần chốt trước.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md) đã gộp 21/12 #527, nhánh «Lấy bản gói» của N1 cho ca 8, ca 13; [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md) đã gộp 21/12 #480; [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md), [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) đã gộp 20/12; [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) đã gộp 19/12, #332); **Mở khóa** [P-B55](P-B55-lenh-tauri-tien-do.md)
  - **Cần có trước bổ sung** theo [quyết định TL 22/12](https://github.com/nguyenvanhoang0/Lilikan/pull/546#issuecomment-7935781242) · [P-A54](P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md) #558, [P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md) #559 đều đã `xong`.
  - **Cần có trước bổ sung** theo [quyết định TL 23/12](https://github.com/nguyenvanhoang0/Lilikan/pull/546#issuecomment-7976033578) · [P-A57](P-A57-gioi-han-sao-chep-va-tham-chieu-tuy-chon.md) đã gộp ở #617.

## Mục lục đọc

**7 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M36`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 600 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–162 | 25–162 | 707 |
| 3 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 1–70 | 1–70 | 449 |
| 4 | `crates/lilikan-core/src/modules/m09_pub/mod.rs` | dòng 1–35 | 1–35 | 92 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 186–210 | 186–210 | 68 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot/document_records.rs` | dòng 30–98 | 30–98 | 445 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 83–95 | 83–95 | 54 |

## Mục tiêu

Truyện A có đích đăng mặc định và hai lần đăng (một gắn revision r5, một chưa gắn bản). Sao lưu Truyện A và Toàn Thư viện đều công bố được; phục hồi vào kho mới đọc lại đủ đích, lần đăng, revision đã gắn và cờ chưa gắn bản. Hiện chỉ cần tạo đích đầu tiên là sao lưu báo «Missing module exchange record» (B4 của #332).

## Bất biến

1. M9 cung cấp `PackageCodec` và `RestoreCodec` tên `m09_pub`, phiên bản codec 1, theo khuôn P-M34. Mỗi bản ghi có `"id"` UUID (đường nhập bắt buộc, `reconcile.rs:79`, `apply.rs:171`): năm loại `pub_target`, `pub_edition`, `pub_readiness` (`id` = `progress_id`), `pub_record` (nhúng mảng `revisions` với `position`), `pub_schedule`. Nạp theo nhóm sau P-A42; `load` tự xếp phụ thuộc (đích trước edition, lần đăng theo chuỗi `replaces_publication_id`).
2. Chụp đích, edition (`pub_editions`), lần đăng (kèm `record_kind`, `replaces_publication_id`), revision của lần đăng (kèm `position`), lịch đăng (`pub_schedule`) và mức sẵn sàng của phạm vi trong giao dịch đọc của lượt chụp. Bảng nào của M9 có dòng trong phạm vi mà codec chưa mang thì lượt chụp thất bại có lý do, không bỏ qua lặng lẽ: `capture` đọc `sqlite_schema` lấy mọi bảng `pub_*` và so với tập đã biết; lỗi là `io.unreadable` với `fields[] = {field: "<tên bảng>", reason_key: "unsupported_table"}`, như P-M38 (sửa 20/12 19:26). Revision mà lần đăng trỏ phải có trong gói; thiếu thì lượt chụp thất bại có lý do.
3. Nạp trong giao dịch dựng kho hoặc nhập của N1, giữ ID, thời điểm và `position`, không tự commit, kể cả khi `lib.pub` tắt. Dòng sổ có sẵn theo quy tắc của P-M34. Làm đủ cả đường phục hồi lẫn `vault_import` vào kho đã có (sửa 20/12). **Sửa 20/12 tối:** đích (`pub_targets`) có dòng `objects` riêng (`targets.rs:37`), nên đi hòa giải thường và nhận quyết định theo **từng đích**; các bản ghi `pub_*` khác (edition, lần đăng, lịch, mức sẵn sàng) khai cha là đích hoặc Truyện qua P-A45: cài `RestoreCodec::load_import` và hỏi `ImportLoadContext::takes_incoming(cha)` để biết đích hay Truyện nào thay nhóm bản ghi đang có (`codecs.rs` 150–160, `import/mod.rs` 83–95). **Cờ mặc định:** sau khi áp quyết định từng đích trong cùng giao dịch, Truyện phải còn đúng một đích mặc định: ưu tiên đích được lấy bản gói có `is_default = 1`, rồi đích mặc định đang có ở máy; các đích khác về `is_default = 0` (báo cáo định kì 00:30, 09:30; `ux_pub_targets_one_default`). Vì SQLite kiểm chỉ mục duy nhất theo từng câu lệnh, nạp mọi đích với `is_default = 0`, rồi đặt đích mặc định bằng một câu lệnh cuối trong cùng giao dịch (sửa 21/12, báo cáo định kì 02:30). `reference_targets` khai cả trường lồng `revisions[].doc_id`, `revisions[].revision_id` (P-A46).
4. `validate` từ chối bản ghi sai hợp đồng bằng `io.unreadable`. Không import mô-đun khác.
6. **Sao chép đích đăng.** Theo P-A57 bất biến 1, `pub_readiness` khai giới hạn Sao chép cho cha `pub_target` với khóa lý do `pub_readiness`. Giới hạn áp dụng cả khi Sao chép Truyện chứa đích. Theo P-A57 bất biến 6, `replaces_publication_id` là tham chiếu tùy chọn tới `pub_record`. Khi có bản sao cùng loại thì trỏ vào bản sao. Nếu không, giữ ID và kiểm tiền nhiệm cùng đích khi nạp.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phạm vi Truyện | sao lưu công bố; phục hồi đủ |
| 2 | Ca ở Mục tiêu, Toàn Thư viện | như ca 1 |
| 3 | `lib.pub` tắt | vẫn chụp và nạp |
| 4 | Lần đăng có ba revision | `position` giữ đúng thứ tự |
| 5 | Bản ghi lần đăng sai trường | `io.unreadable`, không ghi |
| 6 | Lần đăng có `edition_id`, có lịch đăng (bộ thử chèn `pub_editions`, `pub_schedule` bằng SQL như `m09_pub/tests.rs:376`; M9 chưa có ca dùng ghi hai bảng này) | đủ sau phục hồi, không lỗi khóa ngoại |
| 7 | Đăng, gỡ, đăng lại | ba lần đăng và chuỗi `replaces_publication_id` còn |
| 8 | Nhập lại gói sau khi đổi mặc định ở máy, chọn bản gói | đúng một đích mặc định |
| 13 | Lấy bản gói cho đích T1 (mặc định trong gói), giữ bản máy cho T2 (mặc định ở máy) | đúng một đích mặc định là T1, không vỡ chỉ mục |
| 14 | Lần đăng gắn revision của Doc được Copy | `revisions` của bản ghi trỏ revision bản sao |
| 9 | Mức sẵn sàng (`pub_readiness`) của Chương | còn sau phục hồi |
| 10 | Bản ghi `pub_record` `unbound = 1` mà có `revisions`, hoặc `unpublish` có `revisions` | `io.unreadable`, không ghi |
| 11 | Lần đăng trỏ revision không có trong gói | lượt chụp thất bại có lý do |
| 12 | Nhập gói Truyện A vào kho khác, bản ghi lần đăng đứng trước đích theo thứ tự chuỗi | nạp đủ, không lỗi khóa ngoại |
| 15 | Phạm vi có dòng ở một bảng `pub_*` codec chưa mang (bộ thử tạo bảng `pub_probe` trong giao dịch thử) | lượt chụp `io.unreadable`, `fields[0] = {field: "pub_probe", reason_key: "unsupported_table"}` |
| 16 | Sao chép đích còn mốc Sẵn sàng đăng, trực tiếp hoặc qua Truyện | `conflict.state` trước lô ghi đầu, không đổi dòng nghiệp vụ nào |
| 17 | Sao chép đích có chuỗi đăng rồi gỡ | lần gỡ của bản sao trỏ lần đăng của bản sao, chuỗi gốc giữ nguyên |

## Điểm nối

- [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md) → `RestoreCodec::load_import_with_replacements(workspace, records, replacements, context)` ở `foundation/n1_vault/package/codecs.rs`: thân mặc định trả `conflict.state`, codec `m09_pub` cài lại để thay tại chỗ đúng các ID trong `replacements` (ca 8, ca 13). Codec thử đã cài cách thay: `foundation/n1_vault/import/tests/outside_package/replacement.rs`.
- [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md), [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) → `RestoreCodec::load_import` (cùng tệp) và `ImportLoadContext::takes_incoming(parent)` ở `foundation/n1_vault/import/mod.rs`; codec thật làm khuôn: `modules/m02_wiki/package/mod.rs` (`load_import`).
- [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) → bảng và ca dùng của M9 ở `modules/m09_pub/` (`targets.rs`, `records.rs`, `summary.rs`). Đăng ký codec `m09_pub` vào registry của adapter (`package_codecs()` ở `src-tauri/src/backup.rs`) thuộc P-B55, không thuộc phiếu này.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` (codec, nạp, bộ thử). Đăng ký codec thuộc phiếu lệnh Tiến độ (P-B55) và P-B24.

## Hợp đồng

Tên codec `m09_pub`, phiên bản codec 1. Không đổi lệnh, không migration.

**Chốt 21/12** (mô phỏng #500, chủ dự án đồng ý 09:03):

- **Cha của bản ghi con:** `pub_editions`, `pub_readiness`, `pub_schedule`, `pub_records` khai `import_parent = ("target_id", "pub_target")`.
- **Bảng `pub_*` lạ (ca 15):** kiểm có dòng trên toàn kho (`EXISTS … LIMIT 1`), không đoán tên cột phạm vi.
- **Ca 11:** `capture` kiểm (`doc_id`, `revision_id`) có trong `doc_revisions` và Doc nằm trong phạm vi chọn; ghi rõ chế độ lịch sử đã dùng trong bộ thử.
- **Đích mặc định:** đích lấy bản gói có `is_default = 1`, hoặc đích mới chưa có ở máy có `is_default = 1`, thắng và hạ đích mặc định ở máy; theo cách nạp ở Bất biến 3 (câu lệnh cuối).
- «Lấy bản gói» cho đích đã có ở máy (ca 8, 13): N1 thêm nhánh ở P-A48 (chủ dự án chốt 21/12, lựa chọn E2); codec `m09_pub` cài cách thay bản ghi theo hợp đồng P-A48 trong phiếu này.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca (ca B4 của #332 là ca 1)
- [x] Codec chụp, kiểm, nạp
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bảy ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thứ tự revision sau phục hồi ([P-A38](P-A38-thu-tu-revision-qua-goi.md) đã gộp 20/12, #467); lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 6/6 mục sửa góp ý, 7/7 phiếu, 1/1 Rust, [duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/546#pullrequestreview-6460598971) và [quyết định](https://github.com/nguyenvanhoang0/Lilikan/pull/546#issuecomment-7952588442). Đọc thêm Bảng ca, Hợp đồng, Điểm nối và mẫu PR. Tra bộ thử M10 và P-A48 để dựng kho, N1 `package/{snapshot,codecs,reader,reader/identity}.rs`, `import/{mod,parents,preview,reconcile,reconcile/children,apply,apply/modules}.rs` và `rebuild/payload.rs` để lần theo dòng sổ, ánh xạ, quyết định và hậu kiểm. Tra `tools/check_phieu_doc.py` để hiểu bảng sinh.
- **Đã xong** 15 ca ban đầu, gồm sổ cha P-A54, thay theo P-A48, so cờ theo P-A55, kiểm đúng một mặc định, Copy Doc và revision lịch sử. Chặn liên kết khác đích trước ghi M9 dù tiền nhiệm trong lô hoặc chỉ ở kho. Cùng đích vẫn nối được. Thiếu cả hai nguồn mặc định khi nhập trả `io.unreadable`, dữ liệu đích giữ nguyên. Phục hồi giữ cờ nguồn. Có mốc Sẵn sàng đăng vẫn Giữ bản kho hoặc Lấy bản gói được.
- **Kiểm** `cargo test --locked -p lilikan-core --lib m09_pub::tests::codec::decisions` trước sửa đỏ 4/7, B1 chỉ 1/2 liên kết cùng đích, Copy có mốc trả `io.unreadable`. Sau sửa M9 51/53 đạt. Lõi 1.561 đạt, 2 lỗi, 2 bỏ qua. Fmt, Clippy, SQLite, hợp đồng, mọi check_*.py và ba lệnh pnpm đạt.
- **Còn mở** [N1 #592](https://github.com/nguyenvanhoang0/Lilikan/issues/592). `probe_copy_chain` chặn nối sai nhưng chưa ánh xạ tiền nhiệm. `probe_copy_ready` cần báo hạn chế theo đích ở xem trước và trả `conflict.state` trước lô nghiệp vụ đầu. Dùng chung bộ thử M9/M10 thuộc đợt dọn TL.
- **Tiêu hao** 4 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn câu hỏi hành vi. Chờ TL chốt điểm nối N1.
