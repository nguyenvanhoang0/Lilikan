# P-A24 · Giữ siêu dữ liệu phiên bản ảnh trong bộ tệp v2

- **Tạo lúc** 2026-12-13 15:21 (UTC+07:00)
- **Ảnh hưởng đến** [Đặc tả 17 §7.2](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#72-định-dạng-gói-theo-lô), [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md) (đường chụp), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md) (nghiệm thu ảnh thay phiên bản) và các bên dùng bộ chụp P-A16/P-A18.
- **Bản sửa của** Không có.

- **Làn** A · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** dang_lam · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md); **Mở khóa** nghiệm thu ảnh đã thay phiên bản của P-A17

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng mục bằng `python3 tools/check_phieu_doc.py --print P-A24`. Ghi số mục đã đọc trong Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 542–587 | 667 |
| 2 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Đã chốt (13/12, TL bổ sung N6 và ảnh) › khối Ảnh đã thay phiên bản. | 74–74 | 158 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 442–482 | 442–482 | 159 |

Ngoài bảng: đọc khai báo `asset_items`, `asset_versions`, `asset_objects` trong DDL và bộ thử chụp ảnh có sẵn của P-A15.

## Mục tiêu

Gói chụp từ cùng snapshot giữ đủ siêu dữ liệu cho từng phiên bản ảnh. Ví dụ: mục A tạo ở 10 với PNG hash H1, thay bằng JPEG hash H2 ở 30 → kê khai có cả hai hash. Bản ghi hiện hành giữ giờ tạo mục 10, giờ tạo phiên bản 2 là 30. Bản ghi lịch sử giữ MIME PNG của H1 và giờ tạo phiên bản 1.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs`, chỉ `collect_assets`, và bộ thử chụp gói trong `package/tests/`. P-A16 đang sửa nguồn mốc trong cùng tệp. Người gộp sau cập nhật nhánh theo `main` và chạy lại ca chụp của hai phiếu. A17 đọc các trường mới ở đường dựng của mình.

## Hợp đồng

Mở rộng bản ghi hiện có theo Đặc tả 17 §7.2. Bên ghi thêm `version_created_utc_ms` và `first_seen_utc_ms` vào `asset`, thêm `mime` và `first_seen_utc_ms` vào `asset_version`. Lấy MIME và mốc thấy đầu từ `asset_objects` theo đúng SHA-256. Giữ `format_version=2`, `codec_version=1`, đường dẫn, tập tệp, mã lỗi và khóa hash. Bên đọc P-A15 vẫn nhận gói v2 cũ. Quy tắc nạp gói cũ thuộc P-A17.

## Miền hỗ trợ

Trong miền: gói v2 do Lilikan chụp từ Workspace có ảnh hiện hành và ảnh lịch sử, gồm cả các phiên bản dùng chung hash. Ngoài miền: tạo metadata cho gói cũ đã thiếu dữ kiện, nhập vào kho có sẵn, sửa schema hay biến đổi byte ảnh.

## Nghiệm thu

- [ ] Nạp ảnh PNG đời 1 và ảnh JPEG đời 2 cùng ID, hai hash khác nhau và giờ tạo khác nhau. Chụp từ Workspace, mở bằng bộ đọc gói thật, so đúng từng trường mới với giá trị ghi trong SQLite và kiểm SHA-256 của cả hai tệp.
- [ ] Hai bản ghi tham chiếu cùng hash → một tệp ảnh trong kê khai và metadata theo hash trùng nhau. Chụp lại cùng snapshot cho cùng byte các lô.
- [ ] Gói D03 v2 cũ vẫn đọc được. Bàn giao hợp đồng trường cho P-A17 và công bố kết quả các bộ thử chụp sẵn có.

## Bàn giao

(Người làm điền khi xong)
