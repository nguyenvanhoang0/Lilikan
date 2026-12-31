# P-G36 · Sửa câu chữ trong cảnh không làm cảnh mất chỗ gắn (lõi)

- **Tạo lúc** 2026-12-30 14:55 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, cột Cảnh, Cần xử lý.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 14:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1416-can-xu-ly.md), MD-157 (đỏ). TL đã đọc `anchor.rs`, `anchor/scan.rs`: neo của cảnh giữ nguyên văn cả vùng và khi lưu tìm lại đúng nguyên văn đó. Đổi Bất biến 1, 2 và ca 4 của [P-A47](P-A47-do-neo-khi-luu-doc.md) cho neo của cảnh, theo luật chốt 20/11: không gỡ neo chỉ vì đoạn chứa cảnh vừa được sửa. TL sửa 30/12 theo mô phỏng [#1430](https://github.com/nguyenvanhoang0/Lilikan/pull/1430). TL chốt 30/12 theo mô phỏng vòng 2 [#1441](https://github.com/nguyenvanhoang0/Lilikan/pull/1441). TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1441 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A47](P-A47-do-neo-khi-luu-doc.md), [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) đã gộp); **Mở khóa** [P-G01](P-G01-ghi-chu-gan-doan.md), [P-F67](P-F67-can-xu-ly-mo-dung-cho.md), [P-A99](P-A99-chia-chuong-loi.md), [P-K02](P-K02-du-kien-theo-doan-van.md)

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
4. Sửa chữ không tạo thêm chỗ chồng và không đổi thứ tự hai cảnh. Hai cảnh vốn được gắn chồng nhau thì giữ như vậy.
5. Liên kết tên và neo khác giữ luật cũ: luật mới chỉ cho vai của cảnh, và vai nào khai sau này.
6. Lưu Chương có 500 neo không chậm hơn nay.
7. Viết tiếp nhiều giờ ở cuối cảnh không làm lịch sử phình ra: số lần gắn và số bản lưu bị giữ lại không tăng theo số lượt lưu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; đổi một chữ cái, một từ, cả câu ở giữa cảnh; ở đúng đầu và đúng cuối cảnh | cảnh giữ chỗ, vùng co giãn theo chữ |
| 2 | Chèn đoạn mới, xóa đoạn ở giữa cảnh nhiều đoạn | giữ chỗ |
| 3 | Viết thêm ngay sau chữ cuối của cảnh, cùng đoạn; Enter rồi viết đoạn mới sau cảnh | cùng đoạn: thuộc cảnh nếu cảnh vốn hết ở cuối đoạn, hoặc ngay sau nó là cảnh khác (ca 9); đoạn mới: không thuộc |
| 4 | Tách đoạn đầu hay đoạn cuối của cảnh bằng Enter ở giữa | cảnh vẫn đủ chữ cũ, kể cả phần sang đoạn mới |
| 5 | Backspace nối đoạn đầu của cảnh vào đoạn trên, nối đoạn cuối với đoạn dưới | cảnh theo chữ sang đoạn nhận |
| 6 | Xóa đoạn đầu hoặc đoạn cuối | co về đoạn kế còn lại của cảnh nếu cảnh còn đoạn khác; chỉ «Cần gắn lại» khi không còn đoạn nào |
| 7 | Xóa cả cảnh, lưu, Ctrl+Z, lưu | mất, có một việc; hoàn tác thì cảnh về đúng chỗ, việc tự đóng |
| 8 | Cắt cả cảnh dán chỗ khác trong Chương (ID đoạn đổi) | tìm được đúng một chỗ có nguyên văn thì theo sang; không thì «Cần gắn lại» |
| 9 | Hai cảnh A, B liền nhau trong một đoạn: gõ đúng chỗ ranh giới; xóa một khúc vắt qua ranh giới | chữ gõ thêm thuộc A (viết tiếp cảnh đang viết), đầu của B dời theo; khúc xóa cắt vào mỗi cảnh phần của nó; không chồng nhau |
| 10 | Cảnh đã mất chỗ trong kho đang dùng, chữ hai đầu vẫn còn trong Chương | lượt lưu nào của Chương cũng dò các cảnh đang mất: nguyên văn cũ có đúng **một** chỗ, và chỗ đó không thuộc cảnh khác, thì gắn lại. Hai cảnh đang mất có cùng nguyên văn thì không gắn cảnh nào, như `m02_wiki/text_links.rs` dòng 185–191. Không cần nhớ đã dò hay chưa, không migration |
| 10b | Viết tiếp ở cuối cảnh, 100 lượt lưu; rồi dọn lịch sử | Bất biến 7; các bản lưu cũ dọn được |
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
- Phím, nơi đi và chữ của việc «Cần gắn lại»: [P-F67](P-F67-can-xu-ly-mo-dung-cho.md); gắn bằng tay: [P-F67](P-F67-can-xu-ly-mo-dung-cho.md).
- **Lượt lưu chỉ dời đầu mút** thì cập nhật ngay lần gắn mà lượt dò trước đã tạo (vị trí, bản lưu, nguyên văn), miễn là ngoài phần cảnh không bảng nào trỏ tới số đó; có thì tạo lần gắn mới như nay. Nguyên văn luôn theo chữ mới nhất, kể cả khi chỉ sửa ở giữa cảnh, để ca 8 tìm đúng chữ. Cách khác đạt Bất biến 7 thì nêu ở kế hoạch.
- Khớp theo `anchor_id` chỉ áp cho neo đang `Lost`; neo còn sống vẫn khớp cả số lần gắn như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; tiếng Việt NFC, Telex đang ghép; Chương 20.000 tiếng, 500 neo.
- **Ngoài miền:** cảnh nối từ Chương này sang Chương khác.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 4, 5, 7 đỏ trước khi sửa, có ca đi qua `ed_doc_save` thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1462 đã duyệt Đạt.

## Không làm

Gắn lại bằng tay ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

- **Đã đọc** 8/8 mục phiếu, 12/12 bước bắt đầu, 6/6 bước sửa góp ý, báo cáo #1430, #1441 và duyệt vòng 1.
- **Đã xong** Cảnh giữ chỗ theo hai đầu; mất thật thì một việc, chữ trở lại thì việc tự đóng. Không migration, không lệnh.
- **Cách làm** So theo từ trong đoạn (phần đầu, phần cuối trước), nên thay một tên khắp đoạn vẫn giữ ranh giới. Đoạn bị tách hay nối: `scan/flow.rs`, không biết cảnh, [P-G01](P-G01-ghi-chu-gan-doan.md) dùng lại được. Vai khai ở `AnchorSaveHook::span_roles`, mặc định trống.
- **Bất biến 7** Lần gắn do lượt lưu tạo được cập nhật tại chỗ. Lần tác giả tự gắn, lần còn bảng khác trỏ tới và lần co mất đoạn thì tạo lần mới.
- **Ca đỏ** 20 ca đỏ trên mã cũ, gồm ca 1, 2, 4, 5, 7, đều qua `ed_doc_save`. Ba ca xanh sẵn: không lấy chữ của cảnh khác, cảnh đã bỏ gắn không về, số lần đọc bản cũ.
- **Kỳ vọng đổi** P-A47: ca 4, đuôi ca 2. P-M72: ca 4, bất biến 2. Lý do ở thân PR.
- **Ngoài phạm vi** Kỳ vọng của năm ca ở `src-tauri/src/tests/` (`version.rs` ba, `idea.rs` một, `wiki/text_links.rs` một), vì chúng kiểm luật cũ.
- **Số đo** (bản gỡ lỗi, Linux, 20.000 tiếng, 500 cảnh, đo lại sau vòng 3, ba lượt chạy): gõ 47–48 ms, luật cũ 70–72 ms; dời cả 500 cảnh 67–68 ms, luật cũ 199–204 ms. Chưa đo Windows.
- **Kiểm** Bộ kiểm ở `AGENTS.md` đạt trên Linux; ba ca N5 về tệp chỉ đọc đỏ khi chạy bằng root, đạt bằng người dùng thường.
- **Tiêu hao** 4 phiên (làm, sửa vòng 1, 2, 3); không đo được % hạn mức.
- **Sửa vòng 1, vòng 2** Trả lời từng mục ở bình luận PR #1462.
- **Sửa vòng 3 (B3, Quyết định TL hướng A)** Đoạn trở lại đúng nguyên văn của một lần gắn trước thì cảnh về lần gắn đó trước khi xét chữ đang giữ (`scan/verbatim.rs`); đoạn có bản giống hệt trong Chương thì theo luật cũ. Lượt nối đoạn hay xóa qua ranh giới giữ lại lần gắn trước đó, để cảnh đã sửa sau khi gắn cũng về được. Quét 117 cặp vị trí: mã cũ 42 lượt sai, nay 0. Bốn ca mới ở cuối `anchor_save/spans.rs`.
- **Còn hở, có từ trước vòng 2** Tách đoạn ngay trước cảnh, sửa, lưu, rồi hoàn tác mọi bước trong một lượt lưu: cảnh có thể thành «Cần gắn lại» dù chữ đã về đủ (câu 5).

**Câu hỏi cho TL** (đã chọn cách hẹp)

1. Cảnh hết ở giữa đoạn, tác giả xóa vài chữ cuối, app lưu, rồi Ctrl+Z: chữ trở lại đứng ngoài cảnh, vì ca 3 không nhận chữ thêm ngay sau cảnh. Tương tự, xóa hoặc thay chữ ở cả hai bên ranh giới hai cảnh rồi Ctrl+Z: chữ về có thể thuộc cảnh trước (ca 9). Giữ vậy không?
2. Xóa hết chữ của cảnh mà còn đoạn trống: tính là mất (ca 7). Lưu xong mới gõ lại nội dung mới thì cảnh vẫn chờ gắn.
3. Chữ lặp làm hai cách xóa ra cùng một bản: chọn cách không làm mất cảnh, khi có cách đó.
4. `MAX_WORD_EDITS` = 512 là chặn chi phí so trong mã, không đưa vào `tham_so_mac_dinh.toml`.
5. Cảnh mất đoạn ở chính lượt lưu mà chữ gốc trở lại (đoạn đích còn chữ nên không tính là đoạn trở lại) thì chỉ tìm nguyên văn của lần gắn mới nhất. Có mở rộng sang các lần gắn trước không? Chưa làm vì là cơ chế thêm.
6. Sửa một chữ ở cảnh sau rồi xóa qua ranh giới trong **cùng** một lượt lưu, sau đó chỉ hoàn tác phần xóa: chữ trở lại chưa từng được lưu nên không khớp nguyên văn lần gắn nào, cảnh sau vẫn có thể nằm trên chữ cảnh trước như B3. Đoạn có bản giống hệt trong Chương cũng vậy. Có mở rộng luật cho hai ca này không?

**Đóng phiếu (TL, 30/12):** PR #1462 đã gộp vào `main` qua PR ghép #1601. Câu 6 và ba mục Nên sửa sang P-G63.
