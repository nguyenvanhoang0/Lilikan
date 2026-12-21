# P-A46 · Nhập gói: bản ghi con khác khi cha giống, và đổi tham chiếu trong trường lồng

- **Tạo lúc** 2026-12-20 18:55 (UTC+07:00)
- **Ảnh hưởng đến** [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) (đã gộp, bổ sung ca cha giống), [P-M32](P-M32-codec-y-tuong-trong-goi.md), [P-M35](P-M35-codec-goi-timeline.md), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md), phiếu M10 nối tiếp của [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md) (codec khai `reference_targets` cho trường lồng).
- **Bản sửa của** Không có. Báo cáo định kì 09:30 (mục 🔴 1) và 10:30 (mục 🟠 2) ngày 20/12 ([#409](https://github.com/nguyenvanhoang0/Lilikan/pull/409)): P-A45 (đã gộp #469) không có ca cha đã có ở kho, giống bản gói, không quyết định nhưng con khác; `remap_fields` (`import/reconcile.rs:403-440`) chỉ duyệt trường cấp đầu nên ID trong mảng lồng (`revisions` của `pub_record`, thẻ gắn của ý tưởng) giữ nguyên khi Copy. Chủ dự án đồng ý 20/12 18:51.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) đã gộp 20/12, #469); **Mở khóa** P-M35, P-M36

## Mục lục đọc

**5 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A46`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md` | Bất biến | 26–33 | 223 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 40–128 | 40–128 | 505 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 362–462 | 362–462 | 338 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 30–121 | 30–121 | 280 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 145–251 | 145–251 | 321 |

## Mục tiêu

Truyện A có Doc EN, phiên bản EN v2 gắn nguồn B1. Sao lưu; ở máy chỉ đổi nguồn EN v2 sang B2, Doc EN không đổi. Nhập lại gói: xem trước nêu xung đột ở Doc EN với lý do «bản ghi con khác», tác giả chọn theo Doc EN như mọi xung đột khác. Chọn «Sao chép» cho một ý tưởng có thẻ gắn lồng trong bản ghi: thẻ gắn của bản sao trỏ bản sao. Hiện xem trước nêu Doc EN không xung đột rồi con treo ở `conflict.state`, và ID trong mảng lồng giữ nguyên.

## Bất biến

1. **Cha giống, con khác:** cha đã có ở kho đích, giống bản gói, không có quyết định. So theo ID của từng con trong gói. Nếu mọi con của gói đều có ở máy và giống bản máy thì `reuse`, kể cả khi máy có thêm con sau sao lưu. Nếu một con trong gói khác bản máy hoặc đã bị xóa ở máy thì xem trước đặt xung đột cho cha (`reason_key = "child_records"`) để tác giả chọn theo cha; không quyết định thì lượt nhập trả `conflict.state`, không ghi. So con dùng cùng phép so bản ghi của hòa giải.
2. **Tham chiếu trong trường lồng:** `reference_targets` của cả `PackageCodec` và `RestoreCodec` cùng nhận danh sách đường dẫn tới trường trong mảng hoặc đối tượng lồng (ví dụ `revisions[].revision_id`, `revisions[].doc_id`, `tags[].tag_id`). Bộ đọc gói dùng đường dẫn để kiểm đích và bộ hòa giải dùng đường dẫn để đổi ID. Trường cấp đầu giữ cách khai hiện có.
3. Codec hiện có không phải sửa; codec không khai đường lồng thì hành vi như cũ.
4. Thử lại cùng `job_id` (P-A26) cho cùng kết quả.

## Bảng ca

Codec giả trong bộ thử.

| # | Ca | Được |
|---|---|---|
| 1 | Cha giống, con giống | `reuse`, xem trước không nêu xung đột |
| 1a | Như ca 1, máy có thêm con sau sao lưu | Các con của gói ghi `reuse`, xem trước không nêu xung đột, giữ con chỉ có ở máy |
| 2 | Ca ở Mục tiêu: cha giống, con khác, chưa quyết định | xem trước nêu cha với `child_records`; nhập trả `conflict.state`, không ghi |
| 2a | Cha giống, máy đã xóa một con mà gói còn mang, chưa quyết định | Xem trước nêu cha với `child_records`, nhập trả `conflict.state` trước khi nạp nhóm con |
| 3 | Như ca 2, chọn «Lấy bản trong gói» cho cha | con theo gói (ngữ cảnh nhập P-A45) |
| 4 | Như ca 2, chọn «Giữ bản máy» | con của gói bị bỏ |
| 5 | Bản ghi có mảng lồng trỏ Doc, chọn Copy cho Doc | ID trong mảng lồng trỏ bản sao |
| 6 | Mảng lồng đã khai trỏ ID vắng hoặc sai loại trong gói. Đối chiếu với gói đúng ở ca 5 | Xem trước và dựng vùng tạm trả `io.unreadable` với đích sai. Gói đúng qua kiểm và trường lồng trỏ đúng bản sao khi nạp |
| 7 | Codec không khai đường lồng | như trước (hồi quy) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (hòa giải, xem trước), `package/codecs.rs` (cách khai đường lồng), `package/reader.rs` (kiểm tham chiếu lồng) và bộ thử bằng codec giả.

## Hợp đồng

Không đổi lệnh, không migration. `ImportPreview` dùng trường xung đột hiện có, thêm `reason_key` `child_records` (ghi vào `loi.toml` ở mô tả `conflict.state` nếu người làm cần, hỏi TL).

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Cha giống con khác, trường lồng
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Các ca của Bảng ca đạt. Các ca tái hiện lỗi đỏ trước khi sửa. Ca 1a và 2a kiểm hồi quy theo quyết định TL ngày 21/12.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Kiểm tại máy đã đạt. Đối chiếu CI Windows trên PR theo [quy tắc tạm B52](../quy-trinh/duyet-pr.md#1-máy-kiểm).

## Không làm

Cài codec M1, M4, M9, M10 (P-M32, P-M35, P-M36, phiếu M10 nối tiếp); giao diện xem trước.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu, báo cáo vòng 2 và các quyết định TL. Đọc thêm ca codec giả và phần xem trước của P-A37 để đối chiếu các ca đã có và ghép thay đổi của `main`.
- **Đã xong** Đã ghi hai chốt ngày 21/12 vào Bất biến, Bảng ca và Phạm vi sửa. `reuses_matching_children_without_loading` phủ con chỉ có ở máy. `reports_a_deleted_incoming_child_as_a_parent_conflict` phủ con trong gói đã bị xóa. `rejects_missing_nested_reference_before_staging`, `rejects_wrong_kind_nested_reference_before_staging` và `copies_nested_references_and_replays_after_the_child_commit` phủ hai đường đọc và nạp tham chiếu lồng. Rebase lên `5f1a84b` đã ghép phần xem trước của P-A37 và cập nhật lời gọi `Reconciliation::inspect` trong fixture P-A37.
- **Kiểm** 104/104 ca nhập gói đạt, gồm ca mới 2a xanh hồi quy. Cargo fmt, Clippy và 1.329 ca Rust đạt, với 3 ca bỏ qua theo cấu hình. Bộ kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh kiểm app đều đạt.
- **Còn mở** CI Rust Windows chờ bản sửa fixture B37 ở phiếu riêng. Lượt đã duyệt đỏ tại ca B37, ngoài ngoại lệ P-B52. P-M35 và P-M36 tiếp tục sau khi P-A46 được gộp. [Chốt CI](https://github.com/nguyenvanhoang0/Lilikan/pull/480#issuecomment-7899242165)
- **Tiêu hao** 4 phiên thực hiện. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.

**Tự kiểm §4**

1. Đã đối chiếu hai điểm TL làm rõ và chốt về CI Windows của chủ dự án.
2. Ca 2a là hồi quy của hành vi hiện có, đã kiểm ở xem trước và nhập.
3. Ca codec giả kiểm theo nhóm con trên cả hai đường dùng chung phép so.
4. Đã đối chiếu hai trait qua các ca đọc gói sai và nạp bản sao hợp lệ.

**Câu hỏi cho chủ dự án**

Hai điểm về tập con và đường dẫn lồng đã được chốt. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/480#issuecomment-7898005142)
