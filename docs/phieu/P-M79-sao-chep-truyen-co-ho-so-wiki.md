# P-M79 · Sao chép Truyện mang theo hồ sơ Wiki, không ghi vào Truyện gốc

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** codec `m02_wiki`; Sao chép Truyện khi nhập gói; phiếu nối nhập gói (dự kiến).
- **Bản sửa của** Không có. Mô phỏng #840 nêu, TL tái hiện 25/12 trên `7e68f20`; chủ dự án đồng ý 25/12 15:37. Lỗi có sẵn, có cả khi hồ sơ đang dùng. Sửa 25/12 (TL) theo mô phỏng #873, chủ dự án đồng ý 21:22: cho sửa hai chỗ ở phần nhập của N1, ID con cho thẻ, lựa chọn, nhật ký gộp, dọn `moved_links`. Sửa 26/12 (TL) theo mô phỏng #902, chủ dự án đồng ý 08:30: loại phạm vi của tham chiếu, `merge_id` khi hồ sơ giữ lại không được chép, ID lựa chọn tất định. Quyết định TL trên PR #953 (chủ dự án đồng ý 28/12 07:37) cho sửa thêm n1_vault/import/mod.rs, giữ copy_source_id, thêm copy_origin và verify_import. M1, M4 và phần nhật ký liên mô-đun dành cho P-A75.

- **Làn** D · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #902 đã duyệt 26/12 · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-M34](P-M34-codec-goi-wiki.md), [P-M48](P-M48-codec-wiki-ho-so-khong-nhan.md), [P-A58](P-A58-sao-chep-truyen-mang-du-ban-ghi-con.md) đã gộp); **Mở khóa** phiếu nối nhập gói (dự kiến)

## Mục lục đọc

