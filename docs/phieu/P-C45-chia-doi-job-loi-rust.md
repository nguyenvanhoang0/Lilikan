# P-C45 · CI: chia job Lõi Rust thành hai phần chạy song song

- **Tạo lúc** 2026-12-31 19:25 (UTC+07:00)
- **Ảnh hưởng đến** mọi PR có mã Rust, đợt gộp và `main`; [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (TL sửa khi đóng phiếu).
- **Bản sửa của** Không có. Chủ dự án đồng ý 31/12 19:13. TL đo ngày 31/12 trên lượt `52948908513`. TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md). TL sửa 1/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1530.md).

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thẳng · **Dấu** CI · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C22](P-C22-tach-job-tauri-windows-va-dem-goi-linux.md) đã gộp #630) ([P-C23](P-C23-rut-ngan-bo-thu-loi-windows.md) đã gộp #761); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C45`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `.github/workflows/kiem.yml` | dòng 91–169 | 91–169 | 462 |
| 2 | `.github/workflows/kiem.yml` | dòng 301–316 | 301–316 | 63 |
| 3 | `tools/test_generated_ts.py` | dòng 57–93 | 57–93 | 171 |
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

- [x] Số ca trước khi chia, từng hệ
- [x] Hai phần, bộ thử của `tools/`
- [x] Số đo sau khi chia, Bàn giao

## Nghiệm thu

- [x] Bàn giao có bảng số ca của job cũ và của hai phần, từng hệ, trên cùng commit gốc: bằng nhau cả đạt lẫn bỏ qua.
- [x] Ca 4 thử bằng commit tạm trên PR nháp, dẫn lượt đỏ, rồi gỡ.
- [x] Lượt có đệm: phần chậm nhất không quá 26 phút trên Linux, 38 phút trên Windows. Quá thì vẫn nộp, ghi số đo và việc nào chiếm giờ.
- [ ] `python3 -m unittest tools/test_generated_ts.py tools/test_ci_scope.py` đạt; các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1847 đã duyệt Đạt.

## Không làm

Sửa ca chập chờn; đổi tối ưu biên dịch; bớt ca; chia job Tauri Windows hay Giao diện.

## Bàn giao

- **Đã đọc:** 4/4. Đọc thêm `tools/test_bundled_sqlite.py` (xem bước SQLite có cần bộ thử của phần 1 không: không).
- **Đã xong:** job Lõi Rust chia hai phần mỗi hệ, đúng bảng ở Hợp đồng. Bước kiểu TypeScript chạy ở cả hai phần; ca trong tài liệu vẫn chạy khi bước thử trước nó đỏ, như lệnh cũ. Hai ca mới ở `tools/test_generated_ts.py` chặn việc thêm, bớt, lặp lệnh thử và việc dùng chung đệm; đỏ trên workflow cũ.
- **Số ca,** cùng gốc `main` `514df1d8`, job cũ ở lượt [53120171934](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/53120171934), hai phần ở lượt [53124246405](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/53124246405). So theo tên từng ca: không mất, không lặp.

| Hệ | Job cũ: đạt, bỏ qua | Phần 1 | Phần 2 | Cộng |
|---|---|---|---|---|
| Linux | 5.984, 45 | 1.292, 20 | 4.692, 25 | 5.984, 45 |
| Windows | 5.105, 40 | 445, 15 | 4.660, 25 | 5.105, 40 |

- **Ca 4 và số đo có đệm:** lượt [53135623898](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/53135623898), commit tạm `085cb7bb`, đã gỡ. Linux phần 1 chỉ báo `VerRevisionGetRes.ts`, phần 2 chỉ báo `CalChange.ts`. Trên Windows, kiểu của `src-tauri` do job Tauri bắt.

| Hệ | Job cũ | Phần 1 | Phần 2 | Mức | Đệm phần 1, phần 2 |
|---|---|---|---|---|---|
| Linux | 40:55 | **28:21** | 21:04 | 26 | 1.196 MB, 421 MB |
| Windows | 53:42 | 20:39 | 31:07 | 38 | 603 MB, 357 MB |

- **Linux phần 1 quá mức 2 phút 21 giây.** Đệm trúng đủ, không phụ thuộc nào biên dịch lại. Chạy ca chiếm 20 phút, dựng bộ thử 2 phút 25 giây. Máy của lượt này chậm: 838 ca `src-tauri` mất 593 giây, lượt không đệm trước đó 357 giây. Mỗi hệ mới có một lượt đo có đệm.
- **Kiểm:** `fmt`, Clippy, `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_*.py`, bộ thử `tools/` đạt. Bộ thử Rust tại máy đạt, trừ ba ca `p_c13_round_*` về chỉ mục chỉ đọc đỏ vì máy chạy bằng root; chạy lại bằng người dùng thường thì đạt.
- **Còn mở:** TL sửa `duyet-pr.md` §1 (tên job) khi đóng phiếu. Ca `import-package.spec.js:319` đỏ một lần ở lượt đo, ngoài phạm vi.
- **Câu hỏi cho TL:** không có.
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 2/1):** PR #1847 đã gộp vào `main` qua PR ghép #1963. Bộ thử lõi chia hai phần, chạy song song ở cả hai hệ. Lượt thật của #1963: Linux 43 và 23 phút, Windows 36 và 46 phút; cân lại ở P-C50 hàng 26.
