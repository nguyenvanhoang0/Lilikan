# P-A43 · Định danh bản ghi trong gói theo loại

- **Tạo lúc** 2026-12-19 16:40 (UTC+07:00)
- **Ảnh hưởng đến** đọc, dựng lại và nhập gói của N1; [P-M32](P-M32-codec-y-tuong-trong-goi.md) (#394, chờ phiếu này), mọi codec mô-đun có đối tượng mang cùng UUID với revision thân.
- **Bản sửa của** Không có. Chặn B1 của #354, chuyển sang P-M32 rồi tách khỏi P-M32 theo chốt TL trên #394 (19/12 14:24). Ý tưởng tạo qua M1 có ID ý tưởng trùng UUID với revision thân do cùng thao tác tạo; `package/reader/references.rs:31-35` gom mọi `"id"` vào một tập nên từ chối gói với `records/: Duplicate ID`. Chủ dự án đồng ý 19/12 16:29.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** linhLan22
- **Cần có trước** —; **Mở khóa** P-M32

## Mục lục đọc

**3 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A43`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/references.rs` | dòng 1–120 | 1–120 | 353 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 45–62 | 45–62 | 134 |
| 3 | `docs/phieu/P-M32-codec-y-tuong-trong-goi.md` | Bất biến | 25–31 | 175 |

## Mục tiêu

Ý tưởng X tạo qua M1: `idea` X và `doc_revision` thân của X cùng UUID u. Sao lưu Truyện A có X rồi phục hồi vào kho mới: gói đọc được, X và revision thân đều có đủ, cùng UUID u như kho gốc. Hiện gói bị từ chối trước khi công bố.

## Bất biến

1. **Không gian định danh theo bảng đích.** Bản ghi có dòng trong `objects` (doc, đối tượng mô-đun có `owner_part`) dùng chung một không gian vì `objects.object_id` là khóa chính: trùng UUID giữa hai bản ghi loại này vẫn là `io.unreadable` «Duplicate ID». Bản ghi không có dòng `objects` (`doc_revision`, `doc_version`, `context`, tài nguyên, …) là duy nhất trong loại của nó.
2. Tham chiếu giải theo loại đích ghi trong bản ghi (ví dụ `body_revision_id` tra trong `doc_revision`), không theo tập ID chung. Tham chiếu bắt buộc không giải được vẫn là `io.unreadable`.
3. Áp như nhau ở đọc gói, dựng lại và nhập (cả đường Copy có đổi ID của P-A25): ánh xạ ID của lượt nhập lập theo cặp (loại, ID), không theo ID trơn.
4. Không đổi định dạng gói, không migration. Chỉ nới phép kiểm trùng thì chưa đủ (ánh xạ nhập vẫn dựa trên UUID trơn).

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phục hồi | đọc được, X và revision thân cùng u |
| 2 | Như ca 1, nhập vào kho khác, quyết định Copy | X′ và revision thân mới, tham chiếu thân trỏ đúng revision mới |
| 3 | Hai bản ghi `doc_revision` cùng ID | `io.unreadable` «Duplicate ID» |
| 4 | Một `doc` và một `idea` cùng ID | `io.unreadable` «Duplicate ID» (cùng `objects`) |
| 5 | `body_revision_id` trỏ UUID chỉ có ở một `idea` | `io.unreadable`, tham chiếu không giải được |
| 6 | Gói D03 cũ | đọc như cũ (hồi quy) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/reader/`, `import/` (ánh xạ ID), `rebuild/` nếu dùng chung tập ID, và bộ thử. Bộ thử dùng codec giả có loại đối tượng mang cùng UUID với revision; ca dùng M1 thật nghiệm thu ở P-M32.

## Hợp đồng

Không đổi lệnh, mã lỗi, định dạng gói.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Không gian định danh theo bảng, ánh xạ theo (loại, ID)
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Sáu ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 6 là hồi quy).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec mô-đun; thứ tự nạp (P-A42); đối tượng ngoài gói (P-A44).

## Bàn giao
