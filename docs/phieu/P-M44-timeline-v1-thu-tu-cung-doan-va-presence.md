# P-M44 · Timeline v1: thứ tự hai cảnh cùng đoạn khác revision, thứ tự và lọc của `presence`

- **Tạo lúc** 2026-12-21 11:40 (UTC+07:00)
- **Ảnh hưởng đến** `timeline.v1` (bên đọc 8B, 8C, 9, P-T07), [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) (đã gộp, hai dòng Nghiệm thu để phiếu sau).
- **Bản sửa của** Không có. Phiếu nối tiếp của P-M22 theo [Quyết định TL 21/12 trên #517](https://github.com/nguyenvanhoang0/Lilikan/pull/517): hai điểm do báo cáo định kì 08:30 (🟡 7) và 09:30 (🟠 1) nêu, PR TL #520 thêm vào P-M22 sau khi #517 đã mở, được xếp «để phiếu sau».

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) đã gộp 21/12 #517); **Mở khóa** không

## Mục lục đọc

**2 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M44`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M22-hop-dong-doc-timeline-v1-that.md` | Hợp đồng | 41–51 | 603 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | toàn tệp | 1–291 | 1.037 |

## Mục tiêu

Hai chỗ của `timeline.v1` trên kho thật còn chưa đúng ý tác giả. (1) Hai cảnh neo vào cùng đoạn p2 nhưng gắn ở hai revision khác nhau (giữa hai lần gắn, tác giả chèn chữ ở đầu p2): hiện thứ tự so theo `start_offset`, mà hai offset tính trên hai bản chữ khác nhau nên có thể đảo. (2) `presence` của Hạnh khi Chương 3 đã chia cảnh: hàng gắn Chương 3 và hàng gắn cảnh 31 chưa có thứ tự định sẵn, và hàng gắn cảnh `cut` hay cảnh, Chương đã Lưu trữ vẫn có thể được trả.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/reader.rs` và bộ thử của nó. Không đổi trait, kiểu, JSON Schema hay bản giả `gia/timeline.v1.json`.

## Hợp đồng

- **Cùng đoạn, khác revision:** hai cảnh có đoạn biên đầu giống nhau mà lần gắn ở hai revision khác nhau thì không so `start_offset`; xếp theo `plan_sort_key` rồi `scene_id`. Cùng revision thì giữ cách so hiện tại.
- **`presence`:** hàng gắn Chương đứng trước mọi hàng gắn cảnh của Chương đó, theo `chapter_placements.sort_key`, kể cả khi Chương không là đơn vị `chapter` (đã chia cảnh). Hàng gắn cảnh hay Chương bị lọc khỏi `narrative_units` (cảnh `cut`, cảnh hay Chương Lưu trữ, `detached`) thì không trả.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; như P-M22.
- Ngoài miền: neo ngoài bản văn Chương (câu hỏi ở vòng 1 của #517, chờ chủ dự án); thứ tự theo thời gian thế giới (M5).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Sửa thứ tự và lọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chèn chữ ở đầu đoạn p2 giữa hai lần gắn hai cảnh vào p2: thứ tự theo `plan_sort_key`.
- [x] Chương 3 có cảnh 31, có hàng gắn Chương 3 và hàng gắn cảnh 31: `presence` ra Chương 3 rồi cảnh 31.
- [x] Hàng gắn cảnh `cut`, cảnh Lưu trữ, Chương Lưu trữ hay `detached`: `presence` không trả.
- [x] Các ca của P-M22 vẫn đạt (hồi quy).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hợp đồng `timeline.v1`; lệnh Tauri (P-B43); neo ngoài bản văn Chương.

## Bàn giao

- **Đã đọc 2/2** mục trong Mục lục đọc (và 12/12 mục bước `bat-dau`).
- **Đọc ngoài mục lục:** `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` (dòng 48–63, kiểm cột `anchor_revisions.revision_id`), `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` (dòng 100–125, kiểm ràng buộc `tl_mentions`), `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` (dòng 54–59, kiểm `archive_op_id`), `crates/lilikan-core/src/modules/m04_tl/tests/reader.rs` (bộ thử cùng phần), `n2_library/tests/empty_items.rs:78–100` và `m04_tl/tests/volume_lifecycle.rs:1–20, 140–160` (tái dùng `n1_vault::archive::archive`).
- **Thay đổi:**
  - `crates/lilikan-core/src/modules/m04_tl/reader.rs`: chọn thêm `b.revision_id` trong `narrative`, thêm `RawPosition` và `sort_chapter_scenes`, đổi thành phần offset của `Position::Located` sang `Option<i64>`. Khi một cặp `(doc_id, paragraph)` có từ hai `revision_id` khác nhau trong các neo đã định vị của Chương, toàn bộ nhóm đoạn đó đưa offset về `None` để xếp theo `plan_sort_key` rồi `scene_id` (bảo đảm thứ tự toàn phần bắc cầu khi có từ 3 cảnh trở lên); neo cùng revision giữ `start_offset`; neo `lost` không làm bẩn nhóm đoạn.
  - `presence`: mã từ P-M22 đã xếp `(index, scene_id.is_some(), raw)` và lọc theo `narrative_units`, nên không sửa thân hàm `presence`; thêm ca hồi quy phủ thứ tự và lọc.
  - `crates/lilikan-core/src/modules/m04_tl/tests/reader.rs`: thêm 4 ca `same_paragraph_different_revisions_uses_plan_sort_key`, `same_paragraph_revision_edge_cases` (cùng revision, 3 cảnh trộn revision bắc cầu, neo `lost`, trùng khóa theo `scene_id`, khác đoạn), `presence_orders_chapter_before_its_scenes` và `presence_filters_cut_archived_and_detached` (gồm cả cảnh/Chương/Quyển Lưu trữ, `detached`, `cut`, Chương chỉ còn cảnh `cut`, cảnh `cut` chưa đặt).
- **Ca đỏ trước sửa** (`cargo test -p lilikan-core --lib "m04_tl::tests::reader::"`): `14 passed; 2 failed` — `same_paragraph_different_revisions_uses_plan_sort_key` và `same_paragraph_revision_edge_cases` đỏ vì xếp theo `start_offset` khác revision; hai ca `presence` ghi chú hồi quy, xanh trên mã cũ.
- **Kiểm cục bộ sau sửa:**
  - `cargo fmt --check`: đạt
  - `cargo clippy -p lilikan-core --all-targets -- -D warnings`: đạt (lệnh `cargo clippy --all-targets -- -D warnings` toàn workspace chưa hoàn tất cục bộ do hết thời gian chờ sau bộ test `lilikan-core`; không chạm `src-tauri/` và `app/`, kiểm trên CI)
  - `cargo test -p lilikan-core`: `1210 passed; 0 failed; 1 ignored` (gồm `67/67` `m04_tl::`, `16/16` `reader::`); `import_package`: `28/28`; `rebuild_d03`: `1/1`; doc-test: `1/1`
  - `python3 docs/phat-trien/sqlite/kiem_tra.py`: Đạt 2334 · Lỗi 0
  - `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py`: Đạt 337 · Lỗi 0
  - `python3 tools/check_boundaries.py`: Đạt 310 · Lỗi 0
  - `python3 tools/check_generated_ts.py`: khớp
  - `python3 tools/check_phieu_doc.py`: Đạt 177 · Lỗi 0 (chỉ cảnh báo stale có sẵn ở 6 phiếu, gồm số dòng `reader.rs` của P-M44 sau sửa)
- **Câu hỏi còn mở:** Không có.
- **Tiêu hao:** 1 phiên tự động (môi trường Antigravity không báo `% hạn mức 5 giờ` và số token trực tiếp).

