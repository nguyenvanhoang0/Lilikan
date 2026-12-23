# P-C23 · Rút ngắn bộ thử lõi trên Windows

- **Tạo lúc** 2026-12-23 11:20 (UTC+07:00)
- **Ảnh hưởng đến** thời gian job Lõi Rust ở mọi PR có mã Rust; [P-C22](P-C22-tach-job-tauri-windows-va-dem-goi-linux.md) (tách phần `src-tauri`, phiếu này lo phần `lilikan-core`).
- **Bản sửa của** Không có. Chủ dự án đồng ý 23/12 11:04, sau khi hàng chờ CI lên hơn 100 job.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — (không chờ P-C22: không sửa `kiem.yml`); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C23`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 186–262 | 186–262 | 1 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 730–782 | 730–782 | 1 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 119–148 | 119–148 | 1 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 223–271 | 223–271 | 1 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/tests.rs` | dòng 13–39 | 13–39 | 1 |

## Mục tiêu

Bước chạy ca của `lilikan-core` trên Windows còn không quá 7 phút (nay 11 đến 14 phút), với đúng số ca và đúng kết quả như trước.

## Nguyên nhân

| Số đo (22–23/12) | Giá trị |
|---|---|
| Job Lõi Rust Windows, bước `cargo test` | trung vị 1.127 giây, chín phần mười lượt dưới 1.311 giây (102 lượt) |
| Trong đó, 1.552 ca của `lilikan-core` | 834 giây ở lượt của #606; dựng mã khoảng 2 phút, đệm trúng đủ |
| Phân bố trên máy Linux hai nhân, 1.229 ca đầu | trung vị 0,98 giây mỗi ca; 20 ca chậm nhất chỉ chiếm 12% |
| Phần của N1 trên Windows | 451 ca, 346 giây (41%) |

Không có vài ca chậm để sửa riêng: ca nào cũng tốn gần như nhau. Một ca nhỏ của M1 chạy một mình mất khoảng 0,3 giây. Hai nguyên nhân TL nghi, **chưa tách riêng bằng số đo**:

1. **Mỗi ca dựng kho mới.** `Vault::open` chạy lại toàn bộ migration trên bốn tệp SQLite; Workspace dùng `synchronous = FULL`.
2. **SQLite được dựng không tối ưu.** `Cargo.toml` không đặt gì cho phụ thuộc ở bản dựng thử. TL thử `opt-level = 2` cho phụ thuộc: 160 ca của M1, M4 trên Linux từ 91 giây còn 71 đến 78 giây. Chưa đo trên Windows.

## Bất biến

1. **Không mất ca, không bớt kiểm.** Tổng số ca và số ca bỏ qua bằng trước, trên cùng commit. Không thêm `#[ignore]`, không gộp ca, không bớt mẫu.
2. **Sản phẩm không đổi.** Mọi thay đổi ở `crates/` nằm sau `#[cfg(test)]`; bản phát hành không đổi tùy chọn biên dịch. Không đổi `synchronous` hay PRAGMA nào, kể cả khi thử.
3. **Khuôn đúng bằng kho dựng thật.** Kho chép từ khuôn có cùng lược đồ, cùng sổ migration (trừ `applied_utc_ms`), cùng `application_id` và PRAGMA như kho do `Vault::open` dựng từ thư mục trống. Có một ca so hai bên và ca này không dùng khuôn.
4. **Ca về mở kho và migration đi đường thật.** Gồm ca của N1 về migration, sổ, khóa, phục hồi khi lỗi, mở lại, và mọi ca dùng `open_with_workspace_migrations_through`.
5. **Hai kho là hai kho.** Hai kho dựng từ khuôn không chung ID nào (ID kho, ID Thư viện, ID ngữ cảnh), kể cả trong cùng một ca.
6. **Ca vẫn độc lập.** Khuôn chỉ đọc sau khi dựng; chạy song song, chạy một ca, đổi thứ tự đều cho kết quả như nhau.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | So kho từ khuôn với kho dựng thật, đủ bốn tệp | bằng nhau theo Bất biến 3 |
| 2 | Đổi nội dung một migration trong bản thử rồi dựng lại | khuôn mới theo, không dùng khuôn cũ còn sót trên đĩa |
| 3 | Hai kho trong một ca | mọi ID khác nhau |
| 4 | 16 luồng cùng xin khuôn lần đầu | khuôn dựng một lần, không ca nào đọc khuôn dở |
| 5 | Chạy một ca riêng, rồi cả bộ | cùng kết quả |
| 6 | Ca giới hạn mốc migration | không đi qua khuôn |

## Phạm vi sửa

`Cargo.toml` (chỉ mục `profile.dev.package`), `crates/lilikan-core/src/foundation/n1_vault/storage/` (chỉ phần `#[cfg(test)]` và bộ thử), hàm dựng kho trong bộ thử của các phần khác khi cần. Không sửa `.github/workflows/kiem.yml`, `src-tauri/`.

## Hợp đồng

- **Đo trước, sửa sau.** Phiên đầu chỉ nộp kế hoạch kèm số đo tách riêng: thời gian `Vault::open` trên thư mục trống, phần migration, phần còn lại của ca; trên Windows qua CI.
- **Làm theo thứ tự, đo sau mỗi bước:** (a) tối ưu phụ thuộc ở bản dựng thử; (b) khuôn kho. Bước nào không giảm được ít nhất 10% trên Windows thì bỏ bước đó.
- Bước (a) làm lần dựng đầu lâu hơn vì đệm cũ hết hiệu lực: ghi thời gian lượt đầu và lượt có đệm.
- Làm xong cả hai mà vẫn trên 7 phút thì dừng, báo số đo. Không tự chia bộ thử thành nhiều job, vì mỗi job thêm một chỗ trong hàng chờ.

## Miền hỗ trợ

MHT-02. Máy chạy CI của GitHub, `windows-latest` và `ubuntu-latest`.

## Tiến độ

- [ ] Số đo tách riêng, kế hoạch
- [ ] Tối ưu phụ thuộc ở bản dựng thử
- [ ] Khuôn kho, Bảng ca
- [ ] Số đo sau sửa, Bàn giao

## Nghiệm thu

- [ ] Sáu ca của Bảng ca đạt.
- [ ] Bảng số ca trước và sau trên cùng commit: bằng nhau, cả đạt lẫn bỏ qua, trên Linux và Windows.
- [ ] Ba lượt Windows liền có đệm: bước chạy ca của `lilikan-core` trung vị không quá 420 giây; ghi cả số trước sửa.
- [ ] `cargo build --release` cho cùng tùy chọn biên dịch như trước (dẫn `cargo build --release -v` hoặc cách tương đương).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bộ thử `src-tauri` (P-C22, P-B52); đổi công cụ chạy thử; chia job; đổi PRAGMA; sửa ca chập chờn.

## Bàn giao
