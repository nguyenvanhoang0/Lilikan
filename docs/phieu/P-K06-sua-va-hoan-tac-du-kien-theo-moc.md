# P-K06 · Sửa một bản ghi theo mốc và hoàn tác đúng một lượt ghi

- **Tạo lúc** 2026-12-29 01:10 (UTC+07:00)
- **Ảnh hưởng đến** lệnh và màn Wiki × Timeline ([P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), [P-E24](P-E24-man-wiki-x-timeline.md)).
- **Bản sửa của** Không có. Tách từ [báo cáo định kỳ 29/12 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0030.md), mục 6 (TL 29/12). TL sửa theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 4 và 11.  TL sửa tiếp theo mô phỏng [#1045](https://github.com/nguyenvanhoang0/Lilikan/pull/1045). Vòng 2 [#1054](https://github.com/nguyenvanhoang0/Lilikan/pull/1054).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Mô phỏng** #1054 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M47](P-M47-trang-thai-theo-moc.md), [P-M63](P-M63-giu-ban-ghi-da-go.md) đã gộp); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**9 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K06`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 185–403 | 185–403 | 650 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 30–120 | 30–120 | 302 |
| 3 | `docs/phieu/P-M63-giu-ban-ghi-da-go.md` | dòng 37–42 | 37–42 | 228 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 161–185 | 161–185 | 79 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 220–252 | 220–252 | 92 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 239–278 | 239–278 | 135 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 48–64 | 48–64 | 44 |
| 8 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 314–367 | 314–367 | 167 |
| 9 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 143–170 | 143–170 | 89 |

## Mục tiêu

Hạnh ở «Nhà ven sông» từ Chương 1. Tác giả ghi «Chợ Đêm» từ Chương 12: bản ghi trước bị cắt ở Chương 12. Bấm Hoàn tác thì «Nhà ven sông» lại kéo dài như cũ. Sửa «Chợ Đêm» thành «Chợ Nổi», bắt đầu từ Chương 13: chỉ bản ghi đó đổi. Hôm nay lõi không có hàm sửa, và gỡ «Chợ Đêm» để lại ô trống.

## Bất biến

1. **Hoàn tác trả đúng mọi hàng lượt đó đã đụng:** hàng bị cắt lấy lại biên cuối cũ; hàng trùng đầu lấy lại giá trị cũ; hàng mới thêm thì đánh dấu gỡ, không xóa.
2. **Chỉ hoàn tác khi chưa ai đổi tiếp.** Một trong các hàng đó khác lúc vừa ghi xong: `conflict.state`, không ghi gì. Mọi hàng đã đúng như sau khi hoàn tác thì thành công, không ghi; không so giờ gỡ, chỉ so đã gỡ hay chưa.
3. **Sửa chỉ đổi một hàng.** Không cắt, không kéo dài hàng khác. Chồng lên bản ghi khác thì cả hai còn, tra ra Cần đối chiếu, như Bất biến 4 của P-M63.
4. **Sửa kèm giá trị và biên đã xem**; khác hiện trạng thì `conflict.stale`, trừ khi hàng đã đúng giá trị và biên mới: thành công, không ghi, thay đổi trống. **Chỉ kiểm biên nào đổi**, để sửa được giá trị của bản ghi đang mất Chương làm mốc.
5. **Giữ** `fact_id`, giờ tạo, căn cứ. Bản ghi đã gỡ thì không sửa được: `conflict.state`.
6. **Việc Cần xử lý** xét lại trong cùng giao dịch, như `record_from` ([P-M69](P-M69-doi-moc-anh-huong-du-kien.md)): chỉ tính lại việc đang có, không mở việc mới, không mở lại việc đã đóng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, tra từng Chương trước và sau | như Mục tiêu |
| 2 | Ghi ở giữa hai bản ghi, hoàn tác | cả hai bản ghi như cũ |
| 3 | Ghi trùng đầu (chỉ đổi giá trị), hoàn tác | giá trị cũ, vẫn một hàng |
| 4 | Ghi cắt hai bản ghi cùng phủ mốc, hoàn tác | cả hai lấy lại biên |
| 5 | Sau lượt ghi có cắt hàng khác, sửa hoặc gỡ một trong các hàng, rồi hoàn tác | `conflict.state`, không ghi |
| 6 | Hoàn tác hai lần; lượt ghi chỉ thêm một hàng mà tác giả đã tự gỡ hàng đó, rồi hoàn tác | thành công, không ghi |
| 7 | Sửa cuối không sau đầu; giá trị sai kiểu; Chương không có trong mạch | `input.invalid` nêu `end`; `input.invalid` nêu `value`; `notfound.object` như `record_span` |
| 8 | Sửa thành khoảng chồng lên bản ghi khác | ghi được, tra ra Cần đối chiếu |
| 9 | Sửa với giá trị đã xem là cũ | `conflict.stale` |
| 10 | Dời Chương làm mốc giữa lượt ghi và hoàn tác | biên trỏ theo ID nên vẫn hoàn tác đúng |
| 11 | Gộp hồ sơ của lượt ghi vào hồ sơ khác, kể cả khi bản ghi trùng nên không được chuyển; gộp hồ sơ khác **vào** hồ sơ này mà không hàng nào của lượt đổi | `conflict.state`; hoàn tác được |
| 12 | Tắt dữ kiện theo mốc | `module.off` |
| 13 | Lượt sửa làm hết lý do của việc đang mở; lượt sửa gây một chỗ Cần đối chiếu mới | việc đóng hoặc đổi lý do; không mở việc mới |
| 14 | Gửi lại `record_span`, `record_from` cùng `op_id`; cùng `op_id` khác nội dung | ID cũ, thay đổi trống, không thêm hàng, không cắt lại; `conflict.state` |
| 15 | `record_from` trùng đầu, trùng giá trị: còn hàng khác phủ mốc; không còn hàng nào để cắt | vẫn cắt hàng kia như nay (cách tác giả giải Cần đối chiếu); không ghi, thay đổi trống |
| 16 | Hoàn tác rồi Lấy lại bản ghi vừa gỡ | cả hai cùng phủ, Cần đối chiếu, như P-M63 |
| 17 | Cuối của bản ghi trỏ Chương đã vào Lưu trữ: sửa thành «còn tiếp diễn», rồi hoàn tác | về đúng biên cũ, dù Chương vẫn ở Lưu trữ |
| 18 | Chỉ sửa giá trị của bản ghi mất Chương làm mốc | ghi được |
| 19 | Gửi lại `update_fact`; hoàn tác một lượt sửa hai lần | thành công, không ghi |
| 20 | Sửa ID không có, hoặc thuộc hồ sơ hay thuộc tính khác | `notfound.object` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` và bộ thử; `crates/lilikan-core/tests/facts_contract.rs`, `profile_merge.rs`, `profile_merge/shift.rs` chỉ đổi cách gọi. Không migration, không lệnh Tauri, không đổi `moc.v1`.

## Hợp đồng

- `record_span`, `record_from` nhận `op_id` và dùng làm `fact_id` của hàng mới. Tra ID đó trên cả bảng, trước mọi phép cắt. Gặp lại thì so với hàng **hiện tại**: `record_span` so hồ sơ, thuộc tính, giá trị, hai biên; `record_from` so hồ sơ, thuộc tính, giá trị, biên đầu. Giống thì trả ID cũ kèm thay đổi trống; khác, đã gỡ, hay thuộc chỗ khác thì `conflict.state`; màn thấy thay đổi trống thì không hiện Hoàn tác. Lượt ghi trùng đầu không tạo hàng nên gửi lại rơi vào ca 15.
- `record_span`, `record_from` trả thêm một `FactChange`: ID mới hoặc hàng trùng đầu, và các hàng đã đụng với giá trị, biên trước và sau. Kiểu chuyển được qua JSON để màn giữ cho nút Hoàn tác. Chỗ gọi cũ chỉ lấy ID vẫn dùng được, bộ thử chỉ đổi cách gọi.
- `update_fact(id, seen, value, start, end, now) -> FactChange`. `undo_record(change, now)` hoàn tác cả lượt ghi lẫn lượt sửa: đặt lại giá trị, hai biên, mốc gỡ của đúng các hàng đó, **không** kiểm lại biên (biên cũ có thể trỏ Chương đã vào Lưu trữ).
- `FactChange` mang ngữ cảnh, hồ sơ sau chuyển hướng, thuộc tính, và ảnh trước, sau của từng hàng. `undo_record` so ngữ cảnh, hồ sơ, thuộc tính này với phạm vi **đang mở sau chuyển hướng** trước khi so hàng; khác thì `conflict.state`. Chỉ so hàng thì ca 11 lọt, vì bản ghi trùng của hồ sơ nguồn nằm yên khi gộp.
- Quan hệ theo mốc dùng chung `Chain`: vẫn tự sinh ID, giữ nguyên hành vi; hoàn tác cho quan hệ không nằm trong phiếu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 200 bản ghi mỗi trường.
- **Ngoài miền:** biên theo phút, sự kiện, đoạn văn; đổi căn cứ; hoàn tác nhiều bước; nối hai bản ghi theo lời mời của màn.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Trả thay đổi, hoàn tác, sửa
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; bộ thử P-M47, P-M58, P-M63, P-M69 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1070 đã duyệt Đạt, PR ghép #1126 CI xanh.

## Không làm

Lệnh Tauri ([P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)); giao diện.

## Bàn giao

- **Đã đọc** 9/9 mục phiếu, 12/12 mục bước, Rust 1/1. Ngoài mục lục: phần còn lại của `mod.rs`, `storage.rs`, `history.rs`, `shift.rs` và bộ thử M7 (phiếu sửa chính mã này); `Order`, `Case` ở `tests/profile_merge.rs`, `scenes_of_chapters` của `tl.v1`, `ProfileMerge` (dựng ca 11, 13); báo cáo mô phỏng #1054; Hợp đồng của P-E43 (bên gọi).
- **Đã xong** — `record_span`, `record_from` nhận `op_id`, trả `FactChange`; thêm `update_fact` và `undo_record`, ở tệp mới `change.rs`. `FactChange` giữ nguyên chữ JSON của giá trị, nên hoàn tác trả đúng từng cột. So giá trị theo nội dung JSON, không theo thứ tự khóa. Quan hệ theo mốc dùng chung `Chain`, vẫn tự sinh ID và giữ chữ ký.
- **Kiểm** — fmt, Clippy, SQLite 2428/0, hợp đồng 558/0, `tools/check_*.py` và ba lệnh pnpm đạt. `cargo test` cả repo: mọi ca đạt trừ ba ca `p_c13` về tệp chỉ đọc, vì máy chạy bằng root; chạy lại cả nhóm bằng người dùng thường đạt 21/21. Sau lượt đó chỉ thêm một nhánh vào ca 18, chạy lại 82/82 ca M7. Gài 16 lỗi cố ý vào `change.rs`, `storage.rs`, lỗi nào cũng có ca đỏ. Bảng ca ở thân PR.
- **Cách đã chọn** — (1) Sửa một biên trong khi biên kia đã mất khỏi mạch: chỉ kiểm biên mới có trong mạch, không so được thứ tự nên vẫn ghi. (2) Hàng mới bị sửa rồi mới gỡ: hoàn tác trả `conflict.state`, vì nội dung khác lúc vừa ghi. (3) Gửi lại một lượt ghi đã hoàn tác: `conflict.state`, vì bản ghi đã gỡ.
- **Chỗ đặt ca** — Ca 11 gọi thẳng `FactsMerge` trong bộ thử M7, vì phiếu chỉ cho đổi cách gọi ở `tests/profile_merge.rs`. Để thử ca 13, 17, dữ liệu thử M7 nay bỏ Chương đã vào Lưu trữ khỏi mạch kể và trả cảnh theo Chương.
- **Còn mở** — P-E43 nối lệnh Tauri; thay đổi trống thì màn không hiện Hoàn tác. Mục lục đọc của P-E43 và P-M85 trỏ theo số dòng `storage.rs`, nay đã lệch: TL cập nhật.
- **Tiêu hao** — 1 phiên. Hạn mức và ngữ cảnh cao nhất không có số đo.

**Câu hỏi cho chủ dự án:** Không có.

**Đóng phiếu (TL, 29/12):** PR #1070 đã gộp vào `main` qua PR ghép #1126.
