# P-A43 · Định danh bản ghi trong gói theo loại

- **Tạo lúc** 2026-12-19 16:40 (UTC+07:00)
- **Ảnh hưởng đến** đọc, dựng lại và nhập gói của N1; [P-M32](P-M32-codec-y-tuong-trong-goi.md) (#394, chờ phiếu này), mọi codec mô-đun có đối tượng mang cùng UUID với revision thân.
- **Bản sửa của** Không có. Chặn B1 của #354, chuyển sang P-M32 rồi tách khỏi P-M32 theo chốt TL trên #394 (19/12 14:24). Ý tưởng tạo qua M1 có ID ý tưởng trùng UUID với revision thân do cùng thao tác tạo; `package/reader/references.rs:31-35` gom mọi `"id"` vào một tập nên từ chối gói với `records/: Duplicate ID`. Chủ dự án đồng ý 19/12 16:29.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** —; **Mở khóa** P-M32

## Mục lục đọc

**3 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A43`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/references.rs` | dòng 1–120 | 1–120 | 355 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 45–62 | 45–62 | 134 |
| 3 | `docs/phieu/P-M32-codec-y-tuong-trong-goi.md` | Bất biến | 25–31 | 175 |

## Mục tiêu

Ý tưởng X tạo qua M1: `idea` X và `doc_revision` thân của X cùng UUID u. Sao lưu Truyện A có X rồi phục hồi vào kho mới: gói đọc được, X và revision thân đều có đủ, cùng UUID u như kho gốc. Hiện gói bị từ chối trước khi công bố.

## Bất biến

1. **Không gian định danh theo bảng đích.** Các bản ghi có dòng trong `objects` (`library`, `story`, `context`, `volume`, `chapter`, `doc`, `asset`, `doc_version` và đối tượng mô-đun có dòng sổ) dùng chung khóa `objects.object_id`. Hai đối tượng khác nhau trùng UUID vẫn trả `io.unreadable` «Duplicate ID». Bản ghi như `doc_revision` dùng không gian riêng theo loại.
2. Tham chiếu giải theo loại đích ghi trong bản ghi (ví dụ `body_revision_id` tra trong `doc_revision`), không theo tập ID chung. Tham chiếu bắt buộc không giải được vẫn là `io.unreadable`.
3. Áp như nhau ở đọc gói, dựng lại và nhập (cả đường Copy có đổi ID của P-A25): ánh xạ ID của lượt nhập lập theo cặp (loại, ID), không theo ID trơn.
4. Không đổi định dạng gói, không migration. Chỉ nới phép kiểm trùng thì chưa đủ (ánh xạ nhập vẫn dựa trên UUID trơn).

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phục hồi | đọc được, X và revision thân cùng u |
| 2 | Như ca 1, nhập vào kho khác, chọn Copy cả Ý tưởng và Doc thân có ID riêng | X′ và revision thân mới có ID khác nhau, tham chiếu thân trỏ đúng revision mới |
| 3 | Hai bản ghi `doc_revision` cùng ID | `io.unreadable` «Duplicate ID» |
| 4 | Một `doc` và một `idea` cùng ID | `io.unreadable` «Duplicate ID» (cùng `objects`) |
| 5 | `body_revision_id` trỏ UUID chỉ có ở một `idea` | `io.unreadable`, tham chiếu không giải được |
| 6 | Gói D03 cũ | đọc như cũ (hồi quy) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/reader/` và bộ đọc nối các lô với codec, `package/snapshot.rs` theo bổ sung của TL, `import/` (ánh xạ ID), `rebuild/` (dùng chung quy tắc tạo dòng sổ), và bộ thử. Codec khai báo loại đích cho trường tham chiếu qua phương thức mặc định. Bộ thử dùng codec giả có đối tượng mang cùng UUID với revision. Ca dùng M1 thật nghiệm thu ở P-M32.

## Hợp đồng

Không đổi lệnh, mã lỗi, định dạng gói.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Không gian định danh theo bảng, ánh xạ theo (loại, ID)
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Sáu ca của Bảng ca đạt. Ca 1, 2 và 5 đỏ trước khi sửa, ca 3, 4 và 6 là hồi quy.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec mô-đun; thứ tự nạp (P-A42); đối tượng ngoài gói (P-A44).

## Bàn giao

- **Đã đọc** 12/12 mục Bắt đầu + 3/3 mục phiếu + 1/1 mục Rust + 5/5 mục Tiếp tục. Đọc thêm mẫu PR, khung Bàn giao và danh sách tự duyệt để kết phiên. Đối chiếu #394, #423, #426, hai quyết định trên #428 và Điểm nối P-A25. Tra danh mục và DDL cho kiểu đích. Đọc các đoạn `package/{reader.rs,codecs.rs,snapshot.rs}` và `rebuild/{payload.rs,restore.rs}` cho luồng gói, `import/{apply.rs,preview.rs,reconcile.rs,records.rs,resume.rs}` và `apply/receipts.rs` cho Copy và tiếp tục lượt nhập. Tra bộ thử D03 và điểm ngắt nhập để đặt ca.
- **Đã xong** Trình đọc và bộ dựng dùng chung bảng quy tắc tạo dòng `objects`. Bản chụp phân biệt loại khi kiểm bản ghi mô-đun và đầu mút. Codec giả khai báo đích `doc_revision` cho tham chiếu thân. Copy tra theo không gian và UUID, giữ kiểu `ImportRequest.decisions` và cách cấp ID của lượt nhập cũ. Codec chưa khai báo chỉ đổi tham chiếu cũ khi UUID xác định duy nhất một đích.
- **Kiểm** Ca 1, 2 và 5 đỏ trên mã cũ tại trình đọc hoặc hòa giải. Ca 3, 4 và D03 là hồi quy. Ca 2 đã chạm điểm ngắt ở lô mô-đun, mở lại kho và kiểm cùng revision thân đã commit. Bộ Rust, kiểm tài liệu và hợp đồng, ba lệnh `pnpm` và mọi `tools/check_*.py` đạt. CI hiện trên [PR #428](https://github.com/nguyenvanhoang0/Lilikan/pull/428).
- **Còn mở** P-M32 chạy lại B1 với M1 thật. Theo dõi CI trên PR.
- **Tiêu hao** Hai phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

Nếu người dùng cần chọn riêng giữa hai bản ghi cùng UUID đều ngoài `objects`, đề nghị chốt ở phiếu hợp đồng sau. Với yêu cầu chỉ có UUID như hiện nay, lượt nhập báo `conflict.state` khi đích của quyết định không rõ.
