# P-A03 · Truyện, Quyển, Chương tạo tức thì và đánh số theo Truyện

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Ca dùng N2 cho các lệnh `lib_story_create`, `lib_story_get`, `lib_volume_create`, `lib_volume_delete`, `lib_chapter_create`, `lib_chapter_move`, `lib_chapter_list`, `lib_shelf_list` (kiểu Req/Res xuất qua ts-rs).

## Đọc

- [09 · N2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01)
- `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql`
- [A1.2 · Quyết định và lộ trình](../thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md) dòng 3 (tạo tức thì Truyện, Quyển, Chương)
- [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24) dòng "Quyển và Chương ngoài Quyển"; [mục 02/12](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-12-02) dòng "Xóa Quyển", "Lưu trữ cả Quyển", "Đánh số Chương"
- `docs/phat-trien/hop-dong/lenh_nen_v0.toml` các lệnh `lib_*`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`; kiểu Req/Res mới đặt cạnh ca dùng, sinh vào `app/src/lib/types/gen/`.

## Hợp đồng

Theo tên lệnh trong `lenh_nen_v0.toml`; mutation có `op_id`.

## Dữ liệu

Ghi `structure_ops` cho dời, đánh số lại. Xóa Quyển có nội dung: chuyển lên Truyện (giữ ràng buộc) hoặc lưu trữ cả Quyển qua N1.

## Miền hỗ trợ
- Trong miền: thao tác qua các lệnh `lib_*` có `op_id`; số Chương theo Truyện; Quyển rỗng và Quyển có Chương; Chương ngoài Quyển.
- Ngoài miền: Req sai kiểu hoặc ID không tồn tại trả `input.invalid` hoặc lỗi `not_found` theo `loi.toml`, không ghi gì.
- **Cần chốt trước `san_sang`:** "Xóa Quyển rỗng xóa hẳn" mâu thuẫn DDL (cấm xóa dòng `objects`); đề xuất đi thẳng đường xóa vĩnh viễn của N1 (`purged_stub`) và sửa câu nghiệm thu ([Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) A02-Q4). Danh sách Chương khi lưu trữ Quyển: theo nhánh đang thao tác hay mọi nhánh, và Chương đã lưu trữ riêng được bỏ qua (A02-Q1).

## Tiến độ

- [ ] `lib_story_create`, `lib_story_get`, `lib_shelf_list`
- [ ] `lib_volume_create`, `lib_volume_delete`
- [ ] `lib_chapter_create`, `lib_chapter_list` và đánh số theo Truyện
- [ ] `lib_chapter_move`, ghi `structure_ops`

## Nghiệm thu

- [ ] Tạo Truyện không biểu mẫu: có ngay bìa mặc định, tên rỗng hiển thị "đặt tên truyện"
- [ ] Chương mới = Chương cuối + 1; Chương ngoài Quyển xen giữa Chương trong Quyển vẫn đúng số vị trí
- [ ] Gửi lại cùng `op_id` không tạo bản ghi thứ hai
- [ ] Xóa Quyển rỗng xóa hẳn; Quyển có Chương thì mặc định dời Chương lên Truyện, không đổi vị trí
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện; không Doc.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
