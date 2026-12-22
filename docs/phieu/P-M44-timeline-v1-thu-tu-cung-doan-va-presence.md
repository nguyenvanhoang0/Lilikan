# P-M44 · Timeline v1: thứ tự hai cảnh cùng đoạn khác revision, thứ tự và lọc của `presence`

- **Tạo lúc** 2026-12-21 11:40 (UTC+07:00)
- **Ảnh hưởng đến** `timeline.v1` (bên đọc 8B, 8C, 9, P-T07), [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) (đã gộp, hai dòng Nghiệm thu để phiếu sau).
- **Bản sửa của** Không có. Phiếu nối tiếp của P-M22 theo [Quyết định TL 21/12 trên #517](https://github.com/nguyenvanhoang0/Lilikan/pull/517): hai điểm do báo cáo định kì 08:30 (🟡 7) và 09:30 (🟠 1) nêu, PR TL #520 thêm vào P-M22 sau khi #517 đã mở, được xếp «để phiếu sau».

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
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
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #524, Hà Đạt vòng 3, CI 5/5 sau một lần chạy lại Windows theo ngoại lệ P-B52, gộp `7e90b58` 22/12).

## Không làm

Đổi hợp đồng `timeline.v1`; lệnh Tauri (P-B43); neo ngoài bản văn Chương.

## Bàn giao

- **Đã đọc 2/2** mục Mục lục đọc (và 6/6 mục bước `sua-gop-y`).
- **Đọc ngoài mục lục:** `n3_editor/mod.rs:355–385`, `m04_tl/parts/anchor_save.rs:1–121`, `n3_editor/anchor/scan.rs:1–255` (chữ ký và hành vi P-A47), `m04_tl/tests/reader.rs`.
- **Quyết định TL vòng 1 (#524, 21/12 16:17):** Sau P-A47 (`dc65e08`, đã gộp `origin/main`), cùng đoạn biên đầu so `start_offset` không xét `revision_id`; bằng nhau mới xếp `plan_sort_key` rồi `scene_id`. Bỏ hạ offset cả đoạn trộn revision. `presence` giữ nguyên. (TL sửa câu Hợp đồng khi đóng.)
- **Thay đổi:**
  - `m04_tl/reader.rs`: đưa `Position::Located` về `i64`, bỏ `RawPosition`, `RawScene`, `sort_chapter_scenes`, `b.revision_id`; dùng `list.sort_unstable()`.
  - `m04_tl/tests/reader.rs`: `save_paragraphs` dùng `ed_doc_save_with_hooks(..., &[&TimelineAnchorSave])`; thêm `anchor_state`; sửa hai ca `same_paragraph_different_revisions_uses_plan_sort_key` (giữ tên cũ) và `same_paragraph_revision_edge_cases`: trộn revision (`s1` r1:4, `s2` r1:1, `s3` r2:2 → `s2, s3, s1`), chèn chữ đầu đoạn gắn lại sang `r3`, xóa chữ khiến `s3` `lost` xuống cuối Chương, bằng offset xếp `plan_sort_key` rồi `scene_id`, khác đoạn theo vị trí đoạn. Hai ca `presence` giữ nguyên.
- **Ca đỏ trước sửa** (`cargo test -p lilikan-core --lib "m04_tl::tests::reader::"` trên `reader.rs` cũ): `14 passed; 2 failed` — cả hai ca đỏ tại `order` dòng 138 vì mã cũ bỏ `start_offset` khi trộn revision.
- **Kiểm cục bộ:**
  - `cargo fmt --check`: đạt
  - `cargo clippy -p lilikan-core --all-targets -- -D warnings`: đạt (workspace/Tauri/app kiểm trên CI)
  - `cargo test -p lilikan-core --lib "m04_tl::"`: `88/88` (`reader::` `16/16`)
  - `cargo test -p lilikan-core --tests`: lib `1292/0` (1 ignored), `import_package` `28/28`, `rebuild_d03` `1/1`
  - `cargo test -p lilikan-core --doc`: `1/1`
  - `kiem_tra.py`: `2336/0`; `kiem_hop_dong.py`: `338/0`; `check_boundaries.py`: `313/0`; `check_generated_ts.py`: khớp; `check_phieu_doc.py`: `182/0` (chỉ cảnh báo stale có sẵn ở 9 phiếu).
- **Câu hỏi còn mở:** Không có (2 mục Nên sửa vòng 1 chuyển phiếu dọn sau).
- **Tiêu hao:** 1 phiên tự động (Antigravity không báo `% hạn mức 5 giờ` / số token).


