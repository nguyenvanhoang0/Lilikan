# P-A44 · Đối tượng ngoài gói khi nạp: dòng giữ chỗ và nối lại

- **Tạo lúc** 2026-12-19 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [P-M34](P-M34-codec-goi-wiki.md) ca 12, 14 (#399, chờ phiếu này), [P-M35](P-M35-codec-goi-timeline.md) ca 5d, [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md), mọi codec có ref trỏ đối tượng ngoài phạm vi gói.
- **Bản sửa của** Không có. Từ chốt TL trên #399 (19/12 16:14): ca 12, 14 của P-M34 dừng vì ref Wiki trỏ đối tượng không có trong gói cần một dòng `objects` giữ chỗ do N1 ghi, mà N1 chưa có ca dùng này. `objects.presence` đã có `outside_package` (`0001_n1_kho.sql:55`). Chủ dự án đồng ý 19/12 16:29. Sửa 19/12 theo mô phỏng #427, chủ dự án đồng ý 19:40 (mục Chốt 19/12). Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15. Sửa 20/12 theo mô phỏng [#436](https://github.com/nguyenvanhoang0/Lilikan/pull/436), chủ dự án đồng ý 08:37 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** ca 12, 14 của P-M34; ca 5d của P-M35

## Mục lục đọc

**10 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A44`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 534 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 45–69 | 45–69 | 184 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 94–139 | 94–139 | 244 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 67–148 | 67–148 | 244 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/object_registry.rs` | dòng 44–168 | 44–168 | 366 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 296–405 | 296–405 | 331 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 144–230 | 144–230 | 275 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 210–315 | 210–315 | 314 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 59–67 | 59–67 | 26 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 73–157 | 73–157 | 253 |

## Mục tiêu

Hồ sơ Hạnh ở Truyện A có ref tới hồ sơ Z của Truyện B. Sao lưu Truyện A rồi phục hồi vào kho mới: có dòng `objects` Z (đúng ID, đúng loại, `presence = 'outside_package'`), ref của Hạnh trỏ Z, có việc Cần xử lý theo P-M34. Sau đó nhập gói Truyện B (có Z thật): dòng Z được nạp đúng chủ sở hữu và trở thành `present`, ref cũ nối vào Z, không có đích thứ hai.

## Bất biến

1. N1 cung cấp cho codec một ca dùng ghi trong giao dịch nạp: **đảm bảo đối tượng ngoài gói** (ID, loại, phạm vi nguồn nếu kho đích có) → dòng `objects` với `presence = 'outside_package'`, hoặc `lifecycle = 'purged_stub'` khi gói ghi đối tượng đã dọn hẳn. Phạm vi nguồn chưa có trong kho đích thì `owner_scope_id` để trống. Codec không tự ghi `objects`. **Hạ thành `purged_stub`** (ghi lại hành vi mã đã gộp #464, sửa 20/12 19:26): dòng giữ chỗ `outside_package`, `active` gặp một lượt nạp sau khai cùng ID đã dọn thì thành `purged_stub` và không bao giờ về `active` (Bất biến 4); dòng `purged_stub` không đổi ngược lại khi gói sau khai ID đó còn sống. P-A37 ca 4b dựa vào hành vi này.
2. Kho đích đã có đối tượng cùng ID đúng loại (`present`): dùng lại, không đổi. Cùng ID khác loại: `db.integrity`, rollback.
3. **Nối lại:** nạp đối tượng thật sau đó (nhập hay dựng lại) cùng ID và loại thì cập nhật đúng dòng giữ chỗ: `presence = 'present'`, `owner_scope_id`, thời điểm theo nguồn (không đổi `owner_part`: trigger `objects_kind_fixed` chặn; `owner_part` của gói khác dòng giữ chỗ thì `db.integrity`); không tạo dòng thứ hai, mọi ref đã trỏ dòng đó giữ nguyên.
4. Xem trước nhập (`import/preview.rs`) và bước ghi dùng chung **ba trạng thái** của một ID đúng loại ở kho đích: **có** (`presence = 'present'`, không `purged_stub`); **giữ chỗ nối lại được** (`outside_package`, `active`); **đã dọn** (`purged_stub`: không ghi, biên nhận `keep_local`, mọi bản ghi mô-đun có ID đó bị bỏ như mục `keep_local`). Không có dòng thì là mới. P-A37 dùng cùng ba trạng thái (sửa 20/12).
5. Đếm, tìm và danh sách của các mô-đun không thấy dòng giữ chỗ như đối tượng thường (mặc định của truy vấn hiện có đã lọc `presence = 'present'` thì giữ; chỗ chưa lọc ghi vào Bàn giao).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phục hồi | Z giữ chỗ `outside_package`, ref trỏ Z |
| 2 | Như ca 1, nhập gói B sau | Z thành `present` đúng chủ, ref giữ, một dòng Z |
| 3 | Gói ghi Z đã dọn hẳn | Z `purged_stub` |
| 4 | Kho đích đã có Z đúng loại | dùng lại, không đổi |
| 5 | Kho đích có Z khác loại | `db.integrity`, rollback |
| 6 | Xem trước nhập gói A vào kho có Z giữ chỗ | Z tính là chưa có, giống bước ghi |
| 7 | Hai lượt nạp cùng giữ chỗ Z | một dòng Z |
| 8 | Phạm vi nguồn của Z có ở kho đích | `owner_scope_id` đặt đúng |
| 9 | Nối lại Z với `owner_part` khác dòng giữ chỗ | `db.integrity`, rollback |
| 10 | Kho có Z `purged_stub`, nhập gói B có Z thật | giữ `purged_stub`; xem trước nêu lý do; biên nhận `keep_local` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (ca dùng giữ chỗ trong `package/` hoặc `import/`, nối lại ở `import/`, `rebuild/`) và bộ thử bằng codec giả. Thêm phương thức vào trait codec nếu cần thì có mặc định, codec hiện có không phải sửa.

## Hợp đồng

Không đổi lệnh, không migration (`outside_package`, `purged_stub` đã có). Mã lỗi có sẵn.

**Chốt 19/12** (mô phỏng [#427](https://github.com/nguyenvanhoang0/Lilikan/pull/427), chủ dự án đồng ý 19:40):

- Dấu đã dọn ngoài gói: `lifecycle = 'purged_stub'`, `presence = 'outside_package'` (phân biệt với xóa vĩnh viễn trong kho). Dấu `purged_stub` không được nối lại thành `active`; chỉ dòng `presence = 'outside_package'` với `lifecycle = 'active'` mới nối lại.
- Hàm giữ chỗ ở `object_registry.rs` cạnh `create_object`: `owner_part` tra `OBJECT_OWNERS` như `create_object` (loại lạ trả `input.invalid`); thời điểm do bên gọi truyền; lượt sau thấy phạm vi đã có thì cập nhật `owner_scope_id` từ `NULL` sang phạm vi đó, không ghi đè giá trị khác `NULL`.
- Đường nhập tự nối lại dòng giữ chỗ khi gói mang đối tượng thật, không cần `ImportDecision`, biên nhận ghi `take_incoming`. Phép so dòng `object` (`import/apply.rs:361-425`) và hòa giải dùng **hàm mới trả trạng thái dòng** (`kind`, `owner_part`, `lifecycle`, `presence`); không sửa thẳng `object_exists` vì `records.rs:300, 337` dùng nó để tạo bù dòng `objects` (sửa mù sẽ chèn đè dòng giữ chỗ) (sửa 20/12).
- Ca 5: ca dùng giữ chỗ và đường nhập trả `db.integrity`; đường dựng lại giữ quy ước đổi thành `io.unreadable` (`rebuild/payload.rs:108-113`).
- Chỗ truy vấn mô-đun chưa lọc `presence` chỉ ghi vào Bàn giao, không sửa ngoài `n1_vault/`.

**Sửa 19/12 20:38** (báo cáo 16:30 #409, chủ dự án đồng ý): gói B mang Z thật mà kho đích có Z ở dạng `purged_stub` (đã dọn trong kho): giữ `purged_stub`, bỏ Z của gói kèm lý do; xem trước nêu Z «đã xóa vĩnh viễn ở kho này», biên nhận ghi `keep_local`. Không đưa dấu đã dọn về `active`.

**Chốt 20/12** (mô phỏng [#436](https://github.com/nguyenvanhoang0/Lilikan/pull/436), chủ dự án đồng ý 08:37):

- `ImportMatch` thêm trường trạng thái riêng (ví dụ `local_state`: `present`, `placeholder`, `purged`), không dùng `conflict`, để xem trước nêu «đã xóa vĩnh viễn ở kho này» mà không lẫn với xung đột định danh cần tác giả chọn.
- Mọi dòng `lifecycle = 'purged_stub'` (cả `presence = 'present'` lẫn `'outside_package'`) đều giữ nguyên, biên nhận `keep_local`; không bao giờ về `active`.
- Kiểm `kind`, `owner_part` trước: lệch thì `db.integrity` ngay cả khi dòng là `purged_stub`; khớp mới áp `keep_local`.
- Ca 9 (lệch `owner_part`) theo quy ước ca 5: nhập và giữ chỗ trả `db.integrity`, dựng lại đổi thành `io.unreadable`.
- Nối lại cập nhật `created_utc_ms`, `updated_utc_ms` theo nguồn (khớp `rows.verify` ở dựng lại); `owner_scope_id` đang `NULL` hoặc trùng thì đặt hoặc giữ, khác `NULL` mà khác nguồn thì `db.integrity`.
- Đường dựng lại (`rebuild/payload.rs:123, 172`) cũng nối lại dòng giữ chỗ: không `INSERT` đè, không so `owner_scope_id` khi dòng giữ chỗ còn `NULL`.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Giữ chỗ, nối lại, xem trước khớp bước ghi
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt. Ca 4 và kết quả đầu mút còn thiếu của ca 6 là hồi quy xanh trên mã cũ theo xác nhận kế hoạch.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #464, Hà Đạt vòng 1, CI 5/5, gộp 5885991 20/12).
  Kiểm tại chỗ ghi ở Bàn giao. Kết quả CI theo dõi trên #464.

## Không làm

Việc Cần xử lý (`wiki_ref_purged` do M2 qua N2); codec mô-đun; thứ tự nạp (P-A42).

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu, 5/5 mục tiếp tục, 10/10 mục phiếu, 1/1 mục Rust và các điều kiện trên #464. Đọc thêm chốt #409, #427, #436 và Bàn giao P-A42 để nối đường nạp nhóm. Tra quy trình Bàn giao, danh mục, SO_HUU, mẫu PR và các đoạn N1 về bộ đọc, chụp gói, dựng, biên nhận và hàng ghi để đối chiếu thứ tự và rollback. Tra bộ thử nhập nhóm, trường ngày giờ của codec Wiki và các truy vấn đọc mô-đun để đối chiếu tương thích.
- **Đã xong** N1 ghi đầu mút từ khai báo tường minh của codec đã xác thực, trong giao dịch nạp. Tái dùng dòng đúng loại/chủ, nối đúng ID với phạm vi và hai thời điểm nguồn. Xem trước dùng chung phân loại với bước ghi. Giữ hai dạng `purged_stub`, bỏ payload mô-đun và ghi `keep_local`. Nạp nhóm P-A42 hoàn tác cả thay đổi sổ khi codec lỗi. Mã tại `d0b280f`.
- **Kiểm** Mười ô Bảng ca, 15 phép thử Rust. Ca 4 và phần đầu mút còn thiếu của ca 6 hồi quy xanh trên mã cũ. Các ô còn lại đỏ trên mã cũ ở hành vi đích. Kiểm thêm thử lại sau lỗi cuối lô và lượt nạp lại khi phạm vi nguồn đã có. Rust fmt, clippy, test, SQLite, hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check đạt tại chỗ. Dùng môi trường đã dựng vì cache mặc định chỉ đọc. Lượt kiểm nhanh chạy chồng build lỗi mở tiến trình con, bộ đầy đủ chạy riêng. CI theo dõi trên #464.
- **Còn mở** P-M34 và các codec phụ thuộc nối điểm mở rộng. `linked_profiles` trong `m02_wiki/wiki_reader.rs` kiểm vòng đời nhưng thiếu lọc `presence` khi liệt kê liên kết.
- **Tiêu hao** 2 phiên. Công cụ phiên không cung cấp số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Nếu cùng lô codec vừa đánh dấu đã dọn vừa mang bản ghi thật cho một ID, có cần hỗ trợ dạng này sau không? Hiện hai mô tả trái nhau trong lô trả `io.unreadable`.
