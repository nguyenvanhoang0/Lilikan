# P-C55 · SQLite bớt khóa bộ nhớ chung, bộ thử lõi chạy nhanh hơn; lỗi «locking protocol» được thử lại thay vì báo hỏng

- **Tạo lúc** 2027-01-02 20:03 (UTC+07:00)
- **Ảnh hưởng đến** Mọi lượt CI có Rust; lưu và tìm kiếm.
- **Bản sửa của** Không có. Câu hỏi của người làm ở [P-C52](P-C52-ca-rust-cham-nhat.md) và đề xuất ở báo cáo duyệt [#1930](https://github.com/nguyenvanhoang0/Lilikan/pull/1930).

- **Làn** A · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thường · **Dấu** CI · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Gấp** (CI là chỗ nghẽn của mọi phiếu)
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C55`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `.cargo/config.toml` | dòng 1–4 | 1–4 | 34 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 1040–1095 | 1040–1095 | 165 |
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

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giảm số ca để lấy thời gian.

## Bàn giao

- **Đã đọc** 3/3. Đọc thêm `build.rs` của `libsqlite3-sys` (cách nhận cờ), `tests/large_vault/` (bộ đo ca 4), `vault-damage.svelte.ts` (mã nào mở hộp báo hỏng), `kiem.yml`.
- **Đã xong**
  - Ca 1: cờ đặt một chỗ ở `.cargo/config.toml`, không `force`. Cargo tự dựng lại SQLite trên bộ đệm cũ khi cờ đổi, nên không sửa workflow.
  - Ca 2: bộ thử `bundled_sqlite_skips_shared_memory_accounting`. So cả danh sách `compile_options` trước và sau: khác đúng hai cờ của phiếu, vẫn SQLite 3.51.3.
  - Ca 5, 6: `SQLITE_PROTOCOL` thành `db.busy`; bộ thử `sqlite_failures_map_to_their_codes`.
  - Kiểm lại Hợp đồng: mã không gọi hàm đếm hay giới hạn bộ nhớ nào của SQLite.
- **Ca đỏ** Trên mã cũ, hai bộ thử đỏ đúng chỗ: thiếu `DEFAULT_MEMSTATUS=0`; `SQLITE_PROTOCOL` ra `db.integrity`. Các hàng khác của ca 6 là hồi quy. Đặt sẵn `LIBSQLITE3_FLAGS` khác ở máy thì bộ thử ca 2 đỏ.
- **Ca 3, ca đơn vị của lõi** (Linux bốn nhân, bốn luồng, cùng commit, mỗi bản một lượt): 5.162 ca từ **786 giây còn 172 giây**. Job Lõi Rust ở Linux và Windows: chưa có số khi nộp; ghi ở bình luận PR khi CI xong.
- **Ca 4, kho 300.000 tiếng** (`large_vault` bản `--release`, chỉ lõi, không WebView; mỗi bản hai lượt, trung vị, ms)

| Phép | Trước | Sau |
|---|---|---|
| Mở kho | 15,4; 15,4 | 14,2; 14,4 |
| Lưu Chương 1.000 từ | 1,01; 1,02 | 0,98; 1,00 |
| Tìm từ thường gặp | 29,3; 28,5 | 30,5; 25,0 |
| Tìm cụm hiếm | 5,7; 5,8 | 5,2; 5,3 |
| Dựng lại chỉ mục | 1.111; 1.150 | 613; 617 |
| Bộ nhớ cao nhất, MB | 89,7; 90,2 | 88,5; 87,9 |

  Tìm từ thường gặp lệch giữa hai lượt của cùng một bản nhiều hơn giữa hai bản. Cỡ 300.000 tiếng sửa tạm ở bộ đo (sẵn có 200.000), không commit.
- **Kiểm** `fmt`, Clippy, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py` đạt. `cargo test` cả workspace: 6.640 ca đạt, ba ca `p_c13_round_*` về chỉ mục chỉ đọc đỏ vì máy chạy bằng root (mã cũ cũng vậy); chạy bằng người dùng thường thì đạt.
- **Còn mở** Số CI của ca 3.
- **Tiêu hao** Một phiên; % hạn mức không đọc được.

**Câu hỏi cho TL:** không có.
