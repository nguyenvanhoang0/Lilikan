# P-F25 · Các hộp nhập còn lại cũng được chờ khi đóng cửa sổ hay đổi màn

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Timeline, Hành trình viết, Phiên bản, Thuật ngữ, Tiến độ, Ghi chú, đổi tên.
- **Bản sửa của** Không có. Danh sách ở Bàn giao của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md) (#1235): các chỗ này chưa đăng ký với cổng chờ chung. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 1. Thêm ca 4b theo câu 1 của [#1313](https://github.com/nguyenvanhoang0/Lilikan/pull/1313) (TL 30/12). TL sửa 31/12 theo mô phỏng [#1457](https://github.com/nguyenvanhoang0/Lilikan/pull/1457). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo mô phỏng [#1625](https://github.com/nguyenvanhoang0/Lilikan/pull/1625).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1625 đã duyệt 31/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F25`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/pending-saves.ts` | dòng 1–38 | 1–38 | 243 |
| 2 | `docs/phieu/P-E60-cong-dong-chung-cho-moi-man.md` | dòng 36–75 | 36–75 | 781 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 18–94 | 18–94 | 317 |
| 4 | `app/tests/pending-saves.spec.js` | dòng 1–80 | 1–80 | 395 |
| 5 | `app/src/lib/ui/basic/title-edits.ts` | dòng 1–20 | 1–20 | 102 |
| 6 | `app/src/lib/workspace/idea-capture.svelte.ts` | dòng 285–345 | 285–345 | 254 |
| 7 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 165–296 | 165–296 | 413 |

## Mục tiêu

Đang gõ lời ghi cho lần đăng Chương 12, bấm Alt+F4: app hỏi như ở trang Ý tưởng, không mất câu đang gõ. Nay cửa sổ đóng luôn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ở từng chỗ trong danh sách dưới: đang có chữ chưa lưu, đóng cửa sổ, đổi màn, Lùi | hỏi một lần; ở lại thì chữ còn nguyên, focus đúng ô, địa chỉ như cũ; bỏ thì tới đúng màn đang chờ |
| 1b | Alt+← khi hộp đang mở | như ca 1 |
| 2 | Hộp đang mở mà chưa gõ gì, hoặc chữ bằng giá trị đang có | không hỏi |
| 3 | Ô tự lưu (đổi tên tại chỗ) | lưu rồi đi, không hỏi; lưu lỗi mới hỏi |
| 4 | Hai chỗ cùng có chữ chưa lưu | một hộp, không hai hộp nối nhau |
| 4b | Đổi sang kho khác khi hộp «Ghi ý» còn chữ đang nhớ | hỏi như đóng cửa sổ, lưu vào kho **đang mở**; nay chữ giữ lại rồi vào kho mới |
| 5 | Kho chỉ đọc; màn đã đóng | không đăng ký; không còn hàm chờ sót lại |
| 5b | Không ô nào đang mở | đổi màn ngay trong cùng lượt, như nay |

## Danh sách chỗ phải nối

Tên thẻ ở Ý tưởng (`TagNameDialog`, mở từ trang Ý tưởng lẫn từ Quản lý thẻ); hộp Cảnh (`SceneDialog`), hộp Arc (`ArcDialog`); mục tiêu, mốc và tên ở Hành trình viết; tên phiên bản; thuật ngữ bản dịch; hộp ghi lần đăng và hộp thêm nơi đăng ở Tiến độ; hộp «Ghi ý» khi đổi kho (ca 4b); tên đang sửa ở trang Truyện và ở Soạn thảo. Cột Ghi chú chưa có màn thật: [P-G01](P-G01-ghi-chu-gan-doan.md) nhận. Chỗ khác chưa có màn thật thì ghi ở Bàn giao để phiếu nối màn đó nhận.

## Phạm vi sửa

Các thư mục `app/src/lib/features/` có tên ở danh sách, `app/src/app/` (chỗ đăng ký, `leaveScreen`), `app/src/lib/ui/basic/title-edits.ts`, `app/src/lib/workspace/` (`pending-saves.ts`, `writing-session.ts`, `idea-capture.svelte.ts`), `app/src/lib/i18n/vi.json`, `app/tests/`.

## Hợp đồng

- Cổng của P-E60 nay chỉ hỏi khi **đóng cửa sổ**; đổi màn hay Lùi mà gặp `ask` thì đứng yên, không câu nào. Phiếu này cho `ask` trả được cả khi đổi màn, dùng lại **đúng hộp chung**, chữ theo việc đang làm: «Rời màn khi chưa lưu?», «Đổi kho khi chưa lưu?», nút «Ở lại», «Bỏ phần chưa lưu»; đóng cửa sổ giữ câu cũ. Chọn bỏ thì đi tiếp tới màn đang chờ, focus trước đó được nhớ để «Ở lại» trả về. Hộp không tự lưu trả `ask` ngay lần đầu. Không thêm hộp thứ hai, không đổi thứ tự kết phiên viết.
- **Bỏ phần chưa lưu:** `registerPendingSave(drain, { discard })`, `discard` không bắt buộc: cổng gọi nó khi tác giả chọn bỏ mà app còn chạy (đổi màn, đổi kho), để hộp đóng và chữ đang nhớ của «Ghi ý» không theo sang kho mới.
- **Tên sửa tại chỗ:** chỉ đăng ký **khi có ô tên đang mở**: `ui/basic/title-edits.ts` báo lúc ô đầu mở và ô cuối đóng, `App.svelte` đăng ký và gỡ theo đó, không sửa `EditableTitle`. Đăng ký cố định thì `hasPendingSaves()` luôn đúng và mọi lần đổi màn đều phải chờ. Lưu lỗi thì trả `ask`.
- **Tiến độ:** phần tự lưu giữ luật của P-E60 (không hỏi); chỉ hai hộp nhập tay thì hỏi.
- Ý tưởng ở khung bên và Ctrl+N do [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) làm: không chạm.
- Màn nào đang có PR mở thì chừa lại, ghi ở Bàn giao.
- Ca 1b thử bằng `Alt+ArrowLeft` sau khi đã qua một màn khác; trên WebView2 để Người kiểm.
- Dễ sót: `TagNameDialog` còn mở ở `IdeaDetail.svelte`; `SceneDialog` còn mở ở `features/scene-forms/ChapterScenes.svelte`; thuật ngữ bản dịch nằm ở `features/translation-terms/`.
- **Đổi kho:** `openVault` ở `App.svelte` nay gọi `sendPendingSaves()` như lúc rời màn, nên «Ghi ý» giữ chữ trong bộ nhớ thay vì lưu vào kho đang mở. Đổi kho đi cùng đường lưu với đóng cửa sổ, chỉ khác câu ở hộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Thêm MHT-06.
- **Ngoài miền:** khôi phục chữ gõ dở sau khi máy sập.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi chỗ trong danh sách một ca cho hàng 1, đỏ trước khi sửa; hàng 2 đến 5 mỗi hàng ít nhất một ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi giao diện của các hộp.

## Bàn giao

PR #1635. Đã đọc 7/7. Đọc thêm vì phiếu sửa chính các phần đó: `App.svelte` (rời màn, đổi kho, hộp hỏi chung), `EditableTitle.svelte`, `leave.ts`, `DocPane.svelte` (chỗ vùng viết nhận focus), thân các hộp trong danh sách.

- **Cổng:** `registerPendingSave(drain, { discard })`; thêm `sendSavesBeforeSwitch()` và `discardAskedSaves()`. Khi tác giả chọn bỏ, chỉ phần **vừa phải hỏi** bị bỏ; chữ «Ghi ý» còn nhớ trong phiên không mất khi rời một hộp khác.
- **Hộp nhập:** `holdUnsaved()` ở `workspace/unsaved-entry.svelte.ts`, gọi trong chính tệp của hộp nên không chạm màn đang có PR mở. Chỉ đăng ký khi khác giá trị đang có; lượt lưu của hộp đang chạy thì chờ kết quả rồi mới xét.
- **Hộp hỏi chung** dời khỏi `App.svelte` sang `UnsavedDialog.svelte` và `unsaved-question.svelte.ts`. Đóng cửa sổ lúc đang hỏi rời màn: vẫn một hộp, đổi sang câu của lượt đóng.
- **Tên tại chỗ:** `watchTitleEdits()`; lưu lỗi hoặc lõi không trả lời thì hỏi. Chọn bỏ rồi thì tên không bị gửi lại lúc màn cũ gỡ.
- **Đổi kho:** «Ghi ý» lưu vào kho đang mở trước, lưu không được thì hỏi ngay (Quyết định TL 31/12). Màn tự lưu khác giữ luật cũ: chưa lưu xong thì ở lại.
- **Ca cũ đổi kỳ vọng:** `idea-dialog.spec.js` case 5b (ca 5 của P-F11, TL cho phép); `story-progress.spec.js` R1: hộp thêm nơi đăng nay hỏi ngay khi đóng cửa sổ, ca bấm «Ở lại» rồi mới thử lại.
- **Ca mới:** `unsaved-entries.spec.js` 33 ca; 19 ca đỏ trên mã cũ, 14 ca hồi quy. `idea-capture.test.js` thêm 2 ca.
- **Chưa nối, ngoài danh sách:** hộp «Tạo cảnh từ vùng chọn», Timeline mới, Arc của một Chương, gắn ý.
- **Hình:** nợ hình ở `docs/phat-trien/no-hinh/P-F25.md`.
- **Người kiểm:** `Alt+←` bằng phím thật trên WebView2 khi hộp đang mở. Playwright gửi phím vào trang nên không kích hoạt lệnh lùi; ca thử dùng `history.back()`.
- **Tiêu hao:** không đo được; 1 phiên.

**Câu hỏi cho TL**

1. Phiếu chỉ cho tiêu đề và nút. Câu mô tả đang dùng: «Phần vừa nhập chưa lưu vào kho. Rời màn bây giờ sẽ bỏ phần chưa lưu.», đổi kho thì «Đổi kho bây giờ…». Giữ không?
2. Ctrl+N khi form cột mốc còn chữ: bản thảo trống được tạo trước rồi mới hỏi, chọn «Ở lại» thì còn bản trống đó. Ctrl+N thuộc P-E29 nên chưa chạm.
3. «Mở kho mới» sau khi phục hồi đóng hộp phục hồi trước khi hỏi. Chọn «Ở lại» thì phải mở kho đó từ danh sách kho. Có cần giữ hộp phục hồi không?
