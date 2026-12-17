# P-A23 · Ánh xạ lỗi tệp và thử lại khóa chia sẻ của bộ tệp

- **Làn** A · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md) (đã xong); **Mở khóa** [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A18](P-A18-nhap-goi-co-xem-truoc.md). Chạy song song với [P-A22](P-A22-moc-commit-seq-ben-cua-workspace.md) và [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md); không chung tệp.

## Mục lục đọc

**3 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A23`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md` | Bất biến | 26–35 | 264 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.4. Giao dịch an toàn với tệp ảnh | 282–288 | 299 |
| 3 | `docs/quy-trinh/quy-uoc-ma.md` | 3. Rust | 63–74 | 302 |

Ngoài bảng: `docs/phat-trien/hop-dong/loi.toml` (mô tả `io.permission`, `io.unreadable`, `input.invalid`, `op.timeout`, `conflict.state` đã ghi chỗ dùng của phiếu này); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` nhóm `[goi]` (`thu_lai_khoa_chia_se_so_lan`, `_cach`, `_tran`); `docs/quy-trinh/mien-ho-tro.md` MHT-10, MHT-11; `crates/lilikan-core/src/common/file_ops.rs` (hệ tệp giả của P-A21, chỉ để dùng); ánh xạ `From<io::Error>` hiện có ở `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs`.

## Mục tiêu

Mọi thao tác tệp của bộ tệp (sao lưu A16, dựng kho A17, nhập A18) đi qua **một** hàm ánh xạ lỗi Windows sang mã lỗi sản phẩm và **một** bộ thử lại khóa chia sẻ có ngân sách, để ba phiếu không mỗi nơi một cách. Lỗi giả mã 32 ở hai lượt đầu cho đúng một lần công bố tại 300 ms ảo. Khóa kéo dài với mặc định trả `op.timeout` tại 3.000 ms sau 5 lượt I/O, gồm lượt đầu và 4 lượt thử lại. Ca riêng đặt trần cao hơn 3.100 ms để chạm đủ 5 lượt thử lại. Đường `From<io::Error>` của kho SQLite giữ hành vi hiện hành.

## Đã chốt (12/12, quyết định TL, chủ dự án đồng ý)

- **Không thêm mã lỗi mới.** Dùng mã sẵn có trong `loi.toml` (mô tả đã ghi chỗ dùng).
- **Bảng ánh xạ** (mã Win32 → mã sản phẩm, lý do chẩn đoán trong `detail`, tự thử lại):

| Lỗi | Mã sản phẩm | `detail.reason` | Thử lại |
|---|---|---|---|
| 5 (từ chối), 19 (chỉ đọc), `PermissionDenied` | `io.permission` | — | không |
| 112 (đĩa đầy), 39, `StorageFull` ở đích của gói | `io.disk_full` | — | không (người dùng dọn ổ rồi bấm lại) |
| 32, 33 (khóa chia sẻ) | `op.timeout` khi hết ngân sách | `share_violation` | có, theo ngân sách |
| 206, 123, 111, 161 (đường dẫn hoặc tên bị từ chối) | `input.invalid`, trường `destination` có `reason_key = "path_rejected"` | `path_rejected` | không |
| 2, 3, 21, 53, 64, 67, 1167 (đích biến mất, ổ rút) | `io.unreadable` | `target_lost` | không; dừng lượt theo MHT-11 |
| còn lại (gồm 1224) | `io.unreadable` | `unclassified` | không |

- **Ngân sách thử lại** là ba tham số `[goi] thu_lai_khoa_chia_se_so_lan` (5), `_cach` (100 ms, gấp đôi mỗi lần), `_tran` (3.000 ms, đồng hồ đơn điệu), đều `thu`. Ba lượt trong ca của P-A21 chỉ là dữ kiện kiểm thử, không phải ngân sách.
- **Dùng chung cả đường đọc và ghi** của gói; chỉ khóa 32 và 33 được thử lại. Thử lại nằm *trong* một thao tác tệp, không thử lại cả lượt sao lưu hay nhập.
- Hết ngân sách giữ nguyên trạng thái trước lượt (thế hệ hiện hành, độ phủ, kho đích), theo quyết định TL ở PR #155.
- Theo quyết định TL ở PR #182, A16–A18 chọn hành vi bằng `code` và `fields[].reason_key`. `AppError.detail` là chuỗi chẩn đoán, có thể chứa JSON `{"reason":"…"}` cho log và bộ thử.

## Bất biến

1. **Một chỗ ánh xạ.** Mọi lỗi `io::Error` của thao tác tệp bộ tệp đi qua hàm ánh xạ này; không `match` mã Win32 ở nơi khác trong `package/`, `backup/`, `rebuild/`, `import/`. **Ngoại lệ có tên:** việc khóa tệp khóa kho (`try_lock_exclusive` ở `rebuild/folder.rs`, `rebuild/restore.rs`, `storage/mod.rs`) vẫn so `raw_os_error` với `fs2::lock_contended_error()` để trả `vault.locked`; lỗi khóa khác đi qua `From<io::Error>` của kho SQLite. Việc mở tệp khóa vẫn qua `with_file_retry`. Ví dụ: P-A16 gặp mã 206 → `input.invalid` do hàm này trả, không tự dựng.
2. **Chỉ thử lại khóa thoáng qua.** Ví dụ: 32, 32, thành công trong 300 ms → thành công, 2 lần thử lại; 32 mọi lần → khi chạm trần thời gian hoặc hết số lượt, tùy giới hạn nào đến trước, trả `op.timeout`, lý do chẩn đoán `share_violation`, `retry = true`.
3. **Đồng hồ đơn điệu.** Khoảng chờ đo bằng đồng hồ của P-A14, không `sleep` thật trong bộ thử. Ví dụ: chờ 100, 200, 400, 800, 1.600 = 3.100 ms vượt trần nên lần chờ cuối cắt còn 1.500 ms (tổng 3.000). Tại trần, dừng trước lượt I/O kế tiếp. Bộ thử gọi cùng API với `TestClock` và lịch lỗi P-A21.
4. **Lỗi không thử lại dừng ngay.** Ví dụ: 5 ở lần chạm 1 → `io.permission`, không lần thử lại nào.
5. **Giữ hành vi hiện có.** `From<io::Error>` hiện tại (`PermissionDenied` → `io.permission`, `StorageFull` → `db.disk_full`, còn lại `io.unreadable`) không đổi cho đường kho SQLite; hàm mới chỉ dùng cho thao tác tệp của gói. Ví dụ: ca hiện có của `storage` vẫn xanh nguyên.
6. **Số lần thử không vượt cấu hình.** Đổi `thu_lai_khoa_chia_se_so_lan` thành 2 trong bộ thử → đúng 2 lần thử lại.

## Bảng ca

| # | Ca | Kết quả bắt buộc |
|---|---|---|
| 1 | Khóa 32 ở lần chạm 1 và 2, lần 3 thành công | Thành công; 2 lần thử lại; chờ 100 + 200 ms |
| 2 | Khóa 32 mọi lần chạm | `op.timeout`, lý do chẩn đoán `share_violation`, `retry = true`. Mặc định dừng ở 3.000 ms sau 5 lượt I/O. Trần thử trên 3.100 ms cho 6 lượt I/O (5 lượt thử lại). Giữ thế hệ và độ phủ cũ. |
| 3 | Khóa 32 mọi lần, đồng hồ thử vượt 3.000 ms trong lần thử lại thứ ba (lượt I/O thứ tư) | `op.timeout` sau lượt I/O thứ tư |
| 4 | Từ chối 5 ở lần chạm 1 | `io.permission`; không thử lại |
| 5 | Chỉ đọc 19 | `io.permission` |
| 6 | Đĩa đầy 112 ở byte 400 | `io.disk_full`; không thử lại; tệp tạm còn 400 byte để người gọi dọn |
| 7 | Đường dẫn quá dài 206 | `input.invalid`, trường `destination` có `reason_key = "path_rejected"`. Một lượt I/O. |
| 8 | Đích biến mất 3 hoặc ổ rút 21 giữa lượt | `io.unreadable` sau một lượt I/O tại điểm lỗi. Chi tiết chẩn đoán ghi `target_lost`. |
| 9 | Mã lạ (ví dụ 1) | `io.unreadable`, `unclassified` |
| 10 | Đặt số lần thử 2 trong bộ thử, khóa mọi lần | Đúng 2 lần thử lại |
| 11 | Khóa 32 một lần rồi từ chối 5 | `io.permission` ở lần chạm 2; 1 lần thử lại |
| 12 | `PermissionDenied` ngữ nghĩa Rust (Linux) | `io.permission`, cùng kết quả mã 5 |
| 13 | Điểm lỗi đặt mà không chạm | Bộ thử hỏng (P-A21 bất biến 4) |
| 14 | Đường `From<io::Error>` của kho SQLite | Không đổi (bất biến 5) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/file_errors.rs` (ánh xạ và thử lại), `file_errors/tests.rs` và một dòng khai báo trong `n1_vault/mod.rs`. Theo góp ý #182, `common/clock*` cung cấp cách chờ theo đồng hồ P-A14 và `common/file_ops*` đánh dấu nguồn tại lỗi tiêm, dùng chung thư mục tạm cho bộ thử P-A21/P-A23. Không chạm `package/` (P-A15), `storage/`, `modules/`, `app/`, `src-tauri/`, và không đổi `loi.toml`, `tham_so_mac_dinh.toml` (đã chốt ở PR TL). Nếu tệp TS sinh ra đổi, commit lại.

