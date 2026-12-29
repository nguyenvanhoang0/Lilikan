# P-G14 · Dữ kiện theo mốc: nhiều điều cùng lúc, và «Chỉ trong Chương này» (lõi)

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, Wiki.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-84, MD-85 phần 1, MD-89 phần lõi.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M85](P-M85-codec-goi-du-kien-theo-moc.md); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**4 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G14`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 1–200 | 1–200 | 674 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 150–300 | 150–300 | 489 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 1–140 | 1–140 | 449 |
| 4 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 30–60 | 30–60 | 1.197 |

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
| 4 | «Chỉ trong Chương này» ở giữa một khoảng dài; ở Chương cuối; ở Chương chưa có bản ghi nào | khoảng cũ tách làm hai, nối lại đúng khi Hoàn tác; hai ca sau chỉ thêm một khoảng |
| 5 | Dời Chương đó đi chỗ khác | theo P-M69, việc nêu đúng khoảng |
| 6 | Trường có giá trị nền ở hồ sơ, bản ghi đầu tiên từ Chương 12 | đọc ở Chương 1 đến 11 trả «chưa có bản ghi» **kèm** giá trị nền, để màn hiện chữ nhạt |
| 7 | Trường tạo trước phiếu này; gói cũ | một giá trị, như nay |
| 8 | Gộp hồ sơ có cùng trường nhiều điều | giữ đủ các điều của hai bên |
| 9 | Gửi lại cùng `op_id`; ngắt giữa lúc tách khoảng | một kết quả; không có khoảng hở |
| 10 | Bên đọc cũ của `moc.v1` | không vỡ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm phần gói, và bộ thử; `crates/lilikan-core/src/modules/m02_wiki/` (cờ của trường: đọc, ghi, gói); `contracts/facts.rs`, `contracts/` của Wiki, mô tả đọc, schema, bản giả (phiếu cho phép); **tối đa một** migration ở `m02_wiki/`; `lenh_nen_v0.toml` (mô tả lệnh tạo, sửa trường). Không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** nêu dạng trả về của trường nhiều điều trong `moc.v1` và bên đọc nào bị ảnh hưởng.
- Cờ nằm ở định nghĩa trường của M2, chỉ cho kiểu Chữ; đổi được sau.
- Bỏ điều kiện `time_varying = 1` ở P-M47 khi chọn trường để ghi: mọi trường đang tạo với cờ sai mà không lệnh nào đổi.
- Sức khỏe, Đồ mang theo có bật sẵn hay không: **chờ chủ dự án**; phiếu này để tắt.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20 điều cùng lúc, 5.000 dữ kiện.
- **Ngoài miền:** đọc Chương hồi tưởng theo giờ (P-K01; chờ chủ dự án); số lượng của đồ vật.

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
