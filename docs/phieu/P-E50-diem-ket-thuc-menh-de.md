# P-E50 · Điểm kết thúc của mệnh đề và mẫu câu hỏi, trên dữ liệu mẫu

- **Tạo lúc** 2026-12-29 01:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Mệnh đề ([P-E21](P-E21-man-menh-de.md), [P-E42](P-E42-noi-man-menh-de.md)).
- **Bản sửa của** Không có. Tách từ P-E21 theo mô phỏng [#1027](https://github.com/nguyenvanhoang0/Lilikan/pull/1027) (TL 29/12). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 6. TL sửa theo mô phỏng [#1104](https://github.com/nguyenvanhoang0/Lilikan/pull/1104).

- **Làn** B · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1104 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E21](P-E21-man-menh-de.md) đã gộp #1050); **Mở khóa** [P-E42](P-E42-noi-man-menh-de.md)

## Mục lục đọc

**11 mục · khoảng 5.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E50`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1496–1505 | 1496–1505 | 325 |
| 2 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1555–1571 | 1555–1571 | 402 |
| 3 | `docs/phieu/P-M91-dong-menh-de-va-goi-y-dong.md` | dòng 33–91 | 33–91 | 1.187 |
| 4 | `app/src/lib/features/propositions/PropositionDetail.svelte` | dòng 1–137 | 1–137 | 404 |
| 5 | `app/src/lib/features/propositions/sample.ts` | dòng 1–640 | 1–640 | 1.253 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 77–137 | 77–137 | 321 |
| 7 | `app/src/lib/features/propositions/NewPropositionDialog.svelte` | dòng 110–279 | 110–279 | 342 |
| 8 | `app/src/lib/features/propositions/propositions.ts` | dòng 238–272 | 238–272 | 148 |
| 9 | `app/src/lib/features/propositions/sample-tables.ts` | dòng 1–3 | 1–3 | 57 |
| 10 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 2108–2125 | 2108–2125 | 492 |
| 11 | `app/tests/propositions.spec.js` | dòng 286–305 | 286–305 | 80 |

## Mục tiêu

Ở «Ai làm vỡ chậu cây?», tác giả chọn cảnh 22.1, đọc được ai còn chưa biết đáp án, đóng «Bỏ ngỏ», thấy lượt sau đó không còn được tính, rồi Mở lại và Hoàn tác. Khi không biết đặt câu hỏi thế nào, chọn một mẫu câu hỏi là có câu và đáp án gợi ý.

## Phạm vi sửa

`app/src/lib/features/propositions/`, `app/tests/propositions.spec.js`, `docs/phat-trien/no-hinh/P-E50.md`. Chỉ dữ liệu mẫu; không chạm `App.svelte`, `crates/`, `src-tauri/`, `workspace.json`.

## Thiết kế

A8 mục 3 (dòng 1496–1505) và mục 5 (dòng 1555–1571) ở `docs/thiet-ke/bang/A8-Menh-de.dc.html`. Bỏ các điều khiển chỉ của bản thử.

## Hợp đồng

- **Điểm kết thúc:** chọn cảnh, xem gợi ý và danh sách người còn thiếu, chọn một trong bốn kiểu đóng; «sáng tỏ», «sáng tỏ một phần» mờ khi chưa đủ. Mệnh đề cần mở lại hiện dải, nút theo lý do: **đáp án cuối đã đổi** thì Mở lại và Giữ đóng; **chỗ đóng mất vị trí** (Lưu trữ Chương, xóa cảnh) thì Mở lại và «Chọn chỗ đóng khác», không có Giữ đóng vì nút đó chỉ cập nhật tập đáp án, bấm xong dải vẫn còn; có cả hai lý do thì theo trường hợp sau. «Chọn chỗ đóng khác» giữ kiểu đóng cũ nếu còn hợp gợi ý ở chỗ mới, không thì chọn lại kiểu. Hai tùy chọn «tính Độc giả», «đúng mà căn cứ sai» theo A8.
- **Lượt sau điểm kết thúc** mờ đi, ghi «Sau điểm kết thúc, không tính», khác với lượt đang tắt và lượt bản mẫu chưa tính.
- Gợi ý, danh sách người còn thiếu, lượt không tính, người còn tin sai là dữ liệu tính sẵn ở `sample-tables.ts`, đúng hình `suggest_closing` và `closing_state` của P-M91; không viết luật ở TypeScript. Mẫu đủ bốn trạng thái: chưa đủ, đủ sáng tỏ, đủ một phần, cần mở lại (đủ cả hai lý do); cho hai giá trị của mỗi tùy chọn ở một cảnh. Bảng sinh bằng một ca tạm gọi lõi (không commit), không tính tay.
- **Mệnh đề mẫu mới ở `?case=closing`:** không mệnh đề mẫu nào hôm nay từng đạt «sáng tỏ» hay chỉ thiếu mỗi Độc giả. Danh sách thường giữ 8 mệnh đề, ca sẵn có không sửa kỳ vọng.
- **Đóng được trên bản mẫu:** «Ai làm vỡ chậu cây?» và các mệnh đề mẫu mới. Mệnh đề khác hiện khung mờ kèm «Bản mẫu chưa tính phần này.», vì đóng chúng còn đổi bảng của mệnh đề khác qua ngụ ý. Trạng thái chưa tính sẵn thì chỉ cho «Bỏ ngỏ», «Hết liên quan», như lõi.
- **Hoàn tác** đặt lại nguyên bản ghi đóng trước đó, như `restore_closing`: đúng kiểu đóng, chỗ đóng, tập đáp án cuối lúc đóng.
- **Mẫu câu hỏi** nằm ở tầng ba của hộp thêm mệnh đề. Chọn mẫu thì điền câu hỏi và đáp án gợi ý; ô tác giả đã gõ thì không ghi đè, hỏi trước. Làm bốn mẫu đủ dữ liệu: «Ai gây ra…?» (đáp án là người có mặt), «… thật ra là ai?», «… có xảy ra không?» (Có, Không), «Khác»; ba mẫu còn lại ghi Chỗ lệch. Đối tượng lấy từ hồ sơ đầu tiên ở ô Gắn hồ sơ; chưa chọn hồ sơ thì mẫu mờ, nêu lý do. Nhận trùng vẫn so theo câu hỏi như P-E21.
- Cảnh dùng `Dropdown`, giữ thứ tự kể.
- **Dọn ba mục Nên sửa của P-E21** (duyệt PR #1050):
  - Hoàn tác chỉ trả lại đúng việc nêu trong câu báo. Nay `#apply` ở `sample.ts` đặt lại cả trạng thái cũ: thêm lượt, tắt lượt 7, bấm Hoàn tác thì lượt 7 bật lại.
  - Chọn từ Wiki so không phân biệt hoa thường như khi gõ: gõ «lan» rồi chọn «Lan» thì không thành hai đáp án (`pickWiki`, `wikiAnswers`).
  - Bàn giao ghi lý do từng phần của A8 mục 1, 2 chưa vẽ: khung «Kiểm lỗi bằng luật», «Tiêu đề / Chi tiết» của Lượt, «Xem tại cảnh này», thẻ «Đang lọc».

