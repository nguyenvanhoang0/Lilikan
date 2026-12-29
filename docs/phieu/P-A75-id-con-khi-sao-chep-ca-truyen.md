# P-A75 · Sao chép cả Truyện: ID con bên trong bản ghi mô-đun cũng đổi

- **Tạo lúc** 2026-12-28 08:03 (UTC+07:00)
- **Ảnh hưởng đến** phần nhập gói của N1; codec `m01_idea`, `m04_tl`; [P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md), [P-M84](P-M84-codec-goi-quan-he.md), [P-M85](P-M85-codec-goi-du-kien-theo-moc.md), [P-M86](P-M86-codec-goi-menh-de.md) dùng lại; phiếu nối nhập gói (dự kiến).
- **Bản sửa của** Không có. Lỗi có sẵn, tìm ra từ mô phỏng #946, #947; TL tái hiện 28/12 trên `61bde89`. Chủ dự án đồng ý 28/12 07:37. P-M79 đã có người làm trước khi phiếu này gộp, nên hai hàm chung ở N1 để P-M79 làm, phiếu này dùng lại. Sửa 28/12 (TL) theo mô phỏng #969, chủ dự án đồng ý 28/12 14:00: chữ ký `remap_merge_part`, siết phép kiểm của M4, thứ tự so ở M1.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #969 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md) đã gộp #953, hai hàm chung ở N1 đã có trên `main`; [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md), [P-A58](P-A58-sao-chep-truyen-mang-du-ban-ghi-con.md), [P-A71](P-A71-nhap-lai-sau-khi-huy-giua-chung.md), [P-M76](P-M76-nhap-goi-lay-ban-goi-timeline.md) đã gộp); **Mở khóa** [P-M84](P-M84-codec-goi-quan-he.md), [P-M85](P-M85-codec-goi-du-kien-theo-moc.md), [P-M86](P-M86-codec-goi-menh-de.md), [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md)

## Mục lục đọc

**17 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A75`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 113–146 | 113–146 | 176 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 84–204 | 84–204 | 352 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 246–262 | 246–262 | 43 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 493–513 | 493–513 | 57 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 150–251 | 150–251 | 537 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 385–410 | 385–410 | 81 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 532–554 | 532–554 | 88 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/exchange/incoming.rs` | dòng 89–146 | 89–146 | 169 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/tests/exchange/round_one.rs` | dòng 111–168 | 111–168 | 149 |
| 10 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 104–161 | 104–161 | 138 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 159–272 | 159–272 | 369 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/package/records.rs` | dòng 55–140 | 55–140 | 237 |
| 13 | `crates/lilikan-core/src/modules/m01_idea/tests/package/reconciliation.rs` | dòng 296–351 | 296–351 | 165 |
| 14 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 225–318 | 225–318 | 375 |
| 15 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | dòng 15–46 | 15–46 | 173 |
| 16 | `crates/lilikan-core/src/modules/m04_tl/exchange/verify.rs` | dòng 140–170 | 140–170 | 125 |
| 17 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 45–98 | 45–98 | 176 |

## Mục tiêu

«Mùa gió chướng» có cảnh «Đêm trên đò» đánh dấu Hạnh Có mặt, và ý tưởng «Lá thư trong mái chèo» gắn thẻ «Lá thư», đã dùng ở Truyện. Tác giả nhập gói của chính Truyện này vào kho đang có nó, chọn **Sao chép**. Bản sao đủ cảnh, người có mặt, ý tưởng, thẻ và chỗ dùng; Truyện gốc không đổi một hàng nào.

## Nguyên nhân

| Gói | Hiện nay |
|---|---|
| Cảnh có một dòng Có mặt | `UNIQUE constraint failed: tl_mentions.mention_id`, cả lượt hỏng |
| Ý tưởng có thẻ của Truyện | `db.integrity`: `Stored Idea tag differs` |
| Ý tưởng có một lượt dùng | `UNIQUE constraint failed: idea_uses.operation_id` |

