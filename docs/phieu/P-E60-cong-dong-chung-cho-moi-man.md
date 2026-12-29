# P-E60 · Đóng cửa sổ hay đổi màn thì mọi màn đang có chữ chưa lưu đều được chờ

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng, Tiến độ, đóng app; trang hồ sơ Wiki qua [P-E53](P-E53-viet-bai-o-muc-ho-so.md).
- **Bản sửa của** Không có. [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 1 (mức đỏ) và [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 3. **Làm sớm:** đang mất chữ thật ở trang Ý tưởng. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 1 (TL 29/12). TL sửa theo mô phỏng [#1204](https://github.com/nguyenvanhoang0/Lilikan/pull/1204) 29/12. TL sửa theo mô phỏng [#1216](https://github.com/nguyenvanhoang0/Lilikan/pull/1216) 29/12.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1216 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B46](P-B46-noi-trang-y-tuong.md), [P-E09](P-E09-noi-trang-tien-do.md) đã gộp); **Mở khóa** [P-E53](P-E53-viet-bai-o-muc-ho-so.md), [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)

## Mục lục đọc

**15 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E60`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/pending-saves.ts` | dòng 1–38 | 1–38 | 243 |
| 2 | `app/src/lib/features/ideas/leave.ts` | dòng 1–62 | 1–62 | 233 |
| 3 | `app/src/lib/features/ideas/idea-editor.svelte.ts` | dòng 1–149 | 1–149 | 656 |
| 4 | `app/src/lib/workspace/writing-session.ts` | dòng 145–259 | 145–259 | 575 |
| 5 | `app/src/app/App.svelte` | dòng 892–930 | 892–930 | 205 |
| 6 | `app/src/app/App.svelte` | dòng 1075–1088 | 1075–1088 | 43 |
| 7 | `app/src/app/App.svelte` | dòng 742–747 | 742–747 | 42 |
| 8 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 171–181 | 171–181 | 52 |
| 9 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 230–238 | 230–238 | 20 |
| 10 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 286–359 | 286–359 | 313 |
| 11 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 429–454 | 429–454 | 53 |
| 12 | `app/src/app/StudioPage.svelte` | dòng 1217–1239 | 1217–1239 | 136 |
| 13 | `app/src/app/StudioPage.svelte` | dòng 1496–1511 | 1496–1511 | 45 |
| 14 | `app/src/lib/bridge/runtime.ts` | dòng 22–58 | 22–58 | 154 |
| 15 | `app/src/lib/workspace/writing-session.test.js` | dòng 443–491 | 443–491 | 213 |

## Mục tiêu

Tác giả gõ thêm một câu vào ý «Lá thư trong mái chèo» rồi bấm Alt+F4 ngay. Cửa sổ đóng sau khi câu đó đã vào kho; mở lại thấy đủ. Hôm nay trang Ý tưởng chờ 800 ms mới lưu, còn lúc đóng app không hỏi trang này, nên phần gõ cuối mất; lưu đang lỗi thì mất hết phần chưa lưu mà không có câu nào.

## Bất biến

1. **Đóng cửa sổ không làm mất chữ của màn nào** (17 §5.2, bất biến kết phiên 2).
2. **Một cổng, nhiều màn.** Mỗi màn đăng ký một hàm; hàm sau không thay hàm trước. Gỡ màn chỉ gỡ đúng hàm của nó.
3. **Một hàm báo chưa xong thì ở lại:** cửa sổ không đóng, màn không đổi, địa chỉ trả về chỗ đang đứng, chữ còn nguyên và có câu lỗi. Lần đóng sau mới hỏi «Bỏ phần chưa lưu?». Soạn thảo giữ hộp hỏi của nó; mọi màn khác dùng một hộp ở `App.svelte`.
4. **Hỏi các màn khác trước, khép hoặc bỏ phiên viết của Soạn thảo sau cùng.** Nay `discardAndClose` bỏ phiên viết trước rồi mới hỏi màn khác: màn khác lỗi thì cửa sổ ở lại mà chữ đã mất, vùng viết bị khóa.
5. **Đang ghép chữ thì không treo:** hàm chờ tự chốt chữ, không đợi sự kiện kết thúc ghép.
6. Mỗi lượt đóng gọi mỗi hàm một lần; bấm đóng nhiều lần liền không tạo lượt lưu thừa.
7. Điều tác giả thấy ở Soạn thảo và Tiến độ không đổi: Tiến độ vẫn không hỏi, lần đóng thứ hai thì đóng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đóng cửa sổ khi lệnh lưu ý trả `db.busy` | cửa sổ ở lại, chữ còn, có Thử lại; đóng lần hai thì hỏi |
| 3 | Đóng khi ý đang xung đột với bản đã đổi ở nơi khác | như ca 2, nêu xung đột |
| 4 | Hộp «Ghi ý» có chữ mà chưa lưu, đóng cửa sổ | lưu thành ý rồi đóng; lưu lỗi thì ở lại |
| 5 | Hai màn cùng đăng ký, một xong, một lỗi | ở lại; màn đã xong không lưu lại lần nữa |
| 6 | Đổi màn bằng menu, Lùi, phím tắt khi ý còn chữ chưa lưu | như nay: lưu xong mới đổi, một lượt lưu |
| 7 | Đổi màn, đóng cửa sổ khi trang Tiến độ đang ghi (hồi quy) | như nay |
| 8 | Màn đã gỡ rồi mới đóng cửa sổ | hàm cũ không được gọi |
| 9 | Ý vẫn lưu lỗi, đóng lần hai | có hộp hỏi; chọn ở lại thì chữ còn nguyên |
| 10 | Soạn thảo lưu lỗi, tác giả chọn bỏ, nhưng màn khác lưu lỗi | cửa sổ ở lại, bản văn còn nguyên, vùng viết **được mở khóa lại** như nút «Tiếp tục viết» (`cancelWindowClose()` và `handover.resume()`, không chỉ `cancelClose()`) |
| 11 | Đang ghép Telex ở một ý, đóng cửa sổ (bộ thử dùng ghép chữ thật như `editor.spec.js`; sự kiện giả không kết thúc khi bỏ focus nên treo dù mã đúng) | chữ được chốt và lưu, không treo |
| 12 | Hộp hỏi đang mở, bấm đóng lần nữa | vẫn một hộp, không lượt lưu thừa |
| 13 | Không màn nào đăng ký, đổi màn | đổi ngay trong cùng lượt, như nay |
| 14 | Lõi không trả lời lượt lưu ý, đóng cửa sổ; đóng lần nữa | hết hạn chờ thì ở lại; lần hai hỏi |

## Phạm vi sửa

`app/src/lib/workspace/pending-progress.ts` (đổi tên thành `pending-saves.ts`), `writing-session.ts` (chỗ gọi cổng), `app/src/app/App.svelte` (`followHash`, chỗ đổi kho, hộp hỏi chung), `app/src/app/StudioPage.svelte` (chỉ thứ tự bỏ phiên viết), `app/src/lib/i18n/vi.json`, `app/src/lib/features/progress/StoryProgress.svelte` (chỗ đăng ký), `app/src/lib/features/ideas/` (đăng ký), bộ thử. Không Rust, không lệnh mới.

## Hợp đồng

- `registerPendingSave(drain)`, `sendPendingSaves(closing)` thay hai hàm cũ; bên trong là một danh sách. `drain(closing)` trả một trong ba: xong, chưa xong, cần hỏi. Chép nguyên khuôn hai giá trị của Tiến độ thì lần đóng thứ hai ở trang Ý tưởng vẫn mất chữ mà không có câu nào.
- `followHash` hỏi mọi hàm đang đăng ký, bỏ điều kiện ghi cứng `route.id === "progress"`; không hàm nào đăng ký thì đổi màn ngay như nay.
- Trang Ý tưởng đăng ký `IdeaEditor` và hộp «Ghi ý». `guardIdeas` ở `leave.ts` đang chặn sớm hơn cho việc đổi màn và đổi tab: giữ, hai lớp không được lưu hai lần.
- Đổi tên hàm kéo theo ba ca ở `app/tests/story-progress.spec.js` đang nạp thẳng tệp cũ: sửa đường dẫn, giữ kỳ vọng.
- **Gộp ba giá trị:** có một «chưa xong» thì ở lại; không thì có một «cần hỏi» thì hỏi; còn lại là xong. Gọi đủ mọi hàm, không dừng ở hàm lỗi đầu tiên.
- `hasPendingSaves()` trả ngay, để không màn nào đăng ký thì đổi màn không trễ một nhịp.
- **Hộp chung** dùng lại chữ `studio.close.*`, nút giữ lại ghi «Ở lại». Trạng thái «đang hỏi» đặt cạnh `discardAskedBy` ở `writing-session.ts`: bấm đóng lần nữa chỉ đưa focus về hộp. Chọn bỏ ở hộp chung: bỏ phần của các màn khác, không hỏi lại chúng trong lượt này, **vẫn kết phiên viết và gửi số đo**, xong mới gọi `destroyWindow()`; phiên viết lỗi thì ở lại theo luật của Soạn thảo. Ngược lại, đã chọn bỏ ở hộp Soạn thảo mà màn khác «cần hỏi» thì hiện hộp chung.
- **Thứ tự khi đóng, và khi đổi màn từ Soạn thảo:** các hàm đã đăng ký → hỏi nếu cần → phiên viết. Kiểm thế hệ yêu cầu đóng trước khi bỏ phiên.
- **Trang Ý tưởng:** bỏ focus khỏi ô đang gõ như `commitWord()` rồi mới `flush`. Ô «Nội dung» đã tự gửi lưu khi mất focus, nên **đọc «ý đang có lỗi» trước khi bỏ focus**: có thì `flush(true)`, không thì `flush()`, xung đột thì không thử lại; mỗi lần đóng đúng một lượt gửi. Lượt lưu dùng `withDeadline` như Tiến độ: quá hạn thì trả «chưa xong», giữ `op_id`, lần đóng sau thì hỏi. Cửa sổ ở lại thì trả focus về ô đang gõ. «Ghi ý» đang gửi dở thì chờ lượt đó xong. `create()` của «Ghi ý» phải trả kết quả: đang bận, thiếu nơi chứa, lỗi thì không được coi là xong. Đổi màn khi hộp «Ghi ý» có chữ: cũng lưu thành ý rồi đổi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; một cửa sổ; Telex, VNI (đang ghép chữ thì chốt chữ rồi lưu).
- **Ngoài miền:** các hộp nhập khác (cảnh, Arc, mục tiêu, tên phiên bản, cột Ghi chú): người làm liệt kê ở Bàn giao để TL viết phiếu sau; hai cửa sổ; mất điện, tắt tiến trình (đã có nhật ký).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1 đến 5, 9, 10, 11 đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1235 đã duyệt Đạt).
- [ ] Bộ thử Soạn thảo, Tiến độ, đóng cửa sổ sẵn có đạt, không sửa kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1235 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1235 đã duyệt Đạt.
- [ ] **Người kiểm:** gõ ở một ý rồi Alt+F4 ngay trên Windows, mở lại xem đủ chữ.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi thời gian chờ tự lưu; giao diện mới, trừ hộp hỏi ở bất biến 3.

## Bàn giao

- **Đã đọc** 15/15, `ma-ts` 1/1, báo cáo mô phỏng #1216. Đọc thêm `edit-handover.ts` (`request` không mở lại Doc khi phiên còn), `VaultIdeas.svelte` cả tệp, `newDraft` ở `App.svelte`.
- **Đã xong**
  - `pending-saves.ts`: danh sách hàm chờ, kết quả `done`, `blocked`, `ask`. Hàm ném lỗi: `blocked`, khi đóng thì `ask`, để cửa sổ không bị giữ mãi.
  - Đóng cửa sổ và đổi màn: hỏi các màn, hỏi tác giả nếu cần, rồi mới tới phiên viết. Mọi đường ở lại đi qua `cancelWindowClose()`; Soạn thảo đăng ký `handover.resume()` ở đó.
  - Trang Ý tưởng: lưu ý đang mở và chữ ở «Ghi ý», mỗi lần đóng một lượt gửi.
  - Hộp chung ở `App.svelte`, chỉ thêm khóa `studio.close.stay`.
- **Khác hôm nay ngoài lúc đóng** Hạn chờ đặt ngay ở lượt gửi ý, nên tự lưu và nút «Ghi ý» không có câu trả lời sau 15 giây cũng báo lỗi và có Thử lại (trước đó chờ mãi).
- **Kiểm** `pending-saves.spec.js` 11 ca, `writing-session.test.js` thêm 9 ca. Trên mã cũ (cổng cũ bọc tên mới) cả 20 đỏ; riêng ca 8 là hồi quy, nằm chung ca Node với ca 5; ca 7 là `story-progress.spec.js`, chỉ đổi tên hàm. Kết quả bộ kiểm ở thân PR.
- **Hộp nhập khác chưa qua cổng** (cho TL viết phiếu): tên tag ở Ý tưởng; Cảnh, Arc, Timeline mới; mục tiêu, mốc và tên ở Hành trình; tên phiên bản; thuật ngữ bản dịch; hộp ghi lần đăng và thêm nơi đăng đang gõ dở ở Tiến độ; cột Ghi chú; tên đang sửa ở trang Truyện và Soạn thảo (Ctrl+N có chờ, đóng cửa sổ thì không).
- **Còn mở** Ô Người kiểm. Phần hình: [P-E60](../phat-trien/no-hinh/P-E60.md).
- **Tiêu hao** 1 phiên; không có số đo hạn mức.

**Câu hỏi cho TL**

1. Lõi im lặng: lần đóng thứ hai gửi lại cùng `op_id` rồi chờ thêm 15 giây mới hỏi, đúng câu «có lỗi thì `flush(true)`». Có muốn hỏi ngay không?
2. Ctrl+N trong Soạn thảo khép phiên viết trước khi hỏi các màn khác (`newDraft`, ngoài Phạm vi sửa). Hôm nay vô hại vì Soạn thảo chưa có màn đăng ký; [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) thêm màn đầu tiên. Xử lý ở phiếu đó? Cùng lúc đó cần xét: đường ở lại đưa focus về vùng viết, không về ô của khung bên.

**Đóng phiếu (TL, 30/12):** PR #1235 đã gộp vào `main` qua PR ghép #1263. TL trả lời: câu 1 giữ, chờ thêm một lượt rồi mới hỏi; câu 2 làm ở [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md). Các hộp nhập còn lại ở [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md).