## Miền hỗ trợ

- Trong miền: 1440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- Ngoài miền: lệnh thật; điểm bắt đầu «Nền»; mệnh đề lồng, phụ thuộc.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp (chưa đính được), nợ hình, Bàn giao

## Nghiệm thu

- [x] Timeline tắt: đóng ở cả Chương 22, lượt ở mọi cảnh của Chương vẫn tính.
- [x] Gõ «lan», chọn «Lan», rồi bỏ chọn «Lan»: đáp án gỡ được.
- [x] Hoàn tác sau hai việc liên tiếp chỉ trả lại việc nêu ở câu báo; «lan» và «Lan» là một đáp án.
- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [x] Đóng, mở lại, giữ đóng mỗi thao tác một lần Hoàn tác, về đúng bản ghi trước.
- [x] Tắt «tính Độc giả» khi chỉ Độc giả còn thiếu: «sáng tỏ» bật lên.
- [x] Mệnh đề đóng kiểu cũ không có chỗ đóng: không vỡ, không báo cần mở lại.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [x] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1149 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1149 đã duyệt Đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Lệnh thật ([P-E42](P-E42-noi-man-menh-de.md)); luật suy đáp án; định nghĩa đáp án mâu thuẫn.

## Bàn giao

- **Trạng thái:** chờ duyệt vòng 1, PR #1149. Đã đọc 11/11. Đọc thêm: `sample-story.ts`, `labels.ts`, `AnswerBoard.svelte`, `TurnList.svelte`, `PropositionsTab.svelte` (nơi phải nối); A8 dòng 1736–1785 (chữ và nút của Điểm kết thúc); `closings.rs` và bộ thử của nó (viết ca tạm); `turns.rs` 128–220 (lõi từ chối một lượt mẫu).
- **Đã làm:** khung Điểm kết thúc dưới bảng, `?case=closing` với sáu mệnh đề mẫu, mẫu câu hỏi, ba mục dọn của P-E21.
- **Bảng mẫu:** ca tạm (không commit) gọi `suggest_closing`, `closing_state`, `answer_table` trên kho thật. 16 bảng chậu cây sinh lại khớp bảng cũ. `propositions.test.js` đối chiếu lượt không tính với chỗ kể.
- **Tính ở TypeScript:** hai lý do cần mở lại (so tập ID, chỗ còn trong danh sách cảnh), và lượt không tính khi có lượt bản mẫu chưa tính.
- **Kiểm:** 56 ca Playwright của màn, 6 ca Node. Trên mã cũ: Hoàn tác, tạo mệnh đề rồi Hoàn tác, «lan» và «Lan» đều đỏ đúng lỗi; «lượt đã xóa về đúng chỗ» là hồi quy; phần còn lại là khung mới.
- **Cho P-E42:** `suggestClosing` đang đồng bộ, lệnh thật là bất đồng bộ. `closable` chỉ phục vụ bản mẫu.
- **Còn lại:** chưa đính ảnh ở PR, vì REST không tải ảnh lên được.
- **Tiêu hao:** 2 phiên; không có số đo hạn mức.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Điểm kết thúc | Bảng mọi mệnh đề, theo cột cảnh đang bấm | Khung của một mệnh đề; theo cột đang xem tới khi chọn cảnh | Mục tiêu đi trong một mệnh đề |
| Kiểu đóng | Chỉ hiện nút hợp gợi ý | Bốn nút, hai nút đầu mờ khi chưa đủ | Hợp đồng |
| Mẫu câu hỏi | Bảy mẫu, mục riêng | Bốn mẫu, ở tầng ba của hộp | Thiếu thuộc tính, nơi chốn, đánh giá trong hồ sơ mẫu |
| Nhận trùng | Theo mẫu và đối tượng | Theo câu hỏi | Hợp đồng |
| «Kiểm lỗi bằng luật» (mục 1) | Có | Chỉ dải xung đột | Bộ mẫu chỉ có lượt xung đột ghi sẵn, chưa có nơi đọc luật |
| «Tiêu đề / Chi tiết» của Lượt (mục 1) | Có | Luôn Chi tiết | Danh sách lượt mẫu ngắn, phiếu P-E21 không yêu cầu |
| «Xem tại cảnh này» (mục 1) | Có | Bấm đầu cột | Cùng một việc |
| Thẻ «Đang lọc» (mục 2) | Có | Không có | Câu lọc đã hiện điều đang lọc, có Xóa lọc |

**Câu hỏi cho TL**

1. Lõi chỉ nhận một lượt mỗi cảnh cho một mệnh đề (`turns.rs`, MD-02), nhưng chậu cây mẫu có hai lượt ở 22.2 và hộp Thêm lượt vẫn cho thêm vào cảnh đã có lượt. Để P-E42 xử lý được không?
2. A8 ráp «Ai gây ra: Chậu cây?», nghe gượng với đồ vật. Tôi giữ đúng A8; có đổi câu không?
3. Mốc 150k token tính cả phần nạp sẵn của phiên đám mây (khoảng 47k) hay chỉ phần làm việc?

**Đóng phiếu (TL, 29/12):** PR #1149 đã gộp vào `main` qua PR ghép #1185. TL trả lời: câu 1 để [P-E42](P-E42-noi-man-menh-de.md) theo luật của lõi, mỗi cảnh một lượt; câu 2 giữ đúng A8; câu 3 mốc 150k tính cả phần nạp sẵn.
