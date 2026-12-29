# P-A38 · Thứ tự revision của Doc giữ nguyên qua sao lưu và phục hồi

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** đọc «bản cập nhật chờ đăng» của [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), so sánh hai mốc (P-A08), mọi chỗ sắp revision sau khi dựng lại hay nhập gói.
- **Bản sửa của** Không có. Tách từ Chặn B5 của PR #332 (P-M24, dừng vá vòng 3) theo quyết định TL 18/12. Sửa 19/12 theo mô phỏng #421, chủ dự án đồng ý 19:40 (mục Chốt 19/12). Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md) đã gộp); **Mở khóa** ca B5 của P-M24

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A38`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 100–200 | 100–200 | 381 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 1–257 | 1–257 | 812 |
| 3 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Bất biến | 26–36 | 369 |

## Mục tiêu

Doc có hai revision liên tiếp r1 rồi r2 (UUID của r2 xếp trước r1). Sao lưu Toàn Thư viện rồi phục hồi: mọi phép đọc sắp revision theo thứ tự ghi trả r1 trước r2, như ở kho gốc. Trước P-A38, dựng lại gán rowid theo thứ tự bản ghi trong gói nên thứ tự đảo (B5 của #332). N4 ghi khóa bền `write_seq` trong cùng giao dịch với revision. Bản ghi `doc_revision` của gói v2 mang khóa này dưới dạng trường tùy chọn.

## Bất biến

Viết lại 19/12 19:40 theo chốt TL trên mô phỏng [#421](https://github.com/nguyenvanhoang0/Lilikan/pull/421) (giữ A08-Q1). Bản 08:50 (thứ tự dựng từ `parent_revision_id`, không thêm trường) làm đỏ ca `review_a08_q1_uses_durable_session_order_when_utc_repeats_or_moves_back` nên bỏ.

1. **Khóa thứ tự ghi bền do N4 quản lý:** mỗi revision có số thứ tự ghi (cột mới `write_seq` ở bảng revision của N4, migration mới trong thư mục chủ của N4) ghi cùng giao dịch với revision, tăng theo thứ tự ghi trong một Doc. UTC trùng hay lùi không đổi thứ tự (P-A08, A08-Q1). Ví dụ r1 ghi lúc 04:00, r2 ghi sau với giờ 02:00: r1 vẫn trước r2.
2. **Nâng cấp kho cũ:** migration gieo `write_seq` theo thứ tự đọc hiện tại của kho (thứ tự A08-Q1 đang dùng).
3. **Gói:** bản ghi `doc_revision` của gói v2 thêm trường tùy chọn `write_seq`; giữ `format_version = 2`. Phục hồi, nhập và sau `VACUUM INTO` giữ đúng thứ tự, kể cả hai revision cùng cha, UTC lùi hoặc trùng, cha đã dọn. Gói v2 cũ thiếu trường: thứ tự dự phòng theo chuỗi `parent_revision_id` trong gói; cha đã dọn hoặc hai nhánh cùng cha thì `saved_utc_ms`, rồi `revision_id`; ghi chẩn đoán giới hạn. Không dùng thứ tự bản ghi trong gói (là thứ tự UUID, `document_records.rs:36`). `write_seq` không tham gia so danh tính revision (xem trước, hòa giải), chỉ dùng để xếp.
4. **Nhập vào Doc đã có:** giữ thứ tự revision hiện hữu và thứ tự tương đối của nhóm mới nối sau; thử lại cùng lượt giữ thứ tự đã ghi.
5. **Bên đọc:** mọi chỗ sắp revision theo rowid trong N4 và `m09_pub/summary.rs` («bản cập nhật chờ đăng») dùng một hàm so thứ tự chung của N4 theo `write_seq`. `p.rowid AS checkpoint_order` giữ làm khóa phụ cục bộ khi cùng revision.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | r1 04:00 rồi r2 02:00, sao lưu và phục hồi | r1 trước r2 |
| 2 | Như ca 1, nhập gói Truyện vào kho khác | r1 trước r2 |
| 3 | Ba revision cùng `saved_utc_ms` | thứ tự như kho gốc |
| 4 | Cha của r2 đã dọn | thứ tự như kho gốc |
| 5 | Kho gốc chạy `VACUUM INTO` rồi so thứ tự | không đổi |
| 6 | Ca A08-Q1 hiện có (UTC trùng hoặc lùi kèm dọn mốc tự lưu) | vẫn xanh (hồi quy) |
| 7 | M9: phục hồi gói Doc, ghi lần đăng gắn r1 và Ready r2 (r2 ghi sau r1, UTC lùi, mốc tự lưu giữa đã dọn) | có «bản cập nhật chờ đăng»; chạy được trước P-M36 |
| 8 | Gói v2 cũ, r2 cha r1, UTC lùi | r1 trước r2, có chẩn đoán |
| 10 | Nhập lại cùng gói vào Doc đã nhập trước đó | mọi revision `reuse`, không xung đột |
| 9 | Kho cũ nâng cấp | `write_seq` gieo đúng thứ tự cũ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/` (cột, migration, hàm so thứ tự), `n1_vault/package/`, `rebuild/`, `import/` (trường gói), `modules/m09_pub/summary.rs` (chỉ phép so thứ tự), mục sổ chủ và số kỳ vọng migration theo quy tắc chung, bộ thử.

