# P-M74 · Lượt rà bản dịch: ghi mốc của cả bản gốc lẫn bản dịch

- **Tạo lúc** 2026-12-24 22:17 (UTC+07:00)
- **Ảnh hưởng đến** `m10_tr`; phiếu nối Đối chiếu bản dịch (P-B50, dự kiến); màn [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md).
- **Bản sửa của** Không có. Mô phỏng #781 của [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md) (câu 2) thấy lõi có bảng `tr_reviews` mà chưa có ca dùng ghi; chủ dự án đồng ý 24/12 22:13. Sửa 25/12 (TL) theo mô phỏng #802, chủ dự án đồng ý 08:26: cột thứ tự ghi của lượt rà, đủ năm khóa trong gói, thứ tự kiểm khi gửi lại, một ca cũ của P-M38 được đổi.

- **Làn** D · **Bước** Đợt 3 (7F) · **Cỡ** S · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #802 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232 (tự động II)
- **Cần có trước** — ([P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md), [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md), [P-B45](P-B45-lenh-tauri-doi-chieu-ban-dich.md) đã gộp); **Mở khóa** P-B50 (dự kiến)

## Mục lục đọc

**11 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M74`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 18–86 | 18–86 | 304 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 20–115 | 20–115 | 431 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/types.rs` | dòng 30–86 | 30–86 | 201 |
| 4 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 56–175 | 56–175 | 359 |
| 5 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 180–215 | 180–215 | 116 |
| 6 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 336–381 | 336–381 | 102 |
| 7 | `docs/phat-trien/sqlite/workspace/m10_tr/0001_khoi_tao.sql` | dòng 44–60 | 44–60 | 96 |
| 8 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1255–1271 | 1255–1271 | 442 |
| 9 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 420–581 | 420–581 | 470 |
| 10 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 115–169 | 115–169 | 192 |
| 11 | `crates/lilikan-core/src/foundation/n4_versions/retention/storage.rs` | dòng 15–60 | 15–60 | 202 |


## Mục tiêu

EN v1 dịch từ mốc r3 của VI v1. Tác giả sửa tiếp VI v1 tới r7: «Cần rà». Đối chiếu xong, bấm «Đánh dấu đã rà»: hết «Cần rà», bản dịch vẫn ghi «dịch từ VI v1», kèm «đã rà với r7 ngày 24/12». Sửa thêm một câu ở EN v1: lõi báo **bản dịch đã đổi sau lượt rà**. Sửa VI v1 tới r8: lại «Cần rà».

Hiện muốn hết «Cần rà» chỉ có cách đổi nguồn sang r7, làm mất dấu bản này được dịch từ đâu; và sửa bản dịch sau khi rà thì không ai biết.

## Bất biến

