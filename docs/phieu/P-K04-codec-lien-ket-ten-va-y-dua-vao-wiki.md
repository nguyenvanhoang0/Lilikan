# P-K04 · Gói sao lưu mang liên kết tên trong bản văn và ý đã đưa vào Wiki

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md), [P-M94](P-M94-dua-y-tuong-vao-wiki.md), [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md); **Mở khóa** [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md)

## Mục lục đọc

**3 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K04`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–64 | 32–64 | 861 |
| 2 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 34–71 | 34–71 | 832 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 1–120 | 1–120 | 300 |

## Mục tiêu

Chương 12 có ba tên đã xác nhận, một tên từ chối, và một ý đã đưa vào hồ sơ. Phục hồi vào kho trống: ba tên vẫn trỏ đúng hồ sơ, tên từ chối không hỏi lại, ý vẫn ghi «Đã đưa vào Wiki».

## Bất biến

1. Phục hồi rồi chụp lại ra giống từng byte.
2. Liên kết không bao giờ trỏ hồ sơ hay ý của Truyện khác sau khi Sao chép.
3. Thiếu ý hoặc hồ sơ ở gói chọn phần: bỏ đúng hàng đó, báo số lượng ở xem trước. Hàng **từ chối** vốn không có hồ sơ thì giữ, không tính là thiếu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Sao chép cả Truyện | liên kết trỏ hồ sơ của bản sao |
| 3 | Giữ bản máy cho Doc, lấy bản gói cho hồ sơ | neo tìm lại; mất thì ghi mất |
| 4 | Xuất một Truyện có ý thuộc Thư viện | hàng đưa ý bị bỏ, có báo |
| 5 | Gói cũ không có hai bảng | nhập như trước |
| 6 | Hồ sơ đích đã gộp | theo chuyển hướng |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (codec) và bộ thử; đăng ký codec ở adapter (`src-tauri/src/backup.rs`, `import_export.rs`). Không migration, không lệnh mới.

## Hợp đồng

- Cài `PackageCodec`, `RestoreCodec` theo khuôn [P-M84](P-M84-codec-goi-quan-he.md), gồm `remap_import_record` cho ID con khi Sao chép cả Truyện ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md)) và hai phương thức xem trước của [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Thêm `wiki_text_links`, `wiki_adoptions` cùng neo của chúng vào codec sẵn có của M2; tăng `codec_version` chỉ khi bản cũ đọc sai.
- Nhập khi Doc giữ bản máy khác revision: neo tìm lại trên bản máy; không thấy thì liên kết ở trạng thái mất, không bỏ hàng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20.000 liên kết.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đủ 6 ca của Bảng ca, đỏ trước khi sửa.
- [ ] Bộ thử chung của codec (chụp, phục hồi, nhập, Sao chép Truyện) đạt; kho mẫu đợt 4 đi trọn vòng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
