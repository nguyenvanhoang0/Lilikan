# P-K20 · Hồ sơ nhớ được lấy từ đoạn nào của Chương nào

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, sao lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-36. Bảng `wiki_citations` có từ đầu, chưa ca dùng nào ghi, codec chưa mang. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 1. TL sửa 30/12 theo [đối chiếu mục đích 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-91. TL sửa 30/12 theo mô phỏng [#1340](https://github.com/nguyenvanhoang0/Lilikan/pull/1340): chờ codec và điểm nối neo của Wiki; bản ghi theo Chương sang P-K21. Ca 6b, 6c do TL chọn, chủ dự án đổi được.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N10), Hợp đồng · **Mô phỏng** #1340 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md), [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md), [P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) đã gộp #1238); **Mở khóa** [P-K21](P-K21-nguon-cua-ban-ghi-theo-chuong.md)

## Mục lục đọc

**13 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K20`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 88–128 | 88–128 | 203 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/anchor_save.rs` | dòng 1–41 | 1–41 | 148 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 60–205 | 60–205 | 451 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 716–720 | 716–720 | 140 |
| 5 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 10–20 | 10–20 | 250 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 79–166 | 79–166 | 396 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 203–350 | 203–350 | 514 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/text_links/reader.rs` | dòng 85–116 | 85–116 | 185 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 154–166 | 154–166 | 33 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 58–130 | 58–130 | 194 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs` | dòng 171–191 | 171–191 | 83 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/adoption/reader.rs` | dòng 26–91 | 26–91 | 210 |
| 13 | `src-tauri/src/state.rs` | dòng 290–300 | 290–300 | 32 |

## Mục tiêu

Hồ sơ ghi «mất ngón út bàn tay trái». Đầu hồ sơ có «Nguồn: Chương 12, đoạn 8»; bấm thì mở Chương 12 ở đúng đoạn đó. Sửa chữ quanh đó, nguồn vẫn theo.

## Bất biến

1. Nguồn chỉ ghi khi tác giả làm một việc rõ ràng (tạo hồ sơ từ chữ đang bôi, hoặc «Gắn nguồn»); app không tự đoán.
2. Neo đi theo chữ như liên kết tên; mất chỗ thì giữ chữ trích và nói «đoạn này đã đổi», không xóa nguồn.
3. Xóa nguồn không đổi nội dung hồ sơ hay bản văn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Nguồn cho cả hồ sơ; cho một trường | cả hai ghi được, đọc riêng |
| 2b | Xóa giá trị của trường đang có nguồn; Hoàn tác | xóa được, nguồn của trường đi theo; Hoàn tác thì về đủ cả hai. Mô phỏng: nay lõi trả `db.integrity`, tác giả không xóa được |
| 3 | Nguồn là một ý tưởng | lệnh đọc trả hai loại: từ đoạn văn, và từ lượt đưa ý (`wiki_adoptions`, thêm hàm đọc theo hồ sơ); không ghi `wiki_citations` cho ý |
| 4 | Sửa, xóa đoạn; Hoàn tác | theo neo |
| 5 | Chương dời, Lưu trữ, khôi phục, bản thảo thành Chương | nhãn «Chương N» tính lúc đọc; Lưu trữ thì nói |
| 6 | Gộp A vào B, B vào C, hoàn tác từng lượt | không dời hàng, đọc theo chuyển hướng như liên kết tên; nguồn của một trường ở hồ sơ đã gộp hiện ở cấp hồ sơ |
| 6b | Sao chép hồ sơ sang Truyện khác | chỉ mang nguồn nằm trong Truyện đích; phần bỏ lại ghi ở báo cáo sao chép (`Omissions`); hồ sơ mới vẫn có «Sao chép từ…» |
| 6c | Hồ sơ Dùng chung có nguồn ở Truyện A, mở từ Truyện B | thấy, kèm tên Truyện; gói xuất riêng Truyện B bỏ hàng đó và báo số lượng |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; Lấy bản gói khi gói thiếu trường mà máy đang có nguồn | đủ, neo khớp; không trỏ Doc của Truyện gốc; ca cuối lấy được, nguồn đi theo trường (nay từ chối `in_use`) |
| 8 | Gửi lại cùng `op_id`; cùng hồ sơ hay trường, cùng Doc, cùng **vùng chữ** gắn hai lần | một hàng; hai câu khác nhau trong một đoạn là hai nguồn |
| 8b | Bản thảo ở Thư viện | từ chối, như liên kết tên |
| 9 | Lưu Chương có 500 nguồn | không chậm hơn 500 liên kết tên |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (ca dùng, `anchor_save`, `package/`, phần gộp và sao chép) và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh `wiki_citation_add`, `wiki_citation_remove`, `wiki_citation_list`; phiếu cho phép); `app/src/lib/bridge/`; `app/src/lib/features/wiki-browse/` (một dòng «Nguồn»); `app/tests/`; tệp sinh.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Theo khuôn liên kết tên của P-M93 (`text_links.rs`): vai neo riêng, `citation_id` là `op_id`.
- Lệnh đọc trả sẵn Doc, đoạn và vị trí **lúc đọc**. Mở Chương kèm đoạn dùng cách của [P-F26](P-F26-timeline-canh-nam-dung-chuong.md); phiếu đó chưa gộp thì bấm mở Chương, ghi ở Bàn giao. Không tự viết lối nhảy thứ hai.
- Neo của Wiki lúc lưu Chương do [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đăng ký; trước đó ca 4 không kiểm được bằng đường thật.
- Kiểu đích để dạng liệt kê (hồ sơ, trường) cho [P-K21](P-K21-nguon-cua-ban-ghi-theo-chuong.md) thêm bản ghi theo Chương.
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
