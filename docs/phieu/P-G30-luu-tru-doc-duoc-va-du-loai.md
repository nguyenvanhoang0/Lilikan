# P-G30 · Lưu trữ: đọc được chữ, nhận ra mục chưa tên, có cả Arc (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:00 (UTC+07:00)
- **Ảnh hưởng đến** Lưu trữ, Timeline.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 13:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1311-luu-tru-xoa.md), MD-151, MD-152, MD-153. Gom ba mục cùng một danh sách để giảm lượt CI (chủ dự án 29/12 21:23). TL sửa 30/12 theo mô phỏng [#1420](https://github.com/nguyenvanhoang0/Lilikan/pull/1420). TL chốt 30/12 theo mô phỏng vòng 2 [#1427](https://github.com/nguyenvanhoang0/Lilikan/pull/1427). TL sửa 30/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1430.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N2), Hợp đồng · **Mô phỏng** #1427 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md), [P-A83](P-A83-xem-truoc-khi-luu-tru.md) đã gộp); **Mở khóa** [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md), [P-G31](P-G31-luu-tru-ca-truyen.md)

## Mục lục đọc

**13 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G30`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 118–297 | 118–297 | 650 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 1–90 | 1–90 | 361 |
| 3 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 30–37 | 30–37 | 354 |
| 4 | `docs/phieu/P-A74-lenh-luu-tru-va-khoi-phuc.md` | dòng 30–80 | 30–80 | 950 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 1–117 | 1–117 | 620 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 333–370 | 333–370 | 157 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/mod.rs` | dòng 135–153 | 135–153 | 57 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 125–175 | 125–175 | 171 |
| 9 | `src-tauri/src/library.rs` | dòng 262–284 | 262–284 | 48 |
| 10 | `src-tauri/src/version.rs` | dòng 123–137 | 123–137 | 89 |
| 11 | `src-tauri/src/library.rs` | dòng 541–546 | 541–546 | 17 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/mod.rs` | dòng 211–229 | 211–229 | 55 |
| 13 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | dòng 6–13 | 6–13 | 47 |

## Mục tiêu

Cắt Chương 9 từ tháng trước, nay cần lại đoạn tả bến sông: lõi trả được chữ của Chương 9 mà không phải khôi phục. Mười nháp chưa đặt tên đã cất thì mỗi nháp có dòng đầu của nó. Arc vừa xóa có trong danh sách Lưu trữ. Nay cả ba đều không: đọc trả `notfound.archived`, mọi nháp là «Chưa đặt tên», và Arc không ở đâu cả.

## Bất biến

1. Đọc mục ở Lưu trữ không đổi gì: không khôi phục, không tạo mốc, không đổi điểm Viết tiếp, không cấp quyền sửa.
2. Danh sách có đủ mọi loại mà app nói là «đã vào Lưu trữ».
3. Dòng đầu tính cùng một hàm với danh sách nháp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đọc Chương, bản thảo, bản dịch ở Lưu trữ | nội dung bản đang có, tên, tổng số tiếng, chỉ đọc |
| 2 | Chương có v1, v2 | bản chính; danh sách phiên bản đọc được, xem được từng bản |
| 3 | Mục đang dùng, mục đã xóa hẳn | đọc bằng lệnh này thì `notfound.object`. Mục còn «đang dùng» của một **Truyện đã cất** do [P-G31](P-G31-luu-tru-ca-truyen.md) mở thêm |
| 4 | Nháp, Chương, ý chưa có tên | danh sách trả dòng đầu; ô tìm lọc ở màn (P-F65), lõi không thêm tham số tìm |
| 5 | 3.000 mục ở Lưu trữ | dòng đầu đọc theo lô, số câu SQL không theo số mục |
| 6 | Xóa Arc đã gắn 14 Chương | có trong danh sách với loại Arc, tên, Truyện, **số Chương và số cảnh** thuộc Arc; `tl_arc_restore` lấy lại đủ |
| 7 | Timeline đang tắt | Arc vẫn hiện; khôi phục trả `module.off` như nay (P-A74 ca 13), để màn nói «Bật Timeline để lấy lại Arc» |
| 8 | Lọc theo loại, theo Truyện; phân trang | đúng cả với Arc |
| 9 | Kho chỉ đọc | đọc được |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `n1_vault/`, `n3_editor/`, `n4_versions/` (chỉ đọc) và bộ thử; `crates/lilikan-core/src/modules/m04_tl/` (thêm loại `tl_arc` theo trait `ReviewTargetNames` sẵn có, N2 không đọc bảng `tl_*`), `m01_idea/` (dòng đầu của ý); `src-tauri/src/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (**một** lệnh đọc `vault_archive_doc_get`, trường mới ở `vault_archive_list`, phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- `vault_archive_doc_get` trả cùng dạng nội dung với `ver_revision_get`, để khung chỉ đọc sẵn có dùng lại được.
- Trường mới của danh sách là không bắt buộc ở kiểu sinh, để màn hiện tại không gãy.
- Ý, hồ sơ Wiki ở Lưu trữ đã đọc được ở trang của chúng: không làm lại.
- `vault_archive_doc_get` nhận mục, và Doc hay mốc nếu cần; trả Doc, tên, số tiếng, nội dung và **danh sách phiên bản** kèm mốc cuối mỗi bản. `ver_list`, `ver_revision_get` vẫn chặn mục ở Lưu trữ như nay.
- Dòng đầu đọc theo lô: hàm của danh sách nháp nay đọc nội dung từng dòng, chép nguyên là trượt ca 5. Tách thành một hàm nhận nhiều mục, danh sách nháp dùng lại; #1415 đã thêm `first_lines` ở N4, dùng nếu hợp.
- `ReviewTargetNames` thêm một phương thức **có sẵn cách làm mặc định** (trả rỗng) để đưa dòng đầu, chỉ `archive_list.rs` gọi. Không trộn dòng đầu vào `titles`: `lib_review_list` dùng chung `titles`, trộn vào là đổi tên ở Cần xử lý và màn không biết dòng nào phải tô nhạt.
- `VaultArchiveItem` thêm `first_line?`; có khi mục chưa có tên.
- `vault_archive_doc_get` chỉ có mục, không có Doc: chọn bản thảo chính, trả kèm danh sách Doc của mục (bản chính, bản dịch) để màn biết còn bản nào.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 3.000 mục ở Lưu trữ.
- **Ngoài miền:** tìm theo chữ trong Lưu trữ; xóa vĩnh viễn; cảnh, mệnh đề, lịch đã bỏ (có lối riêng).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1511 đã duyệt Đạt.

## Không làm

Giao diện ([P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md)).

## Bàn giao

**Đã đọc** 13/13. Đọc thêm: `n4_versions/list.rs`, `storage.rs`, `content.rs` (đọc phiên bản, `first_lines`); `app/src/lib/editor/word-count.ts` (quy tắc đếm); `m04_tl/view.rs` (thành viên Arc); `archive/vault-rows.ts` (màn nay xử lý loại lạ).

**Đã xong**

- `vault_archive_doc_get { object_id, doc_id?, revision_id? }`: tên, số tiếng, nội dung như `ver_revision_get`, các phiên bản kèm mốc cuối, các Doc của mục. Bỏ trống thì đọc bản thảo chính, phiên bản chính. Chỉ đọc, một ảnh chụp.
- Quyển, ý, hồ sơ, cảnh, Arc ở Lưu trữ gọi lệnh này thì `input.invalid` ở `object_id`, như P-A74 ca 9.
- `first_line` cho nháp, Chương, ý chưa có tên, đọc một lô mỗi loại. Danh sách nháp dùng lại `first_lines` của N4, bỏ bản chép ở `drafts.rs`. Một blob hỏng chỉ làm trống dòng của mục đó.
- Arc là nguồn thứ tư của danh sách, kèm `members { chapters, scenes }`. `lib_review_list` giữ ba nguồn cũ.
- Lõi chưa có bộ đếm tiếng: thêm `n3_editor/word_count.rs` theo quy tắc bản 1, thử bằng bản chép ca mẫu `word-count-cases.json` của giao diện.

**Kiểm:** Linux: lõi 3.747 đạt (ba ca `p_c13_…` đỏ khi chạy bằng root, đạt bằng người dùng thường), adapter và bộ thử tích hợp 813 đạt; fmt, Clippy, SQLite, hợp đồng, `tools/check_*.py`, pnpm check, lint, format:check, Node 623 đạt. Playwright, Windows để CI chạy. Năm ca ở `src-tauri/src/tests/archive_doc.rs` đỏ trên mã cũ; bảng ở thân PR.

**Sửa vòng 1**

- B1 (CI đỏ ở `test_app_files_read_by_rust_are_listed`): lõi không còn đọc tệp của `app/`; ca mẫu chép thành `n3_editor/word_count_cases.json`, như P-B58 đã làm. Không sửa `tools/ci_scope.sh`. Đổi quy tắc đếm thì chép lại cả tệp.
- Lấy `main`: `ARCHIVE_NAMES` thêm Arc, `REVIEW_NAMES` theo `main`; hàm đọc theo lô của phiếu đổi tên thành `review_values` vì `main` đã có `review_rows`.
- Ca 3 thêm mục `purged_stub` (hồi quy, mã đã đúng).
- `vault-list.ts` chưa biết `tl_arc`: để P-F65.
- Kiểm lại sau khi lấy `main`: lõi 3.856 (ba ca `p_c13_…` chạy bằng người dùng thường), tích hợp và adapter đạt; bộ kiểm khác, Node 636, Playwright trang Lưu trữ 107 đạt.

**Chỗ cần biết khi nối màn (P-F65):** trước P-F65, Arc hiện là loại lạ và chưa khôi phục được từ trang Lưu trữ; khi có công cụ đang tắt thì màn lọc theo loại nên Arc không hiện. Bộ đếm lõi coi xuống dòng trong đoạn là hết tiếng; thanh trạng thái nay nối hai tiếng hai bên chỗ đó.

**Câu hỏi cho TL**

1. Khi bản đang làm khác bản chính, `first_line` lấy bản đang làm (Bất biến 3, như danh sách nháp) còn lệnh đọc mở bản chính (ca 2). Đề xuất: giữ.
2. `members` đếm mọi thành viên, kể cả Chương, cảnh đang ở Lưu trữ, vì khôi phục Arc trả lại đủ. Đề xuất: giữ.

**Tiêu hao:** một phiên; ngữ cảnh vượt mốc 150k khi viết bộ thử, làm nốt vì chỉ còn kiểm.

**Đóng phiếu (TL, 30/12):** PR #1511 đã gộp vào `main` qua PR ghép #1589. Hai câu ở Bàn giao đã trả lời ở PR.
