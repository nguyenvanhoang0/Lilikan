# P-A13 · Danh sách Chương trả `doc_id`

- **Làn** A · **Bước** S2 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A12](P-A12-chuong-co-doc-trong.md) · **Mở khóa** [P-B10](P-B10-noi-giao-dien-luong-viet.md)

## Mục tiêu

`lib_chapter_list` trả ID Doc của mỗi Chương để giao diện mở được Chương cũ từ danh sách (câu hỏi B05-Q5, [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6). Từ P-A12, mỗi Chương mới có một Doc trống trong cùng giao dịch.

## Đọc

- P-A12 (cách Chương gắn Doc), `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` (`chapter_docs`)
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

- [ ] Thêm `doc_id` vào kết quả, sinh lại kiểu TS

## Nghiệm thu

- [ ] Tạo hai Chương, `lib_chapter_list` trả đúng `doc_id`; `ed_doc_open` với `doc_id` đó mở được Doc trống
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi phân trang, không thêm trường khác.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
