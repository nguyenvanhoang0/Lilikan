# P-G79 · Dữ kiện theo mốc: món có sẵn không biến mất, đổi được «Chỉ trong Chương này» sau khi ghi (lõi)

- **Tạo lúc** 2027-01-01 06:40 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, hồ sơ, Wiki × Timeline.
- **Bản sửa của** Không có. MD-334, MD-336 ở [đối chiếu mục đích 1/1 6:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0616-du-kien-theo-moc.md); mục 1 của [kiểm định mã nguồn 1/1 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0548.md). Gom một phiếu vì cùng sửa `m07_facts/` và đều cần trước [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, M2), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**4 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G79`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 330–498 | 330–498 | 618 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/change.rs` | dòng 1–202 | 1–202 | 882 |
| 3 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 340–418 | 340–418 | 347 |
| 4 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–47 | 1–47 | 743 |

## Mục tiêu

Hồ sơ Hạnh ghi «Đồ mang theo: con dao, đèn bão». Ở Chương 3 thêm «lá thư». Viết Chương 20, mở hồ sơ: thấy cả ba món. Nay chỉ còn lá thư. Ghi «còn sống» ở Chương 3 hồi tưởng mà quên «Chỉ trong Chương này», hôm sau mở lại sửa: người đã chết từ Chương 2 vẫn chết ở Chương 4. Nay hộp Sửa không làm được, đi vòng thì Chương 4 thành «chưa có bản ghi».

## Bất biến

1. Trường một giá trị: giá trị chung của hồ sơ chỉ hiện ở chỗ không có bản ghi, như nay.
2. Đổi qua lại «Chỉ trong Chương này» và «còn tiếp diễn» là một giao dịch, một Hoàn tác, trả đúng mọi hàng.
3. Dữ kiện theo mốc không đọc thẳng bảng của Wiki.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu | — | mọi Chương từ 3 trở đi trả «lá thư» **và** giá trị chung «con dao, đèn bão», tách riêng để màn hiện thành dòng khác |
| 2 | Trường nhiều điều, mọi điều đã hết; chỗ trống do gỡ | — | chỉ còn giá trị chung; vẫn trả giá trị chung, vì nó không phải điều đã gỡ |
| 3 | «đã chết» từ Chương 2, «còn sống» từ Chương 3 «còn tiếp diễn»; sửa thành chỉ trong Chương 3 | giữa lượt ghi | với lựa chọn «kéo dài bản ghi trước» (chọn sẵn): Chương 3 «còn sống», từ Chương 4 lại là «đã chết», tới bản ghi kế, không có thì còn tiếp diễn |
| 4 | Ngược lại: chỉ trong Chương 3, đổi thành «còn tiếp diễn» | — | như «Ghi từ Chương này»: bản ghi trước kết thúc ở Chương 3, không có «Cần đối chiếu» |
| 5 | Ca 3, tác giả bỏ chọn «kéo dài» | — | bản ghi trước giữ chỗ kết thúc ở Chương 3; chỗ sau thành trống, xem trước nói rõ |
| 6 | Ca 3, 4 ở trường nhiều điều | — | chỉ đổi chính điều đó |
| 7 | Bậc, kỹ năng ([P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md)) đổi qua lại như ca 3, 4 | — | kiểm và ghi kết quả ở Bàn giao; sai thì nêu, không sửa ở phiếu này |
| 8 | Lưới 100 hồ sơ × 300 Chương | — | giá trị chung và cờ «nhiều điều» đọc theo lô, số câu SQL không theo số ô; ghi số đo |
| 9 | Wiki tắt; gửi lại cùng `op_id` | — | như nay; một kết quả |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/`, `crates/lilikan-core/src/contracts/wiki.rs`, `contracts/facts.rs`, `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` và bộ thử; `docs/phat-trien/hop-dong/doc/moc.v1.toml` cùng schema, bản giả (phiếu cho phép); `src-tauri/src/module_hooks.rs`, `wiki.rs` (truyền cổng Wiki). Không migration, không lệnh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `moc.v1`: ở trường nhiều điều, `base` luôn có khi hồ sơ có ghi, bất kể `status`. Trường một giá trị giữ nghĩa cũ.
- `WikiProvider` thêm hai hàm đọc theo lô: cờ «nhiều điều», và giá trị chung của hồ sơ; đọc được cả khi Wiki tắt, như `idea_adoptions`. Hai hàm SQL `many_value_codes`, `base_value` ở `contracts/wiki.rs` bỏ đi. Lượt gộp hồ sơ và lượt dời mốc nhận cổng này từ nơi dựng.
- Chỗ kết thúc do app cắt và do tác giả đặt lưu ra cùng một hàng, không phân biệt được: **không đoán**, hàm nhận lựa chọn `extend_previous` như lượt gỡ.
- Ca 3, 4 dùng lại hàm nối bản ghi kề bên của P-G71 (ca 13, 15).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 dữ kiện.
- **Ngoài miền:** hộp Sửa trên màn ([P-E44](P-E44-noi-wiki-x-timeline.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-G14, P-G71 đạt; ca nào chờ `base` trống ở trường nhiều điều thì đổi kỳ vọng, kể tên.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đọc theo giờ của thế giới (P-K01).

## Bàn giao

Điền trước khi mở PR.
