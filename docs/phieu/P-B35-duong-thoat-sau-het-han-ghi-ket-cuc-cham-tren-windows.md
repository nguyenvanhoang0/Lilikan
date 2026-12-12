# P-B35 · Đường thoát sau hạn ghi kết cục chậm trên Windows

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** [P-B33](P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md) (xong 11/12) · **Mở khóa** — (gỡ ca `b33_native_close_latency` đỏ thật trên CI Windows)

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B35`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/window_recovery.rs` | dòng 425–475 | 425–475 | 143 |
| 2 | `src-tauri/src/state.rs` | dòng 159–172 | 159–172 | 56 |
| 3 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |
| 4 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 33–43 | 741 |
| 5 | `docs/phieu/P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md` | Bất biến | 45–57 | 432 |

## Mục tiêu

Tìm và sửa bước làm tiến trình thoát chậm sau khi bộ ghi đã trả về, để ca `b33_native_close_latency` hết đỏ trên Windows mà **không** nới hạn 500 ms hay cận 900 ms.

**Căn cứ** (CI Windows, sau khi P-B33 gộp 11/12; mọi mẫu đỏ đều có bộ ghi trả về ở khoảng hạn 500 ms, tức nhánh hết hạn):

| Lần | Ca, mẫu | Bộ ghi trả về | Thoát sau lúc ẩn | Phần sau mốc bộ ghi |
|---|---|---|---|---|
| PR #141, lượt 1 | `close`, mẫu 2 | 508 ms | 948 ms | khoảng 440 ms |
| PR #154, lượt 1 | `close`, mẫu 3 | 506 ms | 3.772 ms | khoảng 3.270 ms |
| PR #154, lượt 2 | `late-receipt`, mẫu 1 | 501 ms | 1.385 ms | khoảng 880 ms |
| trước đó, PR #141 | `close`, mẫu 18 | 500 ms | 1.056 ms | khoảng 556 ms |

Bốn trong năm lượt Windows chạy mã mới đỏ; mỗi lần chỉ một mẫu trong 18 mẫu thường. Chạy lại job không giải quyết, vì đuôi trễ nằm ở đường thoát, không ở bộ thử.

**Giả thuyết cần kiểm, theo thứ tự** (`exit_after_incident`, `window_recovery.rs:425–475`; sau khi `finish_incident` trả về, luồng nền làm hai việc cuối):
1. `window.destroy()` gọi từ luồng nền. Lệnh này có thể chờ vòng sự kiện của luồng chính xử lý xong, trong khi WebView2 đang tháo. Chú thích ở dòng 447 nói "không chờ vòng sự kiện", nhưng lệnh gọi lại chờ.
2. `std::process::exit(0)` chạy bước dọn của hệ điều hành và WebView2 trước khi tiến trình biến mất.
3. Phía bộ thử: mốc "hệ điều hành báo con thoát" của tiến trình cha chậm do runner chạy song song (đã có `hide_pipe_delay_ms`).

## Đã chốt (11/12, TL, chủ dự án giao chọn hướng)

- **Giữ ca `b33_native_close_latency` ở CI thường, không đánh dấu `#[ignore]`.** Ca đang phát hiện một lỗi thật; tắt nó che lỗi, trái quyết định 11/12 "không nới để che". Nhiễu tạm thời xử lý bằng quy tắc "ca nhiễu đã biết" ở [duyet-pr.md](../quy-trinh/duyet-pr.md) mục 1, hết hiệu lực khi phiếu này gộp.
- **Bằng chứng trước, sửa sau.** Phiên đầu chỉ nộp kế hoạch (phien-code.md §2). Rồi thêm mốc `cfg(test)` trước và sau `window.destroy()` và ngay trước `process::exit` (cạnh `CloseCheckpoint::RecorderReturned`), chạy 30 mẫu mỗi ca trên Windows và dán bảng khoảng thời gian từng bước vào Bàn giao.
- **Sửa theo bước chậm nhất tìm được**, chỉ ở đường thoát (`exit_after_incident` và nơi nó gọi). Cách sửa nào làm đổi hành vi nhìn thấy được (ví dụ thoát khi cửa sổ chưa hủy xong) thì **dừng và hỏi chủ dự án** trước khi làm.
- Không đổi hợp đồng, không đổi tham số `[chan_doan]`, `[cua_so]`; không đổi hạn 500 ms.

## Bất biến

Chốt 11/12 (TL). Mốc đo từ lúc cửa sổ bị ẩn (t = 0), đơn vị ms; "bộ ghi trả về" là lúc `finish_incident` trả về.

