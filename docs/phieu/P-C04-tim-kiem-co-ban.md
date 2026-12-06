# P-C04 · Tìm ngoại tuyến có dấu và không dấu trên bản văn đã lưu

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A04](P-A04-vong-ghi-ban-van.md) · **Mở khóa** —

## Mục tiêu

`index.sqlite3` cập nhật từ sự kiện `doc.saved` qua con trỏ `search`; hàm bỏ dấu Rust khớp `bo_dau_mau.json`; `search_query`, `search_status`.

## Đọc

- [09 · N5](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-06)
- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §12.3
- `docs/phat-trien/sqlite/index/0001_n5_tim_kiem.sql`, `docs/phat-trien/sqlite/bo_dau.py`, `bo_dau_mau.json`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`

## Hợp đồng

Không đổi.

## Dữ liệu

Chỉ mục dựng lại được; đổi bộ phân tích thì tăng `analyzer_version` và dựng lại.

## Miền hỗ trợ

- MHT-02 và MHT-05. Dùng tệp kho Lilikan và hàng ghi chung của `Vault`.
- Tra bản chính đã lưu trong ngữ cảnh đã chọn. Đoạn trả về kèm revision dùng để lập chỉ mục và con trỏ JSON để định vị trong revision đó.

## Tiến độ

- [x] Hàm bỏ dấu Rust và 17 ca mẫu
- [x] Cập nhật chỉ mục từ `doc.saved` qua con trỏ `search`
- [x] `search_query`, `search_status`
- [x] Lọc nguồn của mô-đun đang tắt

## Nghiệm thu

- [x] 17 ca `bo_dau_mau.json` khớp từng trường
- [x] "duong" và "Đường" ra cùng đoạn, "dương" không ra "đường"
- [x] Lưu Doc rồi tìm thấy trong một chu kỳ con trỏ
- [x] Nguồn của mô-đun đang tắt bị lọc, không xóa
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không tìm cảnh, tìm theo mốc.

## Bàn giao

- Commit triển khai sau rebase `49ecd31`. Commit sửa sau duyệt vòng 1 `05a1697`. Nền `main` tại `bfa79bb`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` và `git diff --check` đều đạt. 249 ca Rust đạt, gồm 10 ca N5 và kiểm đủ 17 mẫu bộ phân tích.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.865 mục. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 mục. Mọi `tools/check_*.py` đạt, gồm 140 mục ranh giới và xác nhận kiểu sinh khớp nguồn.
- `pnpm run check`, `pnpm run lint` và `pnpm run format:check` trong `app/` đều đạt.
- `search_query`, `search_status` và chu kỳ cập nhật dùng API Rust của N5. Nối adapter IPC và gọi chu kỳ từ luồng ứng dụng nằm ngoài phạm vi sửa của phiếu.
- Phiếu kế theo mục Mở khóa · —.

### Quyết định đã chốt

- **C04-1** Lõi tự chọn cột theo Thiết kế SQLite §12.3. Lựa chọn chế độ tìm kiếm đi cùng lúc nối P08.
- **C04-2** N5 dùng `vault_info.vault_id` do luồng `vault_open` cung cấp (P-A09). Lập chỉ mục đợi ID thật và dựng lại khi Index có ID kho khác.
- **C04-3** `search.all` là tính năng lõi trong v0, với một con trỏ chung. Trạng thái tắt tìm theo phạm vi và bù mốc khi bật lại thuộc đợt sau.

**Câu hỏi cho chủ dự án**

- **Đọc cấu hình cùng snapshot.** `cfg_scope_get` hiện chỉ nhận `Vault` và mở snapshot riêng. Mục Nên sửa trong PR #60 cần API đọc cấu hình N6 nhận kết nối của bên gọi. Chủ dự án muốn giao thay đổi API N6 này cho phiếu TL nào?

**Đã tra** N5 §1 và §4, 17 §6.2, Thiết kế SQLite §12.3, `bo_dau.py`, DDL index 0001, MHT-02 và MHT-05, API `Vault` và con trỏ N1, `cfg_scope_get` của N6, `lenh_nen_v0.toml` và [quyết định trên PR #60](https://github.com/nguyenvanhoang0/Lilikan/pull/60#issuecomment-7458593941).

### Bất biến khi sửa sau duyệt vòng 1

- **C04-B1 · Luồng ghi.** Workspace ghi được trong khi N5 đang chờ ghi Index, ở cả lần dựng và lô tăng dần. Chỉ xác nhận mốc đã lập chỉ mục sau commit Index. Lỗi ghi Index giữ mốc và cho phép thử lại.
- **C04-B2 · Nguồn sự kiện.** Doc còn lưu trữ bị lọc. Khi N1 khôi phục một nhóm, N5 lập lại đầu hiện hành của từng Doc trong `items`, kể cả khi `doc.saved` đã qua con trỏ.
- **C04-B3 · Tiêu đề.** Doc trắng đã commit có kết quả tiêu đề ở cả lần dựng và lô `doc.created`. Kết quả dùng revision bền và con trỏ mở cả Doc.
- **C04-B4 · Xếp hạng.** Phép khớp có dấu giữ phân biệt dấu. Tiêu đề khớp đúng được ưu tiên qua chữ hoa/thường. Tìm không dấu ưu tiên khớp dấu gốc khi cùng mức ưu tiên tiêu đề.

### Kiểm trước và sau bản sửa

Trên mã trước sửa `c93abd4` cùng bộ thử mới, `cargo test -q -p lilikan-core review_c04_b` đỏ 4/4 (mã thoát 101).

- `review_c04_b1_saves_while_index_write_is_blocked` hết thời gian chờ lượt lưu khi SQLite báo N5 đang chờ khóa Index.
- `review_c04_b2_indexes_restored_doc_from_group_items` trả 0 kết quả cho Doc đã khôi phục.
- `review_c04_b3_indexes_committed_title_before_first_content_save` trả 0 kết quả cho tiêu đề Doc trắng.
- `review_c04_b4_prioritizes_exact_title_and_original_accents` trả đoạn thân bài trước tiêu đề “Đường” với `limit=1`.

Sau sửa `05a1697`, `cargo test -q -p lilikan-core foundation::n5_search` đạt 10/10. Ca dựng lại bộ phân tích với `limit=1` xác nhận con trỏ tiến đến mốc của snapshot đã dựng và trạng thái hết cập nhật. Ca lỗi ghi Index tiếp tục kiểm con trỏ giữ nguyên rồi thử lại thành công.
