# P-C23 · Rút ngắn bộ thử lõi trên Windows

- **Tạo lúc** 2026-12-23 11:20 (UTC+07:00)
- **Ảnh hưởng đến** thời gian job Lõi Rust ở mọi PR có mã Rust; [P-C22](P-C22-tach-job-tauri-windows-va-dem-goi-linux.md) (tách phần `src-tauri`, phiếu này lo phần `lilikan-core`).
- **Bản sửa của** Không có. Chủ dự án đồng ý 23/12 11:04, sau khi hàng chờ CI lên hơn 100 job. Sửa 23/12 (TL) theo mô phỏng #655, chủ dự án đồng ý 14:01: ba tệp thay vì bốn, chỗ móc khuôn, cách đo trên Windows, dòng Ngoài miền.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #655 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0 (PR #761 gộp `7e761b8c`, 28/12)
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C23`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 186–262 | 186–262 | 283 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 730–782 | 730–782 | 219 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 119–148 | 119–148 | 115 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 223–261 | 223–261 | 106 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/tests.rs` | dòng 13–39 | 13–39 | 65 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 102–130 | 102–130 | 65 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 782–830 | 782–830 | 185 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 11–24 | 11–24 | 39 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 192–221 | 192–221 | 122 |

## Mục tiêu

Theo quyết định TL ngày 25/12 trên PR #761, trung vị thời gian chạy ca của `lilikan-core` qua ba lượt liền có đệm không quá 670 giây trên Windows và 420 giây trên Linux. Giữ đúng tập ca và kết quả trong từng hệ, không tính `src-tauri`. Đo cả hai bước trên hai hệ, chọn theo ngưỡng Windows.

## Nguyên nhân

| Số đo (22–23/12) | Giá trị |
|---|---|
| Job Lõi Rust Windows, bước `cargo test` | trung vị 1.127 giây, chín phần mười lượt dưới 1.311 giây (102 lượt) |
| Trong đó, 1.552 ca của `lilikan-core` | 834 giây ở lượt của #606; dựng mã khoảng 2 phút, đệm trúng đủ |
| Phân bố trên máy Linux hai nhân, 1.229 ca đầu | trung vị 0,98 giây mỗi ca; 20 ca chậm nhất chỉ chiếm 12% |
| Phần của N1 trên Windows | 451 ca, 346 giây (41%) |

Không có vài ca chậm để sửa riêng: ca nào cũng tốn gần như nhau. Một ca nhỏ của M1 chạy một mình mất khoảng 0,3 giây. Hai nguyên nhân TL nghi, **chưa tách riêng bằng số đo**:

1. **Mỗi ca dựng kho mới.** `Vault::open` chạy lại toàn bộ migration trên ba tệp (workspace, journal, index; tệp theo máy mở ở chỗ khác), 214 chỗ gọi trong 74 tệp; Workspace dùng `synchronous = FULL`.
2. **SQLite được dựng không tối ưu.** `Cargo.toml` không đặt gì cho phụ thuộc ở bản dựng thử. TL thử `opt-level = 2` cho phụ thuộc: 160 ca của M1, M4 trên Linux từ 91 giây còn 71 đến 78 giây. Mô phỏng #655 đo trên Linux bốn nhân, 1.630 ca `--lib`: 867 giây; chỉ tối ưu `libsqlite3-sys` còn 606 (−30%); mọi phụ thuộc còn 551 (−36%). Chưa đo trên Windows.

## Bất biến

