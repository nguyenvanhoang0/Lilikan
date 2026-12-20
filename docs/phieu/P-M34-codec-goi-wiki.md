# P-M34 · Wiki đi qua sao lưu và phục hồi: codec gói của M2

- **Tạo lúc** 2026-12-18 20:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (bị chặn tới khi phiếu này gộp, chủ dự án chốt 18/12 20:30), [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) (thẻ «Đã sao lưu»), [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md) (dấu Wiki mở rộng).
- **Bản sửa của** Không có. Mở 18/12 theo lượt kiểm 22:30 17/12 (🔴 sao lưu chưa mang dữ liệu mô-đun): trong `crates/` và `src-tauri/` chưa có `PackageCodec` hay `RestoreCodec` thật nào ngoài bộ thử. Sửa 19/12 theo lượt kiểm 22:30 và 07:30, chủ dự án đồng ý 08:14: định dạng bản ghi, ref ngoài gói, `wiki_merges`, thân và bìa, quyết định nhập, nhãn và mục tự đặt.

- **Làn** D · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md), [P-M14](P-M14-nap-ho-so-wiki-dong-so-co-san-va-bo-doc-chat.md), [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md), [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md) đã gộp); **Mở khóa** P-B24

## Mục lục đọc

**5 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M34`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–162 | 25–162 | 699 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/restore.rs` | dòng 1–116 | 1–116 | 395 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/shared_stamp.rs` | dòng 1–98 | 1–98 | 462 |
| 4 | `docs/phieu/P-M15-dau-wiki-dung-chung-cho-sao-luu.md` | Hợp đồng | 30–37 | 293 |
| 5 | `docs/phieu/P-M32-codec-y-tuong-trong-goi.md` | Bất biến | 25–31 | 175 |

## Mục tiêu

Truyện A có hồ sơ Hạnh (loại `character`, tên chính, hai bí danh, mục «Ngoại hình», trường tùy chọn «Nhóm máu = O», trường ref trỏ Lão Lục, thẻ «Chính»). Sao lưu Truyện A rồi phục hồi vào kho trống: đọc lại Hạnh và Lão Lục cùng ID, đủ tên, mục, trường, thẻ, và ref vẫn trỏ Lão Lục. Hiện `CodecRegistry` của adapter trống nên gói công bố mà không có dữ liệu Wiki nào, và phục hồi mất toàn bộ Wiki.

## Bất biến

1. M2 cung cấp `PackageCodec` và `RestoreCodec` tên `m02_wiki`, phiên bản codec 1. **Mỗi hồ sơ là một bản ghi `wiki_profile` tự đủ**: trường cũ của P-M13 giữ nguyên, thêm các mảng tên và bí danh, loại, mục, giá trị trường (mỗi giá trị kèm định nghĩa và tùy chọn nó dùng), ref, thẻ, chuyển hướng đến hồ sơ này. Bản ghi riêng chỉ cho thứ dùng chung nhiều hồ sơ: `wiki_merge` (một dòng `wiki_merges`) và `wiki_catalog` (nhãn loại, mục tự đặt của phạm vi). P-M13 đọc bản ghi mới bỏ qua phần thêm là được.
2. Chụp trong giao dịch đọc của lượt chụp: mọi hồ sơ được chọn (sở hữu bởi phạm vi hoặc được tham chiếu qua `scope_shared_refs`) cùng loại, tên và bí danh, mục, giá trị trường kèm định nghĩa và tùy chọn đang dùng, ref, thẻ và liên kết thẻ, chuyển hướng gộp kèm dòng `wiki_merges` mà nó trỏ (thiếu thì lỗi khóa ngoại và không hoàn tác gộp được), nhãn loại và mục tự đặt mà hồ sơ dùng (`wiki_type_catalog`, `wiki_section_catalog`). Hồ sơ có `body_doc_id`, `cover_asset_id` thì đưa Doc thân vào `document_ids` và ảnh bìa vào tài nguyên của gói, kể cả hồ sơ Thư viện được tham chiếu. Thiếu dữ liệu bắt buộc thì trả lỗi.
2b. **Ref trỏ ra ngoài phạm vi gói**, ba ca: (a) hồ sơ Thư viện: tự đưa vào gói như ý Thư viện ở P-M32, kèm tham chiếu Dùng chung; (b) hồ sơ của Truyện khác: không mang; khi nạp, kho đích có hồ sơ cùng ID đúng loại thì nối lại, khi thiếu thì N1 giữ chỗ `outside_package` qua P-A44 và M2 giữ ref tới Z. Việc `wiki_ref_outside_package` tự đóng khi Z nối lại; (c) hồ sơ đã dọn hẳn: nếu kho thiếu Z thì N1 giữ `purged_stub`, M2 giữ ref và tạo `wiki_ref_purged` của P-M12; nếu đích đã có Z hợp lệ thì giữ Z của kho. Không ca nào để ref trỏ ID không tồn tại.
3. Nạp trong giao dịch dựng kho hoặc nhập của N1, giữ ID và thời điểm nguồn, không tự commit, kể cả khi Wiki tắt (khuôn P-M13, P-M14). Dòng sổ `objects` có sẵn khớp loại và phạm vi thì dùng lại, khác thì `db.integrity` và rollback. N1 nối lại dòng `outside_package` cùng loại theo P-A44, cho phép phạm vi đang trống. Hồ sơ đã có cùng ID mà khác nội dung: không ghi đè, đi qua quyết định nhập của P-A25 như P-M32 (quyết định TL 18/12 trên #394): chưa chọn thì mục ở `conflict.state` và xem trước nêu chỗ đang dùng; chọn «Giữ bản kho» thì `keep_local`. Không có mặc định ngầm. Phục hồi luôn dựng kho mới nên không gặp ca này.
4. Định nghĩa trường: mã chưa có ở phạm vi đích thì tạo cùng mã; đã có mà khác `value_kind` thì xem trước nêu `field_code` và `reason_key = "field_kind"`. N1 gọi `check_conflicts` của M2 trước lô nền; có xung đột thì trả `conflict.state` và giữ dữ liệu nghiệp vụ nguyên. Tùy chọn ghép theo tên, chưa có thì tạo mới và đổi giá trị trong cùng giao dịch. Thẻ dùng lại thẻ cùng tên ở phạm vi đích, chưa có thì tạo.
5. Dấu Wiki Dùng chung của P-M15 mở rộng cho đúng phần codec này mang (thêm tên, thẻ, revision đầu của Doc thân, ảnh bìa); đổi một tên, thẻ, thân hay bìa của hồ sơ Dùng chung thì dấu đổi.
6. `validate` từ chối bản ghi sai hợp đồng bằng `io.unreadable`. Không import mô-đun khác; N1 không import M2.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | phục hồi đủ, cùng ID, ref trỏ đúng |
| 2 | Wiki tắt ở Truyện A | vẫn chụp và nạp |
| 3 | Hạnh đã gộp hồ sơ X vào | chuyển hướng X → Hạnh còn sau phục hồi |
| 4 | Ref trỏ hồ sơ Thư viện Y (Dùng chung) | gói có Y; phục hồi có Y và tham chiếu |
| 5 | Nhập gói vào kho đã có «Nhóm máu» kiểu chữ | `conflict.state`, không ghi |
| 6 | Nhập gói vào kho đã có tùy chọn «O» cùng tên | dùng lại `option_id` của kho, giá trị đổi theo |
| 7 | Bản ghi hồ sơ sai trường | `io.unreadable`, không ghi |
| 8 | Dòng sổ cùng ID khác loại | `db.integrity`, rollback |
| 9 | Đổi bí danh của Y rồi sao lưu lại | dấu Wiki Dùng chung đổi |
| 10 | Gói D03 cũ chỉ có `wiki_profile` | vẫn nạp như P-M13 |
| 11 | Hạnh có thân và bìa; Y ở Thư viện có thân | phục hồi đủ thân, bìa của cả hai |
| 12 | Ref trỏ Z của Truyện B, sao lưu và phục hồi A, sau đó nhập B có Z | giữ ref vào `outside_package` và một việc «hồ sơ ở ngoài gói»; nối lại Z đúng chủ và đóng việc |
| 13 | Như ca 12, nhập gói A vào kho đã có Z | ref nối lại Z |
| 14 | Ref trỏ hồ sơ đã dọn hẳn | gói mang `purged_stub`, phục hồi đạt |
| 15 | Hạnh dùng nhãn loại tự đặt «Linh thú» | sau phục hồi đổi tên nhãn được |
| 16 | Nhập gói A vào kho đã có Hạnh khác nội dung, chưa chọn | `conflict.state`, xem trước nêu chỗ dùng; chọn «Giữ bản kho» ra `keep_local` |
| 17 | Nhập gói có hồ sơ đứng trước danh mục tùy biến theo thứ tự chuỗi | cả hồ sơ và danh mục cùng có sau nhập |
| 18 | Nhập gói có `wiki_merge` trước cả hai hồ sơ và danh mục sau hồ sơ | đủ hồ sơ, danh mục, chuyển hướng, ref và biên nhận |

## Quyết định của TL

- N1 gọi codec theo nhóm qua P-A42, `load` tự xếp các bản ghi phụ thuộc. Mỗi bản ghi có `id` UUID và `kind`. Ca 17 và 18 chạy qua `vault_import`. [Quyết định TL 19/12](https://github.com/nguyenvanhoang0/Lilikan/pull/399#issuecomment-7862833658)
- Ca 5 giữ cả dữ liệu nghiệp vụ nền và tài nguyên, cho phép ghi trạng thái lỗi của việc. Ca 12 dùng dấu có thể nối lại; ca 14 giữ `purged_stub`. Gói D03 gốc dùng tên `wiki`, gói mới ghi `m02_wiki`. [Xác nhận kế hoạch kèm điều kiện](https://github.com/nguyenvanhoang0/Lilikan/pull/399#issuecomment-7863061826)
- Hai phiếu cần có trước [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) và [P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md) đã gộp vào `main`. M2 cài `check_conflicts` và khai báo đích ngoài gói cho N1. Dấu giữ chỗ cùng loại nối lại theo P-A44. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/399#issuecomment-7868134864) · [Xác nhận hết chặn nền](https://github.com/nguyenvanhoang0/Lilikan/pull/399#issuecomment-7883356861)

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (codec, nạp, dấu, bộ thử). Đăng ký codec vào registry của adapter thuộc P-B24; phiếu này kiểm bằng registry dựng trong bộ thử. Chủ dự án đã chốt mã `wiki_ref_outside_package` và mở đúng phần khai báo trong `docs/phat-trien/sqlite/danh_muc_ma.toml` cùng ca dùng ghi và đóng việc trong `crates/lilikan-core/src/foundation/n2_library/review.rs`.

## Hợp đồng

Tên codec `m02_wiki`, phiên bản codec 1. Không đổi lệnh, không migration. Định dạng từng loại bản ghi ghi vào Bàn giao để P-B24 và phiếu nhập dùng.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Codec chụp, kiểm, nạp và mở rộng dấu
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười tám ca của Bảng ca đạt. Ca 10 và ca 18 là hồi quy xanh.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #399, Hà Đạt vòng 3, CI 5/5, gộp b320fba 20/12).

## Không làm

Liên kết trong chữ (`wiki_text_links`, cần neo N3 đi qua gói), căn cứ và nguồn (`wiki_citations`, `wiki_sources`), chỗ đặt, gợi ý và duyệt sau Chương (`wiki_placements`, `wiki_suggestion_marks`, `wiki_chapter_reviews`, `wiki_adoptions`): phiếu codec sau. Codec của M1 (P-M32), M3, M4. Lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 6/6 mục bước sửa theo góp ý và 5/5 mục phiếu. Đọc thêm quyết định #399, các mục Bất biến và Phạm vi sửa, cùng đường chụp và nạp đầu mút của N1 để kiểm chủ dòng sổ và thứ tự phục hồi.
- **Đã xong** Codec `m02_wiki` v1 và bộ đọc D03 tên `wiki`. Chụp giữ chuyển hướng từ hồ sơ được chọn tới đích đã dọn, kể cả khi đích không còn ref. Phục hồi giữ dấu ngoài gói cùng chủ đã biết và giữ ID tùy chọn. Nhập ghép tên duy nhất trong cùng định nghĩa. N2 ghi và đóng việc `wiki_ref_outside_package`.
  - `wiki_profile` giữ `id`, `owner_scope_id`, `title`, `profile_type`, `created_utc_ms`, `updated_utc_ms` của D03. Phần thêm gồm `owner_scope_kind`, `summary`, `body_doc_id`, `cover_asset_id`, `types`, `names`, `sections`, `attributes`, `tags`, `redirects`. Mỗi trường kèm định nghĩa, tùy chọn đang dùng và ref với vị trí, ID, loại, trạng thái và phạm vi đích nếu biết.
  - `wiki_catalog` có `id`, `owner_scope_id`, `types`, `sections` và `outside_profile_ids` tùy chọn. N1 nạp các ID giữ chỗ qua `external_objects`. ID danh mục dùng 16 byte đầu SHA-256 của chuỗi UTF-8 `wiki_catalog` nối 16 byte UUID phạm vi, đặt version 8 và variant RFC bằng `Builder::from_custom_bytes`.
  - `wiki_merge` có `id`, `kept_profile_id`, `merged_profile_id`, `field_choices`, `moved_links`, `dropped`, `merged_utc_ms`, `undone_utc_ms`. `moved_links` lưu cặp ID trường và vị trí ref, có thể kèm `replaced_attribute`. `kept_stub` tùy chọn có `owner_scope_id`, `owner_scope_kind`, `created_utc_ms`, `updated_utc_ms`. N1 giữ dòng sổ, M2 dựng hàng rỗng và chuyển hướng.
- **Kiểm** 18/18 ca nghiệm thu và 31/31 test codec đạt. Trên mã cũ, `cargo test --locked -p lilikan-core --lib m02_wiki::package_tests` đỏ ở hai ca phục hồi. X trở về chính nó khi Y không còn ref, và dấu Z đã chọn bị mất. Hai ca lỗi khai báo đã xanh tại biên nạp. Rust workspace, DDL, hợp đồng, các bộ kiểm Python và ba lệnh pnpm đạt.
- **Còn mở** Theo dõi CI trong PR #399. P-B24 ghép registry vào adapter.
- **Tiêu hao** 6 phiên. Chưa có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

- Nếu cả đầu chuyển hướng X và đích Y đều đã dọn, gói hiện giữ ref và dấu đã dọn. Có cần mang cả chuyển hướng giữa hai hồ sơ đã dọn không?
