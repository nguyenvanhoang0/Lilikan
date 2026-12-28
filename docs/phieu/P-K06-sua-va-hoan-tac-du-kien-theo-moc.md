# P-K06 · Sửa một bản ghi theo mốc và hoàn tác đúng một lượt ghi

- **Tạo lúc** 2026-12-29 01:10 (UTC+07:00)
- **Ảnh hưởng đến** lệnh và màn Wiki × Timeline ([P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), [P-E24](P-E24-man-wiki-x-timeline.md)).
- **Bản sửa của** Không có. Tách từ [báo cáo định kỳ 29/12 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0030.md), mục 6 (TL 29/12). TL sửa theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 4 và 11. 

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M47](P-M47-trang-thai-theo-moc.md), [P-M63](P-M63-giu-ban-ghi-da-go.md) đã gộp); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**3 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K06`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 185–403 | 185–403 | 712 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 30–120 | 30–120 | 295 |
| 3 | `docs/phieu/P-M63-giu-ban-ghi-da-go.md` | dòng 37–42 | 37–42 | 228 |

## Mục tiêu

Hạnh ở «Nhà ven sông» từ Chương 1. Tác giả ghi «Chợ Đêm» từ Chương 12: bản ghi trước bị cắt ở Chương 12. Bấm Hoàn tác thì «Nhà ven sông» lại kéo dài như cũ. Sửa «Chợ Đêm» thành «Chợ Nổi», bắt đầu từ Chương 13: chỉ bản ghi đó đổi. Hôm nay lõi không có hàm sửa, và gỡ «Chợ Đêm» để lại ô trống.

## Bất biến

1. **Hoàn tác trả đúng mọi hàng lượt đó đã đụng:** hàng bị cắt lấy lại biên cuối cũ; hàng trùng đầu lấy lại giá trị cũ; hàng mới thêm thì đánh dấu gỡ, không xóa.
2. **Chỉ hoàn tác khi chưa ai đổi tiếp.** Một trong các hàng đó khác lúc vừa ghi xong: `conflict.state`, không ghi gì.
3. **Sửa chỉ đổi một hàng.** Không cắt, không kéo dài hàng khác. Chồng lên bản ghi khác thì cả hai còn, tra ra Cần đối chiếu, như Bất biến 4 của P-M63.
4. **Sửa kèm giá trị và biên đã xem**; khác hiện trạng thì `conflict.stale`.
5. **Giữ** `fact_id`, giờ tạo, căn cứ. Bản ghi đã gỡ thì không sửa được: `conflict.state`.
6. **Việc Cần xử lý** xét lại trong cùng giao dịch, như `record_from`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, tra từng Chương trước và sau | như Mục tiêu |
| 2 | Ghi ở giữa hai bản ghi, hoàn tác | cả hai bản ghi như cũ |
| 3 | Ghi trùng đầu (chỉ đổi giá trị), hoàn tác | giá trị cũ, vẫn một hàng |
| 4 | Ghi cắt hai bản ghi cùng phủ mốc, hoàn tác | cả hai lấy lại biên |
| 5 | Sau lượt ghi, sửa hoặc gỡ một trong các hàng, rồi hoàn tác | `conflict.state`, không ghi |
| 6 | Hoàn tác hai lần | lần hai không ghi, trả thành công |
| 7 | Sửa cuối không sau đầu; Chương lạ; giá trị sai kiểu | `input.invalid` nêu `end`, `start`, `value` |
| 8 | Sửa thành khoảng chồng lên bản ghi khác | ghi được, tra ra Cần đối chiếu |
| 9 | Sửa với giá trị đã xem là cũ | `conflict.stale` |
| 10 | Dời Chương làm mốc giữa lượt ghi và hoàn tác | biên trỏ theo ID nên vẫn hoàn tác đúng |
| 11 | Gộp hồ sơ giữa lượt ghi và hoàn tác | `conflict.state` |
| 12 | Tắt dữ kiện theo mốc | `module.off` |
| 13 | Lượt sửa làm hết hoặc sinh «Chưa xác định» | việc Cần xử lý đóng, mở theo |

| 14 | Gửi lại `record_span`, `record_from` cùng `op_id`; cùng `op_id` khác nội dung | ID cũ, thay đổi trống, không thêm hàng, không cắt lại; `conflict.state` |
| 15 | `record_from` trùng đầu và trùng giá trị | không ghi, thay đổi trống |
| 16 | Hoàn tác rồi Lấy lại bản ghi vừa gỡ | cả hai cùng phủ, Cần đối chiếu, như P-M63 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` và bộ thử. Không migration, không lệnh Tauri, không đổi `moc.v1`.

## Hợp đồng

- `record_span`, `record_from` nhận `op_id` và dùng làm `fact_id` của hàng mới. Gặp lại ID đó thì so nội dung lúc ghi, trả ID cũ kèm thay đổi trống; màn thấy thay đổi trống thì không hiện Hoàn tác. Lượt ghi trùng đầu không tạo hàng nên gửi lại rơi vào ca 15.
- `record_span`, `record_from` trả thêm một `FactChange`: ID mới hoặc hàng trùng đầu, và các hàng đã đụng với giá trị, biên trước và sau. Kiểu chuyển được qua JSON để màn giữ cho nút Hoàn tác. Chỗ gọi cũ chỉ lấy ID vẫn dùng được, bộ thử chỉ đổi cách gọi.
- `undo_record(change, now)`; `update_fact(id, seen, value, start, end, now)` trả hàng trước đó, nên hoàn tác một lượt sửa là gọi lại `update_fact` với giá trị cũ.
- Quan hệ theo mốc dùng chung `Chain`: vẫn tự sinh ID, giữ nguyên hành vi; hoàn tác cho quan hệ không nằm trong phiếu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 200 bản ghi mỗi trường.
- **Ngoài miền:** biên theo phút, sự kiện, đoạn văn; đổi căn cứ; hoàn tác nhiều bước; nối hai bản ghi theo lời mời của màn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Trả thay đổi, hoàn tác, sửa
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; bộ thử P-M47, P-M58, P-M63, P-M69 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri ([P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)); giao diện.

## Bàn giao

Điền trước khi mở PR.
