# P-B35 · Đường thoát sau hạn ghi kết cục chậm trên Windows

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** [P-B33](P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md) (xong 11/12) · **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B35`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/window_recovery.rs` | dòng 429–479 | 429–479 | 143 |
| 2 | `src-tauri/src/state.rs` | dòng 162–175 | 162–175 | 56 |
| 3 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |
| 4 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 33–43 | 741 |
| 5 | `docs/phieu/P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md` | Bất biến | 45–57 | 432 |

## Mục tiêu

**Kết luận khép ngày 13/12.** Theo [quyết định TL và chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7663344425), xếp `b33_native_close_latency` vào nhóm ca nhiễu miền tải runner. Trong 270 mẫu thô, chỉ một mẫu vượt cận. Đoạn chậm nằm giữa mốc gọi thoát và lúc Windows ghi `ExitTime`. Giữ nguyên đường thoát sản phẩm, hạn 500 ms và cận quan sát < 900 ms. PR giữ các mốc và ca kiểm thử để phân biệt từng chặng khi gặp lại mẫu chậm.

**Mục tiêu ban đầu.** Xác định bước chậm sau khi bộ ghi trả về và chỉ sửa nếu có bằng chứng bước đó nằm trong mã Lilikan.

**Căn cứ** (CI Windows, sau khi P-B33 gộp 11/12; mọi mẫu đỏ đều có bộ ghi trả về ở khoảng hạn 500 ms, tức nhánh hết hạn):

| Lần | Ca, mẫu | Bộ ghi trả về | Thoát sau lúc ẩn | Phần sau mốc bộ ghi |
|---|---|---|---|---|
| PR #141, lượt 1 | `close`, mẫu 2 | 508 ms | 948 ms | khoảng 440 ms |
| PR #154, lượt 1 | `close`, mẫu 3 | 506 ms | 3.772 ms | khoảng 3.270 ms |
| PR #154, lượt 2 | `late-receipt`, mẫu 1 | 501 ms | 1.385 ms | khoảng 880 ms |
| trước đó, PR #141 | `close`, mẫu 18 | 500 ms | 1.056 ms | khoảng 556 ms |

Bốn trong năm lượt Windows ban đầu đỏ, mỗi lần chỉ một mẫu trong 18 mẫu thường.

