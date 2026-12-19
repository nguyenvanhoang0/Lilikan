# P-A44 · Đối tượng ngoài gói khi nạp: dòng giữ chỗ và nối lại

- **Tạo lúc** 2026-12-19 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [P-M34](P-M34-codec-goi-wiki.md) ca 12, 14 (#399, chờ phiếu này), [P-M35](P-M35-codec-goi-timeline.md) ca 5d, [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md), mọi codec có ref trỏ đối tượng ngoài phạm vi gói.
- **Bản sửa của** Không có. Từ chốt TL trên #399 (19/12 16:14): ca 12, 14 của P-M34 dừng vì ref Wiki trỏ đối tượng không có trong gói cần một dòng `objects` giữ chỗ do N1 ghi, mà N1 chưa có ca dùng này. `objects.presence` đã có `outside_package` (`0001_n1_kho.sql:55`). Chủ dự án đồng ý 19/12 16:29.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** ca 12, 14 của P-M34; ca 5d của P-M35

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A44`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 534 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 45–62 | 45–62 | 134 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–125 | 25–125 | 457 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 20–60 | 20–60 | 141 |

## Mục tiêu

Hồ sơ Hạnh ở Truyện A có ref tới hồ sơ Z của Truyện B. Sao lưu Truyện A rồi phục hồi vào kho mới: có dòng `objects` Z (đúng ID, đúng loại, `presence = 'outside_package'`), ref của Hạnh trỏ Z, có việc Cần xử lý theo P-M34. Sau đó nhập gói Truyện B (có Z thật): dòng Z được nạp đúng chủ sở hữu và trở thành `present`, ref cũ nối vào Z, không có đích thứ hai.

## Bất biến

1. N1 cung cấp cho codec một ca dùng ghi trong giao dịch nạp: **đảm bảo đối tượng ngoài gói** (ID, loại, phạm vi nguồn nếu kho đích có) → dòng `objects` với `presence = 'outside_package'`, hoặc `lifecycle = 'purged_stub'` khi gói ghi đối tượng đã dọn hẳn. Phạm vi nguồn chưa có trong kho đích thì `owner_scope_id` để trống. Codec không tự ghi `objects`.
2. Kho đích đã có đối tượng cùng ID đúng loại (`present`): dùng lại, không đổi. Cùng ID khác loại: `db.integrity`, rollback.
3. **Nối lại:** nạp đối tượng thật sau đó (nhập hay dựng lại) cùng ID và loại thì cập nhật đúng dòng giữ chỗ: `presence = 'present'`, `owner_scope_id`, `owner_part`, thời điểm theo nguồn; không tạo dòng thứ hai, mọi ref đã trỏ dòng đó giữ nguyên.
4. Xem trước nhập (`import/preview.rs`) và bước ghi dùng cùng điều kiện coi là «có ở kho đích»: đúng ID, đúng loại, `presence = 'present'`, `lifecycle <> 'purged_stub'`.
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

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (ca dùng giữ chỗ trong `package/` hoặc `import/`, nối lại ở `import/`, `rebuild/`) và bộ thử bằng codec giả. Thêm phương thức vào trait codec nếu cần thì có mặc định, codec hiện có không phải sửa.

## Hợp đồng

Không đổi lệnh, không migration (`outside_package`, `purged_stub` đã có). Mã lỗi có sẵn.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Giữ chỗ, nối lại, xem trước khớp bước ghi
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Tám ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc Cần xử lý (`wiki_ref_purged` do M2 qua N2); codec mô-đun; thứ tự nạp (P-A42).

## Bàn giao
