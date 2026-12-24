# P-B54 · Vòng đời worker cập nhật chỉ mục Tìm kiếm của phiên

- **Tạo lúc** 2026-12-19 16:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-B29](P-B29-noi-man-tim-lenh-that.md) (#397), đường đóng phiên trong `src-tauri/src/state.rs`, [P-A41](P-A41-mo-lai-kho-ngay-sau-khi-dong.md), nhóm ca b17, b33 (P-B52).
- **Bản sửa của** [P-B29](P-B29-noi-man-tim-lenh-that.md). Tách theo Dừng vá vòng 3 của #397 (19/12 16:14): worker mới do phiên giữ, khi đóng thì hủy, đóng kênh đánh thức và chờ luồng có thể giữ `Vault`, tức là đổi đường đóng phiên; quy tắc tạm `duyet-pr.md` §1 không áp được. Chủ dự án đồng ý 19/12 16:29. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#443](https://github.com/nguyenvanhoang0/Lilikan/pull/443), chủ dự án đồng ý 08:46. Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A41](P-A41-mo-lai-kho-ngay-sau-khi-dong.md) gộp 20/12 #466, [P-B29](P-B29-noi-man-tim-lenh-that.md) gộp 20/12 #397); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B54`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A41-mo-lai-kho-ngay-sau-khi-dong.md` | Bất biến | 28–34 | 129 |
| 2 | `docs/phieu/P-C11-cap-nhat-fts5-sau-khi-ghi.md` | Bất biến | 25–37 | 490 |
| 3 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–16 | 428 |

## Mục tiêu

Tác giả ghi Chương rồi tìm ngay: chỉ mục bắt kịp sau commit nhờ worker nền của phiên. Đóng kho khi worker đang chạy: việc kết thúc hoặc hủy, kho nhả khóa trong hạn đóng hiện có (b33), mở lại ngay cùng tiến trình được, tiến trình khác vẫn bị `vault.locked` (b17).

## Bất biến

1. Worker là của phiên; mỗi lượt bắt kịp giữ `Vault` chỉ trong lượt đó. Đóng kênh đánh thức và không ghi sau khi đóng. Kiểm cờ cả giữa các sự kiện trong lô. Đóng phiên đặt cờ hủy ngay; lô đang chạy rollback ở lần kiểm cờ trước commit. `cho_dong_worker_tim` chỉ là mốc ghi chẩn đoán «worker đóng chậm»; `close()` vẫn chờ tới khi luồng nhả `Vault`, trong hạn đóng của ca b33.
2. Hạn đóng phiên và hạn mở lại giữ nguyên như các ca b17, b33 (hạn sản phẩm không đổi); worker không làm hai nhóm ca này đỏ thêm.
3. `search_status` vẫn là lệnh đọc, không làm tiến con trỏ. Lỗi lượt ghi vào chẩn đoán; `updating` vẫn true tới khi bắt kịp (không đổi lệnh, không sửa lõi N5; chủ dự án chọn 19/12 20:38).
4. Phối hợp P-A41: khi drop handle cuối phải nhả khóa như P-A41 chốt.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ghi rồi tìm ngay | kết quả có nội dung mới sau khi worker bắt kịp. Người kiểm: tìm có dấu và không dấu trên Chương thật (chờ người kiểm) (chuyển từ P-B29) |
| 2 | Đóng kho khi worker đang chạy | kết thúc hoặc hủy, nhả khóa trong hạn b33 |
| 3 | Đóng rồi mở lại ngay cùng tiến trình | mở được |
| 4 | Tiến trình khác mở khi phiên còn | `vault.locked` (hồi quy b17) |
| 5 | Lượt bắt kịp lỗi một lần | có dòng chẩn đoán; `updating` vẫn true; lần ghi sau đánh thức lại và bắt kịp |
| 6 | 30 lượt CI Windows nhóm b17, b33 | không đỏ thêm so với main |
| 7 | Lô giả chậm hơn `cho_dong_worker_tim` (hook chờ trước commit trong bộ thử), đóng phiên khi lô đang chạy | lô rollback, không có commit sau khi đóng, con trỏ chỉ mục không tiến; nhả khóa trong hạn b33 |
| 7b | Hủy giữa hai sự kiện trong lô | không xử lý sự kiện tiếp theo, con trỏ không tiến |
| 8 | `close()` trả rồi mở lại kho ngay trong cùng luồng | mở được, không `vault.locked` |

## Phạm vi sửa

Ngoại lệ [xác nhận kế hoạch #484](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7887937005): trong `crates/lilikan-core/src/foundation/n5_search/` chỉ truyền cờ hủy từ `update_batch` đến `apply_events`, kiểm giữa các sự kiện theo [quyết định 21/12](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7898005384) và sau khi ghi ngay trước commit Index tăng dần, thêm điểm ngắt và bộ thử tại biên đó. Giữ nguyên API công khai.

`src-tauri/src/search/` (worker), `src-tauri/src/state.rs` (chỗ phiên giữ và đóng worker; được nhả mutex phiên trước khi gọi `close()` của journal và worker), điểm đánh thức sau commit (`src-tauri/src/editor.rs`, một dòng ở `vault.rs`, `library.rs`), bộ thử adapter. Mã worker cũ ở commit `4e2537a` (`src-tauri/src/search/worker.rs`, Nam gỡ khỏi #397) dùng làm điểm xuất phát.

## Hợp đồng

Không đổi lệnh. Không SQL, không nghiệp vụ ở adapter. Cỡ lô và mốc chẩn đoán đóng chậm lấy từ `[tim]` (`lo_cap_nhat_chi_muc`, `cho_dong_worker_tim`, TL thêm 20/12). Đóng phiên đặt cờ hủy ngay; lô đang chạy rollback ở lần kiểm cờ trước commit. `cho_dong_worker_tim` chỉ là mốc ghi chẩn đoán «worker đóng chậm»; `close()` vẫn chờ tới khi luồng nhả `Vault`, trong hạn đóng của ca b33. Lỗi lượt ghi qua nhật ký chẩn đoán của adapter, có hook đọc trong bộ thử cho ca 5; không chạm N6.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Worker và đường đóng phiên
- [ ] 30 lượt Windows, Bàn giao

## Nghiệm thu

- [ ] Tám ca của Bảng ca đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối lệnh Tìm kiếm (P-B29); nút thử lại trên giao diện; sửa lõi N1, N5.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 3/3 mục phiếu, 1/1 mục Rust. Đọc thêm mẫu PR, SO_HUU.toml, [tim] và loi.toml để tra phạm vi, tham số và lỗi. Đối chiếu worker 4e2537a, đường mở, ghi, đóng của adapter, N5 và bộ thử P-C11 để đặt điểm ngắt. Tra giao dịch, VaultLease và Writer của N1 để định vị chỗ nhả khóa, ca b16, b17, b33 và cấu hình CI để kiểm khóa, hạn đóng và khả năng chạy lặp.
- **Đã xong** Worker theo phiên nhận tín hiệu mở kho và commit. Chẩn đoán chỉ ghi mã lỗi qua stderr, có hook đọc trong bộ thử. Đóng kênh, hủy rồi chờ nhả kho kể cả khi qua hạn mềm. Theo [điều kiện duyệt](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7887937005), mở hẹp N5 cho ca 7, kiểm cờ sau khi ghi trước commit Index. API công khai và thứ tự xác nhận con trỏ giữ nguyên. Ca 5 chặn một commit thật, kiểm 41 → 43 trên cùng worker.
- **Kiểm** Linux đạt fmt, clippy, cargo test, kiem_tra.py, kiem_hop_dong.py, mọi tools/check_*.py và pnpm check, lint, format:check. [Đối chứng và tự kiểm](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7888152657). Máy thiếu sudo, dùng thư viện cục bộ trong /tmp.
- **Còn mở** Ca 7 vượt hạn 900 ms khi chạy trên Windows. Đã thêm mốc đo để phân biệt chờ nhật ký, join worker, thả phiên và lấy lại khóa. Ca 6 cần 30 cặp lượt Windows trên main và nhánh, đếm lần đầu riêng b17 và b33. Ca 1 tìm có dấu và không dấu trên Chương thật (chờ người kiểm).
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Bất biến cần chốt sau các lượt đo chậm là ngân sách nhả handle cuối của P-A41 trên Windows khi lô giữ hơn 500 ms. Nếu phần chậm nằm sau join, TL có tách phiếu đo tại N1 không? CI hiện không có chế độ lặp. Có cho phép workflow tạm ngoài phạm vi để đo ca 6 hay TL cấp lượt chạy?
