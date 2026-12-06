# P-A03 · Truyện, Quyển, Chương tạo tức thì và đánh số theo Truyện

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** [P-A12](P-A12-chuong-co-doc-trong.md), [P-B05](P-B05-dau-luong-viet.md)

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
- Trong miền: thao tác qua các lệnh `lib_*` có `op_id`; số Chương theo Truyện; Quyển rỗng và Quyển có Chương; Chương ngoài Quyển. Gửi lại theo [MHT-06](../quy-trinh/mien-ho-tro.md).
- Ngoài miền: Req sai kiểu hoặc ID không tồn tại trả `input.invalid` hoặc lỗi `not_found` theo `loi.toml`, không ghi gì.
- Đã chốt 05/12 (Chia nhóm §6): Quyển rỗng xóa ngay đi thẳng đường xóa vĩnh viễn của N1 (`purged_stub`). N2 quyết định danh sách Chương của lượt; N1 bỏ qua mục đã lưu trữ riêng. Theo quyết định 06/12, Lưu trữ cả Quyển từ nhánh phụ trả `conflict.state`.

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

- **Commit thực hiện** `f18d175` cho lõi và kiểu ts-rs, `b1b333f` sinh lại cầu nối đã được duyệt, `6d96dfb` sửa sau duyệt vòng 1 trên `23a562d`.
- **Kiểm Rust** `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked -q` đều đạt. Toàn workspace đạt 165 ca, bỏ qua 1 ca có sẵn.
- **Kiểm đặc tả** `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.864 ca. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 ca.
- **Kiểm công cụ** `python3 tools/check_boundaries.py` đạt 119 ca. `python3 tools/check_generated_ts.py` và `git diff --check` đạt.
- **Kiểm app** `pnpm run check`, `pnpm run lint`, `pnpm run format:check` đạt. `node --test` đạt 8/8 ca của P-D01.
- **Phiếu kế** [P-A12](P-A12-chuong-co-doc-trong.md) nối Doc cho Chương sau P-A03 và P-A04, rồi [P-B05](P-B05-dau-luong-viet.md) nối luồng viết khi đủ phụ thuộc.
- **Hạn mức** Chưa có số liệu của phiên.

### Duyệt vòng 1

Bất biến ghi trước khi sửa, theo phiên bản đã rebase lên `23a562d`.

- C1 · Mặc định cỡ trang lấy từ danh mục. Tổng Truyện là tổng sau lọc, trước khi phân trang. Các trang kế tiếp giữ thứ tự Kệ đã chốt và không trùng mục.
- C2 · Lọc tên tiếng Việt tương đương NFC/NFD, không phân biệt hoa/thường. Xếp tên theo hướng đã chọn trước khi cắt trang. Tiêu đề trả về giữ nguyên dữ liệu đã lưu.
- C3 · Chi tiết Truyện có hai trường nullable `genre`, `word_count`, luôn `null` trong v0 theo quyết định của chủ dự án.
- C4 · Ba phạm vi có tên rõ. Các số vị trí và số Chương được tính trước khi lọc theo phạm vi.
- C5 · Lịch sử dời ghi vị trí trước–sau và mốc sát bên ở cả hai vị trí cùng giao dịch. Gửi lại trong MHT-06 không ghi thêm lịch sử hay sự kiện.
- C6 · Xóa Quyển rỗng giữ ảnh chụp Quyển trong lịch sử của cùng lượt, xóa dòng Quyển và giữ dấu `purged_stub` qua N1.
- C7 · Lưu trữ Quyển từ nhánh phụ trả `conflict.state` trước mọi thay đổi. Nhánh chính và nhánh phụ giữ Chương ở đúng vị trí.
- Q1 · Tạo Truyện, Quyển và Chương ghi đúng một sự kiện mới mỗi lượt cùng giao dịch. Gửi lại trong MHT-06 giữ ID và số sự kiện.

Chạy `cargo test --locked -q -p lilikan-core review_` trên `c6cc4c2` với các bộ thử hồi quy. Tám ca đỏ đúng lỗi bên dưới. Cùng lệnh trên `6d96dfb` cho 21 ca đạt, 1 ca có sẵn bỏ qua, 0 lỗi. Hai nhóm lọc `foundation::n2_library::tests::review_` và `foundation::n2_library::tests::volume::review_` đều đạt, đủ tám ca.

| Mục | Bộ thử hồi quy | Đỏ trước sửa |
| --- | --- | --- |
| C1 | `review_default_shelf_pages_report_the_filtered_total` | Trang mặc định trả 25 Truyện thay vì 24. |
| C2 | `review_shelf_matches_vietnamese_titles_and_sorts_before_paging` | Truy vấn tiếng Việt trả 0 Truyện thay vì 2. |
| C3 | `review_story_details_include_unavailable_genre_and_word_count` | Thiếu trường metadata, trong khi v0 phải có trường nullable. |
| C4 | `review_named_chapter_scopes_keep_story_numbers` | Phạm vi ngoài Quyển trả cả hai Chương. |
| C5 | `review_move_records_neighbors_at_both_positions` | Cột `neighbors` là NULL sau lượt dời. |
| C6 | `review_empty_volume_purge_preserves_its_snapshot` | Thiếu ảnh chụp Quyển ở lượt xóa. |
| C7 | `review_archiving_from_a_branch_leaves_both_contexts_unchanged` | Cả hai nhánh mất Chương khi Lưu trữ từ nhánh phụ. |
| Q1 | `review_creates_emit_one_event_per_operation` | Không có sự kiện tạo cho Truyện, Quyển hoặc Chương. |

Bổ sung ca gửi lại lượt bỏ nhóm sau khi mở lại kho. Kết quả giữ nguyên vị trí Chương, một lượt N1, một lịch sử N2 và hai sự kiện của lượt theo MHT-06.

### Câu hỏi cho chủ dự án

Đã có câu trả lời cho các câu hỏi vòng 1 trong [quyết định ngày 06/12](https://github.com/nguyenvanhoang0/Lilikan/pull/49#issuecomment-7453791930).

- Dùng `structure.created` đã gộp ở #52. Mỗi lần tạo ghi một sự kiện theo loại đối tượng, cùng giao dịch.
- Kệ mặc định theo khóa Kệ, thời điểm tạo và ID. Lọc tên giữ dấu tiếng Việt, xử lý tương đương NFC/NFD và hoa/thường. Khóa phân số là chuỗi mờ nội bộ N2. Tên rỗng của loại Chương chính dùng khóa dịch khi hiển thị.
- V0 trả `genre` và `word_count` là `null`. Nguồn thể loại thuộc bước hồ sơ Truyện, số chữ thuộc bước thống kê bản chính.
- Hoàn tác và trạng thái Lưu trữ riêng từng nhánh chuyển bước sau. V0 lưu dữ liệu Hoàn tác và bảo vệ nhánh chính trước yêu cầu Lưu trữ từ nhánh phụ.
- Theo góp ý Nên sửa, việc điền `FieldError`, đổi lời đầu tệp ts-rs ở nguồn sinh và chỉnh ví dụ `conflict.state` trong `loi.toml` chuyển phiếu TL dọn dẹp. Mặc định xóa Quyển có Chương vẫn đưa Chương lên Truyện và giữ thứ tự.
