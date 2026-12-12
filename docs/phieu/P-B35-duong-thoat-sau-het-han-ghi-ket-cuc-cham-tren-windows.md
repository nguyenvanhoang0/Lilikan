# P-B35 · Đường thoát sau hạn ghi kết cục chậm trên Windows

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** [P-B33](P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md) (xong 11/12) · **Mở khóa** — (gỡ ca `b33_native_close_latency` đỏ thật trên CI Windows)

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B35`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/window_recovery.rs` | dòng 429–479 | 429–479 | 143 |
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

**Giả thuyết cần kiểm, theo thứ tự** (`exit_after_incident`, `window_recovery.rs:429–479`; sau khi `finish_incident` trả về, luồng nền làm hai việc cuối):
1. `window.destroy()` gọi từ luồng nền. Lệnh này có thể chờ vòng sự kiện của luồng chính xử lý xong, trong khi WebView2 đang tháo. Chú thích ở dòng 447 nói "không chờ vòng sự kiện", nhưng lệnh gọi lại chờ.
2. `std::process::exit(0)` chạy bước dọn của hệ điều hành và WebView2 trước khi tiến trình biến mất.
3. Phía bộ thử: mốc "hệ điều hành báo con thoát" của tiến trình cha chậm do runner chạy song song (đã có `hide_pipe_delay_ms`).

## Đã chốt (11/12, TL, chủ dự án giao chọn hướng)

- **Giữ ca `b33_native_close_latency` ở CI thường, không đánh dấu `#[ignore]`.** Ca đang phát hiện một lỗi thật; tắt nó che lỗi, trái quyết định 11/12 "không nới để che". Nhiễu tạm thời xử lý bằng quy tắc "ca nhiễu đã biết" ở [duyet-pr.md](../quy-trinh/duyet-pr.md) mục 1, hết hiệu lực khi phiếu này gộp.
- **Bằng chứng trước, sửa sau.** Phiên đầu chỉ nộp kế hoạch (phien-code.md §2). Rồi thêm mốc `cfg(test)` trước và sau `window.destroy()` và ngay trước `process::exit` (cạnh `CloseCheckpoint::RecorderReturned`), chạy 30 mẫu mỗi ca trên Windows và dán bảng khoảng thời gian từng bước vào Bàn giao.
- **Sửa theo bước chậm nhất tìm được**, chỉ ở đường thoát (`exit_after_incident` và nơi nó gọi). Cách sửa nào làm đổi hành vi nhìn thấy được (ví dụ thoát khi cửa sổ chưa hủy xong) thì **dừng và hỏi chủ dự án** trước khi làm.
- Không đổi hợp đồng, không đổi tham số `[chan_doan]`, `[cua_so]`; không đổi hạn 500 ms.
- [Quyết định TL 12/12](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7647548112) cho phép khảo sát trong bản thử 30 mẫu ca 2 cho mỗi cách `process::exit`, `ExitProcess`, `TerminateProcess`, có giờ thoát của Windows và trạng thái luồng chính. Chỉ áp dụng khi xác định được bước dọn gây chậm, cách mới đạt cận trong 30 mẫu, kho mở lại ngay và WebView2 của ứng dụng đều kết thúc sau tối đa 5 giây. Phạm vi áp dụng nằm sau `finish_incident` trên Windows.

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
| 3 | `late-receipt` · hồi quy | bộ ghi trả về 501 | thoát trước 900; kết cục theo bảng ca P-B33; mẫu thiếu mốc giữ giao dịch ghi riêng, kiểm cận và loại khỏi p95 |
| 4 | `release-slot`, đúng hạn | bộ ghi trả về 499 | thoát trước 900; `forced_close` |
| 5 | `release-slot`, đúng hạn | bộ ghi trả về 480 | thoát sớm hơn ca 4; không phải đợi tới hạn |
| 6 | Mẫu ngoài cận | thoát ở 905 | ca đỏ in ba khoảng của bất biến 5; không loại mẫu |
| 7 | Bản dựng không `cfg(test)` | — | không chứa mốc đo (kiểm bằng biên dịch) |
| 8 | 30 mẫu mỗi ca trên Windows | — | 0 mẫu ngoài cận; bảng p95 từng khoảng trong Bàn giao |
| 9 | Mở lại kho trên Windows | Windows vừa báo tiến trình thoát | mở lại kho ngay, khóa cũ đã nhả |
| 10 | Dọn WebView2 trên Windows | chụp danh sách tiến trình con trước thoát | không còn tiến trình `msedgewebview2` đã chụp sau 5 giây |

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
- [x] Mốc `cfg(test)` ở đường thoát
- [x] Bảng 30 mẫu Windows trước khi sửa
- [x] Khảo sát ba cách kết thúc tiến trình theo quyết định TL
- [x] Khảo sát dừng riêng WebView2 con trên 30 mẫu ca 2 theo quyết định TL
- [ ] Sửa bước chậm nhất; các ca tự động trong Bảng ca đạt
- [ ] Bảng 30 mẫu Windows sau khi sửa
- [x] Ghi Bàn giao

