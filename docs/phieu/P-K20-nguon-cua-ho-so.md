# P-K20 · Hồ sơ nhớ được lấy từ đoạn nào của Chương nào

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, sao lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-36. Bảng `wiki_citations` có từ đầu, chưa ca dùng nào ghi, codec chưa mang. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 1. TL sửa 30/12 theo [đối chiếu mục đích 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-91.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) đã gộp #1238); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K20`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 88–128 | 88–128 | 203 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/anchor_save.rs` | dòng 1–41 | 1–41 | 170 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 60–205 | 60–205 | 443 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 716–720 | 716–720 | 140 |
| 5 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 10–20 | 10–20 | 250 |

## Mục tiêu

Hồ sơ ghi «mất ngón út bàn tay trái». Đầu hồ sơ có «Nguồn: Chương 12, đoạn 8»; bấm thì mở đúng câu đó. Sửa chữ quanh đó, nguồn vẫn theo.

## Bất biến

1. Nguồn chỉ ghi khi tác giả làm một việc rõ ràng (tạo hồ sơ từ chữ đang bôi, hoặc «Gắn nguồn»); app không tự đoán.
2. Neo đi theo chữ như liên kết tên; mất chỗ thì giữ chữ trích và nói «đoạn này đã đổi», không xóa nguồn.
3. Xóa nguồn không đổi nội dung hồ sơ hay bản văn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Nguồn cho cả hồ sơ; cho một trường | cả hai ghi được, đọc riêng |
| 2b | Nguồn cho một **bản ghi theo Chương** («cụt hai ngón từ Chương 12») | trỏ đúng đoạn; gỡ bản ghi thì nguồn đi theo; làm sau khi [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) gộp, chưa gộp thì chừa chỗ trong kiểu đích |
| 3 | Nguồn là một ý tưởng | theo dấu đưa ý vào Wiki sẵn có, không ghi hai lần |
| 4 | Sửa, xóa đoạn; Hoàn tác | theo neo |
| 5 | Chương dời, Lưu trữ, khôi phục, bản thảo thành Chương | nhãn «Chương N» tính lúc đọc; Lưu trữ thì nói |
| 6 | Gộp hồ sơ, hoàn tác gộp; Sao chép hồ sơ | đi theo hồ sơ đích, về đúng chỗ; bản sao mang nguồn |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đủ, neo khớp |
| 8 | Gửi lại cùng `op_id`; cùng đoạn gắn hai lần | một hàng |
| 9 | Lưu Chương có 500 nguồn | không chậm hơn 500 liên kết tên |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (ca dùng, `anchor_save`, `package/`, phần gộp và sao chép) và bộ thử; `src-tauri/src/wiki.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh gắn, gỡ, đọc; phiếu cho phép); `app/src/lib/bridge/`; `app/src/lib/features/wiki-browse/` (một dòng «Nguồn»); `app/tests/`; tệp sinh.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Theo khuôn liên kết tên của P-M93.
- **Neo mất rồi trở lại** (ca 4): lưu nay bỏ qua neo đã mất ở `n3_editor/anchor/scan.rs`. [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) thêm phép thử lại theo vai neo; phiếu này đăng ký vai của mình, không viết phép thứ hai. P-G03 chưa gộp thì để ca này làm cuối, sau khi lấy `main`.
- Nối «tạo hồ sơ từ chữ đang bôi» do [P-E47](P-E47-ten-wiki-trong-vung-viet.md) gọi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** sách, trang web ngoài (`wiki_sources`); chân trang trích dẫn trong bài.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 4, 6, 7 qua đường thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gạch chân trong bản văn.

## Bàn giao

Điền trước khi mở PR.
