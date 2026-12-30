# P-G36 · Sửa câu chữ trong cảnh không làm cảnh mất chỗ gắn (lõi)

- **Tạo lúc** 2026-12-30 14:55 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, cột Cảnh, Cần xử lý.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 14:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1416-can-xu-ly.md), MD-157 (đỏ). TL đã đọc `anchor.rs`, `anchor/scan.rs`: neo của cảnh giữ nguyên văn cả vùng và khi lưu tìm lại đúng nguyên văn đó. Đổi Bất biến 1, 2 và ca 4 của [P-A47](P-A47-do-neo-khi-luu-doc.md) cho neo của cảnh, theo luật chốt 20/11: không gỡ neo chỉ vì đoạn chứa cảnh vừa được sửa. TL sửa 30/12 theo mô phỏng [#1430](https://github.com/nguyenvanhoang0/Lilikan/pull/1430).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1430 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A47](P-A47-do-neo-khi-luu-doc.md), [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) đã gộp); **Mở khóa** [P-G01](P-G01-ghi-chu-gan-doan.md), [P-F67](P-F67-can-xu-ly-mo-dung-cho.md), [P-G38](P-G38-gan-lai-va-bo-gan-canh.md)

## Mục lục đọc

**8 mục · khoảng 4.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G36`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 1–527 | 1–527 | 1.754 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/edit.rs` | dòng 1–209 | 1–209 | 927 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 330–375 | 330–375 | 156 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/parts/anchor_save.rs` | dòng 1–120 | 1–120 | 338 |
| 5 | `docs/phieu/P-A47-do-neo-khi-luu-doc.md` | dòng 30–75 | 30–75 | 1.000 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 15–30 | 15–30 | 60 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 7–113 | 7–113 | 333 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 360–374 | 360–374 | 65 |

## Mục tiêu

Chia Chương 12 thành sáu cảnh rồi đọc lại, chỉnh mỗi cảnh một từ: sáu cảnh vẫn đúng chỗ, không việc nào mới. Nay cả sáu thành «Cần gắn lại», thanh trạng thái báo sáu việc, và Ctrl+Z cũng không trả lại được.

## Bất biến

1. **Cảnh là một vùng có hai đầu.** Hai đầu còn thì cảnh còn, dù chữ bên trong đổi bao nhiêu.
2. Chỉ «Cần gắn lại» khi **không còn đoạn nào của cảnh**, và chữ của nó cũng không nằm trong đoạn liền kề. Mất một đầu mà cảnh còn đoạn khác thì co về đoạn còn lại (ca 6).
3. Đầu đã mất trở lại (Ctrl+Z, khôi phục mốc) thì cảnh trở lại và việc tự đóng, không cần tác giả làm gì.
4. Hai cảnh liền nhau không chồng lên nhau, không đổi thứ tự sau bất kỳ lần sửa nào.
5. Liên kết tên và neo khác giữ luật cũ: luật mới chỉ cho vai của cảnh, và vai nào khai sau này.
6. Lưu Chương có 500 neo không chậm hơn nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; đổi một chữ cái, một từ, cả câu ở giữa cảnh; ở đúng đầu và đúng cuối cảnh | cảnh giữ chỗ, vùng co giãn theo chữ |
| 2 | Chèn đoạn mới, xóa đoạn ở giữa cảnh nhiều đoạn | giữ chỗ |
| 3 | Viết thêm ngay sau chữ cuối của cảnh, cùng đoạn; Enter rồi viết đoạn mới sau cảnh | cùng đoạn: thuộc cảnh nếu cảnh vốn hết ở cuối đoạn; đoạn mới: không thuộc |
| 4 | Tách đoạn đầu hay đoạn cuối của cảnh bằng Enter ở giữa | cảnh vẫn đủ chữ cũ, kể cả phần sang đoạn mới |
| 5 | Backspace nối đoạn đầu của cảnh vào đoạn trên, nối đoạn cuối với đoạn dưới | cảnh theo chữ sang đoạn nhận |
| 6 | Xóa đoạn đầu hoặc đoạn cuối | co về đoạn kế còn lại của cảnh nếu cảnh còn đoạn khác; chỉ «Cần gắn lại» khi không còn đoạn nào |
| 7 | Xóa cả cảnh, lưu, Ctrl+Z, lưu | mất, có một việc; hoàn tác thì cảnh về đúng chỗ, việc tự đóng |
| 8 | Cắt cả cảnh dán chỗ khác trong Chương (ID đoạn đổi) | tìm được đúng một chỗ có nguyên văn thì theo sang; không thì «Cần gắn lại» |
| 9 | Hai cảnh A, B liền nhau trong một đoạn: gõ đúng chỗ ranh giới; xóa một khúc vắt qua ranh giới | chữ gõ thêm thuộc A (viết tiếp cảnh đang viết), đầu của B dời theo; khúc xóa cắt vào mỗi cảnh phần của nó; không chồng nhau |
| 10 | Cảnh đã mất chỗ trong kho đang dùng, chữ hai đầu vẫn còn trong Chương | lượt lưu nào của Chương cũng dò các cảnh đang mất: nguyên văn cũ có đúng **một** chỗ, và chỗ đó không thuộc cảnh khác, thì gắn lại. Không cần nhớ đã dò hay chưa, không migration |
| 11 | Khôi phục mốc cũ, đổi phiên bản | như lượt lưu |
| 12 | Timeline tắt; điểm nối lỗi; gửi lại `op_id` | như P-A47 |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/anchor/`, `anchor.rs`; `crates/lilikan-core/src/modules/m04_tl/parts/` (khai vai, đóng việc khi trở lại); bộ thử của hai bên (được đổi kỳ vọng ca 4 của P-A47, kể tên ở Bàn giao). Dòng trỏ ở P-A47, P-A79 do TL ghi khi đóng phiếu. Không migration, không lệnh.

## Hợp đồng

- Điểm nối khai vai nào là **vùng hai đầu**, như `returning_roles`; N3 không biết vai của mô-đun.
- Dời đầu mút bằng so hai bản của **đoạn chứa nó** (phần đầu, phần cuối giống nhau), không tìm nguyên văn. Đầu ở đúng mép đoạn thì bám mép đoạn.
- `boundary_excerpt` vẫn ghi để hiện và cho ca 8, ca 10; không dùng để quyết định còn hay mất.
- Phép tách, nối đoạn viết thành hàm chung: P-G01 dùng lại.
- #1424 (P-F26) đọc chỗ gắn của cảnh nhưng không sửa hai thư mục này: làm song song được.
- **Vai của Timeline** là cả ba: `outline`, `prose`, `scene_prose` (`m04_tl/parts.rs`).
- **Trở lại từ chỗ đã mất:** `mark_lost` tăng số lần gắn mà `tl_scene_parts` vẫn trỏ số cũ, nên khớp theo số mới là trúng 0 hàng. Khớp theo `anchor_id`; đưa phần cảnh sang số mới, đóng `tl_anchor_issues` (`relinked`) và gọi `close_anchor_relink` sẵn có ở N2, trong cùng giao dịch. Timeline tắt vẫn làm đủ ba việc này.
- `Place` và neo trở lại mang cả `paragraph_id`; nhánh trở lại nhận neo nhiều đoạn.
- Chương không có cảnh đang mất thì không dò toàn văn; có thì một lượt tìm cho mọi cảnh (Bất biến 6).
- Phím, nơi đi và chữ của việc «Cần gắn lại»: [P-F67](P-F67-can-xu-ly-mo-dung-cho.md); gắn bằng tay: [P-G38](P-G38-gan-lai-va-bo-gan-canh.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; tiếng Việt NFC, Telex đang ghép; Chương 20.000 tiếng, 500 neo.
- **Ngoài miền:** cảnh nối từ Chương này sang Chương khác.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 5, 7 đỏ trước khi sửa, có ca đi qua `ed_doc_save` thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gắn lại bằng tay ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

Điền trước khi mở PR.
