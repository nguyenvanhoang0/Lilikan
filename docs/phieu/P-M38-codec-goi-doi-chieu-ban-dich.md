# P-M38 · Liên kết bản dịch đi qua sao lưu và phục hồi: codec gói của M10

- **Tạo lúc** 2026-12-19 14:20 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có liên kết bản dịch, lệnh Đối chiếu bản dịch ([P-B45](P-B45-lenh-tauri-doi-chieu-ban-dich.md), chờ phiếu này), [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md).
- **Bản sửa của** Không có. TL kiểm 19/12: `tr_sources` (P-M25 đã gộp) không có trong phần lõi của gói và M10 chưa có codec. Vì `tr_sources` không tạo dòng `objects` riêng nên `verify_module_objects` không bắt được: sao lưu báo thành công, phục hồi mất liên kết bản dịch mà không báo. Chủ dự án đồng ý 19/12 14:14. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15.

- **Làn** D · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A40](P-A40-loi-thieu-codec-co-ly-do.md) (cùng hàm, cùng dạng lỗi), [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) ([P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md) đã gộp); **Mở khóa** P-B45

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M38`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 534 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–125 | 25–125 | 457 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 186–208 | 186–208 | 51 |
| 4 | `docs/phat-trien/sqlite/workspace/m10_tr/0001_khoi_tao.sql` | dòng 1–22 | 1–22 | 184 |
| 5 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 1–165 | 1–165 | 666 |

## Mục tiêu

Truyện A có Chương 1 bản tiếng Việt (VI v1, v2) và bản tiếng Anh (EN v1, v2); EN v2 gắn nguồn VI v1, EN v1 gắn nguồn ngoài «Bản dịch nhóm X». Sao lưu Truyện A rồi phục hồi vào kho mới: `list_sources` trả đúng hai liên kết, cùng ID, `confirmed_utc_ms`, trạng thái `needs_review` của EN v2 như ở kho gốc. Hiện liên kết mất sau phục hồi mà sao lưu vẫn báo thành công.

## Bất biến

1. M10 cung cấp `PackageCodec` và `RestoreCodec` tên `m10_tr`, phiên bản codec 1, theo khuôn P-M34. Mỗi bản ghi là một dòng `tr_sources` tự đủ, có `"id"` (= `source_binding_id`) và `"kind"`; nạp theo nhóm sau P-A42; `load` tự xếp phụ thuộc trong nhóm.
2. Chụp mọi dòng `tr_sources` (cả `active = 0`, giữ lịch sử đổi nguồn) mà Doc dịch thuộc phạm vi gói, trong giao dịch đọc của lượt chụp. Nguồn nội bộ luôn cùng ngữ cảnh với bản dịch (`set_source` kiểm, P-M25); Doc nguồn ngoài phạm vi gói (gói chỉ chọn Doc dịch): đưa Doc đó vào `ModuleRecords.document_ids` để revision nguồn đi theo gói; nguồn ngoài (`external_source_ref`) chép nguyên JSON.
3. Nạp trong giao dịch dựng kho hoặc nhập của N1, giữ ID và thời điểm, không tự commit, kể cả khi `lang.pair` tắt. `load` kiểm Doc, phiên bản dịch và revision nguồn có trong giao dịch nạp; thiếu thì `io.unreadable` (`validate` chỉ thấy một bản ghi). Quyết định nhập cho `tr_sources` theo cặp (`context_id`, `translated_version_id`), không theo từng dòng: lấy bản gói thì mọi dòng của cặp theo gói, dòng chỉ có ở máy về `active = 0`; giữ bản máy thì bỏ cả nhóm của gói. Doc dịch `keep_local` hoặc chưa quyết định: bỏ dòng của Doc đó, không lỗi.
4. **Mô-đun có dữ liệu mà không có codec thì sao lưu thất bại có lý do, không bỏ qua lặng lẽ.** Codec chưa đăng ký thì `capture` của nó không chạy, nên phép kiểm nằm ở N1 (`snapshot.rs` `verify_module_objects`): `tr_sources` có dòng mà Doc dịch thuộc phạm vi gói, registry không có `m10_tr` → `io.unreadable` với `fields[] = {field: "m10_tr", reason_key: "missing_codec"}` (cùng dạng P-A40); ghi vào Bàn giao danh sách bảng của M3, M5, M6, M7 chưa có codec để TL mở phiếu.
5. `validate` từ chối bản ghi sai hợp đồng (thiếu cả `source_revision_id` lẫn `external_source_ref`, `url: null`, trường dư) bằng `io.unreadable`. Không import mô-đun khác.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phục hồi | hai liên kết đủ, `needs_review` của EN v2 giữ |
| 2 | Đổi nguồn EN v2 hai lần rồi sao lưu | ba dòng, đúng một dòng `active = 1` |
| 3 | Xuất riêng Doc EN (gói nháp lẻ, chỉ chọn đối tượng) | Doc VI đi theo qua `document_ids`, phục hồi được nguồn |
| 4 | `lang.pair` tắt | vẫn chụp và nạp |
| 5 | Gói sửa tay bỏ revision nguồn | `io.unreadable`, không ghi |
| 6 | Bản ghi có `url: null` | `io.unreadable`, không ghi |
| 7 | Nhập gói Truyện A vào kho khác, thứ tự bản ghi đảo | nạp đủ, không lỗi khóa ngoại |
| 8 | Nhập lại gói sau khi đổi nguồn EN v2 ở máy, chọn bản gói | đúng một dòng `active = 1` |
| 9 | Registry không có `m10_tr`, Truyện có liên kết | `io.unreadable` kèm `fields[]` `missing_codec` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` (codec, nạp, bộ thử); `foundation/n1_vault/package/snapshot.rs` (chỉ phép kiểm thiếu codec M10 trong `verify_module_objects`). Đăng ký codec vào registry của adapter thuộc P-B45 và P-B24; phiếu này kiểm bằng registry dựng trong bộ thử.

## Hợp đồng

Tên codec `m10_tr`, phiên bản codec 1. Không đổi lệnh, không migration. `tr_terms`, `tr_alignment_*`, `tr_reviews`, `tr_context_*` chưa có ca dùng ghi (ngoài miền P-M25): codec gặp dòng ở các bảng đó thì lượt chụp thất bại có lý do.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Codec chụp, kiểm, nạp
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chín ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri; giao diện; thuật ngữ, gói ngữ cảnh (P-M30); đổi ngôn ngữ Doc.

## Bàn giao
