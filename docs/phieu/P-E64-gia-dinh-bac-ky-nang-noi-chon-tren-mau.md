# P-E64 · Tab Quan hệ: cây gia đình, cấp bậc, cây kỹ năng, nơi chốn trên dữ liệu mẫu

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1169](https://github.com/nguyenvanhoang0/Lilikan/pull/1169). TL sửa 30/12 theo [đối chiếu mục đích 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-46, MD-48, MD-52. TL sửa 30/12 theo mô phỏng [#1301](https://github.com/nguyenvanhoang0/Lilikan/pull/1301). TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 4. Vòng 2 [#1306](https://github.com/nguyenvanhoang0/Lilikan/pull/1306): TL chốt nốt. TL sửa 31/12 theo [đối chiếu mục đích 1:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0111-quan-he.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 2:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0222-quan-he.md).

- **Làn** B · **Bước** Đợt 4 (8A) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1306 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M71](P-M71-cay-gia-dinh-va-xung-ho.md) đã gộp) ([P-E37](P-E37-man-quan-he-cua-ho-so.md) đã gộp #1211); **Mở khóa** phần gia đình, bậc, nơi chốn của [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**18 mục · khoảng 8.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E64`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/A18-Quan-he-Wiki.dc.html` | dòng 1434–1486 | 1434–1486 | 2.113 |
| 2 | `docs/thiet-ke/van-ban/A18-Quan-he-Wiki.md` | dòng 22–59 | 22–59 | 585 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/family/types.rs` | dòng 1–159 | 1–159 | 512 |
| 4 | `docs/phieu/P-E37-man-quan-he-cua-ho-so.md` | dòng 29–63 | 29–63 | 754 |
| 5 | `app/src/lib/features/relations/RelationsTab.svelte` | dòng 40–190 | 40–190 | 440 |
| 6 | `app/src/lib/features/relations/RelationMap.svelte` | dòng 1–140 | 1–140 | 532 |
| 7 | `app/src/lib/features/relations/map.ts` | dòng 1–120 | 1–120 | 526 |
| 8 | `app/src/lib/features/relations/sample.ts` | dòng 1–320 | 1–320 | 1.166 |
| 9 | `app/tests/relations.spec.js` | dòng 142–169 | 142–169 | 102 |
| 10 | `app/tests/relations.spec.js` | dòng 333–397 | 333–397 | 277 |
| 11 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 62–69 | 62–69 | 42 |
| 12 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 202–226 | 202–226 | 91 |
| 13 | `crates/lilikan-core/src/modules/m03_rel/skills/read_model.rs` | dòng 23–46 | 23–46 | 126 |
| 14 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 11–37 | 11–37 | 101 |
| 15 | `app/tests/relations.spec.js` | dòng 75–85 | 75–85 | 49 |
| 16 | `app/src/lib/features/relations/RelationList.svelte` | dòng 31–83 | 31–83 | 114 |
| 17 | `app/src/lib/features/relations/relations.ts` | dòng 158–185 | 158–185 | 167 |
| 18 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 203–228 | 203–228 | 691 |

## Mục tiêu

Ở tab Quan hệ của Hạnh: xem cây gia đình với xưng hô; chọn Chương «Cầu Bến Gió» thì Hạnh ở bậc Phụ chèo; ở «Bên kia mùa nước lớn» thì Hạnh ở Bến Gió cùng ai. Ở «Cầu Bến Gió», kỹ năng «Vượt nước lớn» là «học sớm, còn thiếu Đọc con nước, Bơi».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đèn bão, cạnh «đang giữ» | mũi tên từ người giữ tới vật |
| 2 | Thái độ chưa rõ biên đầu, xem trước biên cuối | dấu riêng, khác «không có thái độ» |
| 3 | Loại thái độ tự đặt có tên ngược | phía đích nằm ở nửa của đầu kia |
| 4 | Mở sơ đồ bốn hồ sơ; 300 hồ sơ; bấm «Phóng to» lần đầu | thấy trọn; chữ còn đọc được, hồ sơ đang mở ở giữa; không lệch tâm |
| 5 | Thêm cha nuôi cho Hạnh (người mới đang ở Bến Gió, chưa có trong cây); thêm cha ruột thứ ba | cây thêm người, xưng hô «chưa tính ở bản mẫu»; báo đã đủ hai cha mẹ ruột |
| 6 | Mốc trước đám cưới của người chú; «Mọi lúc» | chưa có cạnh vợ chồng; có cạnh kèm khoảng |
| 7 | Hồ sơ chưa có quan hệ nào | vẫn mở được Cấp bậc, Kỹ năng |
| 8 | Bốn trạng thái kỹ năng: Hạnh ở hai Chương; «đã mất» xem ở Ông Sáu, «Cầu Bến Gió» | đúng chữ và dấu |
| 9 | Gỡ quan hệ cha của Hạnh, rồi Hoàn tác; sửa khoảng | cây theo kịp danh sách |
| 10 | Bà Tư chưa ghi giới tính; chọn Nam; chọn Nữ | «chưa ghi giới tính của Bà Tư» kèm chỗ chọn; «bác hoặc chú»; «bác hoặc cô», cả hai kèm «chưa biết ai lớn hơn» |
| 11 | Người có trong cây mà bảng xưng hô không có từ (MD-320) | ghi đường đi: «vợ của em chồng», «cha của ông nội»; không để trống |

## Phạm vi sửa

`app/src/lib/features/relations/`, `app/tests/relations.spec.js`, tệp nợ hình của phiếu ở `docs/phat-trien/no-hinh/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- Dùng khung, ô chọn mốc, dữ liệu và cách nhận hàm xử lý qua props của [P-E37](P-E37-man-quan-he-cua-ho-so.md).
- **Gia đình theo cùng ô chọn mốc** với danh sách: chọn Chương trước đám cưới thì chưa có cạnh vợ chồng; mỗi cạnh ghi khoảng. Xưng hô có nhiều từ thì ghi **đúng** điều đang thiếu, hai câu riêng: «chưa biết ai lớn hơn» («bác hoặc chú»), «chưa ghi giới tính của Bà Tư» (kèm chỗ chọn ngay tại đó). Có một ca cho mỗi câu (MD-214).
- Lỗi mẫu «đã đủ số» của P-E37 đổi sang ca cha **ruột** thứ ba; cha nuôi thêm được ([P-G05](P-G05-quan-he-gia-dinh-theo-moc.md)).
- Bốn cách xem: cây gia đình, thang bậc, cây kỹ năng, cây nơi chốn (kèm ai đang ở đó).
- Xưng hô, bậc tại mốc, kỹ năng còn thiếu là dữ liệu tính sẵn trong mẫu, **mang mã** như `Term`, `Role`, chữ để ở `vi.json`; không viết lại luật.
- **Cạnh và nút của cây lấy từ quan hệ cha mẹ, vợ chồng đang có trong danh sách,** nên thêm, gỡ, sửa khoảng, Hoàn tác đều theo kịp. Chỉ xưng hô là tính sẵn, và chỉ tính cho Hạnh: đường đi chạm cạnh vừa đổi, hoặc xem cây của hồ sơ khác, thì ghi «chưa tính ở bản mẫu».
- Danh sách xếp theo bảng họ ở đặc tả 30/11 §4.2; trong một họ giữ thứ tự tạo. Chỉ xếp ở `RelationList.svelte`, không ở `rowsFor`, để phím mũi tên trên sơ đồ giữ thứ tự.
- Sơ đồ kéo hai chiều, có nút phóng; cùng dữ liệu có dạng danh sách. Mỗi cạnh có chữ.
- **Mỗi cách xem ở từng mốc:**

| Cách xem | «Mọi lúc» | Chọn cảnh |
|---|---|---|
| Gia đình | mọi cạnh, kèm khoảng | theo Chương chứa cảnh |
| Cấp bậc | lịch sử giữ bậc; không ghi «đang ở bậc» | đúng cảnh |
| Kỹ năng | mọi lần học, mất; không ghi «còn thiếu» | đúng cảnh |
| Nơi chốn, ai ở đó | mọi khoảng | theo Chương chứa cảnh |

- **Chọn cách xem bằng dropdown** «Cách xem» (sáu mục). Địa điểm chỉ có Danh sách, Mạng, Nơi chốn; Vật phẩm, Tổ chức có Danh sách, Mạng. **Cấp bậc** luôn có ở Nhân vật, và hiện thêm ở hồ sơ có loại mà ít nhất một hệ áp cho, như hệ «Phẩm cấp đan dược» của Vật phẩm; **Kỹ năng** hiện ở Nhân vật và Sinh vật (MD-215). Câu trống nằm trong từng cách xem: hồ sơ chưa có quan hệ vẫn xem được bậc.
- Kỹ năng có đủ: chưa học (đủ điều kiện hoặc còn thiếu), đã học, đã học khi còn thiếu, đã mất.
- Cạnh `certain` sai vẽ cùng dấu với thái độ «Chưa rõ ở mốc này»; cạnh đã kết thúc có chữ. Cờ «đã kết thúc» tên `former`, như `Kin.former`. Tên trường lấy đúng ở [P-G05](P-G05-quan-he-gia-dinh-theo-moc.md).
- **Dữ liệu thêm vào `sample.ts`:** một anh em trai của cha Hạnh, chưa rõ tuổi, là con **ruột** của Ông Sáu (Cha Hạnh là con nuôi, nên đường đi kèm dấu nuôi); vợ người đó, cưới từ «Cầu Bến Gió»; một người «đang ở» Bến Gió tới «Bên kia mùa nước lớn». Không thêm quan hệ trực tiếp cho Hạnh (nhiều ca đếm đúng năm dòng). `check()` đếm cha mẹ **ruột**. Đặt tên cho ba người mới. Người thứ tư là «Bà Tư», chị em ruột của cha Hạnh, chưa ghi giới tính, chưa rõ tuổi; mẫu mang sẵn ba kết quả xưng hô: chưa chọn, chọn Nam («bác hoặc chú»), chọn Nữ («bác hoặc cô»). `first` giữ bậc và kỹ năng của Hạnh. `many` giữ đúng 300 quan hệ: đổi hai quan hệ thành cha, mẹ của Hạnh, phần còn lại của cây nối qua hai người đó.
- `RelationType` thêm số họ; tên họ, tầng ở `vi.json` theo đặc tả 30/11 §4.2; họ 17 cuối danh sách, không có tầng. `off` là một tình huống cho cả tab; ẩn từng phần do [P-E38](P-E38-noi-man-quan-he.md) làm.
- Tình huống: `first`, `loading`, `read_only`, `off`, `many` (cây 80 người, 300 kỹ năng).
- **Sửa kèm bốn chỗ của P-E37** (duyệt [#1211](https://github.com/nguyenvanhoang0/Lilikan/pull/1211)), mỗi chỗ một ca đỏ trước:
  - sơ đồ có dấu chiều cho loại không có tên ngược («đang giữ», «bảo hộ»);
  - thái độ «Chưa rõ ở mốc này» không vẽ như chắc chắn có, dùng dấu khác đường đứt đang mang nghĩa «không có thái độ»;
  - chia hai phía thái độ theo `relation.source_id`, không theo `incoming`;
  - thêm chú giải dưới sơ đồ, tiêu đề tầng và họ ở danh sách; mở sơ đồ ở «Vừa khung» nhưng không nhỏ hơn 0,6, quá mức đó thì đặt hồ sơ đang mở vào giữa; «Phóng to» lần đầu không lệch tâm.
- Thêm vợ chồng thứ hai cùng lúc: thêm được, có câu nhắc; chỉ cha mẹ ruột thứ ba mới báo đã đủ (chủ dự án chốt 30/12).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** mức Nâng cao; trục năm; sửa bậc, kỹ năng.

## Tiến độ

- [x] Phần 1: bốn chỗ sửa kèm của P-E37 (ca 1–4), tầng và họ ở danh sách
- [x] Phần 2: ô «Cách xem», gia đình và xưng hô (ca 5, 6, 7, 9, 10, 11)
- [x] Phần 3: cấp bậc, kỹ năng, nơi chốn (ca 7, 8), tình huống `many` đủ 80 người và 300 kỹ năng
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, đỏ trước khi sửa.
- [x] Được đổi kỳ vọng của P-E37 ở: ca cha mẹ thứ ba (nay dùng «nuôi» mà đòi bị từ chối), ca sửa khoảng cha mẹ, ca «all time shows five relations» (thứ tự dòng), hai ca kéo (phóng to trước rồi mới kéo), các ca bấm nút cách xem. Kể tên ở Bàn giao.
- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [x] Cây 80 người: kéo, phóng không giật thấy rõ. Không cuộn ngang trang ở 1.100 px.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1743 đã duyệt Đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Lệnh thật ([P-E38](P-E38-noi-man-quan-he.md)).

## Bàn giao

**Trạng thái:** chờ duyệt. Hai phiên; đã đọc 18/18. Còn ô Người kiểm.

**Đã làm.** Phần 1 ở commit 6e695cd8. Phần 2 và 3: ô «Cách xem» sáu mục theo loại hồ sơ; cây gia đình kèm xưng hô; thang bậc; cây kỹ năng; nơi chốn và ai ở đó. Tình huống `many` có cây 80 người, 300 kỹ năng.

| Ca | Bộ thử (`relations.spec.js`) | Trên mã cũ |
|---|---|---|
| 1, 2, 4 | «case 1», «case 2», hai ca «case 4» | đỏ |
| 3 | `relations.test.js` «case 3» | đỏ |
| 5, 6, 7, 8, 9, 10 | «case 5» (hai ca) tới «case 10» | đỏ |
| 11 | hai ca «case 11» | đỏ |
| Vợ chồng thứ hai, bậc, nơi chốn, bàn phím, 1.100 px | năm ca riêng | đỏ |

Ca mới và ca đổi kỳ vọng chạy lặp 10/10. Ca Phần 2, 3 đỏ trên mã cũ phần lớn vì chưa có cách xem đó.

**Đổi kỳ vọng của P-E37:** cha mẹ thứ ba, sửa khoảng cha mẹ (nay dùng cha ruột «Hai Đước»), «all time shows five relations», hai ca kéo, các ca mở sơ đồ và ca bàn phím (nút cách xem thành dropdown).

**Điểm nối cho P-E38.**

- `RelationBoard` thêm `kin`, `ranks`, `skills`: dữ liệu tính sẵn, màn chỉ đọc. Thay `sample-family.ts`, `sample-tools.ts` bằng lệnh.
- `Kin.path` là mã từ, đi từ người đó về phía người nhìn; đường đi của P-G78 là chặng `role`, đi chiều ngược lại, nên cần một phép đổi.
- `ongender` ghi giới tính; `layers.ts` xếp chỗ cho cả hai cây.

**Chỗ lệch bản sao.** Chú giải mạng dùng năm dấu, chưa có màu theo từng thái độ. Cây gia đình và cây kỹ năng không có hàng chú giải vì mỗi cạnh, mỗi nút đã có chữ. Không có trục năm.

**Câu hỏi cho TL.**

1. «vợ của em chồng» không xảy ra được trong cây của Hạnh, nên chỉ thử ở hàm dựng chữ. Mã `husbands_younger_sibling` là tên tạm, chờ P-G78 đặt.
2. «Bà Tư» là con ruột của Ông Sáu như người chú, vì mẫu chưa có cha mẹ ruột của Cha Hạnh. Có cần thêm không?

**Tiêu hao:** không đo được % hạn mức trong phiên này.

**Đóng phiếu (TL, 1/1):** PR #1743 đã gộp vào `main` qua PR ghép #1789. Tab Quan hệ trên dữ liệu mẫu. Nhãn cạnh đè nhau, câu tóm tắt ở Nơi chốn: P-E38.