**Các giả thuyết đã kiểm.** Đo riêng thời gian hủy cửa sổ, thời gian từ lúc gọi `std::process::exit(0)` tới `ExitTime` và thời gian từ `ExitTime` tới khi tiến trình cha quan sát được. Xem [Bàn giao](#bàn-giao) để đối chiếu mẫu vượt cận.

## Đã chốt

- Giữ `b33_native_close_latency` trong CI thường. Theo [quy tắc thường trực](../quy-trinh/duyet-pr.md) mục 1 ([PR #186](https://github.com/nguyenvanhoang0/Lilikan/pull/186)), chỉ chạy lại job Rust Windows tối đa 2 lần nếu PR không chạm `window_recovery.rs`, `state.rs`, `tests/incident.rs`, chỉ ca này đỏ và có dòng `outside supported runner timing`. PR #159 chạm cả ba tệp nên không áp dụng ngoại lệ này.
- Giữ `CloseCheckpoint` và các mốc từng chặng trong `cfg(test)`. Chỉ bản thử truyền thêm hàm quan sát vào `finish_incident`. Giữ nguyên hợp đồng, tham số và cách xử lý kết cục.
- [Khảo sát ngày 12/12](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7647548112) đã thử ba cách thoát và dừng riêng WebView2. Sản phẩm tiếp tục dùng `std::process::exit(0)` như trước. Đã gỡ `winsafe` và mã khảo sát.

## Bất biến

Chốt 11/12 (TL). Mốc đo từ lúc cửa sổ bị ẩn (t = 0), đơn vị ms; "bộ ghi trả về" là lúc `finish_incident` trả về.

1. **Thoát trong cận.** Mọi lần đóng dự phòng, ở nhánh đúng hạn lẫn hết hạn, thoát trước 900 ms kể từ lúc ẩn (MHT-04). Ví dụ: bộ ghi trả về ở 505 ms → thoát trước 900 ms, nghĩa là bước sau bộ ghi dùng dưới 395 ms.
2. **Bước sau bộ ghi dùng phần còn lại của cận.** Từ lúc bộ ghi trả về (mốc b) tới lúc thoát không quá 900 − b. Ví dụ: b = 501, thoát ở 1.385 → bước sau bộ ghi dùng 884 ms, vượt phần còn lại 399 ms → vi phạm.
3. **Không đánh đổi kết cục lấy tốc độ.** Thoát nhanh hơn không được làm mất kết cục `forced_close` đã ghi trước hạn, hoặc dòng ghi bù `unknown` của lần mở sau (P-C10). Ví dụ: bộ ghi trả về ở 499 ms → lần mở sau đọc `forced_close`.
4. **Không đợi vô hạn vòng sự kiện.** Đường thoát không chặn vào việc của luồng chính hay của WebView2 quá hạn ở bất biến 2. Ví dụ: luồng chính bận 1.000 ms → tiến trình vẫn thoát trước 900 ms kể từ lúc ẩn.
5. **Mỗi bước sau bộ ghi có mốc đo** trong bản dựng thử, để mẫu đỏ nói được bước nào chậm. Ví dụ: mẫu đỏ in ba khoảng: bộ ghi → `destroy` trả về → `exit`.

## Bảng ca

Bảng giữ các kỳ vọng ban đầu để đối chiếu. Cùng một mẫu không đạt tiêu chí của ca 8 và ca 10. Quyết định khép giữ nguyên cận và miễn các bước nghiệm thu sau sửa.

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
- [x] Đo trực tiếp 30 mẫu mỗi ca B33 trên Windows và xác định đoạn vượt cận
- [x] Giữ các mốc và ca kiểm thử, gỡ mã khảo sát và đối chiếu đường thoát với `main`
- [x] Ghi Bàn giao theo kết luận khép ngày 13/12

## Nghiệm thu

- [x] Ca 2 có mẫu vượt cận. Ca 3 là hồi quy. Ca 6 kiểm thông báo đủ các chặng khi vượt cận.
- [x] Đối chiếu 270 mẫu thô và ghi rõ giới hạn của mẫu vượt cận trong Bàn giao.
- [x] Chạy bộ kiểm đầy đủ theo `AGENTS.md`. Xem kết quả CI trên [PR #159](https://github.com/nguyenvanhoang0/Lilikan/pull/159/checks).
- [ ] Người duyệt kiểm ở mức L3 rằng hành vi sản phẩm không đổi.

Theo quyết định TL, không yêu cầu bảng sau sửa, 30 job Windows liên tiếp hay 30 lượt Người kiểm trên Windows vì không có bản sửa sản phẩm.

## Không làm

Không nới hạn 500 ms hay cận 900 ms; không đánh dấu `#[ignore]` ca nào; không sửa bộ ghi hay `finish_before` của lõi (nếu bước chậm nằm ở đó thì dừng và hỏi); không đổi thiết kế P-B16.

## Bàn giao

- Đã đọc 5/5 mục Tiếp tục và 5/5 mục phiếu. [TL và chủ dự án đã chốt khép P-B35 ngày 13/12](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7663344425) như ca nhiễu miền tải runner.
- Đã xong việc đo, gỡ khảo sát và gộp `main` vào nhánh. Giữ điểm quan sát `CloseCheckpoint`, mốc từng chặng và bộ thử `incident.rs`, gồm ca hồi quy 3 và ca 6 kiểm tra thông báo lỗi. Đường thoát sản phẩm không đổi.
- Kiểm trực tiếp [B33 trên windows-latest](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48989501273/job/150680535481) tại `bf792b3`, `LILIKAN_TEST_B33_SAMPLES=30`. Bảng dùng 270 mẫu thô, p95 hạng 29 trên cận trên từ lúc ẩn tới khi cha quan sát thoát. Cận dưới xác định vi phạm.

|Ca|n|p95 (ms)|Tối đa (ms)|Mẫu ≥ 900 ms|WebView2 còn sau 5 s|
|---|---:|---:|---:|---:|---:|
|close|30|143|186|0|0|
|close-timeout|30|522|527|0|0|
|close-busy|30|613|1.535|1|5|
|close-during-reload|30|110|187|0|0|
|quit-after-crash|30|143|286|0|0|
|await-receipt|30|401|437|0|0|
|saturated|30|534|544|0|0|
|release-slot|30|108|268|0|0|
|late-receipt|30|522|525|0|0|

- **Chỉ mẫu 8 của `close-busy` vượt cận**, mất 1.528–1.535 ms. Tính từ lúc ẩn, bộ ghi trả ở 501,441 ms, hủy cửa sổ mất 0,109 ms, đánh dấu gọi thoát ở 501,878 ms. Đến khi Windows ghi `ExitTime` mất **1.015,777 ms**, sau đó cha quan sát được trong 11,067 ms. Luồng quan sát độc lập gián đoạn tối đa 25,824 ms. Sau 5 giây còn 5/6 tiến trình WebView2.
- **Giới hạn bằng chứng.** Mẫu thiếu `commit_pending`, chưa loại trừ việc giữ giao dịch SQLite. Kiểm tra WebView2 báo lỗi trước khi cộng mẫu nên B33 chỉ tổng hợp 29 mẫu `close-busy`, p95 580 ms, tối đa 613 ms. Không thấy bước chậm trong mã Lilikan trước khi gọi thoát. Chưa phân biệt được nguyên nhân cụ thể giữa Windows và WebView2.
- Còn mở việc duyệt L3 trên PR #159. Không có yêu cầu nghiệm thu sau sửa.
- Tiêu hao 5 giờ trước → sau và đỉnh ngữ cảnh chưa có số đo. Số phiên 7.

**Câu hỏi cho chủ dự án.** Không còn.