1. **Không mất ca, không bớt kiểm.** Tổng số ca và số ca bỏ qua bằng trước, trên cùng commit. Không thêm `#[ignore]`, không gộp ca, không bớt mẫu.
2. **Sản phẩm không đổi.** Mọi thay đổi ở `crates/` nằm sau `#[cfg(test)]`; bản phát hành không đổi tùy chọn biên dịch. Không đổi `synchronous` hay PRAGMA nào, kể cả khi thử.
3. **Khuôn đúng bằng kho dựng thật.** Kho chép từ khuôn có cùng lược đồ, cùng sổ migration (trừ `applied_utc_ms`), cùng `application_id`, `user_version`, `journal_mode` và cùng dữ liệu mọi bảng như kho do `Vault::open` dựng từ thư mục trống. Không chép tệp khóa, `-wal`, `-shm`, thư mục tạm. Có một ca so hai bên và ca này không dùng khuôn.
4. **Ca về mở kho và migration đi đường thật.** Gồm ca của N1 về migration, sổ, khóa, phục hồi khi lỗi, mở lại, và mọi ca dùng `open_with_workspace_migrations_through`.
5. **Hai kho là hai kho.** Hai kho dựng từ khuôn không chung ID nào (ID kho, ID Thư viện, ID ngữ cảnh), kể cả trong cùng một ca: khuôn chụp **trước** `vault_open` và `ensure_library_scope`.
6. **Ca vẫn độc lập.** Khuôn chỉ đọc sau khi dựng; chạy song song, chạy một ca, đổi thứ tự đều cho kết quả như nhau.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | So kho từ khuôn với kho dựng thật, đủ ba tệp | bằng nhau theo Bất biến 3 |
| 2 | Hàm tính khóa khuôn nhận danh sách migration, một SQL đổi; thư mục khuôn mang khóa cũ còn trên đĩa | khóa khác, không dùng khuôn cũ |
| 3 | Hai kho trong một ca, đều đi qua `vault_open` | mọi ID khác nhau |
| 4 | 16 luồng cùng xin khuôn lần đầu | khuôn dựng một lần, không ca nào đọc khuôn dở |
| 5 | Chạy một ca riêng, rồi cả bộ | cùng kết quả |
| 6 | Ca giới hạn mốc migration | không đi qua khuôn |

## Phạm vi sửa

`Cargo.toml` (chỉ mục `profile.dev.package`), `crates/lilikan-core/src/foundation/n1_vault/storage/` (chỉ phần `#[cfg(test)]` và bộ thử), hàm dựng kho trong bộ thử của các phần khác khi cần. Không sửa `.github/workflows/kiem.yml`, `src-tauri/`.

## Hợp đồng

- **Đo trước, sửa sau.** Phiên đầu chỉ nộp kế hoạch kèm số đo tách riêng: thời gian `Vault::open` trên thư mục trống, phần migration, phần còn lại của ca; trên Windows qua CI.
- **Móc khuôn ở một chỗ:** nhánh `#[cfg(test)]` trong `Vault::open_with_clock`, khi thư mục trống và không giới hạn mốc. Ca của N1 cần đường thật bật một cờ theo luồng như `WORKSPACE_MIGRATION_LIMIT`; `TempDir` của `storage/tests.rs` bật sẵn. Ghi cờ này vào Bàn giao.
- **Đo trên Windows** bằng commit đo tạm trên PR nháp (TL gắn nhãn `giữ-ci`), gỡ trước khi viết mã thật, Bàn giao ghi commit đo. Số đo là tổng giây ở các dòng `test result … finished in` của mọi bộ thử `lilikan-core` trong nhật ký job, kèm số ca của đúng commit đó.
- **Làm theo thứ tự, đo sau mỗi bước:** (a) tối ưu phụ thuộc ở bản dựng thử, đo cả hai cách: chỉ `libsqlite3-sys`, và mọi phụ thuộc; chênh dưới 10 điểm phần trăm thì chọn cách hẹp; (b) khuôn kho. Bước nào không giảm được ít nhất 10% trên Windows thì bỏ bước đó.
- Bước (a) làm lần dựng đầu lâu hơn vì đệm cũ hết hiệu lực: ghi thời gian lượt đầu và lượt có đệm.
- Làm xong cả hai mà vẫn trên 7 phút thì dừng, báo số đo. Không tự chia bộ thử thành nhiều job, vì mỗi job thêm một chỗ trong hàng chờ.

## Miền hỗ trợ

MHT-02 (tệp khuôn và kho chép ra). Máy chạy CI của GitHub, `windows-latest` và `ubuntu-latest`.