## Nghiệm thu

- [ ] Mỗi ô Bảng ca có một bộ thử; ca 2 và 6 đỏ trên mã cũ
- [ ] 30 lượt liền của job Lõi Rust (windows-latest) không có ca `b33_native_close_latency` đỏ
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
- **Người kiểm:** trên Windows thật, tắt `msedgewebview2` rồi bấm Đóng 10 lần. Cửa sổ biến mất trước 1 giây mỗi lần. Kiểm Quản lý tác vụ sau 5 giây để xác nhận các tiến trình WebView2 thuộc lượt thử đã thoát. (không chặn gộp) (chờ người kiểm)

## Không làm

Không nới hạn 500 ms hay cận 900 ms; không đánh dấu `#[ignore]` ca nào; không sửa bộ ghi hay `finish_before` của lõi (nếu bước chậm nằm ở đó thì dừng và hỏi); không đổi thiết kế P-B16.

## Bàn giao

- Đã đọc 5/5 mục Tiếp tục và 5/5 mục phiếu. Nam349256 nhận tiếp phiên 6 theo [quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7653809628).
- Đã xong [đường cơ sở](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48912933102), [ca 2 đỏ](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48914136548), [ba cách thoát](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48949612044) và thử dừng WebView2 con. Đã gỡ khảo sát và `winsafe`. Chưa sửa sản phẩm. Ca 3 hồi quy xanh, 29/30 giữ giao dịch, chưa có p95 hợp lệ.

|Ca 2 ban đầu, n=30|Gọi → ExitTime p95 (ms)|ExitTime → cha p95 (ms)|Ẩn → cha tối đa (ms)|Mẫu còn WebView2 sau 5 s|
|---|---:|---:|---:|---:|
|`process::exit`|58,576|21,5|4.787|1|
|`ExitProcess`|15,7|21,7|1.455|0|
|`TerminateProcess`|50,7|21,7|3.031|1|

- Kiểm trên `windows-latest`. [Không Wry](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48981605108) đạt 30/30. [park_timeout](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48982776341) chậm 678,8 ms sau ExitTime. Phiên 5 giữ luồng như gốc, dùng `process::exit`. Bảng tính trên mẫu đủ mốc, p95 hạng ⌈0,95n⌉.

|Lượt|n|Gọi → ExitTime p95 / tối đa (ms)|Ẩn → cha p95 / tối đa (ms)|Mẫu ≥ 900 ms|WebView2 còn sau 5 s|
|---|---:|---:|---:|---:|---:|
|[1 · gốc](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48984292508/job/150664086059)|29/30|48,552 / 53,332|570 / 604|0|0|
|[2 · gốc](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48985023880/job/150666384957)|29/30|40,009 / 177,316|693 / 728|0|0|
|[3 · dừng con](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48985717052/job/150668605568)|30/30|26,420 / 71,472|597 / 613|0|0|

- Lượt 1–2 đỏ vì hết 15 s chờ, lần lượt mẫu 10 chưa rõ bước và mẫu 13 chờ READY. Chưa tái hiện đuôi trước ExitTime trên 58 mẫu đủ mốc. Lượt 3 mở kho ngay 30/30, nhận 180/180 yêu cầu dừng. Tính cả tìm và dừng, p95 tới ExitTime là 61,520 ms. So với 30 mẫu gốc tại `b3f81db`, p95 ẩn → cha tăng 565 → 597 ms dù tối đa giảm. Linux đạt kiểm nhanh và bộ đầy đủ.
- Còn mở nguyên nhân, sửa, bảng sau sửa, 30 job và 30 lượt Người kiểm. Sau mốc bộ ghi, TL chấp nhận mất nhật ký chưa ghi. Cần bảo toàn SQLite, IPC ghi kho và `forced_close` đã ghi. Chẩn đoán quá hạn theo P-C10.
- Tiêu hao 5 giờ trước → sau và đỉnh ngữ cảnh chưa có số đo. Số phiên 5.

**Câu hỏi cho chủ dự án.** Dừng do p95 tăng. Có cho phép đo đối chứng ghép cặp trên cùng runner để tách chi phí tìm, dừng WebView2 khỏi biến động giữa các máy trước khi xét sửa?
