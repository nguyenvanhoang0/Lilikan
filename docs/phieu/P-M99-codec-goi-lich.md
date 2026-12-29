# P-M99 · Gói sao lưu mang lịch, giờ của cảnh, sự kiện và mốc gốc

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói; lệnh Lịch.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 3, 4, 5. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Tên hàm đổi ID con sửa 29/12 theo mô phỏng [#1075](https://github.com/nguyenvanhoang0/Lilikan/pull/1075). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 10.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M89](P-M89-gio-cua-canh.md), [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) đã gộp); **Mở khóa** [P-E39](P-E39-lenh-tauri-lich.md)

## Mục lục đọc

**4 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M99`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M84-codec-goi-quan-he.md` | dòng 28–75 | 28–75 | 1.098 |
| 2 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 1–120 | 1–120 | 846 |
| 3 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 120–290 | 120–290 | 1.019 |
| 4 | `docs/phat-trien/sqlite/workspace/m05_cal/0002_calendar.sql` | dòng 1–5 | 1–5 | 42 |

## Mục tiêu

Truyện có lịch Âm dương đã chỉnh, 7 cảnh có giờ, 3 sự kiện và mốc gốc. Phục hồi vào kho trống: mọi phút và mốc đã nhập như cũ, dòng chính vẫn là một.

## Bất biến

1. Phục hồi rồi chụp lại ra phần `m05_cal` giống từng byte.
2. Một ngữ cảnh có đúng một dòng `main` sau mọi kiểu nhập.
3. Sao chép cả Truyện: lịch, dòng, sự kiện có ID mới; mốc `at` trỏ lịch của bản sao.
4. Bậc của lịch dùng mã chữ, không phải ID: giữ nguyên trong mọi trường hợp.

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
| 9 | Gói có A trước B, máy có B trước A qua C | `conflict.state` nêu các sự kiện, không ghi |
| 10 | Đọc một ngày trong tháng nhuận Âm dương trước và sau phục hồi | cùng một nhãn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (codec) và bộ thử; đăng ký codec ở adapter (`src-tauri/src/backup.rs`, `import_export.rs`). Không migration, không lệnh mới.

## Hợp đồng

- Cài `PackageCodec`, `RestoreCodec` theo khuôn [P-M84](P-M84-codec-goi-quan-he.md), đổi ID con khi Sao chép cả Truyện ngay trong `load_import`, so lại ở `verify_import`, dùng `copy_origin` như `m02_wiki/package/copies.rs` ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md)) và hai phương thức xem trước của [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Đối tượng: `cal_calendar` (kèm bậc, tên gọi, khu vực), `cal_event` (kèm chỗ đặt, lần kể). Theo Truyện: dòng thời gian, mốc gốc. **Giờ của cảnh** khai cha là cảnh, theo quyết định của từng cảnh.
- **Quan hệ thứ tự** là bản ghi riêng theo Truyện, mỗi cặp một hàng, vì nó thuộc cả hai sự kiện. Hai bên khác nhau thì giữ bản máy, trừ khi tác giả lấy bản gói cho cả hai sự kiện. Ghép vào làm khép vòng thì `conflict.state` kèm ID, không ghi gì.
- Mang đủ cột của `cal_namings`, gồm `leap_after` và `name` thêm ở `0002_calendar.sql`.
- Mang nguyên cả phút lẫn mốc; **không** tính phút lại từ mốc `at`.
- Bảng chưa có mã ghi (khu vực Nâng cao, sự kiện lặp, du hành) mà có hàng thì từ chối sao lưu như [P-M84](P-M84-codec-goi-quan-he.md), nêu tên bảng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 cảnh, 10.000 sự kiện.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] So mọi cột của mọi bảng `cal_*` với kho gốc, không chỉ so hai lần chụp với nhau.
- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử chung của codec (chụp, phục hồi, nhập, Sao chép Truyện) đạt; kho mẫu đợt 4 đi trọn vòng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
