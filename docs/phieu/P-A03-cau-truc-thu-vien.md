# P-A03 · Truyện, Quyển, Chương tạo tức thì và đánh số theo Truyện

- **Làn** A · **Bước** S2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Ca dùng N2 cho các lệnh `lib_story_create`, `lib_story_get`, `lib_volume_create`, `lib_volume_delete`, `lib_chapter_create`, `lib_chapter_move`, `lib_chapter_list`, `lib_shelf_list` (kiểu Req/Res xuất qua ts-rs).

## Đọc

- [09 · N2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01)
- `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql`
- Quyết định 23/11 tạo tức thì, 02/12 đánh số và xóa Quyển (Tổng hợp quyết định)
- `docs/phat-trien/hop-dong/lenh_nen_v0.toml` các lệnh `lib_*`

## Phạm vi sửa

`crates/lilikan-core/src/nen/n2_thu_vien/`; kiểu Req/Res mới đặt cạnh ca dùng, sinh vào `app/src/lib/types/gen/`.

## Hợp đồng

Theo tên lệnh trong `lenh_nen_v0.toml`; mutation có `op_id`.

## Dữ liệu

Ghi `structure_ops` cho dời, đánh số lại. Xóa Quyển có nội dung: chuyển lên Truyện (giữ ràng buộc) hoặc lưu trữ cả Quyển qua N1.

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