**23 mục · khoảng 4.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M79`; không mở cả tệp. Đọc đủ 23/23 mục trước khi sửa, ghi "Đã đọc 23/23" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 22–139 | 22–139 | 300 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 28–165 | 28–165 | 420 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 165–272 | 165–272 | 295 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 24–215 | 24–215 | 536 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 76–130 | 76–130 | 143 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 255–340 | 255–340 | 225 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 367–433 | 367–433 | 212 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 522–554 | 522–554 | 117 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 155–200 | 155–200 | 116 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 108–146 | 108–146 | 202 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 28–48 | 28–48 | 38 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/package_tests.rs` | dòng 262–335 | 262–335 | 218 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 466–513 | 466–513 | 148 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 673–719 | 673–719 | 172 |
| 15 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 200–304 | 200–304 | 281 |
| 16 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 274–331 | 274–331 | 177 |
| 17 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 215–318 | 215–318 | 325 |
| 18 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 219–302 | 219–302 | 325 |
| 19 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 105–150 | 105–150 | 109 |
| 20 | `crates/lilikan-core/src/foundation/n1_vault/import/parents.rs` | dòng 18–33 | 18–33 | 50 |
| 21 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/copies.rs` | dòng 8–30 | 8–30 | 90 |
| 22 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 408–426 | 408–426 | 78 |
| 23 | `crates/lilikan-core/src/modules/m02_wiki/package_tests/archived.rs` | dòng 1–95 | 1–95 | 261 |


## Mục tiêu

«Mùa gió chướng» có hồ sơ Hạnh (bí danh «Hạt») và Ông Sáu. Tác giả nhập lại gói của Truyện này, chọn **Sao chép**. Bản sao có Hạnh và Ông Sáu riêng, đủ bí danh, mục, trường, thẻ; đổi tên Hạnh ở bản sao không đụng bản gốc. Truyện gốc vẫn đúng hai hồ sơ.

## Nguyên nhân

| Gói | Hiện nay |
|---|---|
| Hai hồ sơ không bí danh | nhập báo xong, nhưng **cả bốn** hồ sơ thuộc Truyện gốc; bản sao không có hồ sơ nào |
| Hồ sơ có bí danh | `db.integrity`: `UNIQUE constraint failed: wiki_names.name_id`, cả lượt hỏng |

Codec Wiki không khai `owner_scope_id` ở `reference_targets`, nên N1 đổi ID hồ sơ mà không đổi phạm vi. TL thử thêm khai báo đó: hai hồ sơ về đúng bản sao, 242 ca `m02_wiki` vẫn đạt; hồ sơ có bí danh vẫn hỏng vì ID con còn trùng.

## Bất biến

1. **Bản sao đủ và tách hẳn.** Mỗi hồ sơ của Truyện có một bản ở Truyện mới, với mọi tên, loại, mục, trường, thẻ, tóm tắt. Không hàng nào của Truyện gốc thêm, bớt hay đổi.
2. **ID con mới.** Tên, trường của bản sao có ID mới, suy ra cố định từ ID hồ sơ mới và ID cũ. Thẻ và lựa chọn suy từ ID phạm vi mới và ID cũ khi sang Truyện khác; cùng Truyện (ca 6) thì dùng lại thẻ, lựa chọn sẵn có. `merge_id` suy từ ID mới của hồ sơ giữ lại và ID cũ; hồ sơ giữ lại **không** được chép (đã xóa vĩnh viễn, hoặc chỉ chép hồ sơ bị gộp) thì suy từ ID mới của hồ sơ bị gộp, nếu không sẽ trùng khóa chính. Cả ba là khóa chính của toàn kho. Chạy lại cùng `job_id` cho cùng ID.
3. **Tham chiếu đi theo bản sao.** Trường trỏ hồ sơ cùng Truyện thì trỏ bản sao của hồ sơ đó. Trỏ hồ sơ Dùng chung hay hồ sơ ngoài gói thì giữ đích cũ.
4. **Hồ sơ Dùng chung không bị chép**; bản sao vẫn dùng được nó như Truyện gốc.
5. **Danh mục đi theo.** Loại, mục, định nghĩa trường, lựa chọn, thẻ của Truyện có ở Truyện mới. Giá trị kiểu lựa chọn trỏ lựa chọn của bản sao.
6. **Hồ sơ đã gộp** vẫn là đã gộp ở bản sao: chuyển hướng tới bản sao của hồ sơ giữ lại, nhật ký gộp có ID mới và hoàn tác được phần Wiki. Phần của mô-đun khác trong nhật ký để trống, vì gói chưa mang quan hệ và dữ kiện.
7. **Đường khác không đổi:** nhập lần đầu, Giữ, phục hồi, gói cũ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu; mỗi Truyện hai hồ sơ |
| 2 | Trường của Hạnh trỏ Ông Sáu, và trỏ «Đèn bão» Dùng chung | ở bản sao: trỏ Ông Sáu của bản sao; trỏ đúng «Đèn bão» cũ |
| 3 | Trường kiểu lựa chọn, có lựa chọn tự đặt; thẻ; loại tự đặt; mục con | đủ ở bản sao, không lỗi trùng khóa |
| 4 | Hồ sơ đã gộp vào Ông Sáu; hoàn tác gộp ở bản sao | chuyển hướng đúng; hoàn tác chỉ đổi bản sao. Thử cả khi hồ sơ giữ lại đã xóa vĩnh viễn, và khi nhật ký có trường của hồ sơ Dùng chung |
| 5 | Sao chép khi kho **chưa** có Truyện gốc | bản sao đủ, không tạo Truyện gốc |
| 6 | Sao chép riêng một hồ sơ, Giữ cho Truyện | bản sao ở Truyện gốc, ID con mới, tham chiếu giữ đích cũ |
| 7 | Ngắt sau lô mô-đun rồi chạy tiếp cùng `job_id` | như chạy một mạch |
| 8 | Sao chép hai lần, hai lượt | hai bản sao tách nhau |
| 9 | Sao lưu cả Truyện gốc lẫn bản sao rồi phục hồi | cả hai đạt |
| 10 | Hồ sơ có việc Cần xử lý vì đích đã xóa hoặc ngoài gói | bản sao có việc riêng, việc của bản gốc giữ nguyên |
| 11 | Hồ sơ có nội dung (Doc) và bìa | theo cách N1 chép Doc và ảnh; trỏ bản của bản sao |
| 12 | Hồ sơ đang ở Lưu trữ trong gói ([P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md) đã gộp #881) | bản sao ở Lưu trữ, có lượt Lưu trữ riêng, khôi phục được với đủ bí danh, thẻ, trường; bản gốc không đổi. Thử hồ sơ là gốc của lượt Lưu trữ và hồ sơ đi theo Truyện đang Lưu trữ |
| 13 | Hai hồ sơ gộp lần lượt vào Hạnh; Sao chép Truyện | ở bản sao, `merged_utc_ms` của hai lượt giữ nguyên như gói, để [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md) biết lượt nào sau |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/` và `package_tests*`; `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` và trait codec ở `n1_vault`: **chỉ** hai chỗ ở Hợp đồng (ngoài làn D, phiếu cho phép). Cần sửa `n1_vault/` chỗ khác thì dừng, nêu ở kế hoạch. Không migration, không đổi định dạng gói, không lệnh Tauri.

## Hợp đồng