## Hợp đồng

Không đổi lệnh. Một migration N4 (`write_seq`). Gói v2 thêm trường tùy chọn `write_seq` ở bản ghi `doc_revision`.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Hàm thứ tự chung, đổi các chỗ sắp theo rowid
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt; ca 1, 2, 7 đỏ trước khi sửa; ca 6 là hồi quy.
- [x] Ca B5 của PR #332 chạy lại trên mã M9 đã gộp: đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #467, Hà Đạt, CI 5/5, gộp 6ae187d 20/12).

## Không làm

Codec M9 (P-M36); đổi cách sắp ở mô-đun ngoài `m09_pub/summary.rs`.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 3/3 mục phiếu và 1/1 mục Rust. Đọc thêm các chốt #421/#452/#467, mô phỏng #457, B5 #332 và A08-Q1 để so quyết định. Tra phạm vi, Bảng ca, sổ chủ, khoảng migration và danh mục. Đọc SQL ở `document_records.rs`, `payload.rs`, `records.rs`, `reconcile.rs`, `summary.rs` và `n4_versions/` để dựng ca. Đối chiếu mẫu PR, khung Bàn giao và mục tự duyệt L3.
- **Đã xong** N4 cấp `write_seq` trong giao dịch từ dãy chung của Workspace để giữ thứ tự xét ngân sách giữa các Doc. Migration `0040` gieo theo `rowid` cũ, bảo toàn trigger bất biến. Kho cũ chỉ đọc dùng thứ tự cũ tới khi nâng cấp. Gói v2 mang khóa tùy chọn, phục hồi giữ khóa nguồn, nhập nối nhóm lịch sử được nhận và dùng lại ID khi nhập lại. Gói cũ dùng chuỗi cha và báo `LegacyRevisionOrder` ở Core. Đã sửa câu cũ ở Mục tiêu. Đã cập nhật fixture chèn trực tiếp ở N1, N3 và M2. Sổ chủ và số migration được đối chiếu bằng bộ sinh và tệp nhúng.
- **Kiểm** Cả 10 ca và B5 #332 đạt. Ca 1, 2 và 7 đỏ ở assertion nghiệp vụ trên mã cũ. Ca 10 có khóa đích khác nguồn, nhóm mới nối đúng, chạy lại giữ khóa, xem trước và hòa giải đều `reuse`. Ca 5 và A08-Q1 xanh từ đầu. Fmt, Clippy lõi, 1.039 ca Rust, SQLite/hợp đồng, `tools/check_*.py` và ba lệnh `pnpm` đạt. CI toàn workspace 5/5 trên Linux/Windows. Cloud thiếu thư viện Tauri.
- **Còn mở** Duyệt mã vòng 1 trên #467.
- **Tiêu hao** 2 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.

**Tự kiểm**

1. Đã đọc quyết định trên phiếu, PR và chốt được dẫn.
2. Ca đỏ chạm thứ tự thực. [Bằng chứng trên PR](https://github.com/nguyenvanhoang0/Lilikan/pull/467#issuecomment-7880338140).
3. Sửa ở N4 khi cấp khóa, ở biên lưu khóa trong gói và ở các bên đọc dùng chung quy tắc.
4. Đủ hành vi đã chốt, gồm ưu tiên UTC ở bản chính và khóa phụ checkpoint.

**Câu hỏi cho chủ dự án**

Gói v2 trộn bản ghi có và thiếu `write_seq` trong cùng một Doc hiện trả `io.unreadable`. Có cần đưa dạng gói này vào miền hỗ trợ sau này?
