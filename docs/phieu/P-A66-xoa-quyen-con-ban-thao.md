# P-A66 · Xóa và Lưu trữ Quyển còn bản thảo: bản thảo đi theo, hoàn tác được

- **Tạo lúc** 2026-12-24 23:50 (UTC+07:00)
- **Ảnh hưởng đến** `lib_volume_delete`, hoàn tác xóa Quyển, khôi phục Quyển; [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md); phiếu nối màn Lưu trữ (dự kiến).
- **Bản sửa của** Không có. Đặc tả 09 mục «Xóa, lưu trữ Quyển và đánh số» (02/12) và A1.2 #118 (24/12) nói mọi nội dung về cấp Truyện, còn lõi trả `conflict.state` khi Quyển có bản thảo. Chủ dự án đồng ý theo thiết kế 24/12 23:42.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N2) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md), [P-A63](P-A63-hoan-tac-dat-chuong-ngoai-quyen.md) đã gộp); **Mở khóa** phiếu nối màn Lưu trữ (dự kiến)

## Mục lục đọc

**7 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A66`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 224–425 | 224–425 | 685 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 36–247 | 36–247 | 644 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–99 | 1–99 | 411 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 165–215 | 165–215 | 120 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 60–110 | 60–110 | 224 |
| 6 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 5–16 | 5–16 | 58 |
| 7 | `docs/phieu/P-A60-luu-tru-chuong-va-bao-mo-dun.md` | dòng 37–46 | 37–46 | 288 |


## Mục tiêu

Quyển 3 «Ra cửa sông» có Chương 28–31 và bản thảo «Ghi chép cửa sông». **Xóa Quyển, giữ nội dung:** bốn Chương thành Chương ngoài Quyển, bản thảo về Bản thảo của Truyện, đọc lại đủ chữ và lịch sử. Hoàn tác: Quyển 3 trở lại với cả năm mục.

**Lưu trữ cả Quyển:** Quyển, bốn Chương và bản thảo cùng vào Lưu trữ; khôi phục Quyển thì cả năm về đúng chỗ.

Hiện cả hai cách đều bị từ chối chỉ vì có một bản thảo.

## Bất biến

1. **Bản thảo không mất.** Sau mỗi lượt, mọi bản thảo của Quyển hoặc ở cấp Truyện, hoặc ở Lưu trữ cùng Quyển. ID, phiên bản, mốc, neo và điểm Viết tiếp giữ nguyên; `docs.updated_utc_ms` không đổi (`objects.updated_utc_ms` đổi theo N1, không sửa N1 — Quyết định TL 25/12).
2. **Một lượt.** Bản thảo, Chương và Quyển đổi trong cùng giao dịch và cùng mục lịch sử cấu trúc; lỗi giữa chừng thì không gì đổi.
3. **Xóa Quyển** đặt `volume_id` của bản thảo về trống, giữ `sort_key`, ở **mọi** nhánh có đặt nó trong Quyển, như Chương.
4. **Hoàn tác xóa** chỉ đưa về Quyển những bản thảo chưa bị dời tiếp, chưa thành Chương và chưa xóa vĩnh viễn; mục khác giữ chỗ hiện tại, không làm hỏng cả lượt.
5. **Lưu trữ cả Quyển** đưa bản thảo đang dùng vào cùng nhóm Lưu trữ. Bản thảo đã Lưu trữ **riêng** từ trước giữ nhóm của nó, và vẫn thuộc Quyển.
6. **Khôi phục Quyển** trả đúng các mục của nhóm; bản thảo Lưu trữ riêng vẫn ở Lưu trữ. Khôi phục riêng một bản thảo đi cùng Quyển bị từ chối như Chương.
7. **Quyển rỗng** là không Chương, không bản thảo (kể cả ở Lưu trữ), không cảnh dự kiến. Quyển chỉ có bản thảo mà Lưu trữ thì vào Lưu trữ, không bị xóa hẳn.
8. **Mạch kể không đổi vì bản thảo.** Không gọi điểm báo mạch kể khi lượt chỉ có bản thảo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, cả hai cách, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Quyển chỉ có một bản thảo: xóa; Lưu trữ | bản thảo về Truyện; cả Quyển vào Lưu trữ |
| 3 | Bản thảo ở hai nhánh, cùng Quyển: xóa | trống ở cả hai nhánh (hoàn tác khi chạm quá một nhánh vẫn `conflict.state` — Quyết định TL 25/12) |
| 4 | Bản thảo cũng đặt ở chỗ khác trong nhánh khác: Lưu trữ | `conflict.state`, không ghi, như Chương |
| 5 | Xóa, rồi dời bản thảo sang Quyển 2 (SQL `doc_placements` + `invalidate_volume_undo_placement`, Quyết định TL 25/12), rồi Hoàn tác | Quyển 3 về cùng Chương; bản thảo ở Quyển 2 |
| 6 | Xóa, tạo Chương từ bản thảo, rồi Hoàn tác | Quyển 3 về; Chương mới giữ chỗ |
| 7 | Xóa, dời bản thảo đi rồi về lại cấp Truyện (SQL + `invalidate_volume_undo_placement`, Quyết định TL 25/12), Hoàn tác | bản thảo ở cấp Truyện (đã dời tiếp) |
| 8 | Bản thảo đã Lưu trữ riêng: Lưu trữ Quyển, khôi phục Quyển, khôi phục bản thảo | bản thảo về lại Quyển 3 ở bước cuối |
| 9 | Bản thảo đã Lưu trữ riêng: **xóa** Quyển, khôi phục bản thảo; và nhánh xóa → Hoàn tác → khôi phục bản thảo (Quyết định TL 25/12) | về cấp Truyện; nhánh có Hoàn tác thì về Quyển 3 vẫn ở Lưu trữ rồi mới khôi phục tại Quyển 3 |
| 10 | Khôi phục riêng bản thảo đi cùng Quyển (phần chặn sẵn ở N1, đỏ vì chưa dựng được trạng thái đầu) | `conflict.state` như Chương đi cùng Quyển |
| 11 | Đang giữ quyền sửa bản thảo khi xóa Quyển, rồi lưu tiếp | lưu được, cùng Doc |
| 12 | Gửi lại cùng `op_id` ở xóa, Lưu trữ, Hoàn tác | cùng kết quả, không ghi thêm |
| 13 | Chèn lỗi (trigger tạm) sau khi đổi bản thảo, trước khi xóa Quyển | không gì đổi |
| 14 | Sao lưu lúc Quyển và bản thảo ở Lưu trữ, phục hồi, khôi phục Quyển | đủ mục, đúng chỗ |
| 15 | Quyển không có bản thảo | như trước phiếu |
| 16 | Bản thảo đang là Doc của Chương ở nhánh khác: Lưu trữ Quyển (Quyết định TL 25/12) | `conflict.state`, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử của nó; ca hiện có đòi `conflict.state` khi Quyển còn bản thảo thì đổi kỳ vọng. Không migration, không lệnh Tauri mới, không đổi kiểu `lib_volume_delete`.

## Hợp đồng

- Bỏ phép chặn `has_docs`. Bản thảo ghi vào `structure_op_items` theo khuôn của Chương (`object_kind` của Doc, `before` và `after` có `context_id`, `volume_id`, `sort_key`).
- Mọi đường dời bản thảo ở N2 (hai chỗ: `lib_draft_to_chapter` và nhánh `from` của `lib_draft_move`, Quyết định TL 25/12) gọi `invalidate_volume_undo_placement` như Chương, để Bất biến 4 phát hiện được.
- `archive_children` trả thêm bản thảo và kiểm thêm `chapter_docs` ở nhánh khác (`cd.context_id != p.context_id`, Quyết định TL 25/12). N1 dùng lại nguyên trạng, không mở phạm vi sang N1.
- [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md) cũng chạm `volume_undo.rs`, `volume_lifecycle.rs`; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05; Quyển tới 500 bản thảo.
- **Ngoài miền:** xóa vĩnh viễn Quyển; lệnh Lưu trữ riêng một bản thảo (bộ thử dựng bằng N1); tư liệu đính kèm Quyển.

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ
- [x] Xóa và hoàn tác
- [x] Lưu trữ và khôi phục
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười sáu ca của Bảng ca đạt; mọi ca trừ 15 đỏ trước khi sửa.
- [x] Bộ thử của P-A32, P-A60, P-A63 đạt, chỉ đổi ca `preserves_existing_delete_protection_for_a_volume_with_drafts` (P-A30) nêu ở Phạm vi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (Kiểm cục bộ đạt.)
  - Để trống theo quy tắc tạm cho nhóm ca Tauri Windows (`docs/quy-trinh/duyet-pr.md` §1): lượt đầu và lượt chạy lại chỉ đỏ `b33_native_close_latency`, các job khác xanh. PR #825, duyệt vòng 2 Đạt, gộp `c8ca7b7` 25/12 theo lệnh «đưa các phiếu đạt về main» của chủ dự án.

## Không làm

Giao diện (P-B80 và phiếu nối); Gom Chương; đổi cách xếp danh sách bản thảo.

## Bàn giao

- **Đã đọc:** 7/7 mục Mục lục đọc P-A66, 5/5 mục `tiep-tuc`, 1/1 mục `ma-rust`, báo cáo mô phỏng #809 và Quyết định TL 25/12 trên PR #825. Đọc thêm ngoài mục lục: `draft_move.rs` (sửa trực tiếp), `drafts.rs` dòng 155–260 (`lib_draft_to_chapter`), `volume.rs` dòng 1–30 và 140–225 (import và `previous_delete`), `narrative.rs` dòng 1–164 và 280–350 (kiểm `Sequence` và `restore_volume`), `0001_n1_kho.sql`/`0002_n2_cau_truc.sql`/`0003_n3_soan_thao.sql`/`0004_n4_phien_ban.sql`/`0005_n2_vi_tri_anh_can_xu_ly.sql` (cột bảng cho bộ thử), các test helper ở `tests/volume.rs`, `tests/drafts.rs`, `tests/narrative.rs`, `tests/empty_items/rebuild.rs`, `tests/empty_items/volume_drafts.rs`.
- **Thay đổi:**
  - `volume.rs`: bỏ `has_docs`; đọc `doc_placements`; tính vào điều kiện Lưu trữ, `publish_move`, `structure_op_items` (`object_kind = "doc"`), `UPDATE doc_placements SET volume_id = NULL`, `purge_empty_volume`; `archive_children` kiểm `shared_doc` (cả `doc_placements` khác Quyển và `chapter_docs` khác ngữ cảnh) và trả thêm ID Doc chưa `purged_stub`.
  - `volume_undo.rs`: thêm `restore_docs` (kiểm `volume_id IS NULL`, khớp `sort_key`, không nằm ở `chapter_docs`, `lifecycle != 'purged_stub'`).
  - `drafts.rs`, `draft_move.rs`: gọi `invalidate_volume_undo_placement` sau khi xóa `doc_placements` ở `lib_draft_to_chapter` và nhánh `from` của `lib_draft_move`.
  - `tests/volume_drafts_lifecycle.rs`: thêm 19 ca (ca 1–16, ca kề bên `lib_draft_move` và `purged_stub`). `tests/empty_items/volume_drafts.rs`: cập nhật kỳ vọng ca P-A30.
- **Ca đỏ trước khi sửa:** `cargo test -p lilikan-core --lib foundation::n2_library::tests::volume_drafts_lifecycle` → 1 đạt (ca 15 hồi quy), 18 đỏ (ca 1–14, ca 16 và 2 ca kề bên đều đỏ do `Volume has direct Doc placements` hoặc `moved_again: None`; sau khi sửa cột SQL bộ thử `contexts`/`chapter_docs`/`structure_ops`/`archive_ops`, chạy lại 4 ca xác nhận cùng lý do đỏ thật).
- **Câu hỏi còn mở:** Không có (đã chép đủ Quyết định TL 25/12).
- **Lưu ý tích hợp:** Đã gộp `origin/main` (`feb8eb3`, gồm P-A65) không xung đột; sửa fixture `fake_op` thêm `item_no = 0` (`object_kind = 'volume'`).
- **Sửa vòng 1 (PR #825):**
  - Chặn A: gộp `origin/main` (`feb8eb3`); thêm `item_no = 0` loại `volume` cho `fake_op` trong `adjacent_draft_move_invalidates_from_context_and_purged_stub_is_skipped` (trước sửa: đỏ `left: None, right: Some(true)` tại `volume_drafts_lifecycle.rs:1366`).
  - Nên sửa 1: khẳng định `moved_again == Some(true)` trên dòng `doc` của lượt xóa Quyển ngay sau `lib_draft_to_chapter` trong ca 6 (đã kiểm chứng đỏ khi bỏ tạm lời gọi `invalidate_volume_undo_placement` ở `drafts.rs:230`).
  - Gợi ý 1: cập nhật chú thích `VolumeDeleteMode`, `LibVolumeDeleteReq`, `lib_volume_delete` trong `volume.rs` cho bao gồm cả bản thảo.
- **Tiêu hao:** Không đo được hạn mức/% trong môi trường Antigravity · phiên 3 (sửa theo duyệt vòng 1 PR #825).
