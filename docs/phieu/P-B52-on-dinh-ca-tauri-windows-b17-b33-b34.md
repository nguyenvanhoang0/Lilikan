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

`src-tauri/src/tests/` (reopen, incident) và tiện ích thử. `.github/workflows/kiem.yml` nối bước làm ấm vào job Rust Windows và thêm job lặp có điều kiện. Giữ `cargo test --no-fail-fast` khi tích hợp `main`. Phần mã sửa thuộc bộ thử.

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
- [ ] Sau khi tích hợp `main`, chạy một chuỗi 30 job Rust Windows và đạt ít nhất 29/30. Mọi lượt đỏ phải có nhật ký giai đoạn và thuộc phần chuyển sang [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md). Thấp hơn 29/30 hoặc đỏ ở chặng khác thì ghi kết quả và báo TL. [Quyết định TL ngày 23/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7975608241)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hạn sản phẩm; điều tra ngoài nhóm ca trên.

## Bàn giao

- **Đã đọc 5/5 mục Tiếp tục**, 12/12 mục Bắt đầu, 3/3 mục phiếu và 1/1 mục `ma-rust`. Đọc thêm job Tauri trong `kiem.yml` để đưa bước tắt cập nhật Windows và làm ấm vào lượt đo.
- **Đã xong.** Đồng bộ `main` tại `660630d1` sau #974. Bổ sung stack A ở mốc 15 giây bằng debugger có sẵn, cùng mốc gọi/trả lời mở kho và `a-prepare-entered` của A ban đầu. Job đo đối chứng chạy mặc định–tuần tự rồi tuần tự–mặc định trên cùng runner và cùng binary. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8137310162)
- **Kiểm.** Lượt đo toàn bộ trước đây đạt 379 ca, chưa tái hiện đỏ. Vệt đối chứng #954, #938, #484 và kết quả đo sau #974 ghi ở bình luận PR #380. Chuỗi cũ trước #974 đạt 21/30. [Lượt đo trước](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-8081421326)
- **Còn mở.** Giữ PR nháp và tạm dừng chuỗi 30. Nghiệm thu cần ít nhất 29/30 và mọi lượt đỏ thuộc P-B89. Mẫu thiếu bằng chứng vào chờ vẫn chưa phân loại. Chậm khi thả kết nối bản làm việc thuộc P-A77.
- **Tiêu hao.** 12 phiên. Chưa có số đo hạn mức 5 giờ trước và sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án.** Xem stack và đối chứng hai cách chạy trên PR #380 trước khi xét chuỗi 30. Cửa sổ thay sau lúc cài thuộc P-B89.
