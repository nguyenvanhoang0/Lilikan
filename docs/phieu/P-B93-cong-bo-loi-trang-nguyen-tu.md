# P-B93 · Bộ thử Tauri: công bố lỗi trang một lần, đủ nội dung (b37)

- **Tạo lúc** 2026-12-24 08:50 (UTC+07:00)
- **Ảnh hưởng đến** bộ thử `reopen` của adapter trên Windows; quy tắc tạm CI Windows ở [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (nhóm b37).
- **Bản sửa của** Không có. Tách từ [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md) theo mô phỏng #707; việc gốc ở [issue #518](https://github.com/nguyenvanhoang0/Lilikan/issues/518). Chủ dự án đồng ý 24/12 08:26.

- **Làn** B · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — (#380 cũng sửa `fixture.rs`, bên gộp sau lấy `main`); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B93`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/reopen/fixture.rs` | dòng 90–120 | 90–120 | 95 |
| 2 | `src-tauri/src/tests/reopen/process_test.rs` | dòng 38–60 | 38–60 | 48 |
| 3 | `src-tauri/src/tests/reopen/process.rs` | dòng 228–242 | 228–242 | 25 |
| 4 | `src-tauri/src/tests/reopen/wait.rs` | dòng 185–205 | 185–205 | 95 |
| 5 | `src-tauri/src/tests/reopen/clock.rs` | dòng 1–23 | 1–23 | 80 |
| 6 | `src-tauri/src/tests/reopen/page.html` | dòng 30–42 | 30–42 | 59 |

## Mục tiêu

Trang trong cửa sổ thử báo lỗi `vault_open: vault.locked`: tiến trình cha đọc được đúng cả câu đó, không bao giờ đọc được tệp rỗng hay nửa câu. Trang báo hai lỗi liền nhau thì cha thấy lỗi **đầu**, vì đó là lỗi gốc.

## Nguyên nhân

`fixture.rs` và `process_test.rs` ghi thẳng vào tên `a-error` mà tiến trình cha đang thăm dò. `fs::write` tạo tệp trước rồi mới ghi chữ, nên cha có thể đọc đúng lúc tệp còn rỗng và dừng ca với nội dung lỗi trống (job đỏ của #479). Mỗi sự kiện lỗi lại ghi đè tệp, nên lỗi sau che lỗi gốc.

## Phạm vi sửa

`src-tauri/src/tests/reopen/`. Không sửa mã sản phẩm, không đổi hạn chờ nào.

## Hợp đồng

- Một hàm công bố dùng chung cho **cả hai** chỗ ghi: ghi đủ nội dung vào tệp tạm cùng thư mục, rồi đổi tên một lần thành `<vai>-error`. Khuôn `clock::publish`.
- Đã có `<vai>-error` thì giữ nguyên, không ghi đè. Hai lỗi đến cùng lúc: mỗi lượt một tệp tạm riêng, đúng một lượt thắng.
- Chỗ đọc (`page_error`) không đổi cách hiểu: có tệp là có lỗi, nội dung là câu lỗi đầy đủ.

## Miền hỗ trợ

MHT-04. Trong miền: Windows 10, 11 và máy chạy CI. Ngoài miền: tiến trình bị kết thúc giữa lúc ghi tệp tạm (cha không thấy lỗi, ca vẫn đỏ vì hết hạn).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Hàm công bố, hai chỗ gọi, Bàn giao

## Nghiệm thu

- [ ] Người ghi bị giữ giữa hai phần nội dung: tiến trình cha chưa thấy `a-error`; thả ra thì đọc đủ cả hai phần. Ca đỏ trên mã cũ.
- [ ] Hai lỗi liền nhau: tệp giữ lỗi đầu.
- [ ] Lỗi gốc vẫn đi cùng ảnh chụp tiến trình A còn sống ở `spawned` (`b37_page_error_stops_startup_with_the_live_process_snapshot`).
- [ ] Không còn `fs::write` nào ghi thẳng vào tên `*-error` trong `src-tauri/src/tests/reopen/`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt; CI xanh, và job Tauri (windows-latest) không đỏ ở ca `b37_*`.

## Không làm

Hai chặng của b34, b33 (P-B89); chỗ chờ cửa sổ A ban đầu (P-B52); gỡ quy tắc tạm.

## Bàn giao
