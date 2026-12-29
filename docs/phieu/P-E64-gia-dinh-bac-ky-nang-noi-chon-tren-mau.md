# P-E64 · Tab Quan hệ: cây gia đình, cấp bậc, cây kỹ năng, nơi chốn trên dữ liệu mẫu

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1169](https://github.com/nguyenvanhoang0/Lilikan/pull/1169). TL sửa 30/12 theo [đối chiếu mục đích 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-46, MD-48, MD-52.

- **Làn** B · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M71](P-M71-cay-gia-dinh-va-xung-ho.md) đã gộp) ([P-E37](P-E37-man-quan-he-cua-ho-so.md) đã gộp #1211); **Mở khóa** phần gia đình, bậc, nơi chốn của [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**5 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E64`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/A18-Quan-he-Wiki.dc.html` | dòng 1434–1486 | 1434–1486 | 2.113 |
| 2 | `docs/thiet-ke/bang/A18-Quan-he-Wiki.dc.html` | dòng 1595–1597 | 1595–1597 | 33 |
| 3 | `docs/thiet-ke/van-ban/A18-Quan-he-Wiki.md` | dòng 22–59 | 22–59 | 585 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/family/types.rs` | dòng 1–137 | 1–137 | 393 |
| 5 | `docs/phieu/P-E37-man-quan-he-cua-ho-so.md` | dòng 28–60 | 28–60 | 782 |

## Mục tiêu

Ở tab Quan hệ của Hạnh: xem cây gia đình với xưng hô; chọn Chương «Cầu Bến Gió» thì Hạnh ở bậc Phụ chèo; ở «Bên kia mùa nước lớn» thì Hạnh ở Bến Gió cùng ai. Kỹ năng «Vượt nước lớn» còn thiếu Đọc con nước và Bơi.

## Phạm vi sửa

`app/src/lib/features/relations/`, `app/tests/relations.spec.js`, tệp nợ hình của phiếu ở `docs/phat-trien/no-hinh/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- Dùng khung, ô chọn mốc, dữ liệu và cách nhận hàm xử lý qua props của [P-E37](P-E37-man-quan-he-cua-ho-so.md).
- **Gia đình theo cùng ô chọn mốc** với danh sách: chọn Chương trước đám cưới thì chưa có cạnh vợ chồng; mỗi cạnh ghi khoảng. Xưng hô có hai từ («bác hoặc chú») thì ghi vì sao: «chưa biết ai lớn hơn».
- Lỗi mẫu «đã đủ số» của P-E37 đổi sang ca cha **ruột** thứ ba; cha nuôi thêm được ([P-G05](P-G05-quan-he-gia-dinh-theo-moc.md)).
- Bốn cách xem: cây gia đình, thang bậc, cây kỹ năng, cây nơi chốn (kèm ai đang ở đó).
- Xưng hô, bậc tại mốc, kỹ năng còn thiếu là dữ liệu tính sẵn trong mẫu, **mang mã** như `Term`, `Role`, chữ để ở `vi.json`; không viết lại luật.
- Thêm quan hệ cha mẹ ở phần của P-E37 thì cây thêm người, xưng hô ghi «chưa tính ở bản mẫu».
- Sơ đồ kéo hai chiều, có nút phóng; cùng dữ liệu có dạng danh sách. Mỗi cạnh có chữ.
- Tình huống: `first`, `loading`, `read_only`, `off`, `many` (cây 80 người, 300 kỹ năng).
- **Sửa kèm bốn chỗ của P-E37** (duyệt [#1211](https://github.com/nguyenvanhoang0/Lilikan/pull/1211)), mỗi chỗ một ca đỏ trước:
  - sơ đồ có dấu chiều cho loại không có tên ngược («đang giữ», «bảo hộ»);
  - thái độ «Chưa rõ ở mốc này» không vẽ như chắc chắn có, dùng dấu khác đường đứt đang mang nghĩa «không có thái độ»;
  - chia hai phía thái độ theo `relation.source_id`, không theo `incoming`;
  - thêm chú giải dưới sơ đồ, tiêu đề tầng và họ ở danh sách; mở sơ đồ ở «Vừa khung»; «Phóng to» lần đầu không lệch tâm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** mức Nâng cao; trục năm; sửa bậc, kỹ năng.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [ ] Cây 80 người: kéo, phóng không giật thấy rõ. Không cuộn ngang trang ở 1.100 px.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lệnh thật ([P-E38](P-E38-noi-man-quan-he.md)).

## Bàn giao

Điền trước khi mở PR.
