# P-B52 · Các ca Tauri b17, b33, b34 không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (windows-latest) của mọi PR; quy tắc tạm ở `duyet-pr.md` §1 (18/12).
- **Bản sửa của** [P-B37](P-B37-on-dinh-ca-hai-tien-trinh-reopen-tren-windows.md), [P-B35](P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md); issue #232.

- **Làn** B · **Bước** Đợt 2 (ổn định CI) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** gỡ quy tắc tạm ở `duyet-pr.md` §1

## Mục lục đọc

**3 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B52`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B37-on-dinh-ca-hai-tien-trinh-reopen-tren-windows.md` | Bất biến | 41–54 | 809 |
| 2 | `docs/phieu/P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md` | Bàn giao | 118–138 | 581 |
| 3 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–15 | 353 |

## Mục tiêu

Ba ngày 16–18/12, job Lõi Rust Windows đỏ trên main và trên ít nhất năm PR (#279, #323, #353, #354, #373) ở cùng nhóm ca: `b17_an_external_vault_holder_still_produces_vault_locked` (sẵn sàng đến khoảng 18,5 giây, hạn bộ thử 15 giây), `b33_native_close_latency` («native close test timed out» ở mẫu `close-busy`), `b34_5d`, `b34_5f` (A chưa `prepared` sau 15 giây), có lúc thêm `b35_release_slot…`. Sau phiếu: 30 lượt liền job Windows trên main không đỏ ở nhóm này.

## Bất biến

1. Không nới hạn sản phẩm (3.000 ms của P-B16, P-B17; 500 ms, 900 ms của P-B33, P-B35). Không `#[ignore]`, không bỏ ca khỏi CI.
2. Bằng chứng trước, sửa sau: mỗi ca đỏ phải có nhật ký giai đoạn (sinh tiến trình, vào Job, WebView mở trang, `prepared`, đóng) đủ để phân biệt chậm khởi động của runner, tiến trình con thoát sớm và lỗi của Lilikan.
3. Lỗi trong mã Lilikan thì dừng, báo TL, không vá bộ thử.
4. Chỉ được đổi hạn chờ của bộ thử (15 giây) khi bằng chứng cho thấy đuôi khởi động của runner, và phải ghi phân bố đo được (p50, p95, lớn nhất, số mẫu).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Nhóm b17 chạy lặp 30 lượt trên Windows | 0 đỏ, hoặc mọi lượt đỏ có nhật ký giai đoạn và được phân loại |
| 2 | b33 `close-busy` 30 mẫu | như ca 1 |
| 3 | b34_5d, b34_5f 30 lượt | như ca 1 |
| 4 | b35 30 lượt | như ca 1 |
| 5 | Tiến trình con thoát sớm (tiêm lỗi) | ca báo «thoát sớm», không «hết giờ» |
| 6 | Khởi động chậm giả lập vượt hạn | ca báo «chậm khởi động» kèm số đo |

## Phạm vi sửa

`src-tauri/src/tests/` (reopen, incident) và tiện ích thử; `.github/workflows/kiem.yml` chỉ để thêm job lặp có điều kiện. Không sửa mã sản phẩm.

Hạn chờ fixture `prepared` và `READY` của B17, B33, B35 trên Windows là 25.000 ms, gồm tín hiệu trang đã mở kho hoặc nhận `vault.locked` của B17. Hạn `job-ready`, B34 và các hạn sản phẩm áp dụng như trước. Ghi thêm các mốc từ dựng WebView tới `prepared`. Khi tính chuỗi 30 lượt, ghi riêng ca P-C19 và B40 (P-B53). [Quyết định TL ngày 19/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7858906271)

## Hợp đồng

Không đổi.

## Miền hỗ trợ

MHT-04, MHT-05; tải runner GitHub Windows ngoài miền sản phẩm nhưng trong miền của bộ thử.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Nhật ký giai đoạn và phân loại
- [ ] Sửa theo bằng chứng
- [ ] 30 lượt Windows, Bàn giao

## Nghiệm thu

- [ ] Sáu ca của Bảng ca đạt.
- [ ] 30 lượt liền job Lõi Rust Windows trên nhánh của phiếu không đỏ ở nhóm b17, b33, b34, b35.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hạn sản phẩm; điều tra ngoài nhóm ca trên.

## Bàn giao

- **Đã đọc 5/5 mục Tiếp tục**, 12/12 mục Bắt đầu, 3/3 mục phiếu và 1/1 mục `ma-rust`. Đọc thêm các điểm chờ Job và B33 để dùng lại fixture, cùng bước Rust trong `kiem.yml` để nối bước làm ấm vào CI Windows. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7842448130)
- **Đã xong.** Bộ thử làm ấm một chủ Job PowerShell và một WebView theo ca `close-busy`, chung hạn 60 giây từ đầu bước. Job dọn cây tiến trình sau `READY`. Mọi ca đo và CI thường dùng hạn 15.000 ms. Nhật ký ghi các mốc làm ấm và báo lỗi bước riêng nếu chờ quá hạn. CI Windows thường và job lặp dùng chung tiện ích làm ấm.
- **Kiểm.** Ba ca đồng hồ đỏ ở vòng chờ cũ và xanh khi áp hạn chung, gồm Job sẵn sàng ở 20 giây, WebView ghi ngay trong hoặc đúng hạn chung và mã thoát 101 phát hiện sau 15 giây. Bảng số đo của các lượt chạy nằm ở bình luận PR. [Kết quả đối chứng trước khi làm ấm](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7836441567)
- **Còn mở.** Nghiệm thu chuỗi 30 job Windows có làm ấm và CI thường. Khi cần kích hoạt lượt đo mới, đặt `[đo Windows]` trong tiêu đề PR nháp trước lần đẩy.
- **Tiêu hao.** 4 phiên. Chưa có số đo hạn mức 5 giờ trước và sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án.** Nếu còn đỏ do khởi động sau khi làm ấm, TL xét phương án dự phòng theo quyết định 18/12 và số đo trên PR.
