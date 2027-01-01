# P-C45 · CI: chia job Lõi Rust thành hai phần chạy song song

- **Tạo lúc** 2026-12-31 19:25 (UTC+07:00)
- **Ảnh hưởng đến** mọi PR có mã Rust, đợt gộp và `main`; [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (TL sửa khi đóng phiếu).
- **Bản sửa của** Không có. Chủ dự án đồng ý 31/12 19:13. TL đo ngày 31/12 trên lượt `52948908513`. TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md). TL sửa 1/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1530.md).

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thẳng · **Dấu** CI · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C22](P-C22-tach-job-tauri-windows-va-dem-goi-linux.md) đã gộp #630) ([P-C23](P-C23-rut-ngan-bo-thu-loi-windows.md) đã gộp #761); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C45`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `.github/workflows/kiem.yml` | dòng 91–169 | 91–169 | 368 |
| 2 | `.github/workflows/kiem.yml` | dòng 301–316 | 301–316 | 92 |
| 3 | `tools/test_generated_ts.py` | dòng 57–93 | 57–93 | 169 |
| 4 | `tools/ci_scope.sh` | dòng 1–24 | 1–24 | 279 |

## Mục tiêu

PR có mã Rust chờ Lõi Rust khoảng 23 phút thay vì 35, đợt gộp chờ khoảng 33 phút trên Windows thay vì 50. Đỏ vì một ca thì chạy lại một phần, không chạy lại cả job.

## Nguyên nhân

Job Lõi Rust làm tuần tự mọi việc. Lượt `52948908513`, giây:

| Việc | Linux | Windows |
|---|---|---|
| Ca đơn vị của `lilikan-core` (khoảng 4.500 ca) | 784 | 1.661 |
| Bộ thử `src-tauri` | 421 | ở job Tauri |
| 20 bộ thử trong `tests/` của lõi và `src-tauri` | 426 | 676 |
| Dựng mã cho bộ thử | 289 | 407 |
| Clippy; phiên bản SQLite | 47; 60 | 99; 120 |
| Cả job | 35 phút | 50 phút |

## Bất biến

1. **Không mất ca, không chạy ca hai lần.** Tổng số ca đạt và số ca bỏ qua của hai phần bằng đúng số của job cũ, trên cùng commit, từng hệ.
2. Bộ thử mới thêm sau này tự rơi vào đúng một phần, không phải khai ở đâu.
3. Mọi bước kiểm nay có vẫn chạy ít nhất một lần ở mỗi hệ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | PR chỉ có mã Rust, không chạm phần kho, tệp | hai job Linux, «Lõi Rust (ubuntu-latest, 1/2)» và «(…, 2/2)» |
| 1b | PR có chạm phần kho, tệp, chỉ mục hay `Cargo.toml` | bốn job Lõi Rust, hai mỗi hệ: điều kiện chạy Windows giữ nguyên ở `tools/ci_scope.sh` |
| 1c | Mọi trường hợp | job «Tauri (windows-latest)» giữ nguyên |
| 2 | Đợt gộp, `main`, chạy tay, nhãn `chạy-đủ` | bốn job, hai mỗi hệ |
| 3 | Một ca ở phần 2 đỏ | phần 1 vẫn chạy hết (`fail-fast: false`); chạy lại riêng phần 2 được |
| 4 | Kiểu TypeScript cũ, kiểu đó do ca ở phần 1 sinh; do ca ở phần 2 sinh | phần đó đỏ. Bước kiểm kiểu chạy ở **cả hai** phần, vì phần này không sinh lại kiểu của phần kia |
| 5 | Thêm một tệp ở `crates/lilikan-core/tests/`, một ca đơn vị, một ca trong tài liệu | mỗi thứ chạy đúng một lần |
| 6 | Lượt có đệm trúng đủ | không phần nào biên dịch lại phụ thuộc |

## Phạm vi sửa

`.github/workflows/kiem.yml` (job `rust`), `tools/test_generated_ts.py`. Không sửa `crates/`, `src-tauri/`, `Cargo.toml`, `tools/ci_scope.sh`.

## Hợp đồng

- Chia theo loại bộ thử, thêm `shard: [1/2, 2/2]` vào ma trận như job Giao diện:

| Phần | Lệnh thử | Việc khác |
|---|---|---|
| 1/2 | `cargo test --no-fail-fast --workspace --bins --test '*'`, rồi `cargo test --no-fail-fast --workspace --doc` | `cargo fmt`, `rustfmt`, Clippy, kiểu TypeScript, phiên bản SQLite |
| 2/2 | `cargo test --no-fail-fast --workspace --lib` | kiểu TypeScript |

- Windows thêm `--exclude lilikan` ở mọi lệnh, như nay. Các lệnh giữ `--workspace` để tính năng của phụ thuộc không đổi: TL đã đối chiếu đồ thị dựng trên Linux (`cargo test --unit-graph`), mọi bộ thử nằm đúng một phần, phần 2 không cần WebKit nên bỏ được hai bước gói hệ thống.
- **Không dùng `cargo-nextest`:** nó chạy mỗi ca một tiến trình, làm mất khuôn kho giữ trong bộ nhớ của [P-C23](P-C23-rut-ngan-bo-thu-loi-windows.md).
- **Đệm:** mỗi phần một khóa riêng (`key` của `Swatinem/rust-cache`, thêm số phần). Không dùng chung: khi dựng riêng `--lib`, Cargo bỏ thông tin gỡ lỗi ở `quote`, `heck`, `unicode-ident`, nên các gói đứng sau chúng thành bản khác và phải biên dịch lại ở mọi lượt. Đo từ lượt thứ hai của PR; ghi dung lượng hai bản đệm ở Bàn giao, vì đệm cả repo có giới hạn.
- `tools/test_generated_ts.py` đang khóa đúng chữ hai lệnh thử cũ: đổi theo lệnh mới, vẫn giữ phép kiểm «bước kiểu TypeScript đứng sau mọi lệnh thử».
- Tên job giữ đầu «Lõi Rust (». Lượt CI của chính PR này chạy đủ hai hệ, vì có đổi `.github/`: lấy số đo ở đó.
- [P-C42](P-C42-bo-thu-giao-dien-chay-tren-ban-da-goi.md) sửa job Giao diện cùng tệp: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: máy `ubuntu-latest`, `windows-latest` của GitHub.
- **Ngoài miền:** chia nhỏ hơn hai phần. Ca đơn vị dài thêm nữa thì tách `foundation::n1_vault` (449 giây trên Linux, 595 trên Windows) bằng bộ lọc và `--skip` cùng chữ, ở phiếu sau.

## Tiến độ

- [ ] Số ca trước khi chia, từng hệ
- [ ] Hai phần, bộ thử của `tools/`
- [ ] Số đo sau khi chia, Bàn giao

## Nghiệm thu

- [ ] Bàn giao có bảng số ca của job cũ và của hai phần, từng hệ, trên cùng commit gốc: bằng nhau cả đạt lẫn bỏ qua.
- [ ] Ca 4 thử bằng commit tạm trên PR nháp, dẫn lượt đỏ, rồi gỡ.
- [ ] Lượt có đệm: phần chậm nhất không quá 26 phút trên Linux, 38 phút trên Windows. Quá thì vẫn nộp, ghi số đo và việc nào chiếm giờ.
- [ ] `python3 -m unittest tools/test_generated_ts.py tools/test_ci_scope.py` đạt; các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sửa ca chập chờn; đổi tối ưu biên dịch; bớt ca; chia job Tauri Windows hay Giao diện.

## Bàn giao

Điền trước khi mở PR.
