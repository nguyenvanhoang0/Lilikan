# P-B32 · Ca "P-B19 3 and 5" ổn định trên CI Linux và Windows: có bằng chứng trước, sửa sau

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B30](P-B30-sua-ca-3-and-5-chap-chon-khi-gui-lai-den-cham.md) đã gộp) · **Mở khóa** — (gỡ nhiễu CI của job Giao diện; trả lại mục nghiệm thu của P-B30)

## Mục lục đọc

**7 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B32`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/tests/support/sample-ipc.js` | dòng 46–76 | 46–76 | 125 |
| 2 | `app/tests/support/test-sample-ipc.js` | dòng 19–113 | 19–113 | 302 |
| 3 | `app/tests/support/test-sample-ipc.js` | dòng 172–248 | 172–248 | 285 |
| 4 | `app/src/lib/workspace/autosave.ts` | dòng 56–75 | 56–75 | 98 |
| 5 | `app/src/lib/workspace/autosave.ts` | dòng 200–245 | 200–245 | 230 |
| 6 | `docs/phieu/P-B30-sua-ca-3-and-5-chap-chon-khi-gui-lai-den-cham.md` | Cách làm (đã chốt) | 26–31 | 183 |
| 7 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt › dòng MHT-04 | 32–32 | 210 |

## Mục tiêu

Sau phiếu này, ca `P-B19 3 and 5` (cả hai biến thể `delayTurns` 0 và 5) đạt trên mọi lần chạy CI của job Giao diện, Ubuntu lẫn Windows: 30 lần liền xanh trên CI, không chỉ trên máy làm phiếu.

**Căn cứ** (CI `main` 11/12, sau khi P-B30 gộp): ca đỏ ba lần trên bốn lần chạy, trên **Ubuntu**, `Condition not met after 200 turns: () => saveCalls().length >= 2` tại `test-sample-ipc.js:175`: `9727331` ở `delayTurns=0` (11 ms), `91893d9` ở `delayTurns=5` (17,6 ms). Lượt gửi lại sau `advance(replyDeadlineMs)` không bao giờ vào nhật ký IPC, dù `waitFor` nhường 200 lượt. Lượt duyệt của P-B30 chạy 20/20 trên máy dev; phiên TL chạy 30 lần riêng ca, 15 lần cả bộ `node --test`, thêm 37 lần dưới tải CPU nặng: đều xanh. Nguyên nhân chưa biết. P-B30 đổi cách chờ nhưng triệu chứng (lượt gửi lại không tới) giống lỗi cũ, nên chưa thể coi `waitFor` là nguyên nhân hay là thuốc.

## Đã chốt (11/12, TL)

- **Bằng chứng trước, sửa sau.** Không đoán sửa. Bước 1 chỉ thêm khả năng quan sát và một ca lặp; bước sửa chỉ làm khi CI đã cho thấy nguyên nhân.
- **Giả thuyết cần kiểm** (không phải kết luận): (a) lúc `mock.timers.tick(replyDeadlineMs)` chạy, hạn chờ của lượt đầu (`withDeadline`, `autosave.ts` dòng 59–70) chưa được hẹn, nên lượt gửi lại không bao giờ tới; (b) nhịp `tu_luu_toi_da` hoặc `tu_luu_lang` cùng nổ trong lần `tick` đó và đổi trạng thái `#pending` hay `#resends`; (c) một Promise của bộ lệnh mẫu chưa xả trong 200 lượt. Cách sửa tiềm năng nếu (a) hoặc (b) đúng: tiến đồng hồ từng bước nhỏ, mỗi bước xả một lượt, cho tới khi điều kiện đúng (`advanceUntil`), không tăng `turns`.
- **Không đổi `Autosave`** trừ khi bằng chứng chỉ ra lỗi thật của nó; khi đó dừng và ghi **Câu hỏi cho chủ dự án**, vì đó là lỗi sản phẩm (có thể mất lượt gửi lại), không còn là lỗi bộ thử.

## Cách làm (đã chốt)

1. **Quan sát.** `waitFor` nhận thêm tham số `describe` (hàm trả chuỗi), nối chuỗi đó vào thông báo khi hết lượt. Ca `3 and 5` truyền vào: thời điểm đồng hồ giả (`Date.now()`), số lần `save` đã gọi (`saveAttempts.started`, `succeeded`), `ipc.calls()` gồm tên lệnh, số lượt và cờ `done`, `ipc.held()`, `saved.length`.
2. **Ca lặp.** Thêm ca `P-B32 3 and 5 repeated` lặp thân ca `3 and 5` 30 lần cho mỗi biến thể, mỗi lần một phiên mới (`writingSession`). Chạy mỗi lần CI, nên một PR có 60 phiên trên mỗi hệ điều hành. Ca này thất bại thì in số thứ tự lần lặp.
3. **Thu bằng chứng.** Mở PR nháp chỉ có bước 1–2, chạy lại job Giao diện đủ lần (đến khi đỏ hoặc 10 lần xanh mỗi hệ điều hành). Dán nhật ký của lần đỏ vào Bàn giao. Nếu 10 lần liền không đỏ, ghi rõ và hỏi chủ dự án có chấp nhận bằng chứng bằng lượt chạy tự nhiên của `main` hay không; không sửa mù.
4. **Sửa theo bằng chứng.** Chỉ sửa chỗ nhật ký chỉ ra, trong `app/tests/support/`. Ca lặp phải đỏ trên mã cũ (nếu tái hiện được) và xanh sau khi sửa.

