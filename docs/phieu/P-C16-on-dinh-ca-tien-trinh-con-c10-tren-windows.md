# P-C16 · Các ca tiến trình con của P-C10 không đỏ chập chờn trên Windows

- **Làn** C · **Bước** S3 · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI của job Lõi Rust trên Windows)

## Mục lục đọc

**4 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C16`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/recovery_tests.rs` | dòng 1–130 | 1–130 | 408 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/recovery_tests.rs` | dòng 132–305 | 132–305 | 504 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/recovery_tests.rs` | dòng 357–447 | 357–447 | 262 |
| 4 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |

## Mục tiêu

Sau phiếu này, mọi ca của `recovery_tests.rs` dùng `interrupt` (tiến trình con thật) đạt trên mọi lần chạy job Lõi Rust (windows-latest): 30 lần liền xanh trên CI. Đã đỏ chập chờn: `reopening_records_unknown_after_interruption_while_writing`, `reopening_twice_recovers_each_interrupted_run_once`, `reopening_records_unknown_after_interruption_while_opening_vault`, `closing_run_replaces_its_own_backfilled_outcome`.

**Căn cứ** (bốn lần đỏ ngày 11/12, cả bốn trên Windows):

| Lần | Ca đỏ | Chỗ đỏ |
|---|---|---|
| CI `main` `6b9f925` | `reopening_records_unknown_after_interruption_while_writing` | `recovery_tests.rs:25`, `child stage timed out` (trần 10 giây) |
| CI PR #134 | `reopening_twice_recovers_each_interrupted_run_once` | chạy lại thì xanh |
| CI PR #139 `172a3fe` (PR chỉ có tài liệu) | `reopening_records_unknown_after_interruption_while_opening_vault` | `recovery_tests.rs:132`, `child exited before its signal`: tiến trình con **thoát sớm** (không phải chờ quá lâu); kiểu lỗi khác với hai lần trên |
| CI PR #127 `37a3fa9` (đóng phiếu P-B17, chạy lại thì xanh) | `closing_run_replaces_its_own_backfilled_outcome` | `recovery_tests.rs:25`, `child stage timed out`: cùng kiểu với lần đầu |

 Các ca này sinh tiến trình con từ chính tệp thử, chờ tín hiệu qua tệp, rồi kết thúc tiến trình con. Ghi chú "nên sửa ƯU TIÊN" có từ 09/12 chưa được làm.

**Giả thuyết cần kiểm.** `wait_for` (dòng 15–28) có trần cố định 10 giây. Trên runner Windows, khởi động lại tệp thử (quét của phần mềm diệt vi-rút, nạp DLL, mở SQLite) cộng với các ca khác chạy song song có thể vượt trần. Giả thuyết phụ: tệp tín hiệu được ghi rồi đọc lúc đang bị khóa chia sẻ. Lần đỏ thứ ba cho thấy còn một hướng khác: tiến trình con thoát vì một `unwrap` của `recorder_child` thất bại (ví dụ mở `diagnostics.sqlite3` khi tiến trình cha còn giữ tệp trên Windows). Hiện stdout của con là `Stdio::null()` và stderr không thu lại, nên không biết lý do thoát. Nếu đúng thì đây là lỗi của bộ thử, không phải của bộ ghi chẩn đoán.

## Đã chốt (11/12, TL)

- **Bằng chứng trước, sửa sau.** Không nâng trần mù. Nếu bằng chứng cho thấy tiến trình con thật sự kẹt (không bao giờ ghi tín hiệu), đó là lỗi sản phẩm của P-C10: dừng, ghi **Câu hỏi cho chủ dự án**.

## Cách làm (đã chốt)