## Hợp đồng

Không đổi. Hàm ánh xạ và bộ thử lại là nội bộ của lõi; không lên IPC. Mã lỗi và tham số đã chốt ở PR TL.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: Windows cục bộ, thư mục NTFS, đích ổ cục bộ hoặc ổ rời gắn vào (MHT-07 đến MHT-11).
- **Ngoài miền:** ổ mạng, OneDrive hoặc đồng bộ đám mây giữ khóa lâu; phần mềm diệt vi-rút giữ khóa quá ngân sách (người dùng thử lại theo `op.timeout`); mã lỗi Win32 chưa nằm trong bảng (ra `unclassified`).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế N1: ca đỏ cho 14 ô; chỉ nơi cần gọi hàm ở A16, A17, A18)
- [x] Hàm ánh xạ và ca 4 đến 9, 12, 14
- [x] Bộ thử lại và ca 1 đến 3, 10, 11, 13
- [x] Ghi Bàn giao (chữ ký hàm, cách bọc một thao tác tệp, cách A16, A17, A18 gọi)

## Nghiệm thu

- [x] 14 ca có bộ thử, đỏ trước khi sửa
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt, `kiem_tra.py` đạt, CI xanh (cả Windows)
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).
- [x] Không còn `match` mã Win32 ngoài hàm này trong `n1_vault/` (ghi lệnh tìm vào Bàn giao)

