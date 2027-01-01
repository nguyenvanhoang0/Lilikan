# P-C52 · Bộ thử Rust: ca chậm nhất chạy nhanh hơn, ca kiểm trùng thì gộp

- **Tạo lúc** 2027-01-01 22:37 (UTC+07:00)
- **Ảnh hưởng đến** mọi PR có mã Rust, đợt gộp và `main`.
- **Bản sửa của** Không có. Chủ dự án đồng ý 1/1 22:35. TL đo ngày 1/1 trên lượt CI đủ của `6760b076e` ([#1840](https://github.com/nguyenvanhoang0/Lilikan/pull/1840)). [kiểm định mã nguồn 1/1 23:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2348.md), mục 2.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Thường · **Dấu** CI · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —
- **Gấp** (1/1): cùng lý do với P-C51, phần bộ thử Rust.

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C52`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/tests.rs` | dòng 1–80 | 1–80 | 178 |
| 2 | `docs/phieu/P-C23-rut-ngan-bo-thu-loi-windows.md` | dòng 25–70 | 25–70 | 719 |

## Mục tiêu

Phần chạy ca của job Lõi Rust trên Linux từ khoảng 40 phút xuống dưới 28 phút, mà không bớt điều nào đang được kiểm.

## Nguyên nhân

Nửa thời gian nằm ở khoảng 400 trên 6.200 ca. Số dưới là ước lượng từ giờ ghi trong nhật ký, nên người làm đo lại trước khi sửa:

| Nhóm | Giây | Ca |
|---|---|---|
| `foundation::n1_vault::import` | 250 | 84 |
| `tests::package_jobs::automatic` (Tauri) | 64 | 22 |
| `foundation::n1_vault::rebuild` | 41 | 16 |
| `foundation::n1_vault::package` | 29 | 12 |
| `tests::module_hooks` (Lịch, Lưu trữ, xét lại) | 37 | 13 |
| `foundation::n1_vault::storage` | 15 | 7 |

Bước «Phiên bản SQLite nhúng» dựng riêng một chương trình để chạy một ca: thêm 60 đến 90 giây mỗi hệ.

## Bất biến

1. Mỗi điều đang được kiểm vẫn có ít nhất một ca đỏ khi cố ý làm sai điều đó.
2. Không đổi mã của app để ca chạy nhanh hơn.
3. Ca ngắt giữa lượt, mất điện, hai tiến trình vẫn chạy trên tệp thật, không chuyển hết sang bộ nhớ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca nhập gói cùng dựng một kho, một gói giống nhau | dùng chung khuôn đã dựng sẵn rồi chép ra, theo cách của [P-C23](P-C23-rut-ngan-bo-thu-loi-windows.md); mỗi ca vẫn có kho riêng, không thấy dữ liệu của nhau |
| 2 | Ca có chờ theo giờ thật | đồng hồ giả, hoặc chờ đúng tín hiệu |
| 3 | Ca dùng lượng dữ liệu lớn hơn điều cần kiểm | giảm lượng; ca đo tốc độ giữ nguyên |
| 4 | Hai ca kiểm đúng một điều | gộp hoặc xóa một, kèm bằng chứng: cùng một chỗ làm sai thì cả hai đỏ, và không có chỗ làm sai nào chỉ ca bị xóa bắt được |
| 5 | Phiên bản SQLite nhúng | thành một ca thường trong bộ thử lõi, bỏ bước dựng riêng |
| 6 | Chạy mười lượt liền, và chạy một luồng | cùng kết quả, không ca nào chập chờn |
| 7 | `propositions_contract.rs`, `facts_contract.rs` chép nhau khoảng 130 dòng dựng kho mẫu; bước gỡ `n4.route_merge` nằm ở sáu tệp nữa | một mô-đun dùng chung cho bộ thử; hai tệp này chuyển trước, tệp khác khi có phiếu chạm tới |

## Phạm vi sửa

Bộ thử và đồ dựng của bộ thử ở `crates/lilikan-core/` và `src-tauri/`; `.github/workflows/kiem.yml`, `tools/test_bundled_sqlite.py` (ca 5). Không sửa mã của app, không đổi `Cargo.toml` ngoài phụ thuộc dành cho bộ thử.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): bảng đo trước khi sửa, xếp theo giây.
- Sửa khuôn dùng chung trước, hạn chế sửa từng ca: nhiều PR đang mở chạm `n1_vault/import/`.
- Danh sách ca đã xóa hay gộp kèm bằng chứng ở Bàn giao. Không xóa ca chỉ vì chưa từng đỏ.
- Không dùng `cargo-nextest` (lý do ở [P-C45](P-C45-chia-doi-job-loi-rust.md)).

## Miền hỗ trợ

- Trong miền: máy `ubuntu-latest`, `windows-latest` của GitHub.
- **Ngoài miền:** chọn ca theo mô-đun; chia thêm job.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảng đo trước và sau, từng hệ, ở Bàn giao; đạt mức ở Mục tiêu hoặc nói rõ còn kẹt ở đâu.
- [x] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giảm số ca để lấy thời gian.

## Bàn giao

- **Đã đọc** 2/2. Đọc thêm: `storage/template.rs` và bộ thử của nó, `opening.rs`, đoạn dựng kho ở `src-tauri/src/vault.rs` (chỗ phải nối khuôn).
- **Nguyên nhân chính** Khuôn kho của P-C23 bỏ qua mọi ca `n1_vault`, còn bộ thử tích hợp và Tauri không có khuôn, nên ca nào cũng chạy lại toàn bộ migration.
- **Đã xong**
  - Ô 1: `n1_vault` dùng khuôn, trừ phần lưu trữ; ở đó chỉ ca về ảnh, việc nền, sự kiện, vòng đời, mốc dữ liệu dùng. Ca lượt mở, sổ, migration, khóa, mở lại vẫn dựng thật. Bộ thử tích hợp và Tauri dùng chung `tests/common/template.rs`; `vault_template.rs` so khuôn với kho thật.
  - Ô 2: chờ 6,2 giây còn 0,3; chờ 15 giây còn 4.
  - Ô 5: thành ca `bundled_sqlite_includes_the_wal_reset_fix`; bỏ hai tệp `tools/test_bundled_sqlite.*`.
  - Ô 7: `tests/common/contract_sample.rs`.
  - Ô 3, 4: không giảm lượng, không xóa hay gộp ca nào. Ca 138 mục của P-A64 giữ nguyên vì số đó ghi trong phiếu ấy.
- **Trước và sau** (máy bốn nhân, bốn luồng, cùng ca)

| Nhóm | Ca | Trước | Sau |
|---|---|---|---|
| `package`, `rebuild` | 106 | 101,5 giây | 11,4 giây |
| `calendar_package` | 23 | 66,5 giây | 20,3 giây |
| `fact_package` | 39 | 88,7 giây | 47,7 giây |
| Tauri: sao lưu tự động, Wiki, Timeline, gom | 190 | 194,5 giây | 83,9 giây |

  Số của CI, từng hệ: ghi ở bình luận PR khi CI xong.
- **Kiểm** Ở Linux: fmt, clippy, mọi bộ kiểm trong `docs/` và `tools/` đạt. Mười lượt liền, mỗi lượt 6.175 ca (sáu lượt một luồng, bốn lượt hai luồng), cùng kết quả. Sau khi lấy `main`, `cargo test` cả bộ chạy 24 phút 23 giây. Ba ca `rebuild_faults` cần tệp chỉ đọc đỏ khi chạy bằng root, trên mã cũ cũng vậy; chạy bằng người dùng thường thì đạt.
- **Ca đỏ** Cố ý làm sai rồi chạy: hai lượt mở không chung hàng ghi, lượt gửi lại tính là hoạt động, khuôn chụp sau khi có Truyện, ngưỡng SQLite cao hơn. Năm ca liên quan đều đỏ đúng chỗ.
- **Chạm mã app** Một dòng `#[cfg(test)]` ở `src-tauri/src/vault.rs`, không vào bản phát hành.
- **Tiêu hao** Một phiên; % hạn mức không đọc được.
- **Còn mở** Người duyệt xem số Windows ở đợt gộp: PR không chạy Lõi Rust Windows.

**Câu hỏi cho TL:** bốn luồng chạy chậm hơn bốn tiến trình vì SQLite giữ khóa bộ nhớ chung. Dựng thử với `LIBSQLITE3_FLAGS="-DSQLITE_DEFAULT_MEMSTATUS=0 -USQLITE_ENABLE_MEMORY_MANAGEMENT"`: 862 ca từ 156 giây còn 36 giây. Chưa đưa vào vì SQLite của bộ thử sẽ khác bản app dùng. Có đặt ở CI, hay cho cả app, không?
