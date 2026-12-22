# P-C21 · CI chạy đủ bộ thử Rust khi một tệp thử đỏ

- **Tạo lúc** 2026-12-21 20:00 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (cả hai hệ điều hành) của mọi PR trong `.github/workflows/kiem.yml`; [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (quy tắc tạm cho ca Tauri chập chờn: TL sửa khi đóng phiếu).
- **Bản sửa của** Không có. Chủ dự án đồng ý 21/12 19:51. Ở #478 (P-M38) và #498 (P-M43), cả ba lần chạy job Lõi Rust (windows-latest) đều dừng khi tệp thử của `src-tauri` đỏ ở ca chập chờn b17, b33, b34 (nhóm P-B52), trước khi tới tệp thử của `lilikan-core`: các ca M10, M7 chưa từng chạy trên Windows, người duyệt và TL phải đọc log Ubuntu để biết mã của PR.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C21`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `.github/workflows/kiem.yml` | dòng 40–99 | 40–99 | 270 |
| 2 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–16 | 428 |
| 3 | `tools/ci_scope.sh` | dòng 1–40 | 1–40 | 218 |

## Mục tiêu

Một tệp thử Rust đỏ không làm các tệp thử khác bị bỏ qua: job vẫn đỏ như cũ, nhưng log có dòng `test result` của **mọi** tệp thử, và hai bước kiểm sau đó (kiểu TypeScript sinh ra, phiên bản SQLite nhúng) vẫn chạy để báo kết quả riêng. Ví dụ ở #498: Windows đỏ ở `b33_native_close_latency`, log vẫn có dòng `test result: ok. 8 passed` của các ca `m07_moc`.

## Phạm vi sửa

Chỉ `.github/workflows/kiem.yml`, job `rust` (Lõi Rust). Chủ dự án cho phép sửa thêm đúng dòng 71 của `tools/test_generated_ts.py` để kiểm lệnh mới.

## Hợp đồng

- Bước `cargo test` thành `cargo test --no-fail-fast`. Mã thoát giữ nguyên: còn tệp thử đỏ thì bước đỏ, job đỏ.
- Hai bước sau `cargo test` («Kiểu TypeScript sinh ra đã được commit», «Phiên bản SQLite nhúng») đổi điều kiện thành `!cancelled() && steps.pv.outputs.ma == 'true'` để vẫn chạy khi bước thử đỏ; kết quả của chúng vẫn tính vào job.
- Không đổi `cargo fmt`, `cargo clippy`, các job khác, ma trận hệ điều hành, phạm vi theo `tools/ci_scope.sh`. Không thêm `continue-on-error`.

## Miền hỗ trợ

MHT-02 (không áp dụng trực tiếp; CI của repo).

## Tiến độ

- [x] Sửa `kiem.yml`
- [x] Chứng cứ trên PR (mục Nghiệm thu)
- [x] Bàn giao

## Nghiệm thu

- [x] Một lượt CI của PR có commit tạm làm đỏ một ca của `src-tauri` (ví dụ `assert!(false)` trong một ca, gỡ trước khi chuyển duyệt): log Lõi Rust có dòng `test result` của `lilikan-core` và hai bước kiểm sau vẫn chạy; job đỏ. Dán liên kết log vào Bàn giao.
- [x] Lượt CI cuối (đã gỡ commit tạm) xanh như trước; thời gian job không tăng quá 10% so với một lượt main gần nhất (Hà đo: Ubuntu +4,8%, Windows −22,0%).
- [x] `python3 tools/check_phieu_doc.py` và mọi `tools/check_*.py` đạt, CI xanh (PR #542, Hà Đạt vòng 1, CI 5/5, gộp `2cc8826` 22/12).

## Không làm

Sửa các ca chập chờn (P-B52); đổi quy tắc tạm ở `duyet-pr.md` §1 (TL sửa khi đóng phiếu: người duyệt đọc thêm dòng `test result` của các tệp thử khác trên Windows trước khi kết luận đỏ chỉ do nhóm ca đã biết).

## Bàn giao

- **Đã đọc** 12/12 mục bước + 3/3 mục phiếu. Đọc thêm dòng sở hữu .github trong SO_HUU.toml để kiểm làn, mẫu PR để bàn giao, phần cài gói của setup_env.sh để tìm nguyên nhân thiếu sudo và đoạn kiểm lệnh Cargo trong tools/test_generated_ts.py vì CI đỏ.
- **Đã xong** Job Rust chạy mọi tệp thử sau lỗi và giữ mã thoát. Hai bước sau vẫn chạy khi có mã đổi và lượt chạy chưa bị hủy. Đã gỡ ca tạm.
- **Kiểm** Trên [main cũ](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50821604629/job/156845316302), b17 và b33 đỏ, thiếu kết quả lõi và hai bước sau bị bỏ qua. Với ca Tauri tạm, [Ubuntu](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50828071526/job/156867845983) và [Windows](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50828071526/job/156867845282) đều đỏ, lõi vẫn báo 1.367 và 1.333 ca đạt, bước 12 và 13 đều đạt. Kiểm nhanh, SQLite, hợp đồng và mọi tools/check_*.py đạt. Dùng CI cho Rust và giao diện vì máy Cloud thiếu sudo và Cargo.
- **Còn mở** Đối chiếu CI cuối trên PR với [main xanh gần nhất trước khi nhận](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50821300494) (Ubuntu 12 phút 12 giây, Windows 20 phút 11 giây).
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn. Chủ dự án cho phép cập nhật duy nhất dòng 71 của tools/test_generated_ts.py để kiểm lệnh mới. Trước sửa có 5 lỗi, sau sửa đạt 10/10 ca.
