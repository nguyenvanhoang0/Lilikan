# P-M13 · Nạp hồ sơ Wiki cơ bản từ gói v2

- **Tạo lúc** 2026-12-13 10:21 (UTC+07:00)
- **Ảnh hưởng đến** [P-A17, ca 1](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md#bảng-ca), cung cấp hàm nạp hồ sơ mẫu trong giao dịch dựng kho.
- **Bản sửa của** Không có.

- **Làn** D · **Bước** Đợt 2 (2b) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** xong · **Nhận** Nam349256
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
- **Dòng sổ đã có do A17 nạp** (dùng lại dòng khớp `kind` và `owner_scope_id`, giữ nguyên kể cả `archived`; khác loại hoặc phạm vi → `db.integrity`, rollback) và **hai Nên sửa của vòng 1** (`Deserialize` công khai đi qua `from_package_record`; ca có giờ tạo khác giờ cập nhật và tiêu đề NFD): chủ dự án quyết định 13/12 gộp phần nạp cơ bản đã Đạt trước, phần này **chuyển sang [P-M14](P-M14-nap-ho-so-wiki-dong-so-co-san-va-bo-doc-chat.md)** (Hạng Thẳng, S). Không còn là nghiệm thu của phiếu này.

## Nghiệm thu

- [x] Nạp hồ sơ Hạnh theo mẫu D03. Đọc `objects`, `wiki_profiles` và `wiki_profile_types` đối chiếu đúng ID, phạm vi, tên, loại và thời điểm. Wiki tắt vẫn nạp được.
- [x] Thử với phạm vi sở hữu không hợp lệ. Thử thêm ca bên gọi ngắt trước commit. Mở lại không có hồ sơ hay đối tượng nạp dở trong cả hai ca.
- [x] Bàn giao chữ ký và bản ghi tối thiểu cho P-A17. P-A17 chạy ca 1 với hàm thật qua điểm gọi do bên hợp thành cung cấp. (Đã bàn giao chữ ký và mẫu; ca 1 chạy ở P-A17.)

## Bàn giao

- **Đã đọc** 12/12 mục bước + 3/3 mục phiếu + 1/1 mục Rust. Đọc thêm phạm vi, hợp đồng và nghiệm thu của phiếu để xác định đầu ra, khung Bàn giao và danh sách duyệt L2 để tự kiểm, danh mục và sổ chủ bảng để tra mã và quyền ghi, mục liên quan trên [PR P-A17 #195](https://github.com/nguyenvanhoang0/Lilikan/pull/195) để đối chiếu điểm gọi.
- **Đã xong** `4c060ab` nạp hồ sơ Hạnh từ gói D03 trong giao dịch bên gọi, kể cả khi Wiki ở mức `off`. M2 dùng `create_object` của N1 để đăng ký ID nguồn và ghi hai bảng Wiki của mình.
- **Kiểm** Bốn ca Rust đỏ trên nền chưa có hàm nạp, xanh với mã thật. Ca ngắt chạm `vault.before_workspace_commit` sau khi thấy đủ ba dòng trong giao dịch, rồi mở lại thấy 0 dòng. Đạt `cargo fmt --check`, `cargo clippy`, `cargo test`, `quick_check.py` (6/6), `tools/check_*.py`, kiểm SQLite, hợp đồng, gói mẫu và `pnpm run check`, `lint`, `format:check` trên Linux.
- **Tự kiểm L2** Đã rà mọi quyết định của phiếu và phần Wiki của P-A17. Các ca đỏ kiểm đúng nguyên nhân và biên giao dịch. Xử lý ở đường nạp dùng chung. Hành vi của M2 đã phủ, ca dựng kho toàn tuyến còn ở P-A17.
- **Còn mở** P-A17 nối `RestoreCodec::validate` qua `m02_wiki::WikiProfileRecord::from_package_record(&Value) -> Result<WikiProfileRecord, AppError>` và gọi `m02_wiki::load_wiki_profile(&Transaction<'_>, &WikiProfileRecord) -> Result<(), AppError>` cho mỗi bản ghi sau khi nạp phạm vi, rồi chạy ca 1.
- **Tiêu hao** Hạn mức 5 giờ trước → sau chưa có số đo, 1 phiên, đỉnh ngữ cảnh chưa có số đo.

Bản ghi tối thiểu cho P-A17

```json
{"kind":"wiki_profile","codec_version":1,"id":"00000000-0000-0000-0000-000000000021","owner_scope_id":"00000000-0000-0000-0000-000000000010","title":"Hạnh","profile_type":"character","created_utc_ms":1,"updated_utc_ms":1}
```

**Câu hỏi cho chủ dự án** Khi hai mốc nguồn khác nhau, sổ `objects` có cần mang mốc cập nhật nguồn không? `wiki_profiles` giữ đủ hai mốc, sổ khởi tạo từ mốc tạo theo API N1 hiện có.
