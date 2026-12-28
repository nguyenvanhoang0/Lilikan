# P-M99 · Gói sao lưu mang lịch, giờ của cảnh, sự kiện và mốc gốc

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói; lệnh Lịch.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M89](P-M89-gio-cua-canh.md), [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md), [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md); **Mở khóa** [P-E39](P-E39-lenh-tauri-lich.md)

## Mục lục đọc

**3 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M99`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M84-codec-goi-quan-he.md` | dòng 28–75 | 28–75 | 1.098 |
| 2 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 1–120 | 1–120 | 846 |
| 3 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 120–290 | 120–290 | 1.019 |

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
| 3 | Nhập gói vào Truyện đã có dòng chính khác ID | còn một dòng chính, giờ cảnh trỏ đúng |
| 4 | Lấy bản gói cho lịch; giữ bản máy cho cảnh | giờ cảnh không đổi phút |
| 5 | Sao chép cả Truyện | sửa lịch bản sao không đổi bản gốc |
| 6 | Có hàng ở bảng chưa hỗ trợ | từ chối, nêu bảng |
| 7 | Tắt Lịch rồi sao lưu | vẫn mang đủ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (codec) và bộ thử; đăng ký codec ở adapter (`src-tauri/src/backup.rs`, `import_export.rs`). Không migration, không lệnh mới.

## Hợp đồng

- Cài `PackageCodec`, `RestoreCodec` theo khuôn [P-M84](P-M84-codec-goi-quan-he.md), gồm `remap_import_record` cho ID con khi Sao chép cả Truyện ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md)) và hai phương thức xem trước của [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Đối tượng: `cal_calendar` (kèm bậc, tên gọi, khu vực), `cal_event` (kèm chỗ đặt, thứ tự, lần kể). Theo Truyện: dòng thời gian, giờ của cảnh, mốc gốc.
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

- [ ] Đủ 7 ca của Bảng ca, đỏ trước khi sửa.
- [ ] Bộ thử chung của codec (chụp, phục hồi, nhập, Sao chép Truyện) đạt; kho mẫu đợt 4 đi trọn vòng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
