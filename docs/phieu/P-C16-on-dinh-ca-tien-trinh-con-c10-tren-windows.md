# P-C16 · Hai ca tiến trình con của P-C10 không đỏ chập chờn trên Windows

- **Làn** C · **Bước** S3 · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI của job Lõi Rust trên Windows)

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C16`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/recovery_tests.rs` | dòng 1–60 | 1–60 | 195 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/recovery_tests.rs` | dòng 100–170 | 100–170 | 179 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/recovery_tests.rs` | dòng 225–277 | 225–277 | 167 |
| 4 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |

## Mục tiêu

Sau phiếu này, hai ca `reopening_records_unknown_after_interruption_while_writing` và `reopening_twice_recovers_each_interrupted_run_once` đạt trên mọi lần chạy job Lõi Rust (windows-latest): 30 lần liền xanh trên CI.

**Căn cứ.** CI `main` `6b9f925` (11/12) đỏ ở `recovery_tests.rs:25` (`child stage timed out`); ca `reopening_twice…` đỏ ở lần khác (CI PR #134, chạy lại thì xanh). Cả hai ca sinh tiến trình con từ chính tệp thử, chờ tín hiệu qua tệp, rồi kết thúc tiến trình con. Ghi chú "nên sửa ƯU TIÊN" có từ 09/12 chưa được làm.

**Giả thuyết cần kiểm.** `wait_for` (dòng 15–28) có trần cố định 10 giây. Trên runner Windows, khởi động lại tệp thử (quét của phần mềm diệt vi-rút, nạp DLL, mở SQLite) cộng với các ca khác chạy song song có thể vượt trần. Giả thuyết phụ: tệp tín hiệu được ghi rồi đọc lúc đang bị khóa chia sẻ. Nếu đúng thì đây là lỗi của bộ thử, không phải của bộ ghi chẩn đoán.

## Đã chốt (11/12, TL)

- **Bằng chứng trước, sửa sau.** Không nâng trần mù. Nếu bằng chứng cho thấy tiến trình con thật sự kẹt (không bao giờ ghi tín hiệu), đó là lỗi sản phẩm của P-C10: dừng, ghi **Câu hỏi cho chủ dự án**.

## Cách làm (đã chốt)

1. **Quan sát.** Khi `wait_for` hết trần, thông báo in: thời gian đã chờ, giai đoạn tiến trình con đã báo (nội dung tệp tín hiệu nếu có), trạng thái `try_wait` của tiến trình con, số dòng `diag_runs` đọc được. `interrupt` ghi thời gian từ lúc sinh tới lúc có tín hiệu (ms) vào thông báo lỗi.
2. **Thu bằng chứng.** PR nháp chạy lại job Lõi Rust Windows tới khi đỏ hoặc 10 lần xanh; dán số đo vào Bàn giao. Ghi cả thời gian thành công điển hình để biết biên an toàn.
3. **Sửa theo bằng chứng.** Nếu thời gian khởi động tiến trình con là nguyên nhân: tách hai giai đoạn, một trần cho khởi động tiến trình con (rộng, dựa trên số đo), một trần cho phần còn lại; trần vẫn có giá trị, chỉ để bộ thử không treo. Nếu là khóa tệp tín hiệu: đọc lại khi lỗi chia sẻ, bỏ qua tạm thời. Không dùng `sleep` cố định thay điều kiện.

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

- [ ] Thêm thông tin chẩn đoán vào `wait_for` và `interrupt`; PR nháp; chạy lại job Windows; dán số đo
- [ ] Sửa theo bằng chứng (hoặc dừng và hỏi nếu là lỗi sản phẩm)
- [ ] Ghi Bàn giao

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | `wait_for` hết trần với tiến trình con giả không ghi tín hiệu | Lỗi nêu thời gian chờ, giai đoạn, trạng thái tiến trình con |
| 2 | Hai ca trên CI Windows trước khi sửa | Đỏ ít nhất một lần kèm số đo, hoặc 10 lần xanh và câu hỏi cho chủ dự án |
| 3 | Hai ca sau khi sửa | Xanh; các ca khác của `recovery_tests.rs` vẫn xanh |

- [ ] **Người kiểm:** chạy lại job Lõi Rust (windows-latest) 30 lần liền trên head của PR, đạt cả 30 (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi mã sản phẩm của bộ ghi chẩn đoán. Không đổi cách ngắt tiến trình con. Không đổi workflow CI. Không sửa ca của [P-B33](P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md).

## Bàn giao

(Người làm điền, tối đa khoảng 400 chữ, chỉ trạng thái hiện tại; lịch sử từng vòng ở bình luận PR)
- Đã đọc: 4/4 (phần đọc thêm và lý do)
- Đã xong:
- Kiểm:
- Còn mở:
- Tiêu hao:

**Câu hỏi cho chủ dự án:**
