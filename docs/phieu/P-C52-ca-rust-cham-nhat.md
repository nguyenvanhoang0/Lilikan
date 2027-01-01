# P-C52 · Bộ thử Rust: ca chậm nhất chạy nhanh hơn, ca kiểm trùng thì gộp

- **Tạo lúc** 2027-01-01 22:37 (UTC+07:00)
- **Ảnh hưởng đến** mọi PR có mã Rust, đợt gộp và `main`.
- **Bản sửa của** Không có. Chủ dự án đồng ý 1/1 22:35. TL đo ngày 1/1 trên lượt CI đủ của `6760b076e` ([#1840](https://github.com/nguyenvanhoang0/Lilikan/pull/1840)). [kiểm định mã nguồn 1/1 23:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2348.md), mục 2.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Thường · **Dấu** CI · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảng đo trước và sau, từng hệ, ở Bàn giao; đạt mức ở Mục tiêu hoặc nói rõ còn kẹt ở đâu.
- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giảm số ca để lấy thời gian.

## Bàn giao

Điền trước khi mở PR.
