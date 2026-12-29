# P-E60 · Đóng cửa sổ hay đổi màn thì mọi màn đang có chữ chưa lưu đều được chờ

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng, Tiến độ, đóng app; trang hồ sơ Wiki qua [P-E53](P-E53-viet-bai-o-muc-ho-so.md).
- **Bản sửa của** Không có. [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 1 (mức đỏ) và [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 3. **Làm sớm:** đang mất chữ thật ở trang Ý tưởng. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 1 (TL 29/12). TL sửa theo mô phỏng [#1204](https://github.com/nguyenvanhoang0/Lilikan/pull/1204) 29/12. TL sửa theo mô phỏng [#1216](https://github.com/nguyenvanhoang0/Lilikan/pull/1216) 29/12.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1216 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B46](P-B46-noi-trang-y-tuong.md), [P-E09](P-E09-noi-trang-tien-do.md) đã gộp); **Mở khóa** [P-E53](P-E53-viet-bai-o-muc-ho-so.md), [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)

## Mục lục đọc

**15 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E60`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/pending-progress.ts` | dòng 1–12 | 1–12 | 62 |
| 2 | `app/src/lib/features/ideas/leave.ts` | dòng 1–62 | 1–62 | 233 |
| 3 | `app/src/lib/features/ideas/idea-editor.svelte.ts` | dòng 1–126 | 1–126 | 496 |
| 4 | `app/src/lib/workspace/writing-session.ts` | dòng 119–193 | 119–193 | 374 |
| 5 | `app/src/app/App.svelte` | dòng 885–918 | 885–918 | 140 |
| 6 | `app/src/app/App.svelte` | dòng 1041–1054 | 1041–1054 | 41 |
| 7 | `app/src/app/App.svelte` | dòng 735–740 | 735–740 | 42 |
| 8 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 168–178 | 168–178 | 51 |
| 9 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 226–234 | 226–234 | 20 |
| 10 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 276–314 | 276–314 | 136 |
| 11 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 384–407 | 384–407 | 48 |
| 12 | `app/src/app/StudioPage.svelte` | dòng 1213–1235 | 1213–1235 | 130 |
| 13 | `app/src/app/StudioPage.svelte` | dòng 1493–1508 | 1493–1508 | 45 |
| 14 | `app/src/lib/bridge/runtime.ts` | dòng 22–58 | 22–58 | 154 |
| 15 | `app/src/lib/workspace/writing-session.test.js` | dòng 440–490 | 440–490 | 250 |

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

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1 đến 5, 9, 10, 11 đỏ trước khi sửa.
- [ ] Bộ thử Soạn thảo, Tiến độ, đóng cửa sổ sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** gõ ở một ý rồi Alt+F4 ngay trên Windows, mở lại xem đủ chữ.

## Không làm

Đổi thời gian chờ tự lưu; giao diện mới, trừ hộp hỏi ở bất biến 3.

## Bàn giao

Điền trước khi mở PR.
