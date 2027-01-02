# P-K01 · Dữ kiện có hiệu lực theo phút thế giới và theo sự kiện

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** M7, `moc.v1`, codec M7.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 9. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 4. Chủ dự án chốt 31/12 08:03, câu 35 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1730.md). TL sửa 31/12 theo mô phỏng [#1759](https://github.com/nguyenvanhoang0/Lilikan/pull/1759). TL sửa 31/12 theo mô phỏng [#1765](https://github.com/nguyenvanhoang0/Lilikan/pull/1765). TL sửa 1/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0530.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 6:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0616-du-kien-theo-moc.md). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 1/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0730.md). Phép so giờ đặt ở `contracts/` để [P-K28](P-K28-menh-de-o-chuong-hoi-tuong.md) dùng lại (mô phỏng #1804). TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md). TL sửa 2/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0930.md). TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Schema · **Mô phỏng** #1765 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K02](P-K02-du-kien-theo-doan-van.md) ([P-M98](P-M98-lich-v1-tren-du-lieu-that.md) đã gộp #1168) ([P-M85](P-M85-codec-goi-du-kien-theo-moc.md) đã gộp #1536) ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) đã gộp #1651) ([P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) đã gộp #1821); **Mở khóa** [P-K28](P-K28-menh-de-o-chuong-hoi-tuong.md), M7 bước 2 (đợt 6)

## Mục lục đọc

**5 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K01`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1033–1080 | 1033–1080 | 1.161 |
| 2 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 1–110 | 1–110 | 709 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 80–130 | 80–130 | 141 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 208–355 | 208–355 | 540 |
| 5 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–40 | 1–40 | 637 |

## Mục tiêu

Trận lụt xảy ra ở phút 397.320, được kể ở Chương 9 (hồi tưởng) và Chương 14. Dữ kiện «con đò thủng mạn từ sau trận lụt» tra tại cảnh 4.1, kể chuyện trước lũ, ra chưa thủng; tại cảnh 10.1 ra đã thủng.

## Bất biến

1. Tra tại một cảnh thì so bằng giờ của cảnh đó, không bằng thứ tự kể, khi biên là phút hoặc sự kiện. Tra tại một Chương là tra tới **hết** Chương ([P-G79](P-G79-du-kien-gia-tri-chung-va-chi-trong-chuong.md) ca 12): lấy giờ đầu của cảnh cuối cùng đã có bản văn **và không nằm trong đoạn hồi tưởng** của Chương (nhận ra như [P-G39](P-G39-thieu-gio-chi-tinh-tu-luc-bat.md) ca 10c); cả Chương là hồi tưởng thì lấy cảnh cuối; biên đầu của dữ kiện ghi theo Chương lấy cảnh đầu tiên đã có bản văn **và không thuộc hồi tưởng**; cả Chương là hồi tưởng thì lấy cảnh đầu; Chương chưa chia cảnh là «không rõ».
2. Cảnh chưa có giờ: kết quả là «không rõ», không coi là trước hay sau.
3. Sự kiện dời giờ thì dữ kiện neo theo nó dời theo, không ghi lại.
4. Hai **bản ghi** cùng một thuộc tính, một có biên theo Chương, một có biên theo phút hay sự kiện, mà không so được với nhau: Cần đối chiếu, nêu lý do. Biên **đều theo Chương** mà cảnh thiếu giờ thì không phải ca này: đọc theo thứ tự Chương kèm dấu (Phần 2).
5. **Ghi từ sự kiện E** (hoặc phút P): bản ghi đang phủ E kết thúc ở E, như `record_from` với Chương. Không cắt thì «còn lành» và «đã thủng» cùng phủ, ra Cần đối chiếu.
6. Tắt Lịch: các dữ kiện này vẫn còn, đọc ra «không rõ».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Tra tại cảnh chưa có giờ | không rõ |
| 2b | Tra tại cảnh chỉ ghi «ngày 276», cùng ngày với trận lụt ([P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md)) | không rõ, vì chưa biết trước hay sau trong ngày |
| 2c | Neo theo «Vỡ đê», sự kiện chỉ ghi «năm 812» ([P-G84](P-G84-su-kien-chi-biet-nam.md)); tra ở cảnh trong năm 812, ở cảnh năm 813 | không rõ; đã xảy ra |
| 3 | Dời sự kiện muộn hơn giờ của cảnh 10.1 | cảnh 10.1 thành chưa thủng |
| 4 | Sự kiện chỉ có thứ tự trước, sau, không có phút | không rõ, nêu lý do |
| 5 | Sự kiện vào Lưu trữ | dữ kiện vào Cần gắn lại |
| 6 | Hai dữ kiện, một theo Chương, một theo phút | Cần đối chiếu |
| 7 | Tắt Lịch; bật lại | không rõ; như cũ |
| 8 | Sao lưu, phục hồi | như cũ |
| 9 | Bên đọc cũ của `moc.v1` | không vỡ |
| 10 | Tra tại Chương 10 có ba cảnh, cảnh cuối chưa có bản văn; Chương chưa chia cảnh | theo cảnh thứ hai; không rõ |
| 10b | Đê vỡ giữa cảnh hai và cảnh ba của Chương 10; tra tại Chương 10; tại cảnh hai | đã thủng; chưa thủng |
| 10c | Chương 10 kể ngày 302, khép bằng một cảnh hồi tưởng ngày 10; «gãy tay» từ ngày 300; tra tại Chương 10 | gãy tay; cột có `has_flashback` |
| 10e | Chương 10 **mở** bằng một cảnh hồi tưởng ngày 10 rồi kể ngày 302; ghi «gãy tay» từ Chương 10; tra ở Chương 1 (ngày 290) | chưa gãy tay. Muốn ghi điều của chính cảnh hồi tưởng thì gắn vào cảnh đó |
| 10d | Cảnh cuối (không phải hồi tưởng) chưa ghi giờ, các cảnh trước đều có | không rõ |
| 11 | «Còn lành» từ đầu, ghi «đã thủng» từ sự kiện | hai bản ghi nối nhau, không có Cần đối chiếu |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm codec, `contracts/facts.rs`, một tệp mới ở `crates/lilikan-core/src/contracts/` cho phép so theo giờ dùng chung, bản giả, `moc.v1.toml` và schema, bộ thử. `crates/lilikan-core/tests/fact_package/` (ca đang chờ từ chối biên theo phút đổi sang nhận), `src-tauri/src/module_hooks.rs`, `wiki.rs` (nối Lịch). Không migration: `0002` đã đủ cột.

## Hợp đồng

- Biên nhận thêm `world` (phút) và `event` (ID sự kiện, trước hoặc sau).
- Phải xong cùng lúc ba việc: đường đọc nhận hai dạng (`READABLE` nay bỏ qua lặng lẽ), `moc.v1` có dạng biên và lý do mới, codec [P-M85](P-M85-codec-goi-du-kien-theo-moc.md) mang được.
- Nối Lịch bằng **hàm tạo mới** kèm bên đọc Lịch; giữ nguyên bốn kiểu và cách dựng cũ (coi như Lịch tắt), để không phải sửa hơn mười lăm nơi đang dựng.
- Phần 2: M7 tự xét công tắc `tl.world`, vì `lich.v1` vẫn trả giờ khi chỉ còn Lịch bật.
- Mốc nằm giữa Chương (P-K02) lấy giờ của cảnh chứa nó; không nằm trong cảnh nào thì coi như chưa có giờ.
- Mã lý do mới của `moc.v1`: `calendar_off`, `scene_no_time`, `event_no_time`, `event_archived`, `time_ambiguous`.
- Phút ở biên coi là chính xác tới phút. Sự kiện chưa có phút luôn «không rõ», lý do riêng; không đọc bảng thứ tự sự kiện. `event_edge` là `during` thì `input.invalid` ở bản này.
- Bản ghi được phép có đầu theo Chương, cuối theo sự kiện (ca ghi từ sự kiện E): so từng biên bằng cách của biên đó.
- Bộ đọc `moc.v1` cũ chỉ được bảo đảm với dữ kiện **không** dùng biên mới (ca 9). Giữ `codec_version` 1.
- Giờ đọc qua `lich.v1` (`events_get` theo ID, `scene_times`), không đọc bảng M5. Sự kiện ở Lưu trữ nhận ra lúc đọc qua `lifecycle`: kết quả «không rõ», lý do riêng; việc Cần gắn lại tạo ở lượt xét lại kế tiếp, không đòi P-M90 báo.
- `moc.v1` thêm trường không bắt buộc, giữ `v1`, cùng cách với P-G14 (TL chốt 31/12).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; một dòng thời gian.
- **Ngoài miền:** nhánh, du hành; hiệu lực theo lịch lặp.

## Phần 2 · Chương hồi tưởng đọc theo lúc việc xảy ra

Nay tra tại một Chương luôn theo thứ tự kể: Chương 9 hồi tưởng về năm ngoái vẫn ghi Hạnh «gãy tay», dù tay gãy ở Chương 5 là chuyện năm nay.

| # | Tình huống | Được |
|---|---|---|
| 12 | «gãy tay» từ Chương 5 (cảnh đầu ngày 300); Chương 9 kể chuyện ngày 10, có giờ | tra tại Chương 9: chưa gãy; Chương 10 (ngày 302): gãy |
| 13 | Chương 9 chưa ghi giờ | theo số Chương như nay, kèm dấu «chưa có giờ, đọc theo thứ tự Chương» |
| 14 | Chương 9 có giờ, Chương 5 thì chưa | không so được bằng giờ: như ca 13 |
| 15 | Chỉ biết ngày, trùng ngày | theo thứ tự kể, có dấu |
| 16 | Bản ghi «Chỉ trong Chương này» ở Chương 9 | luôn thắng ở Chương 9, như [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) |
| 17 | Cảnh ở dòng thời gian khác; tắt Thời gian thế giới (`tl.world`) | theo số Chương, không có dấu |
| 18 | Truyện chưa cảnh nào có giờ | y như nay, không có dấu ở đâu cả |
| 19 | Năm Chương, ngày 290, 295, 300, **10**, 302; «Bến Gió» từ Chương 1, «nhà ngoại» từ Chương 4 (hồi tưởng) (MD-332) | Chương 4: «nhà ngoại»; Chương 1, 2, 3, 5: «Bến Gió», vì theo giờ «nhà ngoại» có từ ngày 10 và nhường chỗ từ ngày 290. Đọc nguyên chỗ cắt cũ thì cả năm Chương thành «nhà ngoại» |
| 20 | Hai mạch xen kẽ, năm 2020, 2010, 2021, 2011, 2022; ghi Sài Gòn, quê, Sài Gòn, quê, Sài Gòn (MD-332) | đúng cả năm Chương |
| 21 | «mắt nâu» từ Chương 1 (ngày 295); Chương 9 kể ngày 10 | vẫn «mắt nâu» |
| 22 | «gãy tay» từ Chương 5 (chưa giờ) đến Chương 8 (ngày 302); tra Chương 9, ngày 10 | cả trường theo số Chương, có dấu |
| 23 | Hai bản ghi một giá trị chồng nhau sẵn theo Chương, mọi chỗ có giờ | vẫn «Cần đối chiếu», không tự nhường chỗ |

- **Xét theo cả trường của hồ sơ:** chỗ đang tra và chỗ bắt đầu của mọi bản ghi ở trường đó đều có giờ thì so bằng giờ; thiếu một thì **cả trường** theo số Chương, có dấu như ca 13. Không trộn hai cách trong một câu trả lời.
- **Chỗ kết thúc do app tự cắt được tính lại lúc đọc:** ở trường một giá trị, bản ghi nào kết thúc đúng ở chỗ một bản ghi khác bắt đầu thì, khi so bằng giờ, nó kéo dài tới bản ghi kế **theo giờ**. Bản ghi **còn tiếp diễn** cũng nhường chỗ ở bản ghi kế theo giờ, nếu theo thứ tự Chương hai bản ghi đó không chồng nhau (ca 19). Chỗ kết thúc khác là do tác giả chọn: giữ nguyên. Không ghi lại dữ kiện nào, không thêm cột.
- Chỗ tra sớm hơn mọi bản ghi của trường: bản ghi bắt đầu ở **Chương đầu Truyện** coi là đã có từ trước (ca 21); không có bản ghi nào như vậy thì trống, hiện giá trị chung.
- `moc.v1` trả thêm cách đã so (`by_time`, `by_order`, `by_order_no_time`) để màn đặt dấu. Lưới Wiki × Timeline giữ trục theo Chương, ô tính theo luật này.
- **Dấu hồi tưởng:** trả cho từng Chương `is_flashback` (cả Chương) và `has_flashback` (Chương trộn, như A5). A5 nói «cảnh chính» mà app chưa có khái niệm đó: ghi Chỗ lệch.
- **Trả kèm chỗ nhường theo giờ:** bản ghi nào nhường chỗ vì so bằng giờ thì trả bản ghi kế theo giờ, để [P-K49](P-K49-luoi-va-tai-moc-doc-theo-gio.md) không ghi «đến trước Chương 4» (MD-414). Phiếu màn đó nên gộp cùng đợt.
- Bộ thử P-M47 đổi kỳ vọng chỉ ở ca có giờ; kể tên ở Bàn giao. Quan hệ theo mốc (`relations_at`) theo cùng luật ở phiếu sau, TL viết khi phần này gộp.

## Tiến độ

- [ ] Kế hoạch ghi ở thân PR, không dừng chờ duyệt
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca và của Phần 2; ca 1, 12, 19, 20 đỏ trước khi sửa.
- [ ] Bộ thử [P-M47](P-M47-trang-thai-theo-moc.md), [P-M58](P-M58-lich-su-thay-doi-du-kien.md), [P-M63](P-M63-giu-ban-ghi-da-go.md), [P-M68](P-M68-quan-he-tai-moc.md), [P-M69](P-M69-doi-moc-anh-huong-du-kien.md) đạt, chỉ đổi kỳ vọng ở ca có giờ (Phần 2).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
