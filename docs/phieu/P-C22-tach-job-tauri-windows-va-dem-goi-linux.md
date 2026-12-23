# P-C22 · CI: tách bộ thử Tauri Windows thành job riêng, đệm gói hệ thống Linux

- **Tạo lúc** 2026-12-23 08:44 (UTC+07:00)
- **Ảnh hưởng đến** mọi PR có mã (`.github/workflows/kiem.yml`); [duyet-pr.md](../quy-trinh/duyet-pr.md) §1, §8 và các chỗ ghi «CI 5/5» (TL sửa khi đóng phiếu); [P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md) (#380 cũng sửa `kiem.yml`).
- **Bản sửa của** Không có. Chủ dự án đồng ý 23/12 08:43, sau khi #603 chờ CI 79 phút.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-C21](P-C21-ci-chay-du-bo-thu-khi-mot-tep-thu-do.md) đã gộp #542); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C22`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `.github/workflows/kiem.yml` | dòng 39–99 | 39–99 | 279 |
| 2 | `tools/ci_scope.sh` | dòng 1–40 | 1–40 | 218 |
| 3 | `tools/test_generated_ts.py` | dòng 57–80 | 57–80 | 107 |
| 4 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–16 | 471 |
| 5 | `docs/phieu/P-C21-ci-chay-du-bo-thu-khi-mot-tep-thu-do.md` | Hợp đồng | 28–33 | 87 |

## Mục tiêu

Windows đỏ vì một ca chập chờn của `src-tauri` thì chạy lại riêng job Tauri, khoảng 8 phút, thay vì cả job Lõi Rust 19 đến 27 phút. Job Linux không còn đứng hàng chục phút vì tải gói hệ thống chậm.

## Nguyên nhân

Đo trên #603 (lượt `51101790259`) và 34 lượt CI đủ bộ gần nhất:

| Chỗ | Số đo |
|---|---|
| Windows, `cargo test` lần 3 (xanh) | dựng 122 giây; `src-tauri` 274 ca 186 giây; `lilikan-core` 1.542 ca 660 giây; `lilikan-webview2` 28 ca 21 giây |
| Windows, cả job | trung vị 23 phút, dài nhất 31 phút |
| Linux, bước Thư viện hệ thống | trung vị 29 giây; 4 trong 34 lượt mất 11 đến 23 phút |

Nhóm ca hay đỏ đều ở `src-tauri`, nhưng chạy lại job thì chạy lại cả lõi. Ở lượt Linux chậm, nhật ký cho thấy máy chủ gói `azure.archive.ubuntu.com` tải rất chậm: riêng `libwebkit2gtk-4.1-0` mất khoảng 500 giây. GitHub chỉ cho chạy lại job đỏ khi cả lượt đã xong, nên Linux chậm cũng làm Windows phải đợi.

## Phạm vi sửa

`.github/workflows/kiem.yml`, và `tools/test_generated_ts.py` nếu phép tìm bước `cargo test` cần theo tên lệnh mới. Không sửa mã, bộ thử, `tools/ci_scope.sh`.

## Hợp đồng

- **Job mới «Tauri (windows-latest)»** chạy `cargo test --no-fail-fast` cho gói `lilikan` (`src-tauri`), rồi bước «Kiểu TypeScript sinh ra đã được commit».
- **Job «Lõi Rust (windows-latest)»** giữ tên, giữ mọi bước hiện có; `cargo test` ở đó bỏ gói `lilikan`. `cargo clippy` vẫn kiểm cả workspace. Linux giữ nguyên một job, chạy đủ mọi gói.
- **Không mất ca nào.** Tổng số ca của hai job Windows bằng số ca của job cũ trên cùng commit, gồm bộ thử tích hợp và doc-test. Mọi kiểu TS mà `cargo test` sinh ra vẫn được đối chiếu trên Windows.
- **Phạm vi thay đổi:** job mới dùng cùng bước `tools/ci_scope.sh`; PR chỉ có tài liệu thì job vẫn báo đạt mà không biên dịch.
- **Hai job Windows chạy song song**, không chờ nhau. Bộ đệm Rust của hai job tách khóa, không ghi đè nhau.
- **Gói hệ thống Linux:** đệm các tệp `.deb` đã tải giữa các lượt bằng `actions/cache`. Khóa gồm phiên bản ảnh runner và danh sách gói, nên ảnh mới hoặc gói mới thì tải lại. Vẫn chạy `apt-get update`; bản mới hơn trong kho gói thì tải phần thiếu. Đệm hỏng hay trống thì cài như hiện nay, không làm đỏ job.
- Không thêm `continue-on-error`, không tự chạy lại ca đỏ.
- **Cùng tệp với #380:** bước «Làm ấm Tauri trên Windows» của P-B52 thuộc job mới. Bên gộp sau lấy `main` rồi đặt bước đó vào job Tauri.

## Miền hỗ trợ

MHT-02 (không áp dụng trực tiếp; CI của repo).

## Tiến độ

- [x] Tách job Windows
- [x] Đệm gói Linux
- [x] Chứng cứ trên PR, Bàn giao

## Nghiệm thu

- [x] Bảng số ca theo gói trước và sau khi tách trên cùng commit: tổng bằng nhau.
- [x] Commit tạm làm đỏ một ca của `src-tauri`: chỉ job Tauri đỏ, Lõi Rust Windows xanh; bấm chạy lại job đỏ thì chỉ job Tauri chạy. Gỡ commit tạm trước khi xin duyệt.
- [x] Commit tạm làm lệch một kiểu TS do `src-tauri` sinh: có job Windows báo đỏ ở bước kiểu TS.
- [x] Ba lượt liền: ghi thời gian job Tauri và cả lượt. Job Tauri không quá 12 phút khi đã có bộ đệm; cả lượt không dài hơn trước.
- [x] Hai lượt liền có đệm gói: nhật ký lượt sau cho thấy gói lấy từ đệm; bước Thư viện hệ thống không quá 2 phút.
- [x] PR chỉ có tài liệu: sáu job báo đạt, không biên dịch (thử bằng một commit tạm ở nhánh khác hoặc dẫn lượt có sẵn sau khi gộp).
- [x] `python3 -m unittest tools/test_generated_ts.py`, mọi `tools/check_*.py` đạt và CI xanh. (PR #630, duyệt vòng 2 Đạt, CI xanh, gộp `2203875` 23/12)

## Không làm

Sửa các ca chập chờn (P-B52); tách job Linux; đổi quy tắc chạy lại và chữ «5/5» trong tài liệu (TL sửa khi đóng phiếu, vì CI thành sáu job); bật bảo vệ nhánh.

## Bàn giao

- Đã đọc 6/6 mục bước + 5/5 mục phiếu. Đọc thêm Nghiệm thu và Bàn giao để sửa B1, hai job trong kiem.yml sau dòng 99 và các chỗ gọi run_rust_generated_check để kiểm đúng phạm vi từng job, diff main để giữ cổng #644 khi rebase.
- Đã xong. Tauri Windows chạy riêng, hai job Windows kiểm kiểu sau lệnh thử của mình (702856b2). Linux đệm deb. [Đối chứng](https://github.com/nguyenvanhoang0/Lilikan/pull/630#issuecomment-7979958350) 1.851 ca mỗi cách. PR chỉ tài liệu #651 bỏ qua ba job nặng.
- Kiểm B1 bằng `gh api repos/{owner}/{repo}/actions/runs/ID/attempts/N/jobs` và Python. Đòi ba lượt có đủ ba bước cargo test thực chạy. Mẫu cũ đỏ 2/3 vì fd145ed5 dừng ở Clippy. Mẫu dưới đây đạt 3/3, cùng khóa đệm Rust, Tauri dưới 12 phút. Theo [quyết định chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/630#issuecomment-7982860065), đo từ job đầu đến job cuối như [#603](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51101790259) (78:52). Cột chờ gồm cả xếp hàng từ lúc tạo lượt hoặc yêu cầu chạy lại.

| Lượt | Tauri | Cả lượt | Chờ |
|---|---:|---:|---:|
| [a6b926ae](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51255107893) | 6:01 | 16:58 | 17:05 |
| [6420730f lần 1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51257906129/attempts/1) | 6:47 | 18:04 | 18:11 |
| [6420730f lần 2](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51257906129/attempts/2) | 5:57 | 18:41 | 18:50 |

- Lần 2 chạy đủ, b17 và b33 đỏ. [Chạy riêng Tauri](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51257906129/attempts/3) đạt 6:40, tính riêng. Hai lượt thử lỗi chờ 1:39:51 và 1:43:30 vẫn ghi ở đối chứng.
- Kiểm cục bộ đạt fmt, clippy, cargo test (1.991 đạt, 4 bỏ qua), hai bộ kiểm tài liệu, mọi check_*.py, quick_check, 22 ca unittest, pnpm check/lint/format:check. Xóa hoặc dời từng lệnh Windows sau bước kiểm kiểu trong bản thử, bộ cũ bỏ lọt 4/4, bộ mới bắt đủ.
- Còn mở P-B52 đặt bước làm ấm trong job Tauri khi gộp sau.
- Tiêu hao một phiên sửa vòng 1. Không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án:** Không còn.
