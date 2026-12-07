# P-A13 · Danh sách Chương trả `doc_id`

- **Làn** A · **Bước** S2 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A12](P-A12-chuong-co-doc-trong.md) · **Mở khóa** [P-B10](P-B10-noi-giao-dien-luong-viet.md)

## Mục tiêu

`lib_chapter_list` trả ID Doc của mỗi Chương để giao diện mở được Chương cũ từ danh sách (câu hỏi B05-Q5, [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6). Từ P-A12, mỗi Chương mới có một Doc trống trong cùng giao dịch.

## Đọc

- P-A12 (cách Chương gắn Doc), `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` (`chapter_docs`; sửa 07/12, phiếu ghi nhầm `0002`)
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, kiểu TS sinh lại

## Hợp đồng

Kiểu `Chapter` trong kết quả `lib_chapter_list` thêm `doc_id` (Doc chính của Chương). Không đổi tên lệnh.

## Dữ liệu

Chỉ đọc `chapter_docs` của N2. Không đổi DDL.

## Miền hỗ trợ

- Trong miền: Chương tạo qua `lib_chapter_create` từ P-A12; MHT-01 đến MHT-06.
- Ngoài miền: Chương tạo trước P-A12 chưa có Doc (A12-Q1): trả `doc_id = null`, không lỗi.

## Tiến độ

- [x] Thêm `doc_id` vào kết quả, sinh lại kiểu TS

## Nghiệm thu

- [x] Tạo hai Chương, `lib_chapter_list` trả đúng `doc_id`; `ed_doc_open` với `doc_id` đó mở được Doc trống
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi phân trang, không thêm trường khác.

## Bàn giao

Làm trong phiên TL (07/12) vì phiên nhận phiếu đầu không có `cargo`, `pnpm`, `gh`; phiên đó chỉ tạo nhánh và commit nhận phiếu `c62b954`.

- **Mã:** `Chapter` thêm `doc_id: Option<DocId>`. `read_chapters` đọc Doc chính bằng truy vấn con trên `chapter_docs` theo `context_id`, `chapter_id`, `role_code = 'main'`, `ORDER BY position, doc_id LIMIT 1`. Mọi nơi dùng `read_chapters` (danh sách, dời) nhận trường mới; thứ tự, số kể, số Chương và lọc Quyển giữ nguyên. Không đổi DDL, không thêm lệnh hay thư viện.
- **Kiểu TS:** `app/src/lib/types/gen/Chapter.ts` sinh lại (`doc_id: DocId | null`). Trang Thư viện hiện gõ kiểu theo `samples/`, chưa dùng kiểu sinh này; nối ở P-B10.
- **Bộ thử** (`n2_library/tests/doc_id.rs`): hai Chương trả đúng `doc_id` và `ed_doc_open` mở được Doc trắng; Chương mất dòng `chapter_docs` (dữ liệu trước P-A12) vẫn có trong danh sách với `doc_id = null`, giữ số Chương.
- **Kiểm đã chạy (Linux):** `cargo fmt --check`; `cargo clippy --locked -p lilikan-core --all-targets -- -D warnings`; `cargo test --locked -p lilikan-core` 297/297; `kiem_tra.py` 1868/0; `kiem_hop_dong.py` 211/0; `check_boundaries.py` 152/0; `check_generated_ts.py`; trong `app/`: `pnpm run check`, `lint`, `format:check`, `node --test` 11/11. Kiểm toàn workspace (crate `src-tauri`) dựa vào CI.
- **Miền:** DDL không chặn hai dòng `main` cho một Chương; v0 mỗi Chương chỉ có một Doc chính do `lib_chapter_create` tạo, truy vấn chọn xác định nếu có hơn một.
- **Câu hỏi cho chủ dự án:** không có.
- **Phiếu kế:** P-B10 (cần thêm P-B05, P-C09).