## Không làm

Thêm mã lỗi; đổi `From<io::Error>` của kho SQLite; thử lại cả lượt sao lưu hay nhập; ổ mạng; giao diện thông báo lỗi.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu, 5/5 mục tiếp tục, 6/6 mục sửa góp ý, 3/3 mục phiếu và 1/1 mục Rust. Đọc thêm quyết định #182 và mục giới hạn bản sửa để chốt điểm nối đồng hồ, nguồn lỗi và phạm vi.
- **Đã xong** Mã ở `92f2528`. A16 bọc ghi, flush và đổi tên thế hệ. A17 bọc đọc gói, ghi đích tạm và công bố thư mục. A18 bọc đọc và ghi vùng tạm. Mỗi lần gọi `n1_vault::file_errors::with_file_retry(clock: &dyn Clock, operation: impl FnMut() -> io::Result<T>) -> Result<T, AppError>` bọc một thao tác có thể thử lại an toàn. Bộ thử đặt `TestClock` và lịch `file_ops::with_faults` quanh cùng điểm gọi. Chỉ xác nhận thế hệ, độ phủ hoặc kho đích sau thành công.
- **Kiểm** `cargo test --locked -p lilikan-core round_one_` đỏ ở 3 phép tái hiện tại `ed011ca`: hai ca API dừng ở lượt đầu, phép mô phỏng Win32 gọi 6 lượt và giữ đồng hồ ở 0 ms. Ca API hiện đạt 300 ms với một lần công bố, hoặc dừng ở 3.000 ms sau 5 lượt và giữ thế hệ, độ phủ 40. Ca kề kiểm errno Linux và giới hạn lượt độc lập. `rg -n 'raw_os_error' crates/lilikan-core/src/foundation/n1_vault` xác nhận bảng mã tập trung ở bộ ánh xạ tệp. Fmt, Clippy lõi, bộ thử lõi, kiểm SQLite, hợp đồng, tools và ba lệnh app chạy cục bộ.
- **Còn mở** Không. Đã gộp 13/12 (cd7f558, PR #182) sau duyệt vòng 2 Đạt.
- **Tiêu hao** 3 phiên. Số đo hạn mức 5 giờ và đỉnh ngữ cảnh không khả dụng.

**Câu hỏi cho chủ dự án**

Các câu hỏi vòng 1 đã chốt ở #182. A16–A18 xử lý theo `code` và `fields[].reason_key`. Chuỗi JSON trong `AppError.detail` dùng cho chẩn đoán.
