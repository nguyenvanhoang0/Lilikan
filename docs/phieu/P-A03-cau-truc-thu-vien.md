# P-A03 · Truyện, Quyển, Chương tạo tức thì và đánh số theo Truyện

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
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
- Đã chốt 05/12 (Chia nhóm §6): Quyển rỗng xóa ngay đi thẳng đường xóa vĩnh viễn của N1 (`purged_stub`). N2 quyết định danh sách Chương của lượt; N1 bỏ qua mục đã lưu trữ riêng.

## Tiến độ

- [x] `lib_story_create`, `lib_story_get`, `lib_shelf_list`
- [x] `lib_volume_create`, `lib_volume_delete`
- [x] `lib_chapter_create`, `lib_chapter_list` và đánh số theo Truyện
- [x] `lib_chapter_move`, ghi `structure_ops`

## Nghiệm thu

- [x] Tạo Truyện không biểu mẫu: có ngay bìa mặc định, tên rỗng hiển thị "đặt tên truyện"
- [x] Chương mới = Chương cuối + 1; Chương ngoài Quyển xen giữa Chương trong Quyển vẫn đúng số vị trí
- [x] Gửi lại cùng `op_id` không tạo bản ghi thứ hai
- [x] Xóa Quyển rỗng đi thẳng đường xóa vĩnh viễn (`purged_stub`, không qua Lưu trữ); Quyển có Chương thì mặc định dời Chương lên Truyện, không đổi vị trí
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện; không Doc.

## Bàn giao

- **Commit thực hiện** `a7add4f` cho lõi và kiểu ts-rs. `4e30dd9` sinh lại `app/src/lib/bridge/gen/commands.ts` theo phạm vi bổ sung đã được duyệt.
- **Kiểm Rust** `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` đạt. `cargo test -q` toàn workspace đạt 150 ca, bỏ qua 1 ca có sẵn.
- **Kiểm bộ đặc tả** `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.860 ca. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 ca.
- **Kiểm công cụ** `python3 tools/check_boundaries.py` đạt 118 ca. `python3 tools/check_generated_ts.py` đạt.
- **Kiểm app** `pnpm run check`, `pnpm run lint`, `pnpm run format:check` đều đạt.
- **Phiếu kế** [P-B05](P-B05-dau-luong-viet.md) nối ca dùng vào luồng viết sau khi các phụ thuộc đủ.
- **Hạn mức** Chưa có số liệu của phiên.

### Câu hỏi cho chủ dự án

- `lib_volume_delete`: đặc tả 02/12 §3.1 và nghiệm thu P-A03 mặc định đưa Chương về Truyện. Ví dụ `conflict.state` trong `loi.toml` nói thiếu lựa chọn thì xung đột. Mã theo đặc tả. Có cập nhật ví dụ trong danh mục không?
  - **Đã tra** `loi.toml`, 09 · N2 §2, đặc tả 02/12 §3 và phiếu P-A03.
- `lib_volume_delete`: xóa Quyển có Chương ghi đủ vị trí để đưa Chương lên Truyện và đi qua N1 sau khi bỏ nhóm. Cần API Hoàn tác riêng để trả Quyển và các vị trí về trước lượt xóa. Với Lưu trữ, N1 lưu vòng đời theo đối tượng. Nếu Chương còn đặt ở ngoài Quyển trong nhánh khác, lượt Lưu trữ trả `conflict.state`. Quyển có Doc đặt trực tiếp cũng trả `conflict.state` trong phạm vi P-A03. Chốt hợp đồng Hoàn tác và cách lưu trữ chỉ trong một nhánh ở phiếu nào?
  - **Đã tra** 09 · N2 §2, đặc tả 02/12 §3.1–3.2, Chia nhóm §6, DDL N2 và API N1 của P-A02.
- `lib_shelf_list`, `lib_story_get`, `lib_chapter_move`: bảng lệnh mô tả hành vi, chưa chốt từng trường. Kệ hiện liệt kê Truyện, lọc theo đoạn tên và phân trang bằng độ lệch; dời Chương dùng ID Chương đứng sau vị trí đích, bỏ trống để đưa xuống cuối. P-B05 có dùng các trường này không, và phần mục khác trên Kệ, thể loại và tổng chữ của Truyện sẽ nối qua nguồn nào?
  - **Đã tra** `lenh_nen_v0.toml`, 09 · N2 §1–2, DDL N2 và mục Không làm của P-A03.
- `lib_story_create`, `lib_volume_create`, `lib_chapter_create`: hợp đồng v0 §2 yêu cầu sự kiện cùng giao dịch. Danh mục có `structure.moved` cho dời và đổi thứ tự, chưa có mã sự kiện tạo tức thì. Mã dùng sự kiện có sẵn cho dời, xóa và lưu trữ. Có cần bổ sung mã tạo trong phiếu TL không?
  - **Đã tra** Hợp đồng giao tiếp v0 §2, `danh_muc_ma.toml` mục `event_kind` và `lenh_nen_v0.toml`.
