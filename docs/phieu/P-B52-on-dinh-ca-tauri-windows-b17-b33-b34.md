# P-B52 · Các ca Tauri b17, b33, b34 không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (windows-latest) của mọi PR; quy tắc tạm ở `duyet-pr.md` §1 (18/12).
- **Bản sửa của** [P-B37](P-B37-on-dinh-ca-hai-tien-trinh-reopen-tren-windows.md), [P-B35](P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md); issue #232.

- **Làn** B · **Bước** Đợt 2 (ổn định CI) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** gỡ quy tắc tạm ở `duyet-pr.md` §1

## Mục lục đọc

**3 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B52`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B37-on-dinh-ca-hai-tien-trinh-reopen-tren-windows.md` | Bất biến | 41–54 | 809 |
| 2 | `docs/phieu/P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md` | Bàn giao | 118–138 | 581 |
| 3 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–16 | 471 |

## Mục tiêu

Ba ngày 16–18/12, job Lõi Rust Windows đỏ trên main và trên ít nhất năm PR (#279, #323, #353, #354, #373) ở cùng nhóm ca: `b17_an_external_vault_holder_still_produces_vault_locked` (sẵn sàng đến khoảng 18,5 giây, hạn bộ thử 15 giây), `b33_native_close_latency` («native close test timed out» ở mẫu `close-busy`), `b34_5d`, `b34_5f` (A chưa `prepared` sau 15 giây), có lúc thêm `b35_release_slot…`. Đưa bước làm ấm, nhật ký giai đoạn và hạn chờ của bộ thử vào `main`. Phần còn lại do [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md) tiếp nhận.

## Bất biến

1. Không nới hạn sản phẩm (3.000 ms của P-B16, P-B17; 500 ms, 900 ms của P-B33, P-B35). Không `#[ignore]`, không bỏ ca khỏi CI.
2. Bằng chứng trước, sửa sau: mỗi ca đỏ phải có nhật ký giai đoạn (sinh tiến trình, vào Job, WebView mở trang, `prepared`, đóng) đủ để phân biệt chậm khởi động của runner, tiến trình con thoát sớm và lỗi của Lilikan.
3. Lỗi trong mã Lilikan thì dừng, báo TL, không vá bộ thử.
4. Chỉ được đổi hạn chờ của bộ thử (15 giây) khi bằng chứng cho thấy đuôi khởi động của runner, và phải ghi phân bố đo được (p50, p95, lớn nhất, số mẫu).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Nhóm b17 chạy lặp 30 lượt trên Windows, gồm tiến trình giữ kho có giữ marker và lượt đối chứng | 0 đỏ, hoặc mọi lượt đỏ có nhật ký giai đoạn và được phân loại. Tách mở kho khỏi vào điểm giữ hoặc công bố `foreign-locked`. |
| 2 | b33 `close-busy` 30 mẫu | như ca 1 |
| 3 | b34_5d, b34_5f 30 lượt | như ca 1 |
| 4 | b35 30 lượt | như ca 1 |
| 5 | Tiến trình con thoát sớm (tiêm lỗi) | ca báo «thoát sớm», không «hết giờ» |
| 6 | Khởi động chậm giả lập vượt hạn | ca báo «chậm khởi động» kèm số đo |
| 7 | b37, gồm `b37_page_error_stops_startup_with_the_live_process_snapshot`, trong 30 job Windows | Ghi giai đoạn, lỗi trang gốc và ảnh chụp tiến trình. Phân biệt lỗi `a-error` khi A còn sống ở `spawned` với hết hạn khởi động. Báo TL nếu phải tách phiếu. |

## Phạm vi sửa

`src-tauri/src/tests/` (reopen, incident) và tiện ích thử. `.github/workflows/kiem.yml` nối bước làm ấm vào job Rust Windows và thêm job lặp có điều kiện. Giữ `cargo test --no-fail-fast` khi tích hợp `main`. Phần mã sửa thuộc bộ thử, trừ hai điểm móc `BatchReceived`, `BeforeBegin` của `RecorderCheckpoint` ở `n6_framework/diagnostics/`: bộ thử không tự thấy được lúc luồng ghi lấy hàng và gọi `BEGIN IMMEDIATE`. [Quyết định TL ngày 28/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8163543149)

Ca `b52_release_slot…` dựng lại tối đa ba lần, chỉ khi thiếu mốc `b52_writer_hold_entered` và đường hết hạn của con đã qua mọi phép kiểm.

Hạn chờ fixture `prepared` và `READY` của B17, B33, B35 trên Windows là 25.000 ms, gồm tín hiệu trang đã mở kho hoặc nhận `vault.locked` của B17. Hạn `job-ready`, B34 và các hạn sản phẩm áp dụng như trước. Ghi thêm các mốc từ dựng WebView tới `prepared`. [Quyết định TL ngày 19/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7858906271)

Đo riêng B34 lúc khởi động và lúc thay trang, B17 lúc mở kho ở tiến trình trợ giúp và sau xác nhận đóng, và ca tiêm `release-slot` sau `READY`. So sánh hai lượt cùng fixture có giữ và được phép công bố `foreign-locked`. B33 sau `before_exit` thuộc nhóm đuôi thoát, đo theo trần 5.000 ms đang có. B37 tiếp tục chạy trong nhóm đo, sửa lỗi công bố marker thuộc phiếu riêng [#518](https://github.com/nguyenvanhoang0/Lilikan/issues/518). [Chốt phạm vi đo](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7899230085)

[P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md) tiếp nhận lỗi tải trang sau khi cài cửa sổ thay B34, đuôi thoát B33 và lỗi công bố marker B37 ở [#518](https://github.com/nguyenvanhoang0/Lilikan/issues/518). Các ca này vẫn chạy trong chuỗi P-B52. [Quyết định TL ngày 23/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7975608241)

## Hợp đồng

Không đổi.

## Miền hỗ trợ

MHT-04, MHT-05; tải runner GitHub Windows ngoài miền sản phẩm nhưng trong miền của bộ thử.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Nhật ký giai đoạn và phân loại
- [x] Sửa theo bằng chứng
- [ ] 30 lượt Windows, Bàn giao

## Nghiệm thu

- [ ] Bảy ca của Bảng ca đạt.
- [ ] Mười job đo hẹp, mỗi job lặp nhóm `b17` và ca `b52_release_slot…` trên một bản dựng tới khoảng 20 phút, có debugger: không có đỏ nào ngoài phần đã chuyển sang [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md). [Quyết định TL ngày 28/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8163543149) thay dòng 29/30 của chuỗi 30 job.
- [ ] CI đầy đủ của commit cuối xanh, hoặc chỉ đỏ ca B17 dạng «đứng» đã có ngăn xếp.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt.

Ngăn xếp chỉ vào mã Lilikan thì dừng, báo TL để tách phiếu sửa sản phẩm. Ngăn xếp chỉ vào WebView2 thì chuyển sang P-B89. Hai lần đo vẫn không có ngăn xếp nào thì ghi số và báo TL.

## Không làm

Đổi hạn sản phẩm; điều tra ngoài nhóm ca trên.

## Bàn giao

- **Đã đọc 5/5 mục Tiếp tục**, 3/3 mục phiếu và 1/1 mục `ma-rust`. Mở thêm vòng nhận và `write_batch` ở `n6_framework/diagnostics/storage.rs` để đặt hai điểm móc.
- **Đã xong**, theo [Quyết định TL 28/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8163543149):
  - Bộ ghi có mốc riêng cho từng đoạn: thức dậy, lấy mẫu đang xếp hàng, `BEGIN IMMEDIATE` của mẫu, ghi xong mẫu, lấy kết cục, `BEGIN IMMEDIATE` của kết cục, vào chỗ giữ. Khoảng từ «lấy» tới «BEGIN» là lúc dọn WAL.
  - Ca `b52_release_slot…` dựng lại tối đa ba lần, chỉ khi thiếu mốc vào chỗ giữ và con vẫn thoát đúng theo đường hết hạn. Mỗi lần dựng lại in đủ mốc (`B52_RELEASE_SLOT_REBUILD`).
  - Job Tauri thường của nhánh này trỏ tới debugger như job lặp.
  - Chuỗi đo hẹp 10 job: `narrow_probe.ps1`, bật bằng thẻ `[đo hẹp Windows]` ở tiêu đề PR nháp. Hai bước đo hẹp cũ đã bỏ.
- **Kiểm.** Bộ kiểm ở `AGENTS.md` đạt trên Linux. Ba ca `p_c13_…` của lõi đỏ khi chạy bằng root và đạt bằng người dùng thường. Ca mới đỏ đúng chỗ khi bỏ điểm móc, bỏ dựng lại, hoặc dựng lại vô điều kiện.
- **Bổ sung sau CI.** Ca `b16` quá hạn `READY` nêu đoạn cuối đã qua và lấy ngăn xếp. Mẫu `saturated` báo qua pipe, vì tệp dấu có lúc còn rỗng khi con thoát. Ngăn xếp của A chỉ lấy khi ca đã quá hạn, vì CDB đóng băng A; ngân sách 30 giây.
- **Còn mở.** Chuỗi đo hẹp **không đạt**: 10/202 vòng đỏ, đều ở ca `b52_release_slot…` do ghi đĩa chậm; `b17` 0 đỏ ([số chốt](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8167991950)). Phiếu chờ TL trả lời câu dưới rồi mới sửa ca này.
- **Tiêu hao.** 14 phiên. Chưa có số đo hạn mức 5 giờ trước và sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho TL** ([chi tiết](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8167907665)). Bộ ghi vào chỗ giữ nhưng commit không kịp hạn 500 ms: cho dựng lại như khi thiếu mốc, hay bỏ lô mẫu xếp trước? Sau đó có cần chuỗi đo hẹp thứ hai không?

**Câu hỏi cho chủ dự án.** Không có câu mới.
