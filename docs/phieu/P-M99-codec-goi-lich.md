# P-M99 · Gói sao lưu mang lịch, giờ của cảnh, sự kiện và mốc gốc

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói; lệnh Lịch.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 3, 4, 5. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Tên hàm đổi ID con sửa 29/12 theo mô phỏng [#1075](https://github.com/nguyenvanhoang0/Lilikan/pull/1075). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 10. TL viết lại theo mô phỏng [#1108](https://github.com/nguyenvanhoang0/Lilikan/pull/1108). Vòng 2 [#1116](https://github.com/nguyenvanhoang0/Lilikan/pull/1116): TL chốt nốt, không cần vòng nữa. [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1030.md), mục 10.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1116 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M89](P-M89-gio-cua-canh.md), [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) đã gộp) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082); **Mở khóa** [P-E39](P-E39-lenh-tauri-lich.md)

## Mục lục đọc

**17 mục · khoảng 7.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M99`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M84-codec-goi-quan-he.md` | dòng 31–75 | 31–75 | 1.074 |
| 2 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 1–120 | 1–120 | 846 |
| 3 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 120–258 | 120–258 | 789 |
| 4 | `docs/phat-trien/sqlite/workspace/m05_cal/0002_calendar.sql` | dòng 1–5 | 1–5 | 42 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 119–288 | 119–288 | 896 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 204–291 | 204–291 | 243 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 46–320 | 46–320 | 806 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/reference_path.rs` | dòng 38–60 | 38–60 | 80 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 1–134 | 1–134 | 498 |
| 10 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 191–227 | 191–227 | 126 |
| 11 | `crates/lilikan-core/src/modules/m05_cal/event_order.rs` | dòng 10–281 | 10–281 | 1.013 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 62–66 | 62–66 | 36 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 199–222 | 199–222 | 57 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 304–336 | 304–336 | 159 |
| 15 | `crates/lilikan-core/src/foundation/n1_vault/import/parents.rs` | dòng 33–58 | 33–58 | 93 |
| 16 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 107–240 | 107–240 | 389 |
| 17 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/receipts.rs` | dòng 29–69 | 29–69 | 105 |

## Mục tiêu

Truyện có lịch Âm dương đã chỉnh, 7 cảnh có giờ, 3 sự kiện và mốc gốc. Phục hồi vào kho trống: mọi phút và mốc đã nhập như cũ, dòng chính vẫn là một.

## Bất biến

1. Phục hồi rồi chụp lại ra phần `m05_cal` giống từng byte.
2. Một ngữ cảnh có **tối đa** một dòng `main` sau mọi kiểu nhập; có lịch, cảnh có giờ hoặc sự kiện có giờ thì đúng một. Truyện chưa dùng giờ không có dòng nào và không được tạo thêm.
3. Sao chép cả Truyện: lịch, dòng, sự kiện có ID mới, khóa chung toàn kho `placement_id`, `telling_id` cũng mới; mốc `at` trỏ lịch của bản sao.
4. Bậc của lịch dùng mã chữ, không phải ID: giữ nguyên trong mọi trường hợp.
5. **Cờ ẩn lịch của cảnh theo kho đích,** không chép từ gói: ẩn khi và chỉ khi lịch đó đang ở Lưu trữ tại kho đích. Lấy bản gói cho lịch thì cập nhật cờ của mọi cảnh theo lịch đó. Phục hồi vào kho trống giữ nguyên cờ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Lịch bị sửa sau khi nhập giờ: mốc `at` không còn quy ra đúng phút cũ | giữ cả hai như đã lưu |
| 3 | Nhập gói vào Truyện đã có dòng chính khác ID; gói có sự kiện có giờ | còn một dòng chính; `line_id` ở điểm và chỗ đặt của sự kiện đổi theo; giờ cảnh (`line_id` trống) nguyên |
| 4 | Lấy bản gói cho lịch; giữ bản máy cho cảnh | giờ cảnh không đổi phút |
| 5 | Sao chép cả Truyện | sửa lịch bản sao không đổi bản gốc |
| 6 | Có hàng ở bảng chưa hỗ trợ | từ chối, nêu bảng |
| 7 | Tắt Lịch rồi sao lưu | vẫn mang đủ |
| 8 | Lấy bản gói cho sự kiện A, giữ bản máy cho B; cặp A–B khác nhau ở hai bên | một hàng, theo bản máy |
| 9 | Gói có A trước B, máy có B trước A qua C; Lấy, Giữ, Sao chép Truyện | nhập được; cặp A–B của gói bị bỏ và có `keep_local` ở biên nhận, ngắt rồi chạy tiếp vẫn đủ; Sao chép thì đủ cặp vì không chung sự kiện với máy |
| 10 | Đọc một ngày trong tháng nhuận Âm dương trước và sau phục hồi | cùng một nhãn |
| 11 | Lịch X ở Lưu trữ trong gói, đang dùng ở máy; và ngược lại; Giữ, Lấy | cờ ẩn của cảnh đúng Bất biến 5 ở cả bốn tổ hợp; N1 không đổi trạng thái Lưu trữ của máy, chọn Lấy thì mục còn ở `unresolved_items` |
| 12 | Hai lịch khác ID cho cùng Truyện | còn cả hai, cảnh nào theo lịch nấy |
| 13 | Truyện chưa có giờ nào; sao lưu, phục hồi | không có dòng nào, giống từng byte |
| 14 | Cảnh giống nhau mà giờ khác nhau ở hai bên | theo quyết định của cảnh |
| 15 | Máy đã gỡ cặp A–B; nhập lại gói cũ với Giữ, và nhập gói mà cả hai sự kiện giống hệt | cặp không quay lại |
| 16 | Hai sự kiện của một cặp: mới, Giữ, Lấy, đủ chín tổ hợp | đúng luật ở Hợp đồng |
| 17 | Gói chỉ có giờ của cảnh, máy chưa có dòng chính; Giữ Truyện, nhập cảnh mới | có đúng một dòng chính, `lich.v1` trả `line_id` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (codec) và bộ thử; `n1_vault/import/` chỉ cho hàm đánh dấu bản ghi không nạp và biên nhận của nó (phiếu cho phép); đăng ký codec bằng một dòng ở `src-tauri/src/backup.rs`. Không migration, không lệnh mới.

## Hợp đồng

- Cài `PackageCodec`, `RestoreCodec` theo khuôn [P-M84](P-M84-codec-goi-quan-he.md), đổi ID con khi Sao chép cả Truyện ngay trong `load_import`, so lại ở `verify_import`, dùng `copy_origin` như `m02_wiki/package/copies.rs` ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md)) ; chỉ `placement_id`, `telling_id` đổi ở đây. `constraint_id` là `id` của bản ghi riêng nên N1 đã đổi, đổi lần nữa thì lệch biên nhận. `start_mark[]`, `end_mark[]` khai ở `optional_reference_targets`: N1 tự đổi ID lịch nằm trong mốc. Cài hai phương thức xem trước của [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Đối tượng: `cal_calendar` (kèm bậc, tên gọi, khu vực), `cal_event` (kèm chỗ đặt, lần kể). Theo Truyện: dòng thời gian, mốc gốc. **Giờ của cảnh** khai cha là cảnh, theo quyết định của từng cảnh.
- **Giờ của cảnh có cha ở codec khác** (Timeline): khai cả `capture_parent` lẫn `import_parent` là (`scene_id`, `tl_scene`). Thiếu `capture_parent` thì mọi gói có giờ đều không nhập được (mô phỏng đã chạy).
- **Dòng thời gian:** hai máy tự sinh `line_id` khác nhau. Dòng `main` luôn coi là giống; điểm và chỗ đặt của sự kiện không ghi `line_id` vào gói, vì chỉ dòng `main` được mang.
- **Quan hệ thứ tự** là bản ghi riêng, mỗi cặp một hàng, có `owner_scope_id`, **không khai cha**: khai cha là Truyện thì một cặp khác nhau làm cả Truyện thành mục phải chọn. N1 luôn đưa cho codec, nên codec tự xét theo **cặp sự kiện**, không theo `constraint_id`:
  - chỉ nạp khi ít nhất một trong hai sự kiện nằm trong lô nạp lần này (mới, Lấy bản gói, bản sao). Cả hai giữ hay giống máy thì bỏ qua, để cặp tác giả đã gỡ không sống lại;
  - một bên được nạp mà máy đã có cặp thì theo máy;
  - cả hai lấy bản gói thì theo gói, kể cả khi gói không có cặp.
  - Dựng đồ thị thứ tự **một lần cho cả lô**: `reject_cycle` nay dựng lại mỗi lần gọi, quá chậm ở 10.000 sự kiện.
- **Thứ tự của gói và của máy ghép lại thành vòng** (Chủ dự án chốt 29/12 09:48): giữ thứ tự ở máy, bỏ đúng những cặp của gói làm khép vòng, và nêu cặp đã bỏ: `ImportLoadContext` thêm một hàm để codec đánh dấu ID bản ghi không nạp, N1 ghi `keep_local` thay `take_incoming` vào biên nhận từng mục. Không chặn cả lượt: lúc codec được gọi thì Truyện và Chương đã ghi bền.
- **Hai máy mỗi bên một lịch cho cùng Truyện** (Chủ dự án chốt 29/12 09:48; 09, Lịch §3: một Truyện có nhiều lịch): giữ cả hai, cảnh nào theo lịch nấy, tác giả bỏ bớt ở Bộ lịch. Giữ bản máy cho Truyện mà máy chưa có dòng chính: tạo dòng chính bằng ID của gói khi cảnh có giờ hoặc sự kiện đầu tiên cần.
- Cột chưa có mã ghi (lịch mượn, chủ lịch, chỗ đặt đang thử, dòng khác `main`, khu vực có nơi chốn) mà có giá trị: từ chối như bảng chưa hỗ trợ, nêu `<bảng>.<cột>`.
- Không làm song song với [P-M97](P-M97-bo-lich-dang-dung.md), [P-M98](P-M98-lich-v1-tren-du-lieu-that.md), [P-E39](P-E39-lenh-tauri-lich.md).
- Mang đủ cột của `cal_namings`, gồm `leap_after` và `name` thêm ở `0002_calendar.sql`.
- Mang nguyên cả phút lẫn mốc; **không** tính phút lại từ mốc `at`.
- Bảng chưa có mã ghi (khu vực Nâng cao, sự kiện lặp, du hành) mà có hàng thì từ chối sao lưu như [P-M84](P-M84-codec-goi-quan-he.md), nêu tên bảng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh, 10.000 sự kiện.
- **Ngoài miền:** việc «Cảnh chưa có giờ» sau khi phục hồi, nhập (hàm xét lại của [P-A84](P-A84-diem-noi-chung-cua-lenh.md) lo); gói từ bản app mới hơn.

## Tiến độ

- [x] Kế hoạch: không nộp, làm luôn theo [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4.5; bảng ca → bộ thử ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] So mọi cột của mọi bảng `cal_*` với kho gốc, không chỉ so hai lần chụp với nhau.
- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử chung của codec (chụp, phục hồi, nhập, Sao chép Truyện) đạt; kho mẫu đợt 4 đi trọn vòng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1198 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1198 đã duyệt Đạt.

## Không làm

Lệnh, giao diện.

## Bàn giao

Đã đọc 17/17.

**Kết quả.** Gói của một Truyện mang lịch, giờ của cảnh, sự kiện, mốc gốc và thứ tự. Phục hồi, nhập và Sao chép Truyện chạy trên Timeline và N1 thật.

- Codec ở `m05_cal/package/`: `capture` chụp và từ chối, `storage` đọc kho, `records` bản ghi, `load` nạp và hậu kiểm. Đăng ký một dòng ở `src-tauri/src/backup.rs`.
- N1 thêm `ImportLoadContext::skip_record(kind, id)`: bản ghi được đánh dấu có `keep_local` ở biên nhận, không có đối tượng đích và không vào hậu kiểm. Chỉ dùng cho bản ghi không khai cha.
- `event_order::without_cycles` dựng đồ thị một lần cho cả lô. Chuỗi 10.000 sự kiện ghép theo chiều xấu nhất nhập khoảng 6 giây ở bản debug.
- Không migration, không lệnh mới, không đổi hợp đồng đọc.

**Chỗ khác chữ trong phiếu**

- Lịch cũng khai `capture_parent` trỏ vào chính nó. Thiếu nó thì dòng sổ của lịch đang dùng không vào gói, nên N1 không thấy lịch ở máy đang Lưu trữ (ca 11) và không đổi ID lịch trong mốc `at` (ca 5).
- Chép **riêng** một sự kiện thì `point_id` và `constraint_id` cũng đổi, vì bản sao đứng cùng ngữ cảnh với bản gốc. Sao chép cả Truyện vẫn chỉ đổi `placement_id`, `telling_id`.
- Từ chối thêm các cột chưa có mã ghi mà phiếu không kể tên (`edit_mode`, `overrides`, `unit_kind`, `rate_segments`, `cal_regions.end_mark`, `evidence`, `pov_id`…), cùng luật với cột đã kể.

**Câu hỏi cho TL**

1. Cảnh có giờ ở máy mà gói không có giờ: chọn Lấy cho cảnh thì giờ ở máy vẫn còn, vì N1 không gọi codec khi gói không có bản ghi con. Có cần N1 báo cho codec không? Hiện giữ giờ ở máy.
2. «Kho mẫu đợt 4» ở Nghiệm thu chưa có trong repo. Bộ thử dùng Truyện dựng theo Mục tiêu; ô đó để trống. Miền 3.000 cảnh cũng chưa có ca đo riêng.

**Đọc ngoài mục lục:** phần còn lại của `m05_cal/` để biết mã nào ghi cột nào; `import/reconcile.rs`, `apply/children.rs` để biết N1 đổi ID và chọn cho con ra sao; `m04_tl/exchange/` làm khuôn.

**Tiêu hao:** 1 phiên; không đo được % hạn mức. Ngữ cảnh vượt mốc 150k vì phần đọc N1.

**Đóng phiếu (TL, 29/12):** PR #1198 đã gộp vào `main` qua PR ghép #1238. TL trả lời: câu 1 có, làm ở Phần 2 của [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md) hàng 2; câu 2 để [P-K17](P-K17-codec-lich-nhanh.md) đo 3.000 cảnh. Ba mục Nên sửa về tốc độ và ca thiếu cũng ở phiếu đó.
