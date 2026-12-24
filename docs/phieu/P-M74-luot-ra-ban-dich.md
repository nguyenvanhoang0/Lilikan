# P-M74 · Lượt rà bản dịch: ghi mốc của cả bản gốc lẫn bản dịch

- **Tạo lúc** 2026-12-24 22:24 (UTC+07:00)
- **Ảnh hưởng đến** `m10_tr`; phiếu nối Đối chiếu bản dịch (P-B50, dự kiến); màn [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md).
- **Bản sửa của** Không có. Mô phỏng #781 của [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md) (câu 2) thấy lõi có bảng `tr_reviews` mà chưa có ca dùng ghi; chủ dự án đồng ý 24/12 22:13.

- **Làn** D · **Bước** Đợt 3 (7F) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md), [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md), [P-B45](P-B45-lenh-tauri-doi-chieu-ban-dich.md) đã gộp); **Mở khóa** P-B50 (dự kiến)

## Mục lục đọc

**8 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M74`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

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


## Mục tiêu

EN v1 dịch từ mốc r3 của VI v1. Tác giả sửa tiếp VI v1 tới r7: «Cần rà». Đối chiếu xong, bấm «Đánh dấu đã rà»: hết «Cần rà», bản dịch vẫn ghi «dịch từ VI v1», kèm «đã rà với r7 ngày 24/12». Sửa thêm một câu ở EN v1: lõi báo **bản dịch đã đổi sau lượt rà**. Sửa VI v1 tới r8: lại «Cần rà».

Hiện muốn hết «Cần rà» chỉ có cách đổi nguồn sang r7, làm mất dấu bản này được dịch từ đâu; và sửa bản dịch sau khi rà thì không ai biết.

## Bất biến

1. **Lượt rà không đổi nguồn.** Ghi thêm một hàng `tr_reviews`; `tr_sources` giữ nguyên.
2. **Mốc so của nguồn** là mốc của lượt rà **mới nhất** thuộc liên kết đang hiệu lực; chưa có lượt nào thì là mốc của liên kết, như nay. Mới nhất theo thứ tự ghi, không theo giờ máy.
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
| 6 | Mốc nguồn thuộc VI v2 trong khi liên kết ở VI v1 | `input.invalid` (`source_revision_id`) |
| 7 | Đổi nguồn sang VI v2 sau khi đã rà | theo mốc của liên kết mới, không có lượt rà |
| 8 | Đổi nguồn rồi đổi về đúng mốc cũ | liên kết mới, không nhận lại lượt rà của liên kết cũ |
| 9 | Có VI v2, VI v1 không đổi | vẫn `current` |
| 10 | Nguồn ngoài; chưa có nguồn; bản nguồn ở Lưu trữ | `input.invalid`; `notfound.object`; `notfound.archived` |
| 11 | Gửi lại cùng `op_id`; cùng `op_id` với mốc khác | một lượt; `conflict.state` |
| 12 | `lang.pair` tắt | đọc được; ghi và hoàn tác trả `module.off` |
| 13 | Lùi giờ máy giữa hai lượt rà | lượt ghi sau vẫn là mới nhất |
| 14 | Dọn lịch sử sau khi rà | mốc r7 của cả hai phía còn đọc được |
| 15 | Sao lưu, phục hồi; nhập vào kho khác; Sao chép Truyện | đủ lượt rà; bản chép trỏ ID mới ở cả ba khóa |
| 16 | Gói cũ không có lượt rà; gói có lượt rà trỏ liên kết không có trong gói | nhập như trước; `io.unreadable`, không ghi dở |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` và bộ thử của nó. Không lệnh Tauri. Bảng đã có; chỉ thêm migration nếu không xếp được «mới nhất» bằng cột đang có, người làm nêu trong PR.

## Hợp đồng

- `record_review(vault, { op_id, context_id, translated_version_id, source_revision_id, translated_revision_id }, now) -> review_id`; `op_id` là `review_id`. `undo_review(vault, review_id)`.
- `ActiveSource` thêm `review: Option<{ review_id, source_revision_id, translated_revision_id, reviewed_utc_ms, translation_changed }>`. `status` tính theo Bất biến 2. Trường cũ giữ nghĩa.
- `review_scope` để trống ở phiếu này (rà theo cảnh hoặc đoạn: sau, cần ánh xạ).
- Codec: loại bản ghi mới `tr_review`, theo khuôn `tr_source`, con của Doc dịch; ba khóa đều khai ở `reference_targets`. Bản app cũ gặp loại này trả `io.unreadable` như mọi loại lạ.
- Việc Cần xử lý `tr_review_needed` không thuộc phiếu này.
- Lệnh `tr_review_add`, `tr_review_undo` do TL thêm vào danh mục khi viết P-B50.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- Ngoài miền: rà từng đoạn; so chữ giữa hai mốc; nguồn ngoài.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Ghi, hoàn tác, trạng thái
- [ ] Codec, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười sáu ca của Bảng ca đạt; ca 1, 3–8, 10–13, 15 đỏ trước khi sửa.
- [ ] Bộ thử của P-M25, P-M38, P-B45 đạt; chỉ thêm trường ở chỗ so cả kiểu.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri và giao diện (P-B50); ánh xạ cảnh; đổi cách tính «Cần rà» khi có phiên bản mới.

## Bàn giao
