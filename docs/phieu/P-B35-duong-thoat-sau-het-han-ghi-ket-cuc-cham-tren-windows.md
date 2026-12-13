# P-B35 · Đường thoát sau hạn ghi kết cục chậm trên Windows

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** dang_lam · **Nhận** Nam349256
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

**Chờ TL chốt sau ba vòng kiểm lại.** [Quyết định ngày 13/12](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7664224250) thay hướng khép ngay. Một trong 690 mẫu vượt cận, lần này ở đoạn Windows ghi `ExitTime` đến khi cha quan sát thoát. Chưa tái hiện được đoạn chậm trước `ExitTime` của [lượt trước](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48989501273/job/150680535481). Giữ PR nháp, chưa đổi cách xử lý mẫu vượt cận.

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

Bảng giữ các kỳ vọng ban đầu để đối chiếu. Quyết định khép ngày 13/12 bỏ ca 8 và ca 10 khỏi nghiệm thu sau sửa. Khi kiểm lại vẫn báo số mẫu vượt cận và số tiến trình WebView2 còn sau 5 giây.

| # | Ca | Mốc trước thoát | Kết quả bắt buộc |
|---|---|---|---|
| 1 | `close`, hết hạn | bộ ghi trả về 506, luồng chính rảnh | thoát trước 900; `unknown` ghi bù lần mở sau |
| 2 | `close`, hết hạn | bộ ghi trả về 506, luồng chính bận 1.000 | thoát trước 900 (bất biến 4); nếu không, ca đỏ in khoảng `destroy` |
| 3 | `late-receipt` · hồi quy | bộ ghi trả về 501 | thoát trước 900; kết cục theo bảng ca P-B33; mẫu thiếu mốc giữ giao dịch ghi riêng, kiểm cận và loại khỏi p95 |
| 4 | `release-slot`, đúng hạn | bộ ghi trả về 499 | thoát trước 900; `forced_close` |
| 5 | `release-slot`, đúng hạn | bộ ghi trả về 480 | thoát sớm hơn ca 4; không phải đợi tới hạn |
| 6 | Mẫu ngoài cận | thoát ở 905 | ca đỏ in ba khoảng của bất biến 5; không loại mẫu |
| 7 | Bản dựng không `cfg(test)` | — | không chứa mốc đo (kiểm bằng biên dịch) |
| 8 | 30 mẫu mỗi ca trên Windows (đã bỏ theo quyết định khép 13/12) | — | 0 mẫu ngoài cận; bảng p95 từng khoảng trong Bàn giao |
| 9 | Mở lại kho trên Windows | Windows vừa báo tiến trình thoát | mở lại kho ngay, khóa cũ đã nhả |
| 10 | Dọn WebView2 trên Windows (đã bỏ theo quyết định khép 13/12) | chụp danh sách tiến trình con trước thoát | không còn tiến trình `msedgewebview2` đã chụp sau 5 giây |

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
- [x] Đối chiếu P-B16 → P-B33 → P-B35 và lịch sử CI trên `main`
- [x] Gộp `main` tại `bb30ac6`, kiểm ba vòng Windows, gỡ mã khảo sát và cập nhật Bàn giao
- [ ] TL chốt hướng sau ba vòng kiểm lại

## Nghiệm thu

- [x] Ca 2 có mẫu vượt cận. Ca 3 là hồi quy. Ca 6 kiểm thông báo đủ các chặng khi vượt cận.
- [x] Đối chiếu 270 mẫu thô và ghi rõ giới hạn của mẫu vượt cận trong Bàn giao.
- [x] Chạy bộ kiểm đầy đủ theo `AGENTS.md`. Xem kết quả CI trên [PR #159](https://github.com/nguyenvanhoang0/Lilikan/pull/159/checks).
- [ ] Người duyệt kiểm ở mức L3 rằng hành vi sản phẩm không đổi.

Giữ PR nháp trong lúc chờ TL. Chưa có bản sửa sản phẩm.

## Không làm

Giữ hạn 500 ms và cận < 900 ms. Đề xuất đo lại đúng mẫu vượt cận vẫn dùng cận này và đang chờ TL chốt. Không đánh dấu `#[ignore]` ca nào, không sửa bộ ghi, `finish_before` hay thiết kế P-B16.

## Bàn giao

- **Đã đọc 5/5** mục Tiếp tục, 5/5 mục phiếu và vòng đời P-B16 → P-B33 → P-B35.
- **Đã xong** ba vòng theo [quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/159#issuecomment-7664224250). Đã gỡ `winsafe` và mã khảo sát. Giữ nguyên đường thoát, bộ ghi, hạn 500 ms và ca 6.
- **Kiểm** nhanh 6/6, đủ 11/11 lệnh trên Linux và `cargo check` ngoài bản thử. Trên `windows-latest`, 30 mẫu mỗi ca. Tính p95 và tối đa trên cận trên ẩn → cha của mọi mẫu thô. Cận dưới xác định vi phạm.

| Vòng | n | p95 (ms) | Tối đa (ms) | ≥ 900 ms | Chặng chậm | WebView2 còn sau 5 s |
|---|---:|---:|---:|---:|---|---:|
| [1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49055869962/job/150895675804) · 7 ca main thêm mốc | 210 | 524 | 937 | 1 | `ExitTime` → cha 417 ms | 0 |
| [2](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49057364429/job/150900598068) · bỏ mốc chi tiết | 210 | 526 | 749 | 0 | Không vượt | 0 |
| [3](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49059013278/job/150905914681) · mốc vòng 1, đủ 9 ca | 270 | 531 | 640 | 0 | Không vượt | 0 |

- **Còn mở.** Vòng 1, `saturated` mẫu 4, 929–937 ms. Bộ ghi trả ở 511,586 ms, gọi thoát ở 511,714 ms, tới `ExitTime` mất 1,197 ms. Luồng độc lập thấy tín hiệu sau `ExitTime` 409,851 ms. Hai vòng đầu dùng cửa sổ giả. Vòng 3 có 30 mẫu WebView2 thật. Chưa tái hiện vi phạm trước `ExitTime` từng mất 1.016 ms ở `close-busy`. Chưa thấy mã Lilikan chậm hay mốc đo gây trễ đáng kể. Một mẫu vượt chưa đủ so tỷ lệ. [PR #159](https://github.com/nguyenvanhoang0/Lilikan/pull/159) vẫn nháp.
- **Tiêu hao.** 9 phiên kể cả phiên bàn giao. Không có số đo % hạn mức 5 giờ trước và sau hay đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án.** Với một mẫu chậm ở chặng khác, TL có chấp thuận đo lại đúng mẫu ≥ 900 ms tối đa hai lần, báo số mẫu đo lại và đỏ ngay từ 5 giây, hay cần phép đo khác trước khi đổi ca 6?