## Phạm vi sửa

`app/tests/support/sample-ipc.js`, `app/tests/support/test-sample-ipc.js`. Không chạm `app/src/`, `app/tests/*.spec.js`, `.github/`.

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: MHT-04 (đồng hồ giả `node:test`, `mock.timers` phủ `Date`, `setTimeout`) trên Ubuntu và Windows của CI; runner chậm vài lần so với máy dev; chạy 60 phiên liền trong một tiến trình.
- Ngoài miền: bộ thử Playwright; chờ theo thời gian thật; nâng `turns` để che lỗi.
- Ranh giới: lượt gửi lại phải xuất hiện đúng một lần ở mỗi hạn chờ (`gui_lai_toi_da` trong tham số mặc định); hơn một lần là lỗi của `Autosave`, không phải của bộ thử.

## Tiến độ

- [x] `waitFor` có `describe`; ca `3 and 5` truyền nhật ký đầy đủ; có ca thử cho `describe` (điều kiện không bao giờ đúng, thông báo chứa nhật ký)
- [x] Ca lặp 30 lần mỗi biến thể; PR nháp; chạy lại job Giao diện đủ lần; dán nhật ký lần đỏ vào Bàn giao
- [x] Sửa theo bằng chứng, hoặc dừng và hỏi (lỗi ở `Autosave`)
- [x] Ghi Bàn giao; cập nhật dòng "Nghiệm thu chưa đạt" ở P-B30 thành "đạt nhờ P-B32"

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | `waitFor` với điều kiện không bao giờ đúng và `describe` | Lỗi nêu điều kiện và nhật ký của `describe` |
| 2 | Ca lặp trên mã trước khi sửa, chạy trên CI | Đỏ ít nhất một lần trong các lượt chạy, kèm nhật ký (hoặc ghi 10 lần xanh và hỏi như bước 3) |
| 3 | Ca lặp sau khi sửa | Xanh |
| 4 | Ca 1–2, 4, 6 của P-B19 và ca `waitFor` của P-B30 | Vẫn xanh |

- [ ] **Người kiểm:** chủ dự án chạy lại job Giao diện (ubuntu-latest) và (windows-latest) mỗi bên 30 lần liền trên head của PR, đạt cả 30 (chờ người kiểm). Có thể chạy lại bằng API.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt, CI xanh

## Không làm

Không đổi `Autosave`, `sample-commands.ts`, chữ ký của `nodeClock.advance`. Không thêm `setTimeout` thật. Không sửa ca Playwright. Không đổi workflow CI. Không nâng `turns` để che lỗi. Không sửa các ca Rust chập chờn ([P-B33](P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md), [P-C16](P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md)).

## Bàn giao

- Đã đọc 12/12 mục bước + 7/7 mục phiếu + 1/1 mục `ma-ts`. Đọc thêm các mục quy trình ở chính phiếu, `SO_HUU.toml` (làn B), `docs/AGENTS.md` (quy tắc tệp phiếu), `phieu-viec.md` (khung Bàn giao), `duyet-pr.md` (tự kiểm L2), mẫu PR và job của `kiem.yml` (lệnh CI). Tra danh mục lưu và mã `MockTimers` của Node 26.13.1 để đối chiếu thứ tự hủy hẹn giờ; đọc ghi chú nghiệm thu P-B30 để bàn giao.
- Đã xong: `97a1b15` đóng Vite sau khi tải mô-đun, trước khi dùng đồng hồ giả. Giữ nhật ký khi `waitFor` hết lượt và ca lặp 30 phiên mỗi biến thể. `FSWatcher` hủy timer ngoài phiên theo vị trí cũ trong hàng đợi giả, làm mất hạn chờ IPC. [Dấu nguồn CI](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48744961293/job/149848927041)
- Kiểm: ca `describe` đỏ trên mã cũ và xanh sau khi thêm nhật ký. Ca lặp đỏ trước sửa ở `delayTurns=0`, phiên 6. [Job Ubuntu](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48742763291/job/149844051815)
  ```text
  Condition not met after 200 turns: () => saveCalls().length >= 2
  {"now":16500,"saveAttempts":{"started":1,"succeeded":0},"calls":[{"command":"edDocSave","callNumber":1,"done":false}],"held":[{"command":"edDocSave","callNumber":1}],"savedCount":0}
  ```
- Kiểm sau sửa: bộ thử đích 68/68; `quick_check.py` 6/6; kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và `pnpm` check/lint/format đạt. Rust fmt/Clippy/test chạy trên CI vì máy làm phiếu thiếu `sudo` và Cargo. Cả hai job Giao diện chạy đủ 60 phiên lặp và cả workflow đạt 5/5. [CI bản sửa](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/48746170989)
- Tự kiểm: đã đọc quyết định của TL trên phiếu và PR. Ca đỏ chạm đúng hạn chờ khi lượt đầu bị giữ. Sửa vòng đời Vite ở bộ thử. Hành vi tự động đã chốt đạt.
- Còn mở: 30 lượt CI liên tiếp mỗi hệ điều hành (chờ người kiểm).
- Tiêu hao: % hạn mức 5 giờ và đỉnh ngữ cảnh không có số đo trong phiên; 1 phiên.

**Câu hỏi cho chủ dự án:**

Không có.