1. **Quan sát.** Khi `wait_for` hết trần, thông báo in: thời gian đã chờ, giai đoạn tiến trình con đã báo (nội dung tệp tín hiệu nếu có), trạng thái `try_wait` của tiến trình con, số dòng `diag_runs` đọc được. `interrupt` ghi thời gian từ lúc sinh tới lúc có tín hiệu (ms) vào thông báo lỗi. Khi con thoát sớm, thông báo in mã thoát và nội dung stderr của con (thu qua `Stdio::piped()` vào tệp trong thư mục thử, chỉ in khi lỗi).
2. **Thu bằng chứng.** PR nháp chạy lại job Lõi Rust Windows tới khi đỏ hoặc 10 lần xanh; dán số đo vào Bàn giao. Ghi cả thời gian thành công điển hình để biết biên an toàn.
3. **Sửa theo bằng chứng.** Nếu con thoát sớm vì lỗi của chính nó: sửa theo thông báo thu được (hoặc dừng và hỏi nếu là lỗi mở kho của bộ ghi chẩn đoán). Nếu thời gian khởi động tiến trình con là nguyên nhân: tách hai giai đoạn, một trần cho khởi động tiến trình con (rộng, dựa trên số đo), một trần cho phần còn lại; trần vẫn có giá trị, chỉ để bộ thử không treo. Nếu là khóa tệp tín hiệu: đọc lại khi lỗi chia sẻ, bỏ qua tạm thời. Không dùng `sleep` cố định thay điều kiện.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/diagnostics/recovery_tests.rs`. Không chạm mã sản phẩm của `diagnostics/`, `src-tauri/`, `.github/`.

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: MHT-04, tiến trình con thật và tệp SQLite thật, Windows của CI, runner chậm vài lần so với máy dev.
- Ngoài miền: máy quá tải tới mức tiến trình con không chạy được trong trần mới (ca đỏ nêu rõ, không tăng thêm để che).

## Tiến độ

- [x] Thêm thông tin chẩn đoán vào `wait_for` và `interrupt`; PR nháp; chạy lại job Windows; dán số đo
- [x] Sửa theo bằng chứng (hoặc dừng và hỏi nếu là lỗi sản phẩm)
- [x] Ghi Bàn giao

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | `wait_for` hết trần với tiến trình con giả không ghi tín hiệu | Lỗi nêu thời gian chờ, giai đoạn, trạng thái tiến trình con |
| 2 | Các ca đỏ trên CI Windows trước khi sửa | Đỏ ít nhất một lần kèm số đo, hoặc 10 lần xanh và câu hỏi cho chủ dự án |
| 3 | Các ca đó sau khi sửa | Xanh; các ca khác của `recovery_tests.rs` vẫn xanh |

- [ ] **Người kiểm:** chạy lại job Lõi Rust (windows-latest) 30 lần liền trên head của PR, đạt cả 30 (chờ người kiểm)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi mã sản phẩm của bộ ghi chẩn đoán. Không đổi cách ngắt tiến trình con. Không đổi workflow CI. Không sửa ca của [P-B33](P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md).

## Bàn giao

- Đã đọc 6/6 mục bước + 4/4 mục phiếu. Đọc thêm các mục Mục tiêu đến Bàn giao của phiếu để đối chiếu #145, phần nhánh của `AGENTS.md` và `docs/AGENTS.md` để cập nhật đúng quy trình, danh sách duyệt và quy ước Rust để tự kiểm, các đoạn mở SQLite và mốc bộ ghi để tái hiện tranh khóa, các dòng lệnh CI để kiểm bàn giao.
- Đã xong. Đồng bộ phạm vi theo #145. Bất biến của bộ thử là cha và con chỉ đọc dòng phiên sau commit, ca viết chờ commit mốc sẵn sàng sửa, ca ghi bù báo khi giao dịch còn mở. Hai chẩn đoán hết giờ và thoát sớm giữ trạng thái riêng. Ca hết giờ kiểm `elapsed_ms >= waited_ms >= 25` bằng giá trị số. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/143#issuecomment-7617379380).
- Nghiệm thu 2. Trên baseline `9fc09dc`, Windows xanh ba lượt. Lượt 4 đỏ ở `closing_run_replaces_its_own_backfilled_outcome` sau 10,010 giây khi cha chờ dòng SQLite đầu tiên, trước khi sinh con. 23 tín hiệu thành công có trung vị 212 ms, khoảng 12–361 ms. [Lượt 1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48752740832/job/149872322527) · [Lượt 2](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48752740832/job/149875016704) · [Lượt 3](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48752740832/job/149877756766) · [Lượt 4](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48752740832/job/149880330730).
- Kiểm hồi quy. `cargo test --offline --locked -p lilikan-core closing_run_replaces_its_own_backfilled_outcome` đỏ trên bản sao baseline Linux khi giữ giao dịch đọc lúc mở SQLite rỗng (`waited_ms=10001 missing=true`). Nhóm phục hồi sau bản sửa `f5d59e5` xanh trên Windows, sáu tín hiệu trong 13–461 ms. [Job Windows sau sửa](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48756289844/job/149884470786).
- Kiểm vòng sửa. Ca timeout bắt được `waited_ms=0` khi giả lập trên Linux. Bỏ giả lập, nhóm `recovery_tests` đạt 9 ca và bỏ qua entry point của tiến trình con. Rust fmt, clippy và test (433 đạt), các bộ kiểm SQLite, hợp đồng, `tools/check_*.py` và ba lệnh pnpm đều đạt. `quick_check.py` đạt 6/6. [CI vòng 1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48757659098) · [CI trên head của PR](https://github.com/nguyenvanhoang0/Lilikan/pull/143/checks).
- Còn mở. Người kiểm chạy 30 lượt Lõi Rust Windows liên tiếp trên head PR. Tách harness sang mô-đun thử là việc của phiếu TL dọn dẹp.
- Tiêu hao. Không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất cho lượt sửa này.

**Câu hỏi cho chủ dự án:** Không có.
