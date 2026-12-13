# P-M13 · Nạp hồ sơ Wiki cơ bản từ gói v2

- **Tạo lúc** 2026-12-13 10:21 (UTC+07:00)
- **Ảnh hưởng đến** [P-A17, ca 1](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md#bảng-ca), cung cấp hàm nạp hồ sơ mẫu trong giao dịch dựng kho.
- **Bản sửa của** Không có.

- **Làn** D · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-D03](P-D03-mau-vong-sqlite-bo-tep.md), [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md); **Mở khóa** nghiệm thu ca 1 P-A17

## Mục lục đọc

**3 mục · khoảng 1.100 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-M13`. Ghi «Đã đọc 3/3» vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/mau-bo-tep/README.md` | Đối chiếu gói Truyện với SQLite | 7–38 | 395 |
| 2 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Đã chốt (13/12, TL sau duyệt kế hoạch #195) | 64–70 | 462 |
| 3 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 7–44 | 7–44 | 228 |

Ngoài bảng: đọc bản ghi duy nhất trong `mau-bo-tep/goi-truyen/records/modules/wiki/000001.jsonl` và chữ ký `object_registry::create_object` của N1.

## Mục tiêu

M2 nạp đúng bản ghi `wiki_profile` phiên bản codec 1 của gói mẫu D03 trong giao dịch dựng kho do A17 mở. Ví dụ: Hạnh, ID đuôi `0021`, nhãn `character`, giờ tạo/cập nhật 1 → giữ đúng các giá trị và phạm vi, kể cả khi Wiki đang tắt.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/`: hàm nạp cơ bản và bộ thử, khai báo trong `mod.rs`. Làm trong mô-đun riêng để P-M02 tiếp tục phần từ điển trường. Người gộp sau đưa `main` vào nhánh nếu hai bên cùng thêm khai báo. M2 ghi bảng của M2 và gọi API N1 nếu cần tạo đối tượng cùng ID, trong giao dịch bên gọi.

## Hợp đồng

Trình kiểm nhận bản ghi `wiki_profile` v1 và kiểm trường bắt buộc của bản ghi theo D03. Hàm nạp Rust nhận `&rusqlite::Transaction<'_>` và dữ liệu bản ghi đã kiểm, trả `Result<(), AppError>`. Hàm giữ nguyên ID nguồn, không tự mở hay commit giao dịch, không bật tính năng. Chốt kiểu dữ liệu cụ thể trong Bàn giao để A17 nối ca tích hợp. Không đổi lệnh, schema, định dạng gói hay API của P-M02.

## Miền hỗ trợ

Trong miền: bản ghi Wiki cơ bản v1 trên Workspace mới của A17, có phạm vi sở hữu hợp lệ. Ngoài miền: hồ sơ ở kho đã có cần xem trước hoặc hợp nhất (P-A18), codec/tệp lạ (A17 xử lý), trường linh hoạt, lô dữ kiện theo mốc và gộp/xóa hồ sơ.

## Đã chốt (13/12, TL sau duyệt vòng 1 #210)

- **Mốc của sổ `objects`.** Dòng sổ do M13 tạo giữ `created_utc_ms = updated_utc_ms = giờ tạo` của bản ghi nguồn; giờ cập nhật nội dung hồ sơ chỉ nằm ở `wiki_profiles`. DDL chưa gán `updated_utc_ms` của sổ cho nội dung chi tiết, D03 dùng cùng giá trị ở hai mốc, nên không suy diễn thêm. Ví dụ: `wiki_profile` giờ tạo 1, giờ cập nhật 7 → `wiki_profiles = (1, 7)`, `objects = (1, 1)`.
- **Dòng sổ đã có do A17 nạp.** Nếu `objects` đã có dòng cùng ID và khớp `kind` (`wiki_profile`) cùng `owner_scope_id` của bản ghi, hàm M2 dùng lại dòng đó: không chèn, không đổi `lifecycle`, `archive_op_id`, `created_utc_ms`, `updated_utc_ms`, rồi ghi `wiki_profiles` và `wiki_profile_types`. Hồ sơ đang Lưu trữ vì thế nạp đúng trạng thái. Dòng cùng ID mà khác loại hoặc khác phạm vi → `db.integrity`, rollback, 0 thay đổi (giữ hành vi hiện có). Ví dụ: gói có `object` Hạnh `archived` và `wiki_profile` cùng ID → sau nạp vẫn `archived`, có `wiki_profiles`; dòng sổ cùng ID kind `story` → `db.integrity`.
- **Nên sửa của vòng 1 làm luôn ở vòng 2.** `Deserialize` công khai đi qua bộ kiểm `from_package_record` (kiểu dữ liệu dây riêng); ca thử có giờ tạo khác giờ cập nhật và tiêu đề NFD, kiểm cả hai cột và byte tiêu đề.
- **Vòng 2 (Hạng Thẳng, giới hạn 2).** Chỉ xét phần đổi theo mục này, hai Nên sửa trên và phần gộp `main` (xung đột `m02_wiki/mod.rs` với #174: giữ phần mới của main, thêm `mod restore;` và `pub use restore::…`).

## Nghiệm thu

- [ ] Nạp hồ sơ Hạnh theo mẫu D03. Đọc `objects`, `wiki_profiles` và `wiki_profile_types` đối chiếu đúng ID, phạm vi, tên, loại và thời điểm. Wiki tắt vẫn nạp được.
- [ ] Thử với phạm vi sở hữu không hợp lệ. Thử thêm ca bên gọi ngắt trước commit. Mở lại không có hồ sơ hay đối tượng nạp dở trong cả hai ca.
- [ ] Dòng sổ có sẵn khớp loại và phạm vi (kể cả `archived`) → dùng lại, không đổi dòng sổ; khác loại hoặc phạm vi → `db.integrity`, 0 thay đổi. Giờ tạo 1, cập nhật 7 → `objects = (1, 1)`, `wiki_profiles = (1, 7)`.
- [ ] Bàn giao chữ ký và bản ghi tối thiểu cho P-A17. P-A17 chạy ca 1 với hàm thật qua điểm gọi do bên hợp thành cung cấp.

## Bàn giao

(Người làm điền khi xong)
