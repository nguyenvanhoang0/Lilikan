# P-C55 · SQLite bớt khóa bộ nhớ chung, bộ thử lõi chạy nhanh hơn; lỗi «locking protocol» được thử lại thay vì báo hỏng

- **Tạo lúc** 2027-01-02 20:03 (UTC+07:00)
- **Ảnh hưởng đến** Mọi lượt CI có Rust; lưu và tìm kiếm.
- **Bản sửa của** Không có. Câu hỏi của người làm ở [P-C52](P-C52-ca-rust-cham-nhat.md) và đề xuất ở báo cáo duyệt [#1930](https://github.com/nguyenvanhoang0/Lilikan/pull/1930).

- **Làn** A · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thường · **Dấu** CI · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Gấp** (CI là chỗ nghẽn của mọi phiếu)
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C55`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `.cargo/config.toml` | dòng 1–4 | 1–4 | 34 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 1040–1095 | 1040–1095 | 150 |
| 3 | `docs/phieu/P-C52-ca-rust-cham-nhat.md` | dòng 60–116 | 60–116 | 629 |

## Mục tiêu

862 ca lõi chạy bốn luồng mất 156 giây; người làm P-C52 đo được 36 giây khi SQLite không giữ sổ đếm bộ nhớ chung. Sau phiếu này, app và bộ thử cùng dùng một bản SQLite dựng như vậy, và bảng đo ở Bàn giao nói rõ job Lõi Rust bớt được bao nhiêu trên từng hệ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Dựng app, bộ thử, bộ cài, máy người làm | cùng cờ `-DSQLITE_DEFAULT_MEMSTATUS=0 -USQLITE_ENABLE_MEMORY_MANAGEMENT`, đặt **một** chỗ; `LIBSQLITE3_FLAGS` có sẵn ở máy khác thì bộ thử ca 2 đỏ |
| 2 | Hỏi SQLite đang chạy bằng `PRAGMA compile_options` | `DEFAULT_MEMSTATUS=0` có mặt, `ENABLE_MEMORY_MANAGEMENT` vắng; các cờ khác và phiên bản y như trước |
| 3 | Đo trước và sau: ca đơn vị của lõi, job Lõi Rust ở Linux và Windows | bảng ở Bàn giao, cùng commit, cùng số ca. Không nhanh hơn rõ ở hệ nào thì nói rõ |
| 4 | Kho 300.000 tiếng ở app: mở, lưu, tìm, dựng lại chỉ mục | không chậm hơn, bộ nhớ không tăng rõ |
| 5 | Đọc WAL quá 100 lần không được, SQLite trả `SQLITE_PROTOCOL` | mã `db.busy`, được thử lại; không phải `db.integrity`, không hộp báo hỏng kho |
| 6 | `SQLITE_CORRUPT`, `SQLITE_NOTADB`, các lỗi khác ở bảng ánh xạ | như nay |

## Phạm vi sửa

`.cargo/config.toml` (mục `[env]`), `.github/workflows/` (chỉ khi khóa bộ đệm phải đổi để dựng lại), `crates/lilikan-core/src/foundation/n1_vault/storage/` (`mod.rs`, bộ thử). Không đổi phiên bản `rusqlite`, không migration, không màn.

## Hợp đồng

- Mã hiện không gọi `sqlite3_status`, `sqlite3_memory_used`, giới hạn heap hay `sqlite3_release_memory`, nên hai cờ này không đổi hành vi nào app đang dựa vào. Người làm kiểm lại trước khi sửa.
- Chỉ đặt ở CI là **không** được: bộ thử sẽ chạy trên một bản SQLite khác bản tác giả dùng.
- Ca 5 dựng bằng mã lỗi, không cần tái hiện cuộc đua thật.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-07.
- **Ngoài miền:** đổi `cache_size`, `mmap_size`, chế độ WAL.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giảm số ca để lấy thời gian.

## Bàn giao

Điền trước khi mở PR.