Ngoài miền: nhiều `cargo test` cùng lúc trên một máy cần nhanh (chỉ cần đúng); thư mục tạm trên ổ mạng hay thư mục đồng bộ; công cụ chạy thử khác; bộ thử tích hợp trong `tests/`.

## Tiến độ

- [x] Số đo tách riêng, kế hoạch (đo trước và sau trên cùng bố cục job, P-C22 #630)
- [x] Tối ưu phụ thuộc ở bản dựng thử
- [x] Khuôn kho, Bảng ca
- [x] Số đo sau sửa, Bàn giao

## Nghiệm thu

- [x] Sáu ca của Bảng ca đạt.
- [x] Bảng số ca trước và sau trên cùng commit: bằng nhau, cả đạt lẫn bỏ qua, trên Linux và Windows.
- [x] Trung vị ba lượt liền có đệm của `lilikan-core` không quá 420 giây trên Linux và 670 giây trên Windows. Ghi cả số trước sửa.
- [x] `cargo build --release` cho cùng tùy chọn biên dịch như trước (dẫn `cargo build --release -v` hoặc cách tương đương).
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bộ thử `src-tauri` (P-C22, P-B52); đổi công cụ chạy thử; chia job; đổi PRAGMA; sửa ca chập chờn.

## Bàn giao

**Đã đọc** 12/12 mục bước đầu, 5/5 bước tiếp tục, 9/9 phiếu, 1/1 Rust. Đọc thêm phần đo #655, SO_HUU (phạm vi), mẫu PR, bước cargo trong kiem.yml (cách tính), đoạn khóa, mở index và TempDir của storage (chỗ móc), ca mở và truy vấn Thư viện (đối chiếu ID).

**Đã xong** Điều kiện 1 đo tạm 49848fb5, gỡ 67029c8d. Mở 1.160,95 ms gồm migration 840,33 ms, còn lại 355,02 ms. Windows từ 1.208,12 s xuống 1.083,79 s với SQLite và 868,14 s với mọi phụ thuộc, chọn mọi phụ thuộc. Linux tương ứng 743,12 / 546,67 / 521,55 s.

Điều kiện 2–3 dùng OnceLock giữ byte ba tệp sau đóng, kiểm khóa SQL, so dữ liệu, lược đồ, sổ, PRAGMA, ID và 16 luồng. Cờ REAL theo luồng do TempDir bật, N1 và giới hạn migration đi đường thật.

**Kiểm** 5 ca đỏ, ô 5 hồi quy xanh, sau sửa 6/6 đạt. Trước cập nhật main, [a3cd0041](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51572183105) khớp tên và kết quả. Đã gỡ công tắc đối chứng. [Ba lượt có đệm 44742f18](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51577983374) chỉ tính lõi.

| Hệ | Đạt/bỏ qua tắt → bật | Giây tắt → bật | Ba lượt (s) | Trung vị |
|---|---|---|---|---|
| Windows | 1952/2 → 1952/2 | 899,76 → 513,61 | 669,93 / 861,10 / 540,83 | 669,93 |
| Linux | 1986/2 → 1986/2 | 637,92 → 308,42 | 349,85 / 344,08 / 357,04 | 349,85 |

Đồ thị cargo build --release --unit-graph trùng 6931a7ae sau chuẩn hóa đường dẫn.

Sau khi nhập main 9368ef81, [đối chứng 0e87e6f7](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51964309265) khớp từng tên và kết quả bật/tắt khuôn. Windows 2.534 đạt, Linux 2.568 đạt, mỗi hệ bỏ qua 5. Đã gỡ điều kiện tạm và chạy đủ 11 lệnh kiểm cục bộ, đều đạt.

**Còn mở** TL chấp nhận trung vị cũ ngày 25/12, Windows ≤ 670 s và Linux ≤ 420 s. Ba lượt Windows dao động từ 540,83 đến 861,10 s nên một lượt trên 670 s chưa đủ kết luận chậm lại. TL theo dõi CI sau gộp rồi quyết định có mở phiếu riêng.

**Tiêu hao** 3 phiên. Không có số liệu hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án** Không còn.
