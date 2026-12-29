# P-E50 · Điểm kết thúc của mệnh đề và mẫu câu hỏi, trên dữ liệu mẫu

- **Tạo lúc** 2026-12-29 01:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Mệnh đề ([P-E21](P-E21-man-menh-de.md), [P-E42](P-E42-noi-man-menh-de.md)).
- **Bản sửa của** Không có. Tách từ P-E21 theo mô phỏng [#1027](https://github.com/nguyenvanhoang0/Lilikan/pull/1027) (TL 29/12). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 6.

- **Làn** B · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E21](P-E21-man-menh-de.md) đã gộp #1050); **Mở khóa** [P-E42](P-E42-noi-man-menh-de.md)

## Mục lục đọc

**7 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E50`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1496–1505 | 1496–1505 | 325 |
| 2 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1555–1571 | 1555–1571 | 402 |
| 3 | `docs/phieu/P-M91-dong-menh-de-va-goi-y-dong.md` | dòng 33–91 | 33–91 | 1.187 |
| 4 | `docs/phieu/P-M91-dong-menh-de-va-goi-y-dong.md` | dòng 92–103 | 92–103 | 312 |
| 5 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 42–75 | 42–75 | 360 |
| 6 | `app/src/lib/features/propositions/PropositionDetail.svelte` | dòng 1–120 | 1–120 | 404 |
| 7 | `app/src/lib/features/propositions/sample.ts` | dòng 1–368 | 1–368 | 1.253 |

## Mục tiêu

Ở «Ai làm vỡ chậu cây?», tác giả chọn cảnh 22.1, đọc được ai còn chưa biết đáp án, đóng «Bỏ ngỏ», thấy lượt sau đó không còn được tính, rồi Mở lại và Hoàn tác. Khi không biết đặt câu hỏi thế nào, chọn một mẫu câu hỏi là có câu và đáp án gợi ý.

## Phạm vi sửa

`app/src/lib/features/propositions/`, `app/tests/propositions.spec.js`, tệp nợ hình của phiếu. Chỉ dữ liệu mẫu; không chạm `App.svelte`, `crates/`, `src-tauri/`, `workspace.json`.

## Thiết kế

A8 mục 3 (dòng 1496–1505) và mục 5 (dòng 1555–1571) ở `docs/thiet-ke/bang/A8-Menh-de.dc.html`. Bỏ các điều khiển chỉ của bản thử.

## Hợp đồng

- **Điểm kết thúc:** chọn cảnh, xem gợi ý và danh sách người còn thiếu, chọn một trong bốn kiểu đóng; «sáng tỏ», «sáng tỏ một phần» mờ khi chưa đủ. Mệnh đề cần mở lại hiện dải, nút theo lý do: **đáp án cuối đã đổi** thì Mở lại và Giữ đóng; **chỗ đóng mất vị trí** (Lưu trữ Chương, xóa cảnh) thì Mở lại và «Chọn chỗ đóng khác», không có Giữ đóng vì nút đó chỉ cập nhật tập đáp án, bấm xong dải vẫn còn; có cả hai lý do thì theo trường hợp sau. Hai tùy chọn «tính Độc giả», «đúng mà căn cứ sai» theo A8.
- Gợi ý, danh sách người còn thiếu, lượt không tính, người còn tin sai là dữ liệu tính sẵn ở `sample.ts`, đúng hình `suggest_closing` và `closing_state` của P-M91; không viết luật ở TypeScript. Mẫu đủ bốn trạng thái: chưa đủ, đủ sáng tỏ, đủ một phần, cần mở lại (đủ cả hai lý do); cho hai giá trị của mỗi tùy chọn ở một cảnh.
- **Hoàn tác** đặt lại nguyên bản ghi đóng trước đó, như `restore_closing`: đúng kiểu đóng, chỗ đóng, tập đáp án cuối lúc đóng.
- **Mẫu câu hỏi** nằm ở tầng ba của hộp thêm mệnh đề. Chọn mẫu thì điền câu hỏi và đáp án gợi ý; ô tác giả đã gõ thì không ghi đè, hỏi trước.
- Cảnh dùng `Dropdown`, giữ thứ tự kể.
- **Dọn ba mục Nên sửa của P-E21** (duyệt PR #1050):
  - Hoàn tác chỉ trả lại đúng việc nêu trong câu báo. Nay `#apply` ở `sample.ts` đặt lại cả trạng thái cũ: thêm lượt, tắt lượt 7, bấm Hoàn tác thì lượt 7 bật lại.
  - Chọn từ Wiki so không phân biệt hoa thường như khi gõ: gõ «lan» rồi chọn «Lan» thì không thành hai đáp án (`pickWiki`, `wikiAnswers`).
  - Bàn giao ghi lý do từng phần của A8 mục 1, 2 chưa vẽ: khung «Kiểm lỗi bằng luật», «Tiêu đề / Chi tiết» của Lượt, «Xem tại cảnh này», thẻ «Đang lọc».

## Miền hỗ trợ

- Trong miền: 1440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- Ngoài miền: lệnh thật; điểm bắt đầu «Nền»; mệnh đề lồng, phụ thuộc.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Hoàn tác sau hai việc liên tiếp chỉ trả lại việc nêu ở câu báo; «lan» và «Lan» là một đáp án.
- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [ ] Đóng, mở lại, giữ đóng mỗi thao tác một lần Hoàn tác, về đúng bản ghi trước.
- [ ] Tắt «tính Độc giả» khi chỉ Độc giả còn thiếu: «sáng tỏ» bật lên.
- [ ] Mệnh đề đóng kiểu cũ không có chỗ đóng: không vỡ, không báo cần mở lại.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [ ] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lệnh thật ([P-E42](P-E42-noi-man-menh-de.md)); luật suy đáp án; định nghĩa đáp án mâu thuẫn.

## Bàn giao

Điền trước khi mở PR.
