# P-K01 · Dữ kiện có hiệu lực theo phút thế giới và theo sự kiện

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** M7, `moc.v1`, codec M7.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 9. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 4. Chủ dự án chốt 31/12 08:03, câu 35 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1730.md). TL sửa 31/12 theo mô phỏng [#1759](https://github.com/nguyenvanhoang0/Lilikan/pull/1759).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Schema · **Mô phỏng** #1759 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) ([P-M98](P-M98-lich-v1-tren-du-lieu-that.md) đã gộp #1168) ([P-M85](P-M85-codec-goi-du-kien-theo-moc.md) đã gộp #1536) ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) đã gộp #1651); **Mở khóa** M7 bước 2 (đợt 6)

## Mục lục đọc

**5 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K01`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1033–1080 | 1033–1080 | 1.161 |
| 2 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 1–110 | 1–110 | 709 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 80–130 | 80–130 | 169 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 208–355 | 208–355 | 501 |
| 5 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–40 | 1–40 | 612 |

## Mục tiêu

Trận lụt xảy ra ở phút 397.320, được kể ở Chương 9 (hồi tưởng) và Chương 14. Dữ kiện «con đò thủng mạn từ sau trận lụt» tra tại cảnh 4.1, kể chuyện trước lũ, ra chưa thủng; tại cảnh 10.1 ra đã thủng.

## Bất biến

1. Tra tại một cảnh thì so bằng giờ của cảnh đó, không bằng thứ tự kể, khi biên là phút hoặc sự kiện. Tra tại một Chương thì lấy giờ đầu của cảnh đầu tiên đã có bản văn trong Chương đó; Chương chưa chia cảnh là «không rõ».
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
| 3 | Dời sự kiện muộn hơn giờ của cảnh 10.1 | cảnh 10.1 thành chưa thủng |
| 4 | Sự kiện chỉ có thứ tự trước, sau, không có phút | không rõ, nêu lý do |
| 5 | Sự kiện vào Lưu trữ | dữ kiện vào Cần gắn lại |
| 6 | Hai dữ kiện, một theo Chương, một theo phút | Cần đối chiếu |
| 7 | Tắt Lịch; bật lại | không rõ; như cũ |
| 8 | Sao lưu, phục hồi | như cũ |
| 9 | Bên đọc cũ của `moc.v1` | không vỡ |
| 10 | Tra tại Chương 10 có ba cảnh, cảnh đầu chưa có bản văn; Chương chưa chia cảnh | theo cảnh thứ hai; không rõ |
| 11 | «Còn lành» từ đầu, ghi «đã thủng» từ sự kiện | hai bản ghi nối nhau, không có Cần đối chiếu |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm codec, `contracts/facts.rs`, bản giả, `moc.v1.toml` và schema, bộ thử. `crates/lilikan-core/tests/fact_package/` (ca đang chờ từ chối biên theo phút đổi sang nhận), `src-tauri/src/module_hooks.rs`, `wiki.rs` (nối Lịch). Không migration: `0002` đã đủ cột.

## Hợp đồng

- Biên nhận thêm `world` (phút) và `event` (ID sự kiện, trước hoặc sau).
- Phải xong cùng lúc ba việc: đường đọc nhận hai dạng (`READABLE` nay bỏ qua lặng lẽ), `moc.v1` có dạng biên và lý do mới, codec [P-M85](P-M85-codec-goi-du-kien-theo-moc.md) mang được.
- Nối Lịch bằng một trường **tùy chọn** ở chỗ dựng các bên đọc, vắng thì coi như Lịch tắt: không sửa hết các nơi đang dựng.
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

- Chỉ đổi khi **cả** chỗ đang tra lẫn mốc của bản ghi có giờ. Không ghi lại dữ kiện nào; `record_from` vẫn cắt theo thứ tự kể.
- `moc.v1` trả thêm cách đã so (`by_time`, `by_order`, `by_order_no_time`) để màn đặt dấu. Lưới Wiki × Timeline giữ trục theo Chương, ô tính theo luật này.
- Bộ thử P-M47 đổi kỳ vọng chỉ ở ca có giờ; kể tên ở Bàn giao. Quan hệ theo mốc (`relations_at`) theo cùng luật ở phiếu sau, TL viết khi phần này gộp.

## Tiến độ

- [ ] Kế hoạch ghi ở thân PR, không dừng chờ duyệt
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đủ 11 ca của Bảng ca, đỏ trước khi sửa. Phần 2: ca 12 đến 18, ca 12 đỏ trước.
- [ ] Bộ thử [P-M47](P-M47-trang-thai-theo-moc.md), [P-M58](P-M58-lich-su-thay-doi-du-kien.md), [P-M63](P-M63-giu-ban-ghi-da-go.md), [P-M68](P-M68-quan-he-tai-moc.md), [P-M69](P-M69-doi-moc-anh-huong-du-kien.md) đạt, chỉ đổi kỳ vọng ở ca có giờ (Phần 2).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