1. **Lượt rà không đổi nguồn.** Ghi thêm một hàng `tr_reviews`; `tr_sources` giữ nguyên.
2. **Mốc so của nguồn** là mốc của lượt rà **mới nhất** thuộc liên kết đang hiệu lực; chưa có lượt nào thì là mốc của liên kết, như nay. Mới nhất theo cột thứ tự ghi `write_order`, không theo giờ máy, cũng không theo `rowid` (không giữ được qua nhập gói).
3. **Chỉ rà trong cùng phiên bản nguồn.** Mốc nguồn của lượt rà phải thuộc đúng phiên bản chứa mốc đã liên kết, ví dụ r7 của VI v1. Muốn so với VI v2 thì đổi nguồn (`set_source`, có xác nhận); liên kết mới không mang theo lượt rà cũ.
4. **Ghi đúng cái tác giả đã xem.** Bên gọi gửi hai mốc đang hiện trên màn. Mốc nào không còn là đầu của phiên bản đó thì `conflict.stale`, không ghi.
5. **Hai phía báo riêng.** Bản gốc có mốc mới sau lượt rà: `needs_review`. Bản dịch có mốc mới sau lượt rà: cờ `translation_changed`. Hai điều có thể cùng đúng; cờ sau không làm thành «Cần rà».
6. **Hoàn tác** xóa đúng lượt rà mới nhất vừa ghi; đã có lượt mới hơn thì `conflict.state`. Các lượt trước giữ nguyên.
7. **Mốc đã rà còn mở được** sau khi dọn lịch sử: dọn không xóa mốc đang được `tr_reviews` trỏ tới.
8. **Đi theo gói.** Sao lưu, phục hồi, nhập giữ đủ các lượt rà. Hiện codec báo lỗi khi bảng này có dữ liệu, nên không được gộp phần ghi trước phần codec.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu; `reference` của liên kết vẫn là r3 |
| 2 | Chưa rà lần nào | trạng thái như trước phiếu, không có lượt rà |
| 3 | Rà hai lần, ở r7 rồi r9 | so theo r9; cả hai lượt còn |
| 4 | Hoàn tác lượt r9; hoàn tác lượt r7 khi còn r9 | so theo r7; `conflict.state` |
| 5 | Gửi mốc nguồn r7 khi đầu đã là r8; gửi mốc bản dịch cũ | `conflict.stale`, không ghi |
| 6 | Mốc nguồn thuộc VI v2 trong khi liên kết ở VI v1; mốc bản dịch thuộc phiên bản khác | `input.invalid` (`source_revision_id`); `input.invalid` (`translated_revision_id`) |
| 7 | Đổi nguồn sang VI v2 sau khi đã rà | theo mốc của liên kết mới, không có lượt rà |
| 8 | Đổi nguồn rồi đổi về đúng mốc cũ | liên kết mới, không nhận lại lượt rà của liên kết cũ |
| 9 | Có VI v2, VI v1 không đổi | vẫn `current` |
| 10 | Nguồn ngoài; chưa có nguồn; bản nguồn ở Lưu trữ | `input.invalid`; `notfound.object`; `notfound.archived`, cả khi chỉ phiên bản nguồn ở Lưu trữ |
| 11 | Gửi lại cùng `op_id`, kể cả khi nguồn nay đã sang r8; cùng `op_id` với mốc khác | một lượt; `conflict.state` |
| 12 | `lang.pair` tắt | đọc được; ghi và hoàn tác trả `module.off` |
| 13 | Lùi giờ máy giữa hai lượt rà | lượt ghi sau vẫn là mới nhất |
| 14 | Dọn lịch sử sau khi rà | mốc r7 của cả hai phía còn đọc được |
| 15 | Sao lưu, phục hồi; nhập vào kho khác; Sao chép Truyện | đủ lượt rà, đúng thứ tự kể cả khi giờ của hai lượt ngược nhau; bản chép trỏ ID mới ở cả năm khóa |
| 16 | Gói cũ không có lượt rà; gói có lượt rà trỏ liên kết không có trong gói | nhập như trước; `io.unreadable`, không ghi dở |
| 17 | Hoàn tác một lượt không có hoặc đã hoàn tác | `notfound.object` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` và bộ thử của nó. Không lệnh Tauri. `docs/phat-trien/sqlite/workspace/m10_tr/0002_thu_tu_luot_ra.sql` (mới): thêm cột `write_order`. Kiểu TS sinh lại ở `app/src/lib/types/gen/`.

## Hợp đồng

- `record_review(vault, { op_id, context_id, translated_version_id, source_revision_id, translated_revision_id }, now) -> review_id`; `op_id` là `review_id`; kiểm gửi lại **trước** `conflict.stale`. Doc dịch suy từ phiên bản dịch. `undo_review(vault, review_id)`.
- `tr_reviews.write_order INTEGER NOT NULL DEFAULT 0`: số lớn nhất trong cùng liên kết cộng 1, đi theo bản ghi trong gói.
- `ActiveSource` thêm `review: Option<{ review_id, source_revision_id, translated_revision_id, reviewed_utc_ms, translation_changed }>`. `status` tính theo Bất biến 2. Trường cũ giữ nghĩa.
- `review_scope` để trống ở phiếu này (rà theo cảnh hoặc đoạn: sau, cần ánh xạ).
- Codec: loại bản ghi mới `tr_review`, theo khuôn `tr_source`, con của Doc dịch; cả **năm** khóa khai ở `reference_targets`: `source_binding_id`, `source_doc_id`, `source_revision_id`, `translated_doc_id`, `translated_revision_id`. Bản app cũ gặp loại này trả `io.unreadable` như mọi loại lạ.
- Việc Cần xử lý `tr_review_needed` không thuộc phiếu này.
- Lệnh `tr_review_add`, `tr_review_undo` do TL thêm vào danh mục khi viết P-B50.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- Ngoài miền: rà từng đoạn; so chữ giữa hai mốc; nguồn ngoài.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Ghi, hoàn tác, trạng thái
- [x] Codec, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bảy ca của Bảng ca đạt; ca 1, 3–8, 10–13, 15, 17 đỏ trước khi sửa. Ca 14 khóa hành vi sẵn có của phép dọn, có thể xanh ngay.
- [x] Bộ thử của P-M25, P-M38, P-B45 đạt; chỉ thêm trường ở chỗ so cả kiểu. Ngoại lệ duy nhất: ca của P-M38 ở `m10_tr/tests/codec.rs` (khoảng dòng 1409–1510) đang đòi `tr_reviews` là `unsupported_table`, phải đổi vì bảng nay đã có codec.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #854, duyệt vòng 1 Đạt, CI xanh ở `0087819`, gộp `c215cf7` 25/12)

## Không làm

Lệnh Tauri và giao diện (P-B50); ánh xạ cảnh; đổi cách tính «Cần rà» khi có phiên bản mới.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 1/1 mục `ma-rust`, 11/11 mục phiếu, báo cáo mô phỏng #802. Ngoài mục lục: `n1_vault/import` (`reconcile.rs`, `apply.rs`, `apply/children.rs`, `apply/modules.rs`) và `package/snapshot/document_records.rs`, vì hợp đồng codec không nói mốc nào của Doc được nạp khi Lấy bản gói; bộ thử và bộ dựng dữ liệu của M10.
- **Đã xong** `record_review`, `undo_review` ở `m10_tr/review.rs`; `ActiveSource.review` (kiểu mới `SourceReview`); bản ghi `tr_review` ở `m10_tr/codec/review.rs`; migration `m10_tr/0002`. Không lệnh Tauri.
- **Chọn hẹp**
  - Hoàn tác khi nguồn đã đổi: `conflict.state`, để lịch sử của liên kết cũ giữ nguyên. Doc dịch ở Lưu trữ: `notfound.archived`.
  - Nguồn ngoài: `input.invalid` ghi trường `source_revision_id`.
  - Nhập với Lấy bản gói cho Doc dịch: lượt rà của các liên kết có trong gói theo đúng gói, lượt chỉ có ở máy bị bỏ, như gói ngữ cảnh của P-M30.
  - Hàng có `review_scope` làm lượt xuất gói báo `io.unreadable`, để rà một phần không biến thành rà cả Doc. Phiếu này không ghi cột đó.
- **Kiểm** Hai hàm rỗng: mọi ca mới đỏ, trừ ca gói cũ (hồi quy); codec cũ: các ca của gói đỏ vì `unsupported_table`. Ca gói hỏng viết lại một lần sau khi có mã; ca `review_scope` thêm sau, chưa chạy đỏ. Mã thật: `cargo test` lõi 2.058 đạt, 3 ca `p_c13_round_*` đỏ vì máy phiên chạy bằng root, chạy lại dưới `nobody` thì đạt; bộ thử tích hợp và 295 ca `src-tauri` đạt. fmt, Clippy, kiểm SQLite, hợp đồng, `tools/check_*.py` đạt.
- **Còn mở** CI trên PR. P-B50 thêm lệnh `tr_review_add`, `tr_review_undo` và nối màn.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Kho đã có Truyện, nhập gói từ máy khác và chọn Lấy bản gói cho Doc đã sửa ở cả hai máy: N1 chỉ ghi nội dung của gói thành một mốc mới, không nạp mốc gốc. Lượt rà trỏ mốc gốc đó không có chỗ gắn, nên hiện bị **bỏ qua, gói vẫn nhập**; các lượt khác giữ đủ, và app chưa báo có lượt bị bỏ. Giữ cách này, hay từ chối cả gói như liên kết nguồn đang làm khi thiếu mốc? Nghiêng về giữ: bỏ lượt rà chỉ làm bản dịch hiện lại «Cần rà», còn từ chối thì tác giả không lấy được bản dịch. Ca khóa hành vi: `import_leaves_out_reviews_of_revisions_the_vault_did_not_take`.

**Trả lời (chủ dự án 25/12 14:56).** Nhập gói mà chọn Lấy bản gói thì lượt rà mới của gói không sang, tác giả rà lại; chấp nhận ở bản này. P-B50 nêu số lượt rà bị bỏ nếu lõi trả được. Phiếu nối lượt rà sang mốc mới viết sau.
