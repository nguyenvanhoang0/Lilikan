# P-M14 · Nạp hồ sơ Wiki: dòng sổ có sẵn và bộ đọc chặt

- **Tạo lúc** 2026-12-13 23:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md), hàm `load_wiki_profile` và `WikiProfileRecord` trong `m02_wiki/restore.rs`; [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md) dùng cùng hai tên này.
- **Bản sửa của** [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md): phần chủ dự án chốt ngày 13/12 sau duyệt vòng 1 mà #210 chưa kịp cài.

- **Làn** D · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** dang_lam · **Nhận** Codex (Nam349256)
- **Cần có trước** [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md); **Mở khóa** không chặn ca 1 của P-A17, chỉ cần xong trước khi A17 nạp vào Workspace đã có dòng sổ

## Mục lục đọc

**3 mục · khoảng 700 chữ.** In đúng mục bằng `python3 tools/check_phieu_doc.py --print P-M14`. Ghi số mục đã đọc trong Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M13-nap-ho-so-wiki-tu-goi-v2.md` | Đã chốt (13/12, TL sau duyệt vòng 1 #210) | 38–42 | 168 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/restore.rs` | dòng 1–83 | 1–83 | 269 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/restore/tests.rs` | dòng 41–135 | 41–135 | 302 |

Ngoài bảng: đọc `create_object` của N1 (`object_registry.rs`) và bảng `objects` trong DDL.

## Mục tiêu

Hoàn thiện hai chỗ của P-M13 đã được chủ dự án chốt nhưng chưa nằm trong mã. Một, dòng sổ `objects` đã có thì hàm nạp dùng lại thay vì lỗi trùng khóa. Hai, `WikiProfileRecord` chỉ dựng được qua `from_package_record`. Ví dụ: `objects` đã có dòng ID đuôi `0021`, `kind=wiki_profile`, phạm vi đúng → nạp thành công, dòng sổ giữ nguyên, `wiki_profiles` có dòng giờ tạo 1, cập nhật 7.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/restore.rs` và `restore/tests.rs`. Không đổi chữ ký công khai `from_package_record` và `load_wiki_profile`, lệnh, schema, định dạng gói hay API của P-M02. Không sửa `n1_vault`: chỉ đọc dòng sổ bằng SQL đọc trong giao dịch của bên gọi, ghi dòng mới vẫn qua `create_object`.

## Hợp đồng

- Dòng sổ chưa có: như P-M13 (`create_object` với giờ tạo nguồn ở cả hai mốc).
- Dòng sổ đã có: khớp `kind` và `owner_scope_id` thì dùng lại, không đổi dòng sổ, kể cả `archived`; khác loại hoặc phạm vi thì `db.integrity` và giao dịch của bên gọi rollback, 0 thay đổi.
- `Deserialize` không còn là đường công khai tới `WikiProfileRecord`: mọi bản ghi đi qua `from_package_record` (kiểm `kind`, `codec_version`, trường bắt buộc). Cách làm do người làm chọn, miễn không thêm API công khai mới.

## Miền hỗ trợ

Trong miền: bản ghi Wiki cơ bản v1 trên Workspace mới của A17, phạm vi sở hữu hợp lệ, dòng sổ có sẵn là của chính hồ sơ đó hoặc của loại/phạm vi khác. Ngoài miền: xem trước và hợp nhất hồ sơ ở kho đã có (P-A18), codec lạ, trường linh hoạt.

## Nghiệm thu

- [ ] Dòng sổ có sẵn khớp loại và phạm vi (kể cả `archived`) → dùng lại, không đổi dòng sổ. Giờ tạo 1, cập nhật 7 → `objects` = (1, 1), `wiki_profiles` = (1, 7).
- [ ] Dòng sổ có sẵn khác loại hoặc khác phạm vi → `db.integrity`, 0 thay đổi ở cả `objects`, `wiki_profiles`, `wiki_profile_types` sau rollback.
- [ ] Ca giờ tạo khác giờ cập nhật và ca tiêu đề dạng NFD đi qua `from_package_record` rồi nạp, đọc lại giữ đúng từng chuỗi và số.
- [ ] Không còn đường dựng `WikiProfileRecord` từ JSON không qua kiểm `kind` và `codec_version`, có ca thử.

## Bàn giao

Người làm điền khi xong theo `docs/quy-trinh/phien-code.md`.
