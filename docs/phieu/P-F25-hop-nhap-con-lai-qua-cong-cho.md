# P-F25 · Các hộp nhập còn lại cũng được chờ khi đóng cửa sổ hay đổi màn

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Timeline, Hành trình viết, Phiên bản, Thuật ngữ, Tiến độ, Ghi chú, đổi tên.
- **Bản sửa của** Không có. Danh sách ở Bàn giao của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md) (#1235): các chỗ này chưa đăng ký với cổng chờ chung. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 1. Thêm ca 4b theo câu 1 của [#1313](https://github.com/nguyenvanhoang0/Lilikan/pull/1313) (TL 30/12). TL sửa 31/12 theo mô phỏng [#1457](https://github.com/nguyenvanhoang0/Lilikan/pull/1457). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo mô phỏng [#1625](https://github.com/nguyenvanhoang0/Lilikan/pull/1625).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1625 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F25`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/pending-saves.ts` | dòng 1–38 | 1–38 | 251 |
| 2 | `docs/phieu/P-E60-cong-dong-chung-cho-moi-man.md` | dòng 36–75 | 36–75 | 781 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 18–94 | 18–94 | 354 |
| 4 | `app/tests/pending-saves.spec.js` | dòng 1–80 | 1–80 | 395 |
| 5 | `app/src/lib/ui/basic/title-edits.ts` | dòng 1–20 | 1–20 | 112 |
| 6 | `app/src/lib/workspace/idea-capture.svelte.ts` | dòng 285–345 | 285–345 | 248 |
| 7 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 165–296 | 165–296 | 437 |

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
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi chỗ trong danh sách một ca cho hàng 1, đỏ trước khi sửa; hàng 2 đến 5 mỗi hàng ít nhất một ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1635 đã duyệt Đạt.
- [ ] **Người kiểm:** trên Windows, mở hộp Cảnh, gõ vài chữ rồi bấm Alt+←: app hỏi, «Ở lại» thì chữ còn nguyên.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi giao diện của các hộp.

## Bàn giao

- **Đã đọc** 7/7, `ma-ts` 1/1, báo cáo mô phỏng #1457, #1625. Đọc thêm `writing-session.ts`, `App.svelte`, `modal.ts`, thân các hộp phải nối.
- **Đã xong**
  - `pending-saves.ts`: `registerPendingSave(drain, { discard })`; hàm chờ biết đang rời màn, đổi kho hay đóng cửa sổ. `discard` chỉ chạy khi chắc chắn đi tiếp: phiên viết lưu lỗi hay kho mới không mở được thì chữ còn nguyên.
  - `pending-form.svelte.ts` (mới): mọi hộp nhập tay nối bằng `askAboutForm`. Chỉ đăng ký khi còn chữ khác lúc mở hoặc đang gửi; đang gửi thì chờ kết quả, lỗi mới hỏi.
  - Hộp hỏi chung dời từ `App.svelte` sang `LeaveQuestion.svelte`. Đóng cửa sổ khi đang hỏi rời màn thì chính hộp đó đổi câu. «Ở lại» trả focus và con trỏ về ô đang gõ; Lùi khi đang hỏi đổi kho là ở lại kho.
  - Đã nối: tên tag, Cảnh (Timeline và Soạn thảo), Arc, mục tiêu, ô tạo và đổi tên cột mốc, tên phiên bản, thuật ngữ, ghi lần đăng, thêm nơi đăng, tên sửa tại chỗ, «Ghi ý» khi đổi kho.
- **Kiểm** `pending-forms.spec.js` 41 ca, chạy lặp 10/10. Trên mã cũ 24 đỏ, 12 hồi quy (hàng 2, 5b); 5 ca của vòng 1 trên `c5285b4b`: 4 đỏ, 1 hồi quy. Thêm 2 ca Node. Ca cũ đổi kỳ vọng: `idea-dialog` 5b (TL cho phép ở #1635), `rename` P-E56 ca 12 (lưu tên xong mới rời trang), `story-progress` R1 (hộp nhập tay hỏi ngay), `versions` (màn mẫu đổi trạng thái trước rồi mới gõ).
- **Hộp chưa nối**, ngoài danh sách, cho TL viết phiếu: `CreateSceneDialog`, `NewTimelineDialog`, hộp đổi tên hồ sơ Wiki. Dữ kiện, mệnh đề, quan hệ, giờ thế giới mới có màn mẫu: phiếu nối màn đó gọi `askAboutForm`. Cột Ghi chú để [P-G01](P-G01-ghi-chu-gan-doan.md).
- **Còn mở** Ca 1b: trình duyệt của bộ thử không có phím tắt Alt+←, nên ca thử gọi `history.back()`; Người kiểm bấm phím thật trên WebView2. Phần hình: [P-F25](../phat-trien/no-hinh/P-F25.md).
- **Tiêu hao** 1 phiên; không có số đo hạn mức.

**Câu hỏi cho TL**

1. Chỉ tính chữ gõ, theo hàng 2 của Bảng ca. Đổi mỗi Loại cảnh, dãy Chương hay thành viên Arc, hồ sơ gắn thuật ngữ mà không gõ gì thì rời màn vẫn không hỏi. Có muốn hỏi cả không?
2. Có sẵn từ P-E60: ở lại sau khi bị chặn đổi màn thì lịch sử có hai mục cùng địa chỉ, nên lần Lùi kế tiếp có thể không đi đâu. Có mở phiếu riêng không?
3. Hai lỗi có sẵn ngoài phạm vi, chi tiết ở bình luận #1635: `Dialog` đóng bằng chuột không trả con trỏ về ô; bốn hộp đóng trước khi gửi nên gửi lỗi thì mất chữ. Có mở phiếu không?

**Đóng phiếu (TL, 1/1):** PR #1635 đã gộp vào `main` qua PR ghép #1761. Các hộp nhập còn lại qua cổng chờ lưu. Chỉ hỏi khi có chữ gõ: giữ như PR. Ba lỗi có sẵn: P-F95.
