# P-G14 · Dữ kiện theo mốc: nhiều điều cùng lúc, và «Chỉ trong Chương này» (lõi)

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, Wiki.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-84, MD-85 phần 1, MD-89 phần lõi. TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 1, 9, 10. TL sửa 31/12 theo [đối chiếu mục đích 1:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0111-quan-he.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M85](P-M85-codec-goi-du-kien-theo-moc.md); **Mở khóa** [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), [P-K02](P-K02-du-kien-theo-doan-van.md)

## Mục lục đọc

**5 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G14`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 1–202 | 1–202 | 679 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 150–300 | 150–300 | 489 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 1–140 | 1–140 | 450 |
| 4 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 30–60 | 30–60 | 1.197 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 205–270 | 205–270 | 239 |

## Mục tiêu

Hạnh gãy tay ở Chương 5, sốt ở Chương 7, hết sốt ở Chương 9. Tra Sức khỏe ở Chương 8 thấy cả hai, ở Chương 10 còn «gãy tay trái». Chương 9 hồi tưởng, ghi Cha Hạnh «còn sống» chỉ trong Chương đó: Chương 10 vẫn «đã chết». Nay ghi điều sau thì mất điều trước, và sửa một Chương hồi tưởng thì các Chương sau đổi theo.

## Bất biến

1. Trường «một giá trị» giữ đúng kết quả như nay.
2. Trường «nhiều điều cùng lúc»: thêm một điều không cắt điều đang có; chồng nhau không phải mâu thuẫn; mỗi điều có đầu, cuối riêng.
3. «Chỉ trong Chương này» không đổi giá trị ở bất kỳ Chương nào khác.
4. Đổi một trường từ nhiều về một khi đang có hai điều chồng nhau: không mất bản ghi nào, chỗ chồng nhau ra Cần đối chiếu.
5. Không giá trị nào bị chép sang bảng khác: giá trị nền vẫn ở Wiki.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Kết thúc «sốt» từ Chương 9 | «gãy tay trái» còn; Chương 9 không còn «sốt» |
| 3 | Thêm hai điều cùng chữ, khoảng chồng nhau | báo đã có, không thêm hàng |
| 4 | «Chỉ trong Chương này» ở giữa một khoảng dài; ở Chương cuối; ở Chương chưa có bản ghi nào | **không** tách khoảng cũ: thêm một bản ghi có đầu và cuối cùng là Chương đó, nghĩa là trọn Chương; Hoàn tác là gỡ một hàng |
| 4b | Ghi như ca 4 ở Chương 9 đang là Chương cuối, rồi viết thêm Chương 10; chen một Chương mới ngay sau Chương 9 | Chương 10, Chương mới vẫn «đã chết» |
| 4c | Trường nhiều điều có một điều «chưa quyết» hay biên chưa rõ | ô hiện các điều chắc chắn, rồi tới điều chưa rõ kèm lý do; không cả ô thành «Chưa xác định» |
| 5 | Dời Chương đó đi chỗ khác | theo P-M69, việc nêu đúng khoảng |
| 6 | Trường có giá trị nền ở hồ sơ; Chương 1 đến 11 chưa có bản ghi; bản ghi cuối đã hết ở Chương 20 | đọc ở **mọi** chỗ trống, trước và sau, trả «chưa có bản ghi» **kèm** giá trị nền, để màn hiện chữ nhạt |
| 7 | Trường tạo trước phiếu này; gói cũ | một giá trị, như nay |
| 8 | Gộp hồ sơ có cùng trường nhiều điều | giữ đủ các điều của hai bên |
| 9 | Gửi lại cùng `op_id`; ngắt giữa lượt ghi | một kết quả; hoặc không có gì |
| 10 | Bên đọc cũ của `moc.v1` | không vỡ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm phần gói, và bộ thử; `crates/lilikan-core/src/modules/m02_wiki/` (cờ của trường: đọc, ghi, gói); `contracts/facts.rs`, `contracts/` của Wiki, mô tả đọc, schema, bản giả (phiếu cho phép); **tối đa một** migration ở `m02_wiki/`; `lenh_nen_v0.toml` (mô tả lệnh tạo, sửa trường). Không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): nêu dạng trả về của trường nhiều điều trong `moc.v1` và bên đọc nào bị ảnh hưởng.
- **Trọn một Chương** ghi bằng biên đầu và biên cuối cùng một Chương; `CHECK` của bảng đã cho phép nên M7 không cần migration. Ở trường một giá trị, bên đọc cho nó thắng khoảng dài đang phủ. `FactsShift` không được coi dạng này là `empty_range`; codec của P-M85 nhận nguyên hai cột.
- Cờ nằm ở định nghĩa trường của M2, chỉ cho kiểu Chữ; đổi được sau.
- Bỏ điều kiện `time_varying = 1` ở P-M47 khi chọn trường để ghi: mọi trường đang tạo với cờ sai mà không lệnh nào đổi.
- Sức khỏe, Đồ mang theo có bật sẵn hay không: **chờ chủ dự án**; phiếu này để tắt.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20 điều cùng lúc, 5.000 dữ kiện.
- **Ngoài miền:** đọc Chương hồi tưởng theo giờ (P-K01; chờ chủ dự án); số lượng của đồ vật.

## Phần 2 · Bậc và kỹ năng «Chỉ trong Chương này» (MD-217)

Hạnh lên bậc 3 từ Chương 5. Chương 9 hồi tưởng ngày mới nhập môn: ghi bậc 1 chỉ trong Chương 9 thì Chương 10 vẫn là bậc 3. Nay bậc là chuỗi mốc chỉ có đầu nên ghi ở Chương 9 là các Chương sau tụt bậc theo.

| # | Tình huống | Được |
|---|---|---|
| 11 | Ca trên, với bậc và với kỹ năng | như trên; Chương 9 đọc ra bậc 1 |
| 12 | Chen một Chương mới sau Chương 9; dời Chương 9 | Chương mới vẫn bậc 3; ghi chú đi theo Chương 9 |
| 13 | Hoàn tác; gửi lại cùng `op_id`; sao lưu, phục hồi, nhập gói; gói cũ | gỡ một hàng; một kết quả; đủ; đọc như nay |

- Cùng nghĩa và cùng chữ với phần dữ kiện: đầu và cuối cùng một Chương, thắng khoảng dài đang phủ. Lần giữ đang có không bị cắt.
- Phạm vi thêm: `crates/lilikan-core/src/modules/m03_rel/` (`ranks/`, `skills/`, phần gói) và bộ thử; **tối đa một** migration ở `m03_rel/` nếu bảng chưa có cột cuối.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-M47, P-M58, P-M63, P-M69, P-K06 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh ([P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)), màn ([P-E44](P-E44-noi-wiki-x-timeline.md)).

## Bàn giao

Điền trước khi mở PR.
