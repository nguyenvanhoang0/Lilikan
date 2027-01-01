# P-G67 · Đọc bản thảo Word: hiểu tên Chương ở dòng dưới, «Chap 1», «[Chương 1]», nhiều tệp nhiều Chương; nhớ số Chương trong tệp

- **Tạo lúc** 2026-12-31 13:50 (UTC+07:00)
- **Ảnh hưởng đến** Nhập bản thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 13:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1318-nhap-xuat.md), MD-269 đến MD-272. P-G34 đã đóng; TL tách riêng phần tách Chương để làm song song với P-G35. TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md). TL sửa 31/12 theo mô phỏng [#1648](https://github.com/nguyenvanhoang0/Lilikan/pull/1648).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1648 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G34](P-G34-doc-tep-word-va-tach-chuong.md) đã gộp #1461); **Mở khóa** [P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md)

## Mục lục đọc

**3 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G67`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/split.rs` | dòng 1–476 | 1–476 | 1.836 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/label.rs` | dòng 1–636 | 1–636 | 2.391 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/model.rs` | dòng 110–160 | 110–160 | 171 |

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
| 1c | Dòng dưới là câu mở đầu của bài («Hạnh dừng lại.»), dài, kết thúc bằng `.` `!` `?` `…` `:` hoặc dấu đóng ngoặc, hay mở bằng gạch thoại, dấu mở ngoặc | không lấy làm tên |
| 1d | Đoạn thường ngắn ngay dưới dòng «Chương N»: 5 trên 60 Chương có; lượt chỉ có hai Chương | không áp. Đếm trên **cả lượt nhập**, không theo từng tệp; chỉ áp khi lượt có từ ba Chương và quá nửa cùng dạng |
| 1e | Tệp do Lilikan xuất (`001-…`, `NT-001-…`), Chương chưa tên, câu đầu ngắn «Sài Gòn, tháng Chạp»; 60 tệp như vậy | nhập lại vẫn chưa tên, câu đầu còn trong thân bài: tệp có dạng tên này không áp ca 1 cho đoạn thường |
| 2 | Tệp có Chương 41 đến 60 | mỗi Chương trả kèm số gốc; kết quả nêu «41–60». Số gốc là **chữ** («12a», «12.5»), kèm số nguyên khi đọc được |
| 2b | Số trùng hay nhảy: 1, 2, 2, 4 | thứ tự giữ nguyên, nêu chỗ trùng và chỗ nhảy; xét **trong từng Quyển**, bỏ qua ngoại truyện |
| 2c | Hai Quyển, Quyển nào cũng đánh từ Chương 1 đến 30 | không báo trùng; trả khoảng số theo từng Quyển |
| 3 | `Quyển 1.docx`, `Quyển 2.docx`, mỗi tệp ba Chương | hai Quyển, sáu Chương; tên Quyển lấy từ tên tệp |
| 3b | 60 tệp, mỗi tệp một Chương; lẫn một tệp có hai dòng «Chương N» | tệp có từ hai dòng «Chương N», hoặc từ hai Heading 1, thì tách bên trong; tệp còn lại là một Chương. Lẫn hai kiểu thì mọi Chương nối liền, **không** tạo Quyển theo tên tệp; tệp tự có dòng «Quyển» thì theo dòng đó |
| 3c | Một tệp chỉ có một Chương: tên là Heading 1, bên trong có Heading 2 «Sáng», «Chiều» | một Chương; «Sáng», «Chiều» ở trong bài |
| 3d | Nhiều tệp | có cách tách «Mỗi tệp một Chương»; cách tách đã chọn áp cho cả lượt |
| 4 | «Chap 1: …», «[Chương 1] …», «Chap.1» | nhận như «Chương 1» |
| 4b | Cách tách mới «Dòng bắt đầu bằng…» với chữ do tác giả gõ (`Phần`, `#`, `1.`) | tách ở mọi dòng bắt đầu bằng chữ đó và ngắn dưới mức dài của tên. Số trong ô chữ đại diện cho **mọi** số: gõ `1.` khớp «1.», «2.», «60.». Tên là phần sau chữ và số, không còn gì thì chưa tên; số đọc được là số gốc. Trả số Chương sẽ ra; chữ trống hay không dòng nào khớp thì nói rõ |
| 4c | 60 dòng «1. Bến Gió», «2. Lũ»…, gõ `1.` | 60 Chương có tên |
| 5 | «Mở đầu», «Vĩ thanh», «Tiền truyện», «Kết» đứng riêng một dòng, tệp đã có dòng «Chương N» | tách riêng, kèm cờ **không số**, nên Chương 1 của tác giả vẫn là Chương 1; tệp không có «Chương N» nào thì không tách |
| 5b | «Kết thúc.» trong lời kể; mục lục ở đầu tệp | không tách; mục lục nhận ra như P-G34 |
| 6 | 3.000 Chương, 5 triệu tiếng | thời gian không quá 1,2 lần nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/manuscript/` và bộ thử. Không lệnh, không giao diện, không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `SplitChapter` thêm số gốc và cờ không số; `SplitBy` thêm cách tách theo chữ đầu dòng, mang theo chữ đó. [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md) đưa hai thứ này ra lệnh: bên gộp sau nối.
- Ca 1, 1b áp cho cả `.docx`, `.md`, `.txt`; đề mục thì áp ngay, đoạn thường theo ca 1d.
- Đặt số khởi đầu cho Truyện là việc của [P-G69](P-G69-hop-cai-dat-cua-truyen.md), không làm ở đây.
- `split_files` giữ nguyên chữ ký; thêm `split_files_by` nhận cách tách, có cách «Mỗi tệp một Chương». `SplitBy` mang chữ nên hết `Copy`.
- `Split` thêm phần tóm tắt số: khoảng số theo từng Quyển, danh sách số trùng và số nhảy. Không nhồi vào `Report`, vốn chỉ đếm thứ không giữ được. Ca 4b: ô chữ trống là `input.invalid`; không dòng nào khớp thì trả không Chương nào.
- Ca 1: đọc thêm căn giữa của đoạn Word (`w:jc`), thành một cờ ở `Block`. Ca 1e: một hàm riêng nhận tên tệp do Lilikan xuất, tách khỏi `file_group`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-13.
- **Ngoài miền:** tên Chương trải trên ba dòng; bản quét ảnh; tệp có nhiều ngôn ngữ đề mục trong một bộ.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 1b, 3, 4 đỏ trước khi sửa.
- [x] Bộ thử của P-G34 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1668 đã duyệt Đạt.

## Không làm

Màn xem trước ([P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md)).

## Bàn giao

**Trạng thái:** đã sửa góp ý vòng 1, chờ duyệt vòng 2 ở PR #1668. Đã đọc 3/3.

- **Sửa vòng 1:** `adds_unnumbered` (`suggest.rs`) chỉ đổi cách chọn sẵn sang «Chương N» khi mọi dòng thêm vào là «Mở đầu», «Vĩ thanh»… Ca `keeps_part_lines_inside_heading_chapters`: bảy trường hợp đều đỏ trên `026b7ee8`, xanh sau khi sửa.
- **Hệ quả:** Chương là Heading 1 mà tệp có «Phần N», «Quyển N» gõ tay thì hai loại dòng này và «Vĩ thanh» gõ tay ở lại trong bài, như P-G34; tác giả vẫn chọn được cách «Chương N».
- **Điểm nối cho P-G35, P-F66:** `split_files_by(files, by)`, `suggest_split_files(files)`; `SplitBy::LinePrefix(chữ)`; `SplitBy::Whole` với nhiều tệp là «Mỗi tệp một Chương». `SplitChapter` có `source_number` (`text`, `value`), `unnumbered`; `Split::numbers` có khoảng số, `repeated`, `jumps` theo từng Quyển.
- **Mã:** `cut.rs` cắt một tệp, `plan.rs` đếm cả lượt rồi nhận tên, `prefix.rs` chữ đầu dòng, `numbers.rs` số gốc, `suggest.rs` gợi ý.
- **Bộ thử:** `tests/layouts.rs`, `tests/numbers.rs`; bảng ca ở thân PR. Bộ thử P-G34 không đổi kỳ vọng.
- **Ca 6:** trung vị 2,08 giây, mã cũ 2,06 giây.
- **Cách hẹp nhất đã chọn:**
  - Heading 2 ngay dưới «Chương N» là tên khi ở quá nửa số Chương như vậy nó là đề mục duy nhất cấp đó.
  - Tệp Lilikan xuất: đề mục nhỏ đầu bài không thành tên.
  - «Mở đầu» ngay dưới «Chương N» chỉ là tên khi quá nửa số Chương có tên ở đó.
  - `#` không khớp `##`; `1.` không khớp «1.5 triệu»; phân biệt hoa thường.
- **Chưa thử** với tệp Word thật.

**Câu hỏi cho TL:**

1. `Quyển 1.docx`: tên Quyển để trống, `Quyển 2 – Mùa lũ.docx` thì là «Mùa lũ». Có giữ «Quyển 1» làm tên không?
2. Tên ở dòng dưới «QUYỂN MỘT», «Ngoại truyện 1»: phiếu chưa nói nên chưa nhận. Có làm không?
3. Cách tách theo chữ đầu dòng vẫn nhận dòng «Quyển N» làm Quyển. Đúng ý không?
4. Thêm «Lời tựa», «Lời kết», «Prologue», «Epilogue» vào tên không số không?
5. «KẾT» cuối truyện, sau nó không còn chữ, nay thành Chương rỗng theo ca 5 (người duyệt hỏi chủ dự án). Giữ hay để trong bài?
6. Trần độ dài cho ô chữ đầu dòng (gợi ý của người duyệt) cần một số chưa có ở danh mục. Đặt ở P-G35?

**Đóng phiếu (TL, 1/1):** PR #1668 đã gộp vào `main` qua PR ghép #1761. Hiểu tên Chương ở dòng dưới, «Chap 1», «[Chương 1]», nhiều tệp nhiều Chương. Dòng «KẾT» cuối truyện không có chữ theo sau: hàng 12 của P-F94.