N1 đổi `id` của mọi bản ghi đi theo Truyện được Sao chép, nhưng `copy_sources` chỉ ghi bản ghi **tự nó** có quyết định Sao chép. Vì vậy `copy_source_id` trả trống và codec không biết phải đổi ID con lồng bên trong. M4 chỉ đúng khi chọn Sao chép riêng một cảnh; M1 chưa đổi ở cả hai đường.

TL đã thử: N1 ghi thêm một bảng cho mọi bản ghi đổi ID, `load.rs` của M4 tra bảng đó cho cảnh. Ca Sao chép Truyện hai lần liền, cảnh có Phần, Có mặt và hàng Cần gắn lại, thì đạt; 567 ca của M1, M4 và phần nhập đều đạt, không sửa kỳ vọng.

## Bất biến

1. **Bản sao tách hẳn.** Không khóa chính toàn kho nào của Truyện gốc xuất hiện ở bản sao; Truyện gốc không thêm, bớt, đổi hàng nào.
2. **ID con suy cố định** từ ID mới của bản ghi chứa nó và ID cũ. Ngắt rồi chạy tiếp cùng `job_id` cho cùng ID; hai lượt Sao chép cho hai bộ ID.
3. **`copy_source_id` giữ nguyên nghĩa** «được chọn Sao chép riêng». M4 dựa vào nghĩa này để không chép thành viên Arc khi chỉ chép một Arc.
4. **Đường khác không đổi:** nhập lần đầu, Giữ, Lấy bản gói, phục hồi. Phép kiểm sau phục hồi giữ độ chặt như nay.
5. **N1 không biết bên trong nhật ký của mô-đun.** Phần nhật ký gộp của mô-đun nào do codec mô-đun đó đổi ID.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Cảnh có Phần, Có mặt gắn Phần, hàng Cần gắn lại; Có mặt ở mức Chương | đủ ở bản sao; Có mặt trỏ Phần của bản sao |
| 3 | Sao chép Truyện hai lượt | ba Truyện tách nhau |
| 4 | Arc có nhiều thành viên: Sao chép Truyện; Sao chép riêng Arc | đủ thành viên; như nay |
| 5 | Sao chép riêng một cảnh | như ca `copy_children` hiện có |
| 6 | Hai ý cùng một thẻ; thẻ có màu | bản sao có **một** thẻ ở Truyện mới, gắn cả hai ý |
| 7 | Ý có ba lượt dùng: Truyện, Chương, đích ngoài gói | đủ ba; hai lượt đầu trỏ đích của bản sao, lượt thứ ba giữ đích |
| 8 | Sao chép riêng một ý, Giữ cho Truyện | bản sao ở cùng Truyện, dùng lại đúng thẻ sẵn có, lượt dùng có ID mới |
| 9 | Ngắt sau lô mô-đun, chạy tiếp cùng `job_id` | như chạy một mạch |
| 10 | Sao chép khi kho **chưa** có Truyện gốc, rồi nhập Truyện gốc | cả hai lượt đạt |
| 11 | Codec giả có phần nhật ký gộp: có đổi được; không khai gì | nhật ký mang ID của bản sao; bên gọi nhận «không có» |
| 12 | Sao lưu cả Truyện gốc lẫn bản sao rồi phục hồi | cả hai đạt |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và `package/codecs.rs` (hàm cho nhật ký gộp); `modules/m02_wiki/package/`: **chỉ** chỗ dựng `parts` của nhật ký gộp ở bản sao; `modules/m01_idea/package.rs`, `package/`; `modules/m04_tl/exchange/`; bộ thử của bốn phần (M1, M2, M4 ngoài làn A, phiếu cho phép). Không migration, không đổi định dạng gói, không lệnh Tauri. [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) cũng sửa codec Ý tưởng: bên gộp sau lấy `main`.

