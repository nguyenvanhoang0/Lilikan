# P-B52 · Các ca Tauri b17, b33, b34 không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (windows-latest) của mọi PR; quy tắc tạm ở `duyet-pr.md` §1 (18/12).
- **Bản sửa của** [P-B37](P-B37-on-dinh-ca-hai-tien-trinh-reopen-tren-windows.md), [P-B35](P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md); issue #232.

- **Làn** B · **Bước** Đợt 2 (ổn định CI) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** gỡ quy tắc tạm ở `duyet-pr.md` §1

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B52`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B37-on-dinh-ca-hai-tien-trinh-reopen-tren-windows.md` | Bất biến | 41–54 | 809 |
| 2 | `docs/phieu/P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md` | Bàn giao | 118–138 | 581 |
| 3 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–14 | 195 |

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

## Hợp đồng

Không đổi.

## Miền hỗ trợ

MHT-04, MHT-05; tải runner GitHub Windows ngoài miền sản phẩm nhưng trong miền của bộ thử.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [ ] Nhật ký giai đoạn và phân loại
- [ ] Sửa theo bằng chứng
- [ ] 30 lượt Windows, Bàn giao

## Nghiệm thu

- [ ] Sáu ca của Bảng ca đạt.
- [ ] 30 lượt liền job Lõi Rust Windows trên nhánh của phiếu không đỏ ở nhóm b17, b33, b34, b35.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hạn sản phẩm; điều tra ngoài nhóm ca trên.

## Bàn giao

- **Đã đọc 12/12 mục bước + 3/3 mục phiếu** và 1/1 mục `ma-rust`. Đọc thêm các mục Mục tiêu–Không làm của P-B52, khung Bàn giao và mục Phiếu Cơ chế của `phieu-viec.md`, `docs/AGENTS.md` về cập nhật tài liệu, mẫu PR và dòng `src-tauri` trong `SO_HUU.toml` để xác định phạm vi và cách nộp. Đọc issue #232, bình luận TL trên #219 và mô tả #375 để đối chiếu quyết định và bằng chứng Windows.
- **Đã xong.** Nhận phiếu tại `e6126c9`; đã đăng [kế hoạch sáu ca](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7829871445).
- **Kiểm.** Cổng `bat-dau` đạt trên `main` tại `4f2a94a`. Bộ kiểm phiếu báo 138 đạt, 0 lỗi và ba cảnh báo cột Dòng/Chữ đã có trên `main`. Đã đối chiếu các quyết định trên phiếu và đường chờ hiện tại trong `reopen.rs`, `reopen/{fixture,job,process,replacement,wait,wait_tests,process_test}.rs` và `incident.rs` để đặt điểm tiêm lỗi. Đã xem trigger và bước Rust trong `kiem.yml` để dự kiến cách lặp Windows.
- **Còn mở.** Khi có «Xác nhận kế hoạch», chạy đỏ trên mã cũ ở các điểm ngắt đã nêu, sửa tại đường chờ hoặc đo nếu bằng chứng quy lỗi về bộ thử, rồi đo lại và chạy bộ kiểm đầy đủ. Ca đỏ và hành vi trong bốn bất biến mới ở mức kế hoạch.
- **Tiêu hao.** 1 phiên. Chưa có số đo hạn mức 5 giờ trước và sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án.** Cần bằng chứng đối chiếu nào để xác nhận đoạn chậm thuộc runner trước khi xét đổi hạn bộ thử? Trong lúc đo dùng hạn 15.000 ms.