1. **Thoát trong cận.** Mọi lần đóng dự phòng, ở nhánh đúng hạn lẫn hết hạn, thoát trước 900 ms kể từ lúc ẩn (MHT-04). Ví dụ: bộ ghi trả về ở 505 ms → thoát trước 900 ms, nghĩa là bước sau bộ ghi dùng dưới 395 ms.
2. **Bước sau bộ ghi dùng phần còn lại của cận.** Từ lúc bộ ghi trả về (mốc b) tới lúc thoát không quá 900 − b. Ví dụ: b = 501, thoát ở 1.385 → bước sau bộ ghi dùng 884 ms, vượt phần còn lại 399 ms → vi phạm.
3. **Không đánh đổi kết cục lấy tốc độ.** Thoát nhanh hơn không được làm mất kết cục `forced_close` đã ghi trước hạn, hoặc dòng ghi bù `unknown` của lần mở sau (P-C10). Ví dụ: bộ ghi trả về ở 499 ms → lần mở sau đọc `forced_close`.
4. **Không đợi vô hạn vòng sự kiện.** Đường thoát không chặn vào việc của luồng chính hay của WebView2 quá hạn ở bất biến 2. Ví dụ: luồng chính bận 1.000 ms → tiến trình vẫn thoát trước 900 ms kể từ lúc ẩn.
5. **Mỗi bước sau bộ ghi có mốc đo** trong bản dựng thử, để mẫu đỏ nói được bước nào chậm. Ví dụ: mẫu đỏ in ba khoảng: bộ ghi → `destroy` trả về → `exit`.

## Bảng ca

| # | Ca | Mốc trước thoát | Kết quả bắt buộc |
|---|---|---|---|
| 1 | `close`, hết hạn | bộ ghi trả về 506, luồng chính rảnh | thoát trước 900; `unknown` ghi bù lần mở sau |
| 2 | `close`, hết hạn | bộ ghi trả về 506, luồng chính bận 1.000 | thoát trước 900 (bất biến 4); nếu không, ca đỏ in khoảng `destroy` |
| 3 | `late-receipt` | bộ ghi trả về 501 | thoát trước 900; kết cục theo bảng ca P-B33 |
| 4 | `release-slot`, đúng hạn | bộ ghi trả về 499 | thoát trước 900; `forced_close` |
| 5 | `release-slot`, đúng hạn | bộ ghi trả về 480 | thoát sớm hơn ca 4; không phải đợi tới hạn |
| 6 | Mẫu ngoài cận | thoát ở 905 | ca đỏ in ba khoảng của bất biến 5; không loại mẫu |
| 7 | Bản dựng không `cfg(test)` | — | không chứa mốc đo (kiểm bằng biên dịch) |
| 8 | 30 mẫu mỗi ca trên Windows | — | 0 mẫu ngoài cận; bảng p95 từng khoảng trong Bàn giao |

## Phạm vi sửa

`src-tauri/src/window_recovery.rs`, `src-tauri/src/state.rs` (chỉ đường thoát), `src-tauri/src/tests/incident.rs` (mốc đo, ca mới, ca 6 của Bảng ca).

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: đóng dự phòng khi WebView2 sập hoặc giao diện không báo nhận (P-B16), mọi ca của P-B33; runner Windows chạy song song 80 ca.
- **Ngoài miền:** đóng cửa sổ khi chương trình khác đang giữ máy quá tải (đĩa, CPU kín) làm cả hệ điều hành đứng hơn 1 giây; ca đo ghi mốc tải nhưng không đòi đạt.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [ ] Mốc `cfg(test)` ở đường thoát
- [ ] Bảng 30 mẫu Windows trước khi sửa
- [ ] Sửa bước chậm nhất; ca 1–8 xanh
- [ ] Bảng 30 mẫu Windows sau khi sửa
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Mỗi ô Bảng ca có một bộ thử; ca 2 và 6 đỏ trên mã cũ
- [ ] 30 lượt liền của job Lõi Rust (windows-latest) không có ca `b33_native_close_latency` đỏ
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
- **Người kiểm:** trên Windows thật, tắt `msedgewebview2` rồi bấm Đóng 10 lần; cửa sổ biến mất trước 1 giây mỗi lần (không chặn gộp) (chờ người kiểm)

## Không làm

Không nới hạn 500 ms hay cận 900 ms; không đánh dấu `#[ignore]` ca nào; không sửa bộ ghi hay `finish_before` của lõi (nếu bước chậm nằm ở đó thì dừng và hỏi); không đổi thiết kế P-B16.

## Bàn giao

- Đã đọc 12/12 mục bước, 5/5 mục phiếu và 1/1 mục Rust. Đọc thêm các mục nghiệp vụ của P-B35 để lập kế hoạch, khung Bàn giao trong `phieu-viec.md` để ghi trạng thái, quyết định mở phiếu ở #157 và các đoạn bộ thử/đường đóng để xác định điểm ngắt.
- Đã xong nhận phiếu (commit `5aa3467`) và đăng [kế hoạch trên PR nháp #159](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7640877436).
- Kiểm điều kiện bắt đầu đã đạt trên `main` tại `46dc289`. `git diff --check` đạt, `python3 tools/quick_check.py` đạt 2/2. Ca đỏ, bảng đo Windows trước/sau, bộ kiểm đầy đủ và ca Người kiểm còn chờ.
- Còn mở xác nhận kế hoạch trên PR trước khi viết mã. Bước tiếp theo là bổ sung mốc đo và thu mẫu trước khi sửa đường thoát.
- Tiêu hao hạn mức 5 giờ và đỉnh ngữ cảnh không có số đo trong phiên này. Số phiên 1.

**Câu hỏi cho chủ dự án.** Nếu bằng chứng cho thấy phải đổi thứ tự hủy cửa sổ và thoát, phiên viết mã sẽ xin quyết định trước khi áp dụng thay đổi có thể nhìn thấy.