## Hợp đồng

- **Có sẵn từ P-M79:** `ImportLoadContext::copy_origin(target) -> Option<Uuid>` cho ID nguồn của **mọi** bản ghi không có cha mà ID đã đổi trong lượt này, dù chọn trực tiếp hay đi theo Truyện. `RestoreCodec::verify_import(db, records, ctx)` là phép kiểm sau khi nạp ở đường **nhập**, mặc định gọi `verify`. Đường phục hồi vẫn gọi `verify`. P-M79 đặt tên khác thì theo tên trên `main`. Codec nào đổi ID con thì so theo ID đã đổi, không bỏ qua cột ID.
- **Nhật ký gộp:** `RestoreCodec::remap_merge_part(log: &Value, ids: &dyn Fn(Uuid) -> Option<Uuid>) -> Result<Option<Value>, AppError>`, mặc định `Ok(None)`; `ids` trả ID mới, chỉ cho ID **đã đổi** trong lượt. `ImportLoadContext` có hàm cho codec Wiki gọi: đưa tên phần và nhật ký, N1 chuyển cho codec cùng tên; không có codec nào mang tên đó thì trả `Ok(None)`. Hàm này gọi được ở **cả** `load_import` lẫn `verify_import`, và `ImportLoadContext` vẫn phải dựng được bằng `default()` cho bộ thử cũ. `None` nghĩa là phần đó không đi theo bản sao: Wiki bỏ nó khỏi `parts` và `order` (P-M79 đang để trống cả hai). Ở phiếu này chỉ codec giả của bộ thử cài; P-M84, P-M85, P-M86 cài thật.
- M4: `load.rs` tra `copy_origin` thay `copy_source_id` khi đổi ID con của cảnh. `incoming.rs` giữ `copy_source_id` cho Arc. `verify.rs` dòng 153–166 đang nhận **cả hai** ID (gốc hoặc đã đổi): cài `verify_import` để chỉ nhận đúng ID đã đổi khi có `copy_origin`, đúng ID gốc khi không.
- M1: `use_id`, `operation_id` suy từ ID mới của ý. `tag_id` suy từ ID phạm vi mới và ID cũ khi sang Truyện khác; cùng Truyện thì giữ. Cách băm như `copy_id` của M4 (`Uuid::new_v5`). `storage::read` xếp thẻ, lượt dùng theo ID, nên `verify_import` phải xếp lại sau khi đổi ID; không sửa `storage::read`. Lượt dùng trỏ đích ngoài gói giữ đường `resolve_usages` sẵn có.
- Rà M9, M10: mọi khóa chính toàn kho nằm **lồng** trong một bản ghi. Ghi bảng kết quả ở Bàn giao; thấy lỗi thì dừng, nêu cho TL.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- Ngoài miền: lượt dùng ở Truyện gốc của ý Dùng chung (ý không được chép nên bản sao không có lượt đó, như nay); sửa kho đã chép hỏng (lượt hỏng không ghi gì).

## Tiến độ

- [x] Kế hoạch: bỏ qua theo lam-tu-dong.md mục 4 (viết mã ngay); bảng ca đỏ ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] N1, rồi M4, rồi M1
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt; phục hồi vẫn đi qua `verify`, không đổi ID con; ca 1, 2, 3, 6, 7 đỏ trước khi sửa.
- [x] Bộ thử gói của M1, M2, M4, M9, M10 và `n1_vault` đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1082 đã duyệt Đạt.

## Không làm

Hồ sơ Wiki và ID con của nó ([P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md)); màn nhập gói; chép lượt dùng của ý Dùng chung.

## Bàn giao

