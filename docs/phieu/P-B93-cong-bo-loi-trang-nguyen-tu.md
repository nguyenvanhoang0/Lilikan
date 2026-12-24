# P-B93 · Bộ thử Tauri: công bố lỗi trang một lần, đủ nội dung (b37)

- **Tạo lúc** 2026-12-24 08:50 (UTC+07:00)
- **Ảnh hưởng đến** bộ thử `reopen` của adapter trên Windows; quy tắc tạm CI Windows ở [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 (nhóm b37).
- **Bản sửa của** Không có. Tách từ [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md) theo mô phỏng #707; việc gốc ở [issue #518](https://github.com/nguyenvanhoang0/Lilikan/issues/518). Chủ dự án đồng ý 24/12 08:26. Sửa 24/12 (TL) theo mô phỏng #743, chủ dự án đồng ý 14:18: `persist_noclobber` thay khuôn `clock::publish`, giải mã câu lỗi, cách xét CI. #380 gộp trước thì tính lại số dòng.

- **Làn** B · **Bước** Đợt 3 (dọn CI) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #743 đã duyệt 24/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — (#380 cũng sửa `fixture.rs`, bên gộp sau lấy `main`); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B93`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/reopen/fixture.rs` | dòng 90–120 | 90–120 | 95 |
| 2 | `src-tauri/src/tests/reopen/process_test.rs` | dòng 38–60 | 38–60 | 48 |
| 3 | `src-tauri/src/tests/reopen/process.rs` | dòng 228–242 | 228–242 | 25 |
| 4 | `src-tauri/src/tests/reopen/wait.rs` | dòng 185–205 | 185–205 | 95 |
| 5 | `src-tauri/src/tests/reopen/clock.rs` | dòng 1–23 | 1–23 | 80 |
| 6 | `src-tauri/src/tests/reopen/page.html` | dòng 30–42 | 30–42 | 59 |
| 7 | `src-tauri/src/tests/reopen/process.rs` | dòng 18–55 | 18–55 | 108 |
| 8 | `src-tauri/src/tests/reopen/page.html` | dòng 73–103 | 73–103 | 165 |

## Mục tiêu

Trang trong cửa sổ thử báo lỗi `vault_open: "io.unreadable"`: tiến trình cha đọc được đúng cả câu đó, không bao giờ đọc được tệp rỗng hay nửa câu. Trang báo hai lỗi liền nhau thì cha thấy lỗi **đầu**, vì đó là lỗi gốc.

## Nguyên nhân

`fixture.rs` và `process_test.rs` ghi thẳng vào tên `a-error` mà tiến trình cha đang thăm dò. `fs::write` tạo tệp trước rồi mới ghi chữ, nên cha có thể đọc đúng lúc tệp còn rỗng và dừng ca với nội dung lỗi trống (job đỏ của #479). Mỗi sự kiện lỗi lại ghi đè tệp, nên lỗi sau che lỗi gốc.

## Phạm vi sửa

`src-tauri/src/tests/reopen/`. Không sửa mã sản phẩm, không đổi hạn chờ nào.

## Hợp đồng

- Một hàm công bố dùng chung cho **cả hai** chỗ ghi: ghi đủ nội dung vào tệp tạm cùng thư mục, rồi `NamedTempFile::persist_noclobber` của `tempfile` (đã có trong `src-tauri`) thành `<vai>-error`. **Không** theo khuôn `clock::publish`: `fs::rename` ghi đè tệp đích, còn kiểm tệp có chưa rồi mới đổi tên thì hai luồng cùng tới vẫn sai (mô phỏng: 964/2.000 lượt). Hàm nhận một hàm ghi nội dung, để bộ thử giữ được giữa hai phần. Tên tệp tạm không kết thúc bằng `-error`.
- Đã có `<vai>-error` thì giữ nguyên, không ghi đè. Hai lỗi đến cùng lúc: mỗi lượt một tệp tạm riêng, đúng một lượt thắng. Lượt thua (`AlreadyExists`) là bình thường, không làm ca đỏ; lỗi khác thì báo.
- Nội dung lưu là câu lỗi đã giải mã JSON như `checkpoint`; giải mã không được thì giữ nguyên payload.
- Chỗ đọc (`page_error`) không đổi cách hiểu: có tệp là có lỗi, nội dung là câu lỗi đầy đủ.

## Miền hỗ trợ

Trong miền: Windows 10, 11 và máy chạy CI. Ngoài miền: tiến trình bị kết thúc giữa lúc ghi tệp tạm (cha không thấy lỗi, ca vẫn đỏ vì hết hạn).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Hàm công bố, hai chỗ gọi, Bàn giao

## Nghiệm thu

- [ ] Người ghi bị giữ giữa hai phần nội dung: tiến trình cha chưa thấy `a-error`; thả ra thì đọc đủ cả hai phần. Chạy trong một tiến trình được: một luồng ghi, luồng của ca đọc bằng đúng `page_error()`. Cách làm đỏ: tách hàm trước, giữ cách ghi cũ, thấy ca này và ca sau đỏ, rồi mới đổi cách ghi.
- [ ] Hai lỗi liền nhau: tệp giữ lỗi đầu. Hai luồng cùng công bố, lặp nhiều lượt: luôn đúng một câu, đủ chữ.
- [ ] Payload `"vault_open: \"io.unreadable\""` ra câu không còn `\"`.
- [ ] Lỗi gốc vẫn đi cùng ảnh chụp tiến trình A còn sống ở `spawned` (`b37_page_error_stops_startup_with_the_live_process_snapshot`).
- [x] Không còn `fs::write` nào ghi thẳng vào tên `*-error` trong `src-tauri/src/tests/reopen/`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt; CI xanh. Job Tauri (windows-latest): `b37_page_error_*` và các ca mới phải xanh. Phiếu này sửa `tests/reopen/` nhưng **vẫn được** dùng quy tắc tạm ở [duyet-pr.md](../quy-trinh/duyet-pr.md) §1 cho `b17_*`, `b33_*`, `b34_*`, `b35_*` và các ca `b37_*` khác (đỏ do hết giờ khởi động là việc của P-B52), chủ dự án đồng ý 24/12.

## Không làm

Hai chặng của b34, b33 (P-B89); chỗ chờ cửa sổ A ban đầu (P-B52); gỡ quy tắc tạm.

## Bàn giao

- **Đã đọc:** 12/12 `bat-dau`, 5/5 `tiep-tuc`, 8/8 mục lục P-B93. Đọc thêm: `src-tauri/src/tests.rs:40-65` (`#[cfg(windows)] mod reopen`), `src-tauri/Cargo.toml`, `clippy.toml`, `docs/mo-phong/P-B93.md` (PR #743), `tempfile-3.27.0/src/file/imp/windows.rs` (kiểm `FILE_ATTRIBUTE_TEMPORARY` và `MoveFileExW` không cờ ghi đè).
- **Đã xong:** Thêm `publish_page_error_with` và `publish_page_error` ở `src-tauri/src/tests/reopen/process.rs`: ghi vào tệp tạm `.page-err-*.tmp` cùng thư mục (`tempfile_in`), `flush()`, `NamedTempFile::persist_noclobber(path)` (bỏ qua `AlreadyExists`, trả lỗi khác), giải mã chuỗi JSON như `checkpoint` (không phải chuỗi JSON thì giữ nguyên). Đổi cả hai chỗ ghi (`fixture.rs:111`, `process_test.rs:49`) sang `publish_page_error`. Thêm 3 ca trong `process_test.rs`: `b37_page_error_is_hidden_until_write_finishes`, `b37_page_error_keeps_first_error_across_serial_and_concurrent_writes` (nối tiếp, 200 lượt 2 luồng qua `Barrier`, cha thiếu, lỗi ghi dọn tệp tạm), `b37_page_error_decodes_json_string_payload`.
- **Ca đỏ trước (khung thử riêng trên Linux vì `mod reopen` chỉ biên dịch trên Windows):** bản ghi thẳng cũ (`File::create`) đỏ 3/3 (`Some("original ")`, `"second error"`, còn `\"`); bản `persist_noclobber` xanh 3/3.
- **Kiểm:** `cargo fmt --check` đạt; `cargo clippy --offline --all-targets -- -D warnings` đạt; `cargo test --offline -p lilikan` 264 đạt, 0 lỗi, 2 bỏ qua (`error_catalog` 1 đạt, `lilikan-webview2` 0 lỗi); `lilikan-core` (không chạm) qua ~550 test đầu, 0 lỗi trước khi chạm giới hạn 10 phút lệnh nền. `sqlite/kiem_tra.py`: 2372/0; `hop-dong/kiem_hop_dong.py`: 513/0; `check_boundaries.py`: 358/0; `check_generated_ts.py` đạt; `tools/test_*.py`: 22/22. Chờ CI `Tauri (windows-latest)` chạy thật `b37_page_error_*` trên Windows (ô Nghiệm thu runtime để trống chờ CI).
- **Còn mở:** Theo dõi job `Tauri (windows-latest)`; #380 cũng sửa `fixture.rs` (bên gộp sau lấy `main`).
- **Tiêu hao:** không đo được hạn mức; 2 phiên (phiên 1 dừng vì môi trường cũ thiếu cache crate, phiên 2 tiếp tục và hoàn tất mã).
**Câu hỏi cho chủ dự án:** Không có.
