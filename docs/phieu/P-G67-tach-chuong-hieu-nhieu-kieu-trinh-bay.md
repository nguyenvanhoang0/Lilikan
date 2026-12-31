# P-G67 · Đọc bản thảo Word: hiểu tên Chương ở dòng dưới, «Chap 1», «[Chương 1]», nhiều tệp nhiều Chương; nhớ số Chương trong tệp

- **Tạo lúc** 2026-12-31 13:50 (UTC+07:00)
- **Ảnh hưởng đến** Nhập bản thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 13:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1318-nhap-xuat.md), MD-269 đến MD-272. P-G34 đã đóng; TL tách riêng phần tách Chương để làm song song với P-G35.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G34](P-G34-doc-tep-word-va-tach-chuong.md) đã gộp #1461); **Mở khóa** [P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md)

## Mục lục đọc

**2 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G67`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/split.rs` | dòng 1–440 | 1–440 | 1.676 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/label.rs` | dòng 1–240 | 1–240 | 882 |

## Mục tiêu

Bộ 60 Chương trình bày kiểu sách in: dòng «CHƯƠNG 1», dòng dưới «Bến Gió». Đưa tệp vào: 60 Chương, đủ tên, không còn dòng tên thừa ở đầu bài. Nay 60 Chương đều không tên; dùng Heading 1 cho cả hai dòng thì ra 120 Chương.

## Bất biến

1. Không mất chữ nào: chữ không thành tên, không vào báo cáo thì nằm trong thân bài.
2. Không chắc thì để trong thân bài, không đoán làm tên.
3. Tệp đang tách đúng ở P-G34 thì kết quả không đổi.
4. Lõi chỉ đọc và tách, không ghi gì.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, gõ tay căn giữa in đậm; Heading 1 rồi Heading 2; `.txt` | 60 Chương có tên; dòng tên không còn trong thân bài |
| 1b | «Chương 1» và tên đều là Heading 1 | một Chương, không phải hai |
| 1c | Dòng dưới là câu mở đầu của bài («Hạnh dừng lại.»), dài hoặc kết thúc bằng dấu chấm câu | không lấy làm tên |
| 1d | Chỉ 5 trên 60 Chương có dòng ngắn ngay dưới | với đoạn thường, chỉ áp khi quá nửa số Chương của tệp cùng dạng: không áp |
| 2 | Tệp có Chương 41 đến 60 | mỗi Chương trả kèm số gốc; kết quả nêu «41–60» |
| 2b | Số trùng hay nhảy: 1, 2, 2, 4 | thứ tự giữ nguyên, nêu chỗ trùng và chỗ nhảy |
| 3 | `Quyển 1.docx`, `Quyển 2.docx`, mỗi tệp ba Chương | hai Quyển, sáu Chương; tên Quyển lấy từ tên tệp |
| 3b | 60 tệp, mỗi tệp một Chương; lẫn một tệp có hai Chương | tệp nào tự nó có từ hai Chương theo cách tách gợi ý thì tách bên trong; tệp còn lại là một Chương |
| 4 | «Chap 1: …», «[Chương 1] …», «Chap.1» | nhận như «Chương 1» |
| 4b | Cách tách mới «Dòng bắt đầu bằng…» với chữ do tác giả gõ (`Phần`, `#`, `1.`) | tách ở mọi dòng bắt đầu bằng chữ đó và ngắn dưới mức dài của tên; trả số Chương sẽ ra; chữ trống hay không dòng nào khớp thì nói rõ |
| 5 | «Mở đầu», «Vĩ thanh», «Tiền truyện», «Kết» đứng riêng một dòng, tệp đã có dòng «Chương N» | tách thành Chương riêng; tệp không có «Chương N» nào thì không tách |
| 5b | «Kết thúc.» trong lời kể; mục lục ở đầu tệp | không tách; mục lục nhận ra như P-G34 |
| 6 | 3.000 Chương, 5 triệu tiếng | thời gian không quá 1,2 lần nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/manuscript/` và bộ thử. Không lệnh, không giao diện, không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `SplitChapter` thêm số gốc; `SplitBy` thêm cách tách theo chữ đầu dòng, mang theo chữ đó. [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md) đưa hai thứ này ra lệnh: bên gộp sau nối.
- Ca 1, 1b áp cho cả `.docx`, `.md`, `.txt`; đề mục thì áp ngay, đoạn thường theo ca 1d.
- Đặt số khởi đầu cho Truyện là câu 43 của Kế hoạch đợt 5 và 6, không làm ở đây.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-13.
- **Ngoài miền:** tên Chương trải trên ba dòng; bản quét ảnh; tệp có nhiều ngôn ngữ đề mục trong một bộ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 1b, 3, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-G34 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn xem trước ([P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md)).

## Bàn giao

Điền trước khi mở PR.
