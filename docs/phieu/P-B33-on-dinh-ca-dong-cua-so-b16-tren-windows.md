# P-B33 · Ca đóng cửa sổ "saturated" của P-B16 không đỏ chập chờn trên Windows

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI của job Lõi Rust trên Windows)

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B33`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/incident.rs` | dòng 215–262 | 215–262 | 130 |
| 2 | `src-tauri/src/tests/incident.rs` | dòng 328–415 | 328–415 | 211 |
| 3 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |
| 4 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bảng ca | 44–64 | 480 |

## Mục tiêu

Sau phiếu này, ca `b16_native_close_exits_at_the_shared_deadline_if_the_queue_stays_full` đạt trên mọi lần chạy job Lõi Rust (windows-latest): 30 lần liền xanh trên CI.

**Căn cứ** (CI `main` `91893d9`, 11/12): đỏ ở `src-tauri/src/tests/incident.rs:404`, thông báo `forced close did not enter the real recorder wait`. Ca đọc tệp `b16.recorder-taken` và đòi nội dung `true`.

**Giả thuyết cần kiểm.** Tệp đó do một luồng phụ ghi: luồng ngủ tới `now + 100 ms` tính từ lúc cửa sổ bị ẩn rồi kiểm `lock_recorder().is_none()` (dòng 246–254). Đó là điều kiện "luồng đóng đã lấy bộ ghi", nhưng ca chờ nó bằng **thời gian cố định**. Runner Windows chậm hơn 100 ms thì luồng đóng chưa lấy bộ ghi, `entered` thành `false`, ca đỏ dù mã sản phẩm đúng. Nếu đúng, đây là lỗi của bộ thử.

## Đã chốt (11/12, TL)

- **Bằng chứng trước, sửa sau.** Không sửa trước khi CI cho thấy giá trị `entered` và thời điểm đo trong lần đỏ.
- Nếu bằng chứng cho thấy luồng đóng thật sự không bao giờ lấy bộ ghi (đóng cửa sổ thoát mà không chờ bộ ghi), đó là lỗi sản phẩm của P-B16: dừng, ghi **Câu hỏi cho chủ dự án**.

## Cách làm (đã chốt)

1. **Quan sát.** Luồng phụ ghi vào `b16.recorder-taken` thêm khoảng thời gian thực từ lúc ẩn tới lúc kiểm (ms) và số lần thăm dò; thông báo lỗi ở dòng 404 in cả hai. Ca chạy lặp 30 lần trong một bộ thử riêng (`#[ignore]` bỏ, dùng vòng lặp trong ca) để mỗi lần CI thu 30 mẫu.
2. **Thu bằng chứng.** PR nháp chạy lại job Lõi Rust Windows tới khi đỏ hoặc 10 lần xanh; dán số đo vào Bàn giao.
3. **Sửa theo bằng chứng.** Nếu giả thuyết đúng: thay "ngủ 100 ms rồi kiểm một lần" bằng thăm dò điều kiện `is_none()` (nhịp 5 ms) với trần là hạn đóng chung trừ một biên an toàn; `entered` là kết quả của thăm dò. Báo nhận và kết quả vẫn phát sau khi điều kiện đúng, nên ca 13 ("cả báo nhận và kết quả đến khi luồng đóng đang chờ chỗ") giữ nguyên ý nghĩa. Không nới `elapsed < 900`.

## Phạm vi sửa

`src-tauri/src/tests/incident.rs`. Không chạm mã sản phẩm của `src-tauri/src/` ngoài thư mục `tests/`, `crates/`, `.github/`.

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: MHT-04 trên Windows của CI, tiến trình con thật, runner chậm vài lần so với máy dev.
- Ngoài miền: máy quá tải tới mức luồng đóng không chạy trong cả hạn đóng chung (ca đỏ nêu rõ, không tăng trần để che).

## Tiến độ

- [ ] Thêm số đo và vòng lặp 30 lần; PR nháp; chạy lại job Windows; dán số đo
- [ ] Sửa theo bằng chứng (hoặc dừng và hỏi nếu là lỗi sản phẩm)
- [ ] Ghi Bàn giao

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | Ca lặp trên mã cũ, trên CI Windows | Đỏ ít nhất một lần kèm số đo (hoặc 10 lần xanh và câu hỏi cho chủ dự án) |
| 2 | Ca lặp sau khi sửa | Xanh |
| 3 | Ba ca còn lại của nhóm `b16_*` | Vẫn xanh |

- [ ] **Người kiểm:** chạy lại job Lõi Rust (windows-latest) 30 lần liền trên head của PR, đạt cả 30 (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi mã sản phẩm đóng cửa sổ. Không nới hạn `elapsed < 900`. Không đổi workflow CI. Không sửa hai ca của [P-C16](P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md).

## Bàn giao

(Người làm điền, tối đa khoảng 400 chữ, chỉ trạng thái hiện tại; lịch sử từng vòng ở bình luận PR)
- Đã đọc: 4/4 (phần đọc thêm và lý do)
- Đã xong:
- Kiểm:
- Còn mở:
- Tiêu hao:

**Câu hỏi cho chủ dự án:**
