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

- Commit thực hiện `63a4e48`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đều đạt. 240 ca Rust đạt, gồm 5 ca P-C04. Ca bộ phân tích đối chiếu cả ba trường của 17 mẫu.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1865 ca. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 ca. `tools/check_boundaries.py` đạt 139 ca và `tools/check_generated_ts.py` xác nhận kiểu sinh khớp nguồn.
- `pnpm run check`, `pnpm run lint` và `pnpm run format:check` trong `app/` đều đạt.
- `search_query`, `search_status` và chu kỳ cập nhật dùng API Rust của N5. Nối adapter IPC và gọi chu kỳ từ luồng ứng dụng nằm ngoài phạm vi sửa của phiếu.
- Phiếu kế theo mục Mở khóa · —.

**Câu hỏi cho chủ dự án**

- **C04-1** 09 §1 mặc định tìm có dấu và tách lựa chọn không dấu. Thiết kế SQLite §12.3 tự chọn cột bằng `co_dau` để “duong” và “Đường” khớp cùng đoạn như nghiệm thu. Lõi dùng quy tắc §12.3. Khi nối giao diện, tác giả sẽ có thêm lựa chọn ép chế độ có dấu cho từ không có dấu như “duong” không?
- **C04-2** `Vault::open` mới dựng schema và chưa điền `vault_info`. N5 dùng ID Thư viện cho đến khi có `vault_info.vault_id` rồi dựng lại nếu căn cước đổi. Luồng mở kho sẽ điền `vault_info.vault_id` ở bước nào trước khi lập chỉ mục?
- **C04-3** 09 §1 yêu cầu dừng tác vụ FTS khi tắt `search.all` theo phạm vi. Truy vấn đọc cờ hiệu lực N6 và chu kỳ cập nhật tôn trọng con trỏ `paused`. Khi nối luồng ứng dụng, bên nào giữ lịch cập nhật và bù các mốc đã lưu trong thời gian một phạm vi tắt tìm kiếm?

**Đã tra** N5 §1 và §4, Thiết kế SQLite §12.3, `bo_dau.py`, DDL index 0001, MHT-02 và MHT-05, API `Vault` và con trỏ của N1, cấu hình N6, `lenh_nen_v0.toml`.
