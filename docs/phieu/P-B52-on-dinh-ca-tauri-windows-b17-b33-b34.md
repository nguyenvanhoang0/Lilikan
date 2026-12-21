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
| 1 | Nhóm b17 chạy lặp 30 lượt trên Windows, gồm tiến trình giữ kho có giữ marker và lượt đối chứng | 0 đỏ, hoặc mọi lượt đỏ có nhật ký giai đoạn và được phân loại. Tách mở kho khỏi vào điểm giữ hoặc công bố `foreign-locked`. |
| 2 | b33 `close-busy` 30 mẫu | như ca 1 |
| 3 | b34_5d, b34_5f 30 lượt | như ca 1 |
| 4 | b35 30 lượt | như ca 1 |
| 5 | Tiến trình con thoát sớm (tiêm lỗi) | ca báo «thoát sớm», không «hết giờ» |
| 6 | Khởi động chậm giả lập vượt hạn | ca báo «chậm khởi động» kèm số đo |
| 7 | b37, gồm `b37_page_error_stops_startup_with_the_live_process_snapshot`, trong 30 job Windows | Ghi giai đoạn, lỗi trang gốc và ảnh chụp tiến trình. Phân biệt lỗi `a-error` khi A còn sống ở `spawned` với hết hạn khởi động. Báo TL nếu phải tách phiếu. |

## Phạm vi sửa

`src-tauri/src/tests/` (reopen, incident) và tiện ích thử; `.github/workflows/kiem.yml` chỉ để thêm job lặp có điều kiện. Không sửa mã sản phẩm.

Hạn chờ fixture `prepared` và `READY` của B17, B33, B35 trên Windows là 25.000 ms, gồm tín hiệu trang đã mở kho hoặc nhận `vault.locked` của B17. Hạn `job-ready`, B34 và các hạn sản phẩm áp dụng như trước. Ghi thêm các mốc từ dựng WebView tới `prepared`. Khi tính chuỗi 30 lượt, ghi riêng ca P-C19 và B40 (P-B53). [Quyết định TL ngày 19/12](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7858906271)

Đo riêng B34 lúc khởi động và lúc thay trang, B17 lúc mở kho ở tiến trình trợ giúp và sau xác nhận đóng, và ca tiêm `release-slot` sau `READY`. So sánh hai lượt cùng fixture có giữ và được phép công bố `foreign-locked`. B33 sau `before_exit` thuộc nhóm đuôi thoát, đo theo trần 5.000 ms đang có. B37 tiếp tục chạy trong nhóm đo, sửa lỗi công bố marker thuộc phiếu riêng [#518](https://github.com/nguyenvanhoang0/Lilikan/issues/518). [Chốt phạm vi đo](https://github.com/nguyenvanhoang0/Lilikan/pull/380#issuecomment-7899230085)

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
- [ ] 30 lượt liền job Lõi Rust Windows trên nhánh của phiếu không đỏ ở nhóm b17, b33, b34, b35 và b37 theo phạm vi đo hiện tại.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hạn sản phẩm; điều tra ngoài nhóm ca trên.

## Bàn giao

- **Đã đọc 5/5 mục Tiếp tục**, 12/12 mục Bắt đầu, 3/3 mục phiếu và 1/1 mục `ma-rust`. Đọc thêm các điểm chờ, tạo trang và ghi marker trong `reopen.rs`, `reopen/{fixture,replacement_fixture,process,process_test,job}.rs`, `reopen/page.html` và `incident.rs` để nối mốc và đọc lỗi #479; xem job lặp trong `kiem.yml`.
- **Đã xong.** Thêm số đo tải trang, tín hiệu kịch bản, ghi và quan sát marker cho hai chặng B34; đo từ xác nhận đóng tới lúc cha thấy A thoát cho B17; ghi lúc vào điểm giữ của bộ ghi, lúc adapter giữ và lúc xác nhận được quan sát cho ca tiêm `release-slot`. B37 vào phạm vi đo. Các hạn vẫn theo quyết định hiện hành.
- **Kiểm.** Ca tiêm `release-slot` đỏ với nhật ký cũ vì thiếu `hold_ack_observed`, xanh sau khi kiểm cả xác nhận thực tế trong tệp và bằng chứng từ tiến trình cha. Lỗi B37 trên #479 xảy ra ở marker lỗi tiêm sẵn và payload đọc được rỗng. [Windows #479](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50626126478/job/156219737412)
- **Còn mở.** Nghiệm thu chuỗi 30 lượt Windows theo các chặng mới và CI thường. Số đo và phân loại theo từng lượt ghi trong bình luận PR.
- **Tiêu hao.** 6 phiên. Chưa có số đo hạn mức 5 giờ trước và sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án.** TL xem tách lỗi xuất bản marker `a-error` của fixture B37. Khi có lỗi sản phẩm, TL xem bằng chứng trước khi quyết định hướng sửa.
