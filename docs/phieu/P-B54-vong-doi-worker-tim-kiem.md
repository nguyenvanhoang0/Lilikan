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

1. Worker là của phiên; mỗi lượt bắt kịp giữ `Vault` chỉ trong lượt đó. Đóng phiên: đặt cờ hủy, đóng kênh, chờ luồng có hạn; không ghi vào kho sau khi phiên đã đóng. Mỗi lô kiểm cờ hủy ngay trước commit; thấy cờ thì rollback lô đó. `close()` của worker không trả trước khi luồng đã nhả `Vault`, kể cả khi vượt `cho_dong_worker_tim` (hạn này chỉ là lúc dừng nhận lô mới; hạn cứng vẫn là hạn đóng phiên của ca b33; sửa 20/12 19:26).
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
| 8 | `close()` trả rồi mở lại kho ngay trong cùng luồng | mở được, không `vault.locked` |

## Phạm vi sửa

Ngoại lệ [xác nhận kế hoạch #484](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7887937005): trong `crates/lilikan-core/src/foundation/n5_search/` chỉ truyền cờ hủy từ `update_batch` đến `apply_events`, kiểm sau khi ghi ngay trước commit Index tăng dần, thêm điểm ngắt và bộ thử tại biên đó. Giữ nguyên API công khai.

`src-tauri/src/search/` (worker), `src-tauri/src/state.rs` (chỗ phiên giữ và đóng worker; được nhả mutex phiên trước khi gọi `close()` của journal và worker), điểm đánh thức sau commit (`src-tauri/src/editor.rs`, một dòng ở `vault.rs`, `library.rs`), bộ thử adapter. Mã worker cũ ở commit `4e2537a` (`src-tauri/src/search/worker.rs`, Nam gỡ khỏi #397) dùng làm điểm xuất phát.

## Hợp đồng

Không đổi lệnh. Không SQL, không nghiệp vụ ở adapter. Cỡ lô và hạn chờ đóng worker lấy từ `[tim]` (`lo_cap_nhat_chi_muc`, `cho_dong_worker_tim`, TL thêm 20/12); chạm hạn thì chỉ dừng ở biên lô. Lỗi lượt ghi qua nhật ký chẩn đoán của adapter, có hook đọc trong bộ thử cho ca 5; không chạm N6.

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

- **Đã đọc** 12/12 mục bước + 3/3 mục phiếu, 1/1 mục Rust. Đọc thêm mẫu PR để khai báo, SO_HUU.toml để kiểm làn, hai tham số [tim] để lập ví dụ, các dòng kiểm hủy và gọi bộ chiếu ở N5 (runner.rs, index.rs, projectors.rs) để xác định điểm ngắt ca 7.
- **Đã xong** Nhận phiếu và đăng [kế hoạch](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7887785806).
- **Kiểm** Cổng bắt đầu đạt. Phiên kế hoạch chưa chạy ca đỏ hay bộ kiểm mã.
- **Còn mở** Chờ xác nhận kế hoạch trước khi viết mã. Còn tám ca, gồm phần Người kiểm ở ca 1, và 30 lượt Windows.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Ca 7 cần kiểm hủy ngay trước commit Index. N5 chưa truyền cờ vào apply_events. Có mở phạm vi N5 hay tách phiếu bổ sung điểm kiểm và hook không?
