# P-G14 · Dữ kiện theo mốc: nhiều điều cùng lúc, và «Chỉ trong Chương này» (lõi)

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, Wiki.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-84, MD-85 phần 1, MD-89 phần lõi. TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 1, 9, 10. TL sửa 31/12 theo [đối chiếu mục đích 1:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0111-quan-he.md). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo [đối chiếu mục đích 5:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0514-du-kien-theo-moc.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). Chủ dự án chốt 31/12 08:03, câu 36 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M85](P-M85-codec-goi-du-kien-theo-moc.md) đã gộp #1536); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), [P-K02](P-K02-du-kien-theo-doan-van.md)

## Mục lục đọc

**5 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G14`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 1–204 | 1–204 | 684 |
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
- **Sức khỏe, Đồ mang theo bật sẵn** «Nhiều điều cùng lúc» ở trường gợi ý của Lilikan, tức với trường tạo từ nay. Trường đã tạo ở Truyện cũ giữ một giá trị, tác giả tự đổi được (ca 7).
- Bậc, kỹ năng «Chỉ trong Chương này» tách sang [P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md), cùng nghĩa và cùng chữ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20 điều cùng lúc, 5.000 dữ kiện.
- **Ngoài miền:** đọc Chương hồi tưởng theo giờ ([P-K01](P-K01-du-kien-theo-moc-the-gioi.md) Phần 2); số lượng của đồ vật.

## Phần 2 · Gỡ, sửa, cất Chương: bản ghi kề bên không bị bỏ quên (MD-232 đến 235)

Ghi mới thì app tự kết thúc bản ghi trước. Gỡ, sửa hay cất một Chương thì không, nên một thao tác nhỏ để lại ô trống, mâu thuẫn giả hoặc «Chưa xác định» trên cả Truyện.

| # | Tình huống | Được |
|---|---|---|
| 11 | «mất tích» từ Chương 3, chưa rõ đến đâu; ghi «đã về làng» từ Chương 40 | Chương 40 trở đi là «đã về làng»; «mất tích» kết thúc ở **đầu chắc chắn kế tiếp** sau nó, muộn nhất là Chương 40, nên các Chương ở giữa chắc chắn. Kết quả nêu bản ghi vừa được kết thúc |
| 11b | Như ca 11 mà đã có «bị thương» từ Chương 20 đến 30 | «mất tích» kết thúc trước Chương 20; Chương 20 đến 29 vẫn là «bị thương», không có việc cần đối chiếu |
| 11c | Bản ghi có **đầu** chưa rõ | chỉ đặt chỗ kết thúc; các Chương trước vẫn «Chưa xác định» |
| 12 | «khỏe» từ 1, «gãy tay» từ 3; cất Chương 3 | Chương 1, 2 «khỏe», từ Chương 4 «gãy tay»: mốc trỏ Chương ở Lưu trữ mà kho còn giữ chỗ thì tính là Chương kế còn lại, kèm dấu «không chắc» **chỉ ở hai bản ghi đó**. Hai việc vẫn vào Cần xử lý |
| 12b | Như ca 12, ghi lại «gãy tay» từ Chương 4 | hết «không chắc» từ Chương 4 |
| 12c | Chương 9 có «còn sống» **chỉ trong Chương này**; cất Chương 9 | Chương 10 không đổi: bản ghi trọn một Chương mà Chương đó ở Lưu trữ thì bỏ qua khi đọc; khôi phục thì có lại |
| 12d | Mốc trỏ **cảnh**: cất cảnh 12.2, hoặc cất Chương 12 | tính là đơn vị kể kế tiếp còn lại, cùng dấu «không chắc» |
| 12e | Cất Chương cuối; cất cả Quyển | không có chỗ chuyển, chỉ trả số bản ghi bị động tới; đọc theo ca 12 |
| 13 | Đổi «giữ bến» từ Chương 52 thành từ Chương 30, chọn dời kèm | bản ghi trước kết thúc đúng chỗ mới, không có mâu thuẫn; một giao dịch, một Hoàn tác. Không chọn thì như nay |
| 14 | Như ca 13 mà mốc mới vượt qua cả bản ghi trước | xem trước nêu các giá trị sẽ bị chồng; không tự gỡ bản ghi nào |
| 15 | Gỡ «lành» (từ Chương 4) khi «gãy tay» vừa hết ở đó, chọn kéo dài | «gãy tay» chạy tiếp tới bản ghi kế; một Hoàn tác |
| 15b | Gỡ mà không kéo dài | chỗ trống trả «chưa có bản ghi» kèm cờ «trống do gỡ», để màn không hiện giá trị nền ở đó |
| 16 | Chuyển mốc của mọi bản ghi đang trỏ một Chương, **gồm cả mốc trỏ cảnh của Chương đó**, sang Chương khác | cả đầu lẫn cuối, một giao dịch, một Hoàn tác; trả số bản ghi đã chuyển. Không chuyển bản ghi «chỉ trong Chương này» |
| 16b | «gãy tay» từ Chương 12, «bó bột» từ Chương 13; chuyển mốc của Chương 12 sang 13 | «gãy tay» có đầu trùng cuối nên được đánh dấu gỡ trong cùng giao dịch, **không** thành «trọn Chương 13»; Chương 13 là «bó bột»; Hoàn tác trả lại |

- Ca 11 đổi Bất biến 7 của P-M47, ca 12 đổi Bất biến 2: ghi câu mới ở phiếu đó, kể ca đổi kỳ vọng ở Bàn giao.
- Ca 13, 15, 16 trả **một kiểu thay đổi mới** mang nhiều nhóm hồ sơ, trường và cờ «hàng này vừa bị gỡ»; `FactChange` nay chỉ mang một hồ sơ, một trường nên không hoàn tác được các ca này. Số bản ghi đang trỏ một Chương là một hàm đọc của M7.
- Ca 13, 15, 16 là hàm ở lõi; lệnh ở [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), màn ở [P-E44](P-E44-noi-wiki-x-timeline.md).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 11, 12, 13, 15 đỏ trước khi sửa.
- [ ] Bộ thử của P-M47, P-M58, P-M63, P-M69, P-K06 đạt, không đổi kỳ vọng, trừ các ca về biên mất và biên chưa rõ, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh ([P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)), màn ([P-E44](P-E44-noi-wiki-x-timeline.md)).

## Bàn giao

Điền trước khi mở PR.