- **Đã đọc** 17/17 mục phiếu, 12/12 mục `bat-dau`, 1/1 mục `ma-rust`, báo cáo mô phỏng #969. Đọc thêm `import/reconcile.rs` (cách N1 đổi tham chiếu), `import/apply.rs`, `m02_wiki/package/copies.rs`, `m01_idea/uses.rs`.
- **Đã xong**
  - Sao chép cả Truyện chép đủ cảnh, Phần, Có mặt, việc Cần gắn lại, Arc và thành viên, ý, thẻ, lượt dùng, vị trí ý trong Quyển. Truyện gốc không đổi hàng nào.
  - N1: `RestoreCodec::remap_merge_part`, `ImportLoadContext::remap_merge_part` như Hợp đồng. Thêm `ImportLoadContext::remapped_id(kind, id)` vì ngữ cảnh, đích, neo của lượt dùng nằm lồng trong bản ghi ý. Khai chúng qua `optional_reference_targets` thì ý **không** được chép cũng đổi theo và thành mục chưa giải quyết (`conflict.state`); có ca hồi quy giữ điều này.
  - M4 tra `copy_origin`; `verify_import` chỉ nhận đúng một ID, `verify` chỉ nhận ID gốc. `copy_source_id` giữ nghĩa cũ ở `incoming.rs`.
  - M1 đổi `use_id`, `operation_id`, `tag_id`. Thẻ của Thư viện giữ nguyên, kể cả ý Dùng chung từ kho khác.
  - Wiki giữ phần nhật ký codec đổi được, bỏ phần còn lại khỏi cả `parts` và `order`.
- **Rà M9, M10:** không có khóa chính toàn kho nằm lồng.

| Bảng | Khóa | Trong gói |
|---|---|---|
| `pub_targets`, `pub_editions`, `pub_readiness`, `pub_records`, `pub_schedule` | một cột | mỗi hàng một bản ghi, N1 đổi `id` |
| `pub_record_revisions` | (`publication_id`, `position`) | lồng, theo khóa cha |
| `tr_sources`, `tr_reviews`, `tr_terms`, `tr_context_packages` | một cột | mỗi hàng một bản ghi, N1 đổi `id` |
| `tr_context_items` | (`package_id`, `item_no`) | lồng, theo khóa cha |
| `tr_alignment_groups`, `tr_alignment_members` | `group_id`; (`group_id`, `member_no`) | codec v1 chưa chụp |

- **Kiểm** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py` đạt. Bộ thử Rust: 3330 ca đạt, 7 bỏ qua. Máy chạy bằng root nên ba ca `rebuild_faults` về chỉ mục chỉ đọc đỏ, y như trên `main`; chạy bằng tài khoản thường thì đạt. Ba đột biến (N1 không chuyển nhật ký, khai lượt dùng là tham chiếu tùy chọn, đổi cả thẻ Thư viện) đều bị ca mới bắt.
- **Còn mở** P-M84, P-M85, P-M86 cài `remap_merge_part` thật.
- **Tiêu hao** 1 phiên; không có số đo hạn mức.

**Câu hỏi cho TL**

1. **Lỗi có sẵn trên `main`, ngoài phiếu, nên có phiếu riêng sớm:** ý đã gắn dùng ở một **cảnh** (`attach_idea_use` nhận `tl_scene`) thì gói của Truyện **không phục hồi và không nhập được**, kể cả lần đầu vào kho trống: `io.unreadable`, `Missing Idea usage target in the object registry`. Lô `m01_idea` chạy trước `m04_tl` nên cảnh chưa có trong sổ. Đã chạy lại trên `40a9329e`. Phiếu này không sửa, bộ thử dùng đích Truyện và Chương.
2. `needs_review` của nhật ký gộp ở bản sao vẫn để trống như P-M79; phiếu không nói tới. Giữ vậy hay đổi ID khi P-M84 nối?

**Đóng phiếu (TL, 29/12):** PR #1082 đã gộp vào `main` qua PR ghép #1143. TL trả lời: câu 1 thành [P-A87](P-A87-goi-co-y-tuong-gan-vao-canh.md); `needs_review` ở bản sao để trống như P-M79.
