# P-F21 · Đổi tên hồ sơ thì thay được chữ trong bản văn, có xem trước và Hoàn tác

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-41 (phần 2). Chủ dự án chốt chức năng này 14/12 (17 §6.9, «Đổi tên Wiki có tùy chọn thay văn bản»), tới nay chưa phiếu nào nhận. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 6. TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) đã gộp #1323) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F21`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 81–213 | 81–213 | 586 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 24–184 | 24–184 | 658 |
| 3 | `app/src/lib/features/wiki-usage/RenameDialog.svelte` | dòng 1–138 | 1–138 | 402 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 535–535 | 535–535 | 92 |
| 5 | `docs/phieu/P-E58-thay-hang-loat-khong-tinh-chu-go.md` | dòng 20–61 | 20–61 | 388 |
| 6 | `app/src/lib/features/wiki-browse/RenameDialog.svelte` | dòng 1–49 | 1–49 | 197 |

## Mục tiêu

Tới Chương 30, đổi «Ông Sáu» thành «Ông Tám». Hộp đổi tên có «Thay chữ ở 42 chỗ đã xác nhận»; xem trước từng chỗ, bỏ chọn hai chỗ là lời kể cũ, bấm Đổi tên. Bốn mươi chỗ đổi, liên kết còn nguyên. Hoàn tác thì cả tên và chữ trở lại.

## Bất biến

1. Chỉ thay ở liên kết **đã xác nhận của đúng hồ sơ**; chỗ khớp chữ mà chưa xác nhận không bị đụng.
2. Đổi tên và thay chữ là **một lượt**: lỗi ở một Chương thì không Chương nào đổi, hoặc báo rõ Chương nào chưa và làm tiếp được bằng cùng `op_id`. Kế hoạch chọn một và nêu lý do.
3. Mỗi Chương bị đổi có revision mới và mốc trong Phiên bản; liên kết ở mọi chỗ vừa thay vẫn là đã xác nhận.
4. Hoàn tác trả đúng những chỗ của lượt đó. Chỗ đã sửa tay sau lượt thay thì giữ, nói còn bao nhiêu.
5. Chữ thay hàng loạt không tính là chữ gõ (P-E58).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hai hồ sơ cùng tên «Alex», đổi Alex #2 | Alex #1 giữ nguyên chữ |
| 3 | Chỗ xác nhận bằng tên khác («Sáu Đò») | không thay; hộp nói thay tên nào |
| 3b | Đổi hai lần liên tiếp: Sáu, Tám, Chín | lần nào cũng thay đủ 40 chỗ |
| 3c | Quên chọn thay chữ, hay bỏ chọn hai chỗ | đổi tên xong thông báo ghi «Còn 42 chỗ ghi «Ông Sáu»», kèm «Thay chữ…» mở đúng bản xem trước |
| 4 | «ông Sáu» giữa câu, «Ông Sáu» đầu câu | giữ kiểu hoa thường của tiếng đầu |
| 5 | Một Chương đang mở, có chữ chưa lưu | lưu trước rồi thay; con trỏ không nhảy |
| 6 | Neo lỗi thời, mất chỗ | không thay, liệt kê riêng |
| 7 | Chương ở Lưu trữ, bản thảo đã gộp | không thay, có nêu |
| 8 | Bỏ chọn «Giữ tên cũ làm tên khác» (mặc định chọn sẵn) | tên cũ không nằm ở Tên khác, đúng 17 §6.9; lõi nay luôn giữ nên lượt này gỡ trong cùng giao dịch |
| 9 | Mất phản hồi, gửi lại cùng `op_id`; kho bận; kho chỉ đọc | một lượt; Thử lại; mờ kèm lý do |
| 10 | 3.000 Chương, 5.000 chỗ | có tiến độ, không treo màn; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; ca dùng lưu Doc của N3 gọi từ đó (không viết đường lưu thứ hai); `src-tauri/src/wiki.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (lệnh xem trước và lệnh thay, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/` (hộp đổi tên), `app/src/app/` (khung đang mở đọc lại); `app/tests/`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): nêu dữ liệu hoàn tác nằm ở đâu; được thêm một migration nếu cần.
- **Hoàn tác là một lượt ở lõi**, không phải đổi tên ngược: trả tên, chữ, và gỡ tên khác do chính lượt đó thêm.
- Khung đang mở: Ctrl+Z **không** đi qua lượt thay; chỉ nút Hoàn tác của lượt đó trả lại.
- Khôi phục phiên bản trước lượt thay: [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) chỉ so chữ của lần gắn vừa mất, nên phiếu này tự làm phần thử chữ của lần gắn liền trước, kèm một ca.
- Theo đúng hàng «Đổi tên Wiki có tùy chọn thay văn bản» ở 17 §6.9. Mặc định ô thay chữ **không** chọn sẵn.
- Đổi tên trong cốt truyện (nhân vật lấy tên mới từ một Chương) là thêm tên khác, không dùng phiếu này; hộp có một câu nói vậy.
- **Chỗ của tên chính** xét theo chữ **đang có trong bài** so với tên chính cũ, bỏ qua hoa thường, giữ dấu; không xét theo `name_id`, vì đổi tên giữ dòng tên cũ làm tên khác. Chỗ vừa thay thì trỏ sang dòng tên chính mới trong cùng lượt; Hoàn tác trả lại dòng cũ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thay ở ghi chú, ý tưởng, bài viết của hồ sơ khác; thay theo khoảng Chương.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa; ca 1, 5, 9 qua lệnh thật.
- [ ] **Người kiểm:** đổi tên một nhân vật ở truyện thật trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự xác nhận tên.

## Bàn giao

Điền trước khi mở PR.
