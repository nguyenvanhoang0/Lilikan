# P-B30 · Ca "P-B19 3 and 5" không đỏ chập chờn khi lượt gửi lại đến chậm

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** — · **Mở khóa** — (gỡ nhiễu CI cho mọi PR chạm job Giao diện trên Windows)

## Mục lục đọc

**5 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B30`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/tests/support/sample-ipc.js` | toàn tệp | 1–73 | 272 |
| 2 | `app/tests/support/test-sample-ipc.js` | dòng 60–106 | 60–106 | 151 |
| 3 | `app/tests/support/test-sample-ipc.js` | dòng 156–199 | 156–199 | 191 |
| 4 | `docs/phieu/P-B19-dong-ho-va-giu-lenh-cho-bo-thu-giao-dien.md` | Bảng ca | 29–41 | 183 |
| 5 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |

## Mục tiêu

Sau phiếu này, ca `P-B19 3 and 5` đạt ổn định trên Linux và Windows, kể cả khi lượt gửi lại của `Autosave` đến chậm hơn một lượt vòng lặp sự kiện. Không còn PR nào đỏ job Giao diện (windows-latest) vì ca này.

**Căn cứ** (đọc log job đỏ của `main` `3481e73`, 11/12): ca đỏ sau 27 ms với `TypeError: Cannot read properties of undefined (reading 'done')` tại `test-sample-ipc.js:133:23`. Dòng 133 là `assert.equal(resend.done, false)`: sau `clock.advance(replyDeadlineMs)` nhật ký mới có một lượt gọi (`first`), lượt gửi lại (`resend`) chưa tới lúc ca đọc nhật ký.

**Nguyên nhân.** `nodeClock.advance` (`sample-ipc.js`, dòng 47–55) sau `mock.timers.tick` chỉ nhường đúng một lượt `setImmediate`. Lượt gửi lại đi qua chuỗi Promise của `Autosave` và của bộ lệnh mẫu; máy chạy chậm (runner Windows) thì chuỗi chưa xong lúc ca đọc nhật ký. Các chỗ `release(...)` rồi `advance(0)` (dòng 138–139, 151–152) dùng cùng kiểu chờ một lượt, cùng rủi ro nhưng chưa thấy đỏ. Giả thuyết trong bàn giao 10/12 (chỉ nghi cặp `release` và `advance(0)`) vì vậy đúng về loại lỗi, lệch về chỗ đỏ thật. Lỗi của bộ thử, không phải của `Autosave`.

## Cách làm (đã chốt)

- Thêm `waitFor(điều kiện, { turns = 200 })` vào `sample-ipc.js`: lặp `await new Promise(setImmediate)` tối đa `turns` lượt cho tới khi điều kiện đúng; hết lượt mà chưa đúng thì ném lỗi nêu điều kiện. Chờ theo **lượt vòng lặp sự kiện**, không theo ms thật: `mock.timers` đang phủ `setTimeout`, nên không dùng `setTimeout` thật (bất biến 1 của P-B19: bộ thử không chờ thời gian thật).
- Trong ca `P-B19 3 and 5`, thay mỗi chỗ đọc nhật ký ngay sau `advance` hay `release` bằng `waitFor` đúng điều kiện ca đang chờ: đủ hai lượt gọi `edDocSave` sau hạn chờ; cờ `done` của hai lượt là `[true, false]` sau khi thả lượt 1; đủ hai lượt `done` sau khi thả lượt 2.
- Cho `writingSession` nhận tham số `delayTurns` (mặc định 0): bọc `save` đưa vào `Autosave` bằng một hàm chờ thêm `delayTurns` lượt `setImmediate` trước khi gọi `commands.edDocSave`. Chạy ca `3 and 5` hai lần, `delayTurns` = 0 và 5, để lỗi "đến chậm" có ca hồi quy cố định ngay cả trên máy nhanh.

## Phạm vi sửa

`app/tests/support/sample-ipc.js`, `app/tests/support/test-sample-ipc.js`. Không chạm `app/src/`, `app/tests/*.spec.js`, `.github/`.

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: MHT-04 (đồng hồ giả của `node:test`, `mock.timers` phủ `Date`, `setTimeout`) trên Linux và Windows của CI; runner chậm vài lần so với máy phát triển.
- Ngoài miền: bộ thử Playwright (dùng `page.clock`, không đi qua `nodeClock`); chờ theo thời gian thật; máy quá tải tới mức 200 lượt vòng lặp không đủ (lỗi nêu điều kiện, không tự tăng số lượt để che).

## Tiến độ

- [x] Ca đỏ trước: thêm tham số `delayTurns`, chạy ca `3 and 5` với `delayTurns` = 5 trên helper cũ, thấy đúng lỗi `resend` không xác định (dòng 133)
- [x] Thêm `waitFor` và thay các chỗ chờ một lượt trong ca
- [x] Chạy ca 20 lần liền trên Linux, cả hai biến thể 0 và 5 lượt
- [ ] Ghi Bàn giao, mở PR; chờ chủ dự án chạy lại job Windows

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | Ca `3 and 5` với `delayTurns` = 5 trên helper cũ (`advance` một lượt) | Đỏ, đúng lỗi `resend` không xác định tại dòng 133 |
| 2 | Cùng ca sau khi sửa | Xanh, cả `delayTurns` = 0 và 5 |
| 3 | `waitFor` với điều kiện không bao giờ đúng | Ném lỗi nêu điều kiện sau `turns` lượt, không treo |
| 4 | Ca 1–2, 4, 6 của P-B19 | Vẫn xanh, không đổi |

- [x] Ca 1 đỏ trên mã cũ, đã ghi lỗi vào Bàn giao
- [x] `node --test` (cwd `app/`) đạt 20 lần liền trên Linux
- [ ] **Người kiểm:** chủ dự án chạy lại job Giao diện (windows-latest) 5 lần liền trên head của PR, đạt cả 5 (như B08-1)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi `Autosave`, `sample-commands.ts`, chữ ký của `nodeClock.advance`. Không thêm `setTimeout` thật. Không sửa ca Playwright. Không đổi workflow CI. Không nâng `turns` để che lỗi.

## Bàn giao

(Người làm điền, tối đa khoảng 400 chữ, chỉ trạng thái hiện tại; lịch sử từng vòng ở bình luận PR)
- Đã đọc: N/N (phần đọc thêm và lý do)
- Đã xong: kết quả quan sát được, commit cuối
- Kiểm: trên helper cũ với `delayTurns=5`, ca đỏ tại `assert.equal(resend.done, false)` với `TypeError: Cannot read properties of undefined (reading 'done')` (dòng 133 trên `main`, dòng 145 khi thêm mô phỏng trễ).
- Còn mở: mã việc, phiếu kế
- Tiêu hao: % hạn mức 5 giờ trước → sau, số phiên, ngữ cảnh cao nhất

**Câu hỏi cho chủ dự án:** (điền khi có)
