# P-M96 · Gói sao lưu mang thang cấp bậc và cây kỹ năng

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói; [P-E36](P-E36-lenh-tauri-quan-he.md).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 6. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Tên hàm đổi ID con sửa 29/12 theo mô phỏng [#1075](https://github.com/nguyenvanhoang0/Lilikan/pull/1075). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 10.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M84](P-M84-codec-goi-quan-he.md) ([P-M55](P-M55-cay-ky-nang.md) đã gộp #1071); **Mở khóa** lệnh ghi bậc và kỹ năng ở [P-E36](P-E36-lenh-tauri-quan-he.md)

## Mục lục đọc

**3 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M96`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M84-codec-goi-quan-he.md` | dòng 28–75 | 28–75 | 1.098 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0005_rank_holdings.sql` | dòng 1–32 | 1–32 | 184 |
| 3 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 150–286 | 150–286 | 776 |

## Mục tiêu

Truyện có hệ «Cảnh giới tu luyện», Hạnh giữ Trúc Cơ từ Chương 5, và cây «Kiếm thuật». Sao lưu rồi phục hồi: tra bậc và kỹ năng tại Chương 7 ra như cũ. Nay [P-M84](P-M84-codec-goi-quan-he.md) từ chối sao lưu Truyện này.

## Bất biến

1. Phục hồi vào kho trống rồi chụp lại ra gói giống từng byte phần `m03_rel`.
2. «Lấy bản gói» cho một hệ thay các bậc của hệ đó; bậc, kỹ năng ở kho còn được dùng mà gói không có thì **ở lại**, như ca 13, 14 của [P-M86](P-M86-codec-goi-menh-de.md).
3. Sao chép cả Truyện cấp ID mới cho hệ, bậc, cây, kỹ năng, lần giữ; mọi tham chiếu trong bản sao trỏ vào bản sao.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Nhập lại cùng gói | không nhân đôi, không đổi |
| 3 | Lấy bản gói khi kho có bậc, kỹ năng đang dùng mà gói đã bỏ | bậc, kỹ năng đó ở lại, không mất lần giữ |
| 4 | Sao chép cả Truyện | hai bản độc lập: sửa bậc bản sao không đổi bản gốc |
| 5 | Người giữ là hồ sơ đã gộp | ID hiện hành sau phục hồi như trước |
| 6 | Hệ, cây đang Lưu trữ | phục hồi vẫn ở Lưu trữ |
| 7 | Tắt `wiki.stat` rồi sao lưu | vẫn mang đủ |
| 8 | Lấy bản gói cho Hạnh, giữ hệ ở kho; lần giữ trong gói trỏ bậc kho không có | `conflict.state` nêu hệ, không ghi gì |
| 9 | Như ca trên với cây kỹ năng, gồm kỹ năng làm điều kiện | như trên, nêu cây |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (codec) và bộ thử; đăng ký codec ở adapter (`src-tauri/src/backup.rs`, `import_export.rs`). Không migration, không lệnh mới.

## Hợp đồng

- Cài `PackageCodec`, `RestoreCodec` theo khuôn [P-M84](P-M84-codec-goi-quan-he.md), đổi ID con khi Sao chép cả Truyện ngay trong `load_import`, so lại ở `verify_import`, dùng `copy_origin` như `m02_wiki/package/copies.rs` ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md)) và hai phương thức xem trước của [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Hai loại đối tượng mới: `rel_rank_system` (kèm các bậc), `rel_skill_tree` (kèm kỹ năng, điều kiện). Lần giữ bậc và kỹ năng đã học theo quyết định của **người giữ**, như Bất biến 5 của [P-M85](P-M85-codec-goi-du-kien-theo-moc.md).
- Bỏ chỗ từ chối của [P-M84](P-M84-codec-goi-quan-he.md); gói cũ không có hai loại này vẫn nhập được.
- Mã bậc, mã kỹ năng chữ cũ giữ nguyên.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20 hệ, 300 kỹ năng, 5.000 lần giữ.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử chung của codec (chụp, phục hồi, nhập, Sao chép Truyện) đạt; kho mẫu đợt 4 đi trọn vòng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri; giao diện.

## Bàn giao

Điền trước khi mở PR.
