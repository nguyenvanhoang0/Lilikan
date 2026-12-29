# P-B54 · Vòng đời worker cập nhật chỉ mục Tìm kiếm của phiên

- **Tạo lúc** 2026-12-19 16:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-B29](P-B29-noi-man-tim-lenh-that.md) (#397), đường đóng phiên trong `src-tauri/src/state.rs`, [P-A41](P-A41-mo-lai-kho-ngay-sau-khi-dong.md), nhóm ca b17, b33 (P-B52).
- **Bản sửa của** [P-B29](P-B29-noi-man-tim-lenh-that.md). Tách theo Dừng vá vòng 3 của #397 (19/12 16:14): worker mới do phiên giữ, khi đóng thì hủy, đóng kênh đánh thức và chờ luồng có thể giữ `Vault`, tức là đổi đường đóng phiên; quy tắc tạm `duyet-pr.md` §1 không áp được. Chủ dự án đồng ý 19/12 16:29. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#443](https://github.com/nguyenvanhoang0/Lilikan/pull/443), chủ dự án đồng ý 08:46. Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A41](P-A41-mo-lai-kho-ngay-sau-khi-dong.md) gộp 20/12 #466, [P-B29](P-B29-noi-man-tim-lenh-that.md) gộp 20/12 #397); **Mở khóa** [P-C38](P-C38-dong-app-dung-luc-ghi-chi-muc.md)

## Mục lục đọc

**3 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B54`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A41-mo-lai-kho-ngay-sau-khi-dong.md` | Bất biến | 28–34 | 129 |
| 2 | `docs/phieu/P-C11-cap-nhat-fts5-sau-khi-ghi.md` | Bất biến | 25–37 | 490 |
| 3 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–26 | 766 |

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
| 7 | Lô giả chậm hơn `cho_dong_worker_tim` (hook chờ trước commit trong bộ thử), đóng phiên khi lô đang chạy | hủy ngay, lô rollback, không commit sau khi bắt đầu đóng, con trỏ đứng yên. `close()` chờ worker nhả `Vault`, mở lại ngay được. In thời gian nhả khóa, [P-A77 ca 9](P-A77-dong-kho-nhanh-tren-windows.md) kiểm hạn 900 ms |
| 7b | Hủy giữa hai sự kiện trong lô | không xử lý sự kiện tiếp theo, con trỏ không tiến |
| 8 | `close()` trả rồi mở lại kho ngay trong cùng luồng | mở được, không `vault.locked` |

## Phạm vi sửa

Theo [quyết định 28/12](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8137309926), `src-tauri/src/tests.rs` đóng kho khi hủy Harness để worker dừng trước khi dọn thư mục thử.

Theo [quyết định 23/12](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7997945922), chỉ thêm nơi báo commit có đổi dữ liệu tại `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs`. Phiên gắn và gỡ bên nhận. Thử thêm Ý tưởng, nhập gói, số vòng khi nghỉ và bản sao Vault ghi sau khi phiên đóng.

Ngoại lệ [xác nhận kế hoạch #484](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7887937005): trong `crates/lilikan-core/src/foundation/n5_search/` chỉ truyền cờ hủy từ `update_batch` đến `apply_events`, kiểm giữa các sự kiện theo [quyết định 21/12](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7898005384) và sau khi ghi ngay trước commit Index tăng dần, thêm điểm ngắt và bộ thử tại biên đó. Theo [quyết định 29/12 19:55](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8185708904), kiểm thêm giữa các đích ở `project_events`, `write_updates`, `write_snapshot`. Giữ nguyên API công khai.

`src-tauri/src/search/` (worker), `src-tauri/src/state.rs` (chỗ phiên giữ và đóng worker; được nhả mutex phiên trước khi gọi `close()` của journal và worker), đánh thức khi mở kho ở `vault.rs`, bộ thử adapter. Mã worker cũ ở commit `4e2537a` (`src-tauri/src/search/worker.rs`, Nam gỡ khỏi #397) dùng làm điểm xuất phát.

## Hợp đồng

Không đổi lệnh. Không SQL, không nghiệp vụ ở adapter. Cỡ lô và mốc chẩn đoán đóng chậm lấy từ `[tim]` (`lo_cap_nhat_chi_muc`, `cho_dong_worker_tim`, TL thêm 20/12). Đóng phiên đặt cờ hủy ngay; lô đang chạy rollback ở lần kiểm cờ trước commit. `cho_dong_worker_tim` chỉ là mốc ghi chẩn đoán «worker đóng chậm»; `close()` vẫn chờ tới khi luồng nhả `Vault`, trong hạn đóng của ca b33. Lỗi lượt ghi qua nhật ký chẩn đoán của adapter, có hook đọc trong bộ thử cho ca 5; không chạm N6.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Worker và đường đóng phiên, điểm đánh thức chung và bốn ca bổ sung
- [x] Đo đối chứng trên nhánh riêng theo [quyết định 22/12](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-7935780233)
- [x] Đã đo lại 30 cặp Windows sau khi sửa Harness, ca 6 đạt và đã ghi Bàn giao
- [x] Lấy `main` tại `59142f21`, giữ `TimelineAnchorSave` của #907 cùng worker
- [x] Đo `close-busy` theo [quyết định 28/12 16:21](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8145612256): không ca nào đỏ ở cả hai bản ([số](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8163525726))
- [x] Lấy `main` tại `70fc766c`, sửa bộ thử Ý tưởng mới cho hợp với worker
- [x] Đo mở và đóng kho theo [quyết định 29/12 17:24](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8182357862): mở đạt, đóng giữa lô lớn **không đạt**
- [x] TL chọn cách rút ngắn chặng ghi lô khi hủy: [quyết định 29/12 19:55](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8185708904)
- [x] Kiểm cờ hủy giữa các đích ở ba vòng lặp của N5, hai ca đỏ trước
- [x] Đo lại, kèm cỡ lô 200, 100 và 50: sáu trên bảy tình huống đạt, đóng giữa lô 200 Chương **chưa đạt** vì chặng commit
- [x] TL quyết chặng commit Index ([29/12 21:55](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8189319225)): chấp nhận số đo, giữ cỡ lô 200, chặng commit tách sang [P-C38](P-C38-dong-app-dung-luc-ghi-chi-muc.md)
- [x] Lấy `main` tại `40cabab0` (đã có #380 qua đợt #1238, và đợt #1263), chạy lại bộ kiểm

## Nghiệm thu

- [x] Ca 6 đạt trên 30 cặp sau #974. Giữ kết quả 30 cặp đầu tại bình luận PR.
- [x] Ca 7 hủy ngay, rollback, con trỏ đứng yên, không commit sau khi đóng, chờ nhả kho và mở lại ngay.

- [x] Đo đóng kho ở `release`: sáu trên bảy tình huống dưới 500 ms p95. Đóng giữa lô 200 Chương: 545 ms, phần còn lại ở P-C38.
- [ ] Các ca trong Bảng ca đạt, gồm 7b. Riêng ca 7 chuyển phép so 900 ms sang P-A77 ca 9. Giữ hạn b33 và mốc chẩn đoán 500 ms.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #484 đã duyệt Đạt).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #484 đã duyệt Đạt.

## Không làm

Nối lệnh Tìm kiếm (P-B29); nút thử lại trên giao diện; sửa lõi N1, N5 ngoài hai ngoại lệ trên.

## Bàn giao

- **Đã đọc** 5/5 mục bước tiếp tục, 3/3 phiếu, mọi quyết định trên #484 đến [TL 29/12 21:55](https://github.com/nguyenvanhoang0/Lilikan/pull/484#issuecomment-8189319225).
- **Đã xong** Phiên đăng ký nguồn một lần, nhận báo commit Workspace có đổi dữ liệu kể cả từ bản sao Vault. Đóng phiên hủy ngay, chờ worker nhả kho; ca 7 giữ rollback, con trỏ và mở lại ngay. Phép so 900 ms ở P-A77 ca 9. Worker dừng ngay sau đích đang làm, ở cả lô tăng dần lẫn lần dựng đầu tiên (`tests/cancel_targets.rs`, đỏ trên mã cũ). Lượt này chỉ lấy `main` tại `40cabab0` và sửa phiếu, không đổi mã.
- **Kiểm** (Linux) fmt, Clippy, SQLite, hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check, bộ lõi và Tauri đạt. Ba ca `p_c13_…read_only…` đỏ khi chạy bằng root, đạt bằng người dùng thường.
- **Đo đóng kho** [lượt 52531680985](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/52531680985), Windows, `release`, p95 worker nhả kho: giữa lần dựng đầu 296 ms; giữa lô 200 Chương **545 ms**, vượt 500 vì lệnh commit Index, TL chấp nhận và tách sang P-C38; năm tình huống còn lại tối đa 18 ms. Giữ cỡ lô 200. Không đo lại sau khi lấy `main`, vì `main` không đổi `n5_search`, `src-tauri/src/search/`, `state.rs`.
- **Còn mở** CI chính thức ở commit cuối. Ca 1 tìm có dấu và không dấu trên Chương thật (chờ người kiểm). Nhánh `do/P-B54-mo-dong-kho` giữ phép đo cho P-C38.
- **Lưu ý người duyệt** Phiếu sửa đường đóng phiên trong `state.rs`, nên CI Tauri Windows đỏ ở nhóm b17, b33 không được dùng quy tắc tạm.
- **Tiêu hao** 10 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho TL** Không có.

**Đóng phiếu (TL, 30/12):** PR #484 đã gộp vào `main` qua PR ghép #1325. TL trả lời: các câu đã trả trên PR ngày 29/12. Ba mục Nên sửa của lượt duyệt (chẩn đoán qua N6, mở kho khi worker không chạy được, `Shelf` ở bộ thử) giao [P-G17](P-G17-don-worker-tim-va-sao-luu.md).