- `reference_targets` thêm `owner_scope_id` cho hồ sơ và danh mục. Đích của trường tham chiếu, `from_profile_id`, `merge_id` khai ở `optional_reference_targets` nếu đích có thể không có trong gói. Riêng `attributes[].refs[].target_scope_id` khai loại `story`, **không** phải `scope`: N1 ghi loại của phạm vi là `story` hoặc `library`, nên khai `scope` thì ID đó không được đổi.
- Nhận ra bản sao và đổi ID con theo cách M4 đang làm: `ImportLoadContext::copy_source_id` và `remap_children` (`m04_tl/exchange/load.rs`). 
- **N1, chỗ một:** `copy_sources` hiện chỉ ghi khi bản ghi có quyết định Sao chép riêng, nên hồ sơ được chép vì **Truyện** được chép không có mặt. Ghi cả nhóm này. Bộ thử gói của M4 và các mô-đun khác phải đạt, không sửa kỳ vọng; mô-đun nào đổi hành vi thì nêu ở kế hoạch.
- `load/fields.rs` đang cấp ID lựa chọn bằng `Uuid::new_v4()` khi trùng, trái Bất biến 2. Sang phạm vi mới thì suy cố định từ ID phạm vi mới và ID cũ; còn trùng thì băm kèm số đếm, không dùng số ngẫu nhiên.
- **N1, chỗ hai:** `verify` chạy sau khi nạp mà không có `ImportLoadContext`, nên so nguyên ID con của gói. Thêm một phương thức kiểm cho đường nhập, nhận ngữ cảnh, mặc định gọi `verify`; Wiki tự hiện thực. Đường phục hồi giữ độ chặt như nay.
- `wiki_merge` trong gói không có `owner_scope_id`, và phiếu không đổi định dạng: suy hồ sơ giữ lại từ `copy_sources`, dùng chung một bảng ID cũ → mới cho nhật ký và chuyển hướng.
- ID trong `moved_links` (trường đã chuyển, trường bị thay) đổi cùng quy tắc với ID trường, qua bảng ánh xạ của **cả lô**, vì trường có thể thuộc hồ sơ khác. Trường thuộc hồ sơ không được chép thì bỏ khỏi `moved_links` của bản sao, để hoàn tác ở bản sao không chạm hồ sơ khác. Ở bản sao, `parts`, `order`, `needs_review` để trống. `refs[].target_scope_id` cũng đổi theo phạm vi mới.
- Hồ sơ giữ lại đã xóa vĩnh viễn (`purged_stub`): bản sao vẫn chuyển hướng tới chính bản đã xóa đó.
- Phép so kiểu trường ở `conflicts.rs` giữ như nay, kể cả khi chọn Sao chép (ngoài phạm vi).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 hồ sơ, 200 trường mỗi hồ sơ.
- Ngoài miền: sửa các kho đã lỡ có hồ sơ chép nhầm (app chưa có màn nhập gói); «Lấy bản gói» cho hồ sơ.

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ
- [x] Ca đỏ theo Bảng ca
- [x] Khai tham chiếu, đổi ID con, nhật ký gộp
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ba ca của Bảng ca đạt; ca 1–9, 12 đỏ trước khi sửa.
- [x] Bộ thử gói của Wiki và `n1_vault` đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp 28/12 19:41: PR #953 đã duyệt, CI xanh, bằng chứng ở Bàn giao và báo cáo duyệt.

## Không làm

Màn nhập gói; tên mục ở bản xem trước ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)).

## Bàn giao

- **Đã đọc 6/6 mục bước + 23/23 mục phiếu**. Đọc thêm báo cáo R1 và quyết định trên #953, hai tệp copies.rs của Wiki để lần theo chỗ nạp và hậu kiểm, phần đổi lifecycle.rs trên main để kiểm ảnh hưởng của rebase.
- **Đã xong** N1 giữ copy_source_id, thêm copy_origin và verify_import. Wiki ánh xạ ID con và nhật ký theo cả lô. Mỗi nguồn gộp chỉ có một đích. Nếu chỉ chép hồ sơ giữ lại, cả nạp và hậu kiểm loại chuyển hướng và nhật ký thuộc nguồn cũ. Chép riêng nguồn vẫn trỏ đích cũ. Chép cả hai tạo chuyển hướng riêng và hoàn tác chỉ đổi bản sao.
- **Kiểm** R1 chạy `cargo test -p lilikan-core --lib package_tests::copies::review_kept_only` trước sửa, đỏ với `db.integrity` do trùng `wiki_redirects.from_profile_id`. Sau sửa, `cargo test -p lilikan-core --lib package_tests::copies` đạt 17/17, gồm R1 mở lại kho có ba hồ sơ, một đường Ông Sáu → Hạnh gốc, một nhật ký gốc. Đã kiểm đích xóa vĩnh viễn và hoàn tác. Hai điều kiện kế hoạch đạt. Arc theo Truyện giữ hai Cảnh mới, Arc chép riêng không mang thành viên. Ca 7 ngắt sau commit Wiki khi job chưa xong, ID con khớp lượt chạy liền. Ca 8 hai job tách biệt, gốc nguyên. Cargo fmt, Clippy, cargo test (3.073 đạt, 7 bỏ qua), SQLite, hợp đồng, mọi tools/check_*.py và ba lệnh pnpm đạt.
- **Còn mở** CI và duyệt lại #953. P-A75 phụ trách M1, M4 và nhật ký liên mô-đun.
- **Tiêu hao** 3 phiên. Không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không có.

**Đóng phiếu (TL, 28/12):** PR #953 đã gộp vào `main`, chủ dự án cho gộp 28/12 19:41. Còn một Nên sửa của lượt duyệt vòng 2, chưa có phiếu nhận: chép riêng hồ sơ giữ lại (Hạnh) vào kho chưa có hồ sơ đã gộp (Ông Sáu) thì Ông Sáu hiện lại thành hồ sơ rời, mất lượt gộp. Chỉ bỏ chuyển hướng và nhật ký khi lượt gộp gốc đã có trong kho; còn lại giữ Ông Sáu là đã gộp, vào hồ sơ có sẵn hoặc vào bản sao.
