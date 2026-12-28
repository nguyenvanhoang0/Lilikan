# P-A73 · Đánh dấu việc của Truyện ở Lưu trữ thì báo đang ở Lưu trữ

- **Tạo lúc** 2026-12-26 11:03 (UTC+07:00)
- **Ảnh hưởng đến** `lib_review_resolve`; phiếu nối màn Cần xử lý (dự kiến).
- **Bản sửa của** Không có. Câu 1 của lượt duyệt #915 ([P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md)): Truyện vào Lưu trữ sau khi danh sách đã tải, rồi tác giả đánh dấu việc của nó, thì lõi báo không tìm thấy dù việc vẫn còn. Chủ dự án chọn 26/12 11:01: báo đang ở Lưu trữ, để tác giả biết là khôi phục được. TL đã chạy thử hướng sửa ở Hợp đồng: đạt, 21 ca cũ không đổi.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md) đã gộp #915); **Mở khóa** [P-E10](P-E10-noi-man-can-xu-ly.md)

## Mục lục đọc

**5 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A73`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 126–162 | 126–162 | 170 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 264–299 | 264–299 | 154 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/tests/review_commands.rs` | dòng 1–133 | 1–133 | 329 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/tests/review_commands.rs` | dòng 265–335 | 265–335 | 186 |
| 5 | `docs/phat-trien/hop-dong/loi.toml` | dòng 33–34 | 33–34 | 43 |


## Mục tiêu

Tác giả mở Cần xử lý, thấy một việc của «Mùa gió chướng», rồi đưa Truyện đó vào Lưu trữ ở màn khác. Quay lại bấm Bỏ qua: app nhận lỗi «đang ở Lưu trữ», không phải «không tìm thấy», và việc giữ nguyên. Khôi phục Truyện rồi bấm lại thì được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | `notfound.archived`, hàng việc không đổi; khôi phục Truyện thì đánh dấu được |
| 2 | Việc đã ở đúng trạng thái muốn đặt, Truyện ở Lưu trữ | `notfound.archived` |
| 3 | `item_id` không có | `notfound.object` như nay |
| 4 | Việc có **đích** ở Lưu trữ, Truyện đang dùng | đánh dấu được như nay |
| 5 | Đọc danh sách khi Truyện ở Lưu trữ | không có việc của Truyện đó, như nay |
| 6 | Tắt cả Wiki và Timeline; một việc của Wiki, một việc của Timeline | đọc được cả hai, đánh dấu từng việc được (hồi quy, bù ca 10 của [P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md)) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/review_commands.rs`, `crates/lilikan-core/src/foundation/n2_library/tests/review_commands.rs`; một ca ở bộ thử adapter của hai lệnh. Không migration, không đổi kiểu, không mã lỗi mới.

## Hợp đồng

- `lib_review_resolve`: việc có trong hàng đợi nhưng phạm vi của nó ở Lưu trữ thì trả `notfound.archived`; việc không có, hoặc phạm vi đã xóa vĩnh viễn, thì `notfound.object`. Kiểm trong cùng giao dịch, trước khi so trạng thái.
- `lib_review_list` không đổi.
- **Tên thiếu là chuỗi rỗng**, không phải `null` (chủ dự án chốt 26/12 11:01): `story_title`, `target_title` giữ kiểu như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- Ngoài miền: tự khôi phục Truyện từ màn Cần xử lý.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Sửa `lib_review_resolve`, chú thích của hàm
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Sáu ca của Bảng ca đạt; ca 1, 2 đỏ trước khi sửa.
- [x] Bộ thử của [P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md) đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - Gộp #934 (`1f99e706`) 28/12 theo quy tắc tạm Tauri Windows (`duyet-pr.md` §1), chủ dự án cho gộp 08:12: ba lượt chỉ đỏ `b17`, rồi `b33` hai lần; mọi job khác xanh. Lệnh kiểm trên máy đạt.

## Không làm

Nối màn Cần xử lý; ẩn tên đích của loại việc app chưa biết (góp ý Nên sửa khác của #915, để đợt dọn dẹp).

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu**, 1/1 mục Rust. Đọc thêm SO_HUU.toml (làn), danh mục và hợp đồng (đối chiếu tên), src-tauri/src/tests.rs (ca IPC), chữ ký TestVault (mở lại kho), duyet-pr.md §2–6 và mẫu PR (tự duyệt).
- **Đã xong** · Trong giao dịch đánh dấu, kiểm phạm vi trước khi so trạng thái, kể cả khi đã trúng đích. Truyện ở Lưu trữ trả `notfound.archived`, việc giữ nguyên qua lần mở kho sau. Khôi phục rồi đánh dấu được. Thiếu việc hoặc phạm vi đã xóa trả `notfound.object`. Giữ nguyên danh sách, tên và cách xử lý đích.
- **Kiểm** · Ca 1, 2 và IPC đỏ trên mã cũ với `notfound.object`, xanh sau sửa. Ca 3–6 hồi quy xanh cả hai lượt. Đạt 25 ca review_commands và IPC. Đạt fmt, Clippy, cargo test --no-fail-fast (2.844 đạt, 7 bỏ qua), SQLite, hợp đồng, mọi tools/check_*.py, check, lint, format:check của app. Chạy trực tiếp vì quick_check giới hạn 900 giây. Dùng môi trường có sẵn vì setup_env.sh thiếu sudo.
- **Tự kiểm** · Đã rà quyết định trên phiếu và PR. Ca đỏ đi qua thao tác lưu trữ trước khi gửi lệnh. Sửa tại truy vấn phạm vi, không phụ thuộc loại việc. Không thấy hành vi đã chốt nào còn thiếu trong phạm vi.
- **Còn mở** · P-E10 nối màn Cần xử lý.
- **Tiêu hao** · Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo. Một phiên.
- **Câu hỏi cho chủ dự án** · Không có.
