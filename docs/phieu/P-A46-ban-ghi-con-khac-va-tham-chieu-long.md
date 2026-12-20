# P-A46 · Nhập gói: bản ghi con khác khi cha giống, và đổi tham chiếu trong trường lồng

- **Tạo lúc** 2026-12-20 18:55 (UTC+07:00)
- **Ảnh hưởng đến** [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) (đã gộp, bổ sung ca cha giống), [P-M32](P-M32-codec-y-tuong-trong-goi.md), [P-M35](P-M35-codec-goi-timeline.md), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md), phiếu M10 nối tiếp của [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md) (codec khai `reference_targets` cho trường lồng).
- **Bản sửa của** Không có. Báo cáo định kì 09:30 (mục 🔴 1) và 10:30 (mục 🟠 2) ngày 20/12 ([#409](https://github.com/nguyenvanhoang0/Lilikan/pull/409)): P-A45 (đã gộp #469) không có ca cha đã có ở kho, giống bản gói, không quyết định nhưng con khác; `remap_fields` (`import/reconcile.rs:403-440`) chỉ duyệt trường cấp đầu nên ID trong mảng lồng (`revisions` của `pub_record`, thẻ gắn của ý tưởng) giữ nguyên khi Copy. Chủ dự án đồng ý 20/12 18:51.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) đã gộp 20/12, #469); **Mở khóa** P-M35, P-M36

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A46`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md` | Bất biến | 26–33 | 223 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 40–128 | 40–128 | 505 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 361–461 | 361–461 | 338 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 29–117 | 29–117 | 270 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 135–233 | 135–233 | 304 |

## Mục tiêu

Truyện A có Doc EN, phiên bản EN v2 gắn nguồn B1. Sao lưu; ở máy chỉ đổi nguồn EN v2 sang B2, Doc EN không đổi. Nhập lại gói: xem trước nêu xung đột ở Doc EN với lý do «bản ghi con khác», tác giả chọn theo Doc EN như mọi xung đột khác. Chọn «Sao chép» cho một ý tưởng có thẻ gắn lồng trong bản ghi: thẻ gắn của bản sao trỏ bản sao. Hiện xem trước nêu Doc EN không xung đột rồi con treo ở `conflict.state`, và ID trong mảng lồng giữ nguyên.

## Bất biến

1. **Cha giống, con khác:** cha đã có ở kho đích, giống bản gói, không có quyết định. Con giống bản máy thì `reuse`, không hỏi. Con khác thì xem trước đặt xung đột cho cha (`reason_key = "child_records"`) để tác giả chọn theo cha; không quyết định thì lượt nhập trả `conflict.state`, không ghi. So con dùng cùng phép so bản ghi của hòa giải.
2. **Tham chiếu trong trường lồng:** `reference_targets` nhận đường dẫn tới trường trong mảng hoặc đối tượng lồng (ví dụ `revisions[].revision_id`, `revisions[].doc_id`, `tags[].tag_id`). `remap_fields` và phép kiểm tham chiếu đi vào các trường đó; trường cấp đầu giữ cách khai hiện có.
3. Codec hiện có không phải sửa; codec không khai đường lồng thì hành vi như cũ.
4. Thử lại cùng `job_id` (P-A26) cho cùng kết quả.

## Bảng ca

Codec giả trong bộ thử.

| # | Ca | Được |
|---|---|---|
| 1 | Cha giống, con giống | `reuse`, xem trước không nêu xung đột |
| 2 | Ca ở Mục tiêu: cha giống, con khác, chưa quyết định | xem trước nêu cha với `child_records`; nhập trả `conflict.state`, không ghi |
| 3 | Như ca 2, chọn «Lấy bản trong gói» cho cha | con theo gói (ngữ cảnh nhập P-A45) |
| 4 | Như ca 2, chọn «Giữ bản máy» | con của gói bị bỏ |
| 5 | Bản ghi có mảng lồng trỏ Doc, chọn Copy cho Doc | ID trong mảng lồng trỏ bản sao |
| 6 | Mảng lồng trỏ ID không có trong gói lẫn kho | `io.unreadable` như trường cấp đầu |
| 7 | Codec không khai đường lồng | như trước (hồi quy) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (hòa giải, xem trước), `package/codecs.rs` (cách khai đường lồng) và bộ thử bằng codec giả.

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

- [x] Bảy ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa theo quy tắc hồi quy của phiên.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Kiểm tại máy đã đạt. Đối chiếu CI Windows trên PR theo [quy tắc tạm B52](../quy-trinh/duyet-pr.md#1-máy-kiểm).

## Không làm

Cài codec M1, M4, M9, M10 (P-M32, P-M35, P-M36, phiếu M10 nối tiếp); giao diện xem trước.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu + 5/5 mục phiếu, 5/5 mục tiếp tục và 1/1 mục Rust. Đọc thêm các đoạn tự duyệt trong `duyet-pr.md`, hợp đồng codec, biên lô ghi, đường công bố ảnh và fixture tiếp tục việc để đối chiếu Bảng ca. Mục lục phiếu đã cập nhật khoảng dòng sau khi sửa.
- **Đã xong** `517c51f`. Xem trước và lô ghi đầu cùng so con theo codec và ID đích. Con khớp nhận `reuse` với 0 lần nạp, con chỉ có ở máy được giữ. Con khác gắn `child_records` vào UUID cha. Lượt chưa có quyết định dừng trước khi ghi dữ liệu nhập và công bố ảnh. Lấy gói truyền cả nhóm và ngữ cảnh P-A45, giữ máy bỏ qua cả nhóm. Đường dẫn đã khai dùng chung phép duyệt khi kiểm và Copy. Tiếp tục cùng `job_id` sau commit lô con giữ ID, đích lồng và biên nhận với một lần nạp.
- **Kiểm** Mã cũ đỏ 7 lượt tại đúng điểm kiểm, ca 7 xanh hồi quy. Sau sửa 83/83 ca nhập gói đạt. Bộ Rust toàn workspace đạt 1.265 ca, 3 ca được đánh dấu bỏ qua. Các bộ kiểm SQLite, hợp đồng, `tools/check_*.py` và ba lệnh kiểm app đều đạt. [Đối chiếu ca đỏ](https://github.com/nguyenvanhoang0/Lilikan/pull/480#issuecomment-7887857636)
- **Còn mở** P-M35 và P-M36 tiếp tục sau khi P-A46 được duyệt và gộp.
- **Tiêu hao** 2 phiên thực hiện. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.

**Tự kiểm §4**

1. Đã rà mọi quyết định hiện có trong phiếu và PR.
2. Ca đỏ chạm đúng biên xem trước, lô ghi, dựng vùng tạm hoặc Copy. Ca tiếp tục đi qua commit lô con thật.
3. Sửa ở phép so bản ghi và phép duyệt đường dẫn dùng chung.
4. Bảy ca và bốn điều kiện xác nhận đều có kết quả kiểm.

**Câu hỏi cho chủ dự án**

Các câu hỏi về phạm vi `package/reader.rs` và con chỉ có ở máy đã được chốt trên PR. [Quyết định của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/480#issuecomment-7887477008)
