# P-F11 · «Ghi ý»: gõ được ngay, lỡ đóng không mất chữ, mở được từ mọi màn

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng, mọi hộp có ô nhập, vỏ app.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2112-y-tuong.md), MD-23, MD-24, MD-28; TL đã đọc mã, đúng. **Làm sớm:** lỡ bấm Esc là mất cả đoạn đang ghi. Thêm ca 4b theo câu 2 của [#1249](https://github.com/nguyenvanhoang0/Lilikan/pull/1249) (TL 30/12). TL sửa 30/12 theo mô phỏng [#1362](https://github.com/nguyenvanhoang0/Lilikan/pull/1362). Phần 2 tách sang P-F55. TL chốt 30/12 theo mô phỏng vòng 2 [#1370](https://github.com/nguyenvanhoang0/Lilikan/pull/1370).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1370 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp) ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) đã gộp #1313); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F11`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/overlay/modal.ts` | dòng 1–45 | 1–45 | 235 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 267–364 | 267–364 | 386 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 370–385 | 370–385 | 376 |
| 4 | `docs/phieu/P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md` | dòng 28–75 | 28–75 | 932 |
| 5 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 767–797 | 767–797 | 69 |
| 6 | `app/src/app/App.svelte` | dòng 734–803 | 734–803 | 218 |
| 7 | `app/src/lib/features/settings-general/shortcuts.ts` | dòng 30–50 | 30–50 | 176 |
| 8 | `app/src/lib/workspace/idea-capture.svelte.ts` | dòng 10–110 | 10–110 | 435 |
| 9 | `app/src/lib/workspace/idea-capture.svelte.ts` | dòng 180–311 | 180–311 | 455 |
| 10 | `app/tests/pending-saves.spec.js` | dòng 195–230 | 195–230 | 147 |

## Mục tiêu

Ý vừa đến, bấm «Ghi ý» rồi gõ luôn: chữ vào ô ngay từ chữ đầu, Ctrl+Enter là lưu. Lỡ bấm Esc thì mở lại hộp, đoạn đang ghi còn nguyên. Đang ở Timeline bấm Ctrl+Shift+I cũng ghi được, «Nơi chứa» chọn sẵn Truyện đó. Nay focus nằm ở nút ×, dấu cách đóng luôn hộp, và đóng là mất chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở «Ghi ý», gõ ngay «Hạnh giấu», cả bằng Telex | đủ chữ trong ô |
| 2 | Esc, × khi có chữ; mở lại | chữ và «Nơi chứa» còn; hộp ghi «Đoạn ghi dở lúc trước» |
| 3 | Nút «Hủy» | bỏ chữ |
| 4 | Lưu xong; lưu lỗi | ô trống ở lần mở sau; chữ còn, gửi lại cùng `op_id` |
| 4a | Hết hạn chờ, Esc, mở lại | chữ còn và **sửa được**; «Thử lại» vẫn ra đúng một ý, mang chữ mới nhất (gửi lại chữ cũ cùng `op_id`, rồi `idea_update`), như `IdeaCapture` |
| 4b | Mất phản hồi, gửi lại, lần này kho bận, gửi lại nữa | vẫn đúng một ý. Chỗ lỗi là biến `creating` ở `VaultIdeas.svelte:309-337`; `ideas/pending-op.ts` và `idea-editor.svelte.ts:140` cùng họ lỗi, sửa kèm |
| 5 | Còn đoạn ghi dở mà đóng cửa sổ, đổi kho | đóng cửa sổ: **lưu thành ý** qua cổng chung của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md), lưu không được mới hỏi. Đổi kho: không hỏi, quay lại kho cũ thì còn |
| 5b | Gõ ở kho A, sang kho B rồi đóng cửa sổ | B **không** có ý của A |
| 5c | Hộp còn chữ mà đổi màn | chữ giữ lại như Esc, không tự thành ý; đổi nửa sau ca 6 ở bộ thử của P-E60 theo |
| 5d | Ctrl+Enter trong hộp | lưu |
| 6 | Ctrl+Shift+I ở Wiki, Timeline, Kệ, trang Truyện, Cài đặt | hộp «Ghi ý»; lưu xong ở nguyên trang, focus về chỗ cũ |
| 7 | Ctrl+Shift+I ở vùng viết | để cho [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md): phiếu này không gán ở đó |
| 8 | Ý tưởng tắt ở nơi chứa chọn sẵn (trang không có Truyện thì xét Thư viện); kho chỉ đọc; đang có hộp khác mở | không mở, có câu báo; không báo khi có hộp khác |
| 9 | Mọi hộp khác có ô nhập (đặt tên thẻ, tạo Truyện…) | focus vào trường đầu tiên; trước ô chữ có dropdown thì vào dropdown đó, có nhóm nút thì vào nút đang chọn. Hộp chỉ có ô đánh dấu hay dropdown (Gắn nhãn, Thêm hoặc bỏ mục, Tách) cũng vào điều khiển đầu, không vào ×; Enter ở hộp Tách không được đóng hộp mà chưa tách. Hộp chỉ có nút thì như nay; hộp đang tự đặt focus giữ nguyên |

## Phạm vi sửa

`app/src/lib/ui/overlay/`, `app/src/lib/features/ideas/`, `app/src/lib/features/idea-capture/` (dời lớp chung), `app/src/lib/workspace/` (kho chữ dở dùng chung), `app/src/app/App.svelte`, `app/src/lib/features/settings-general/shortcuts.ts` (chỉ đọc phím mặc định), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Đoạn ghi dở giữ **trong phiên**, một đoạn cho mỗi kho; không ghi ra đĩa.
- Đổi chỗ đặt focus ở `ModalFocus` một lần cho mọi hộp; liệt kê ở Bàn giao các hộp đổi hành vi.
- **Làm sau P-E29 và dùng lại `IdeaCapture`** của phiếu đó (giữ chữ, giữ `op_id`, cổng đóng). Hai thư mục tính năng không import nhau, nên dời phần chung sang `lib/workspace/`, kèm `answered`, `message`, `ideaText`; lớp dời xong không lấy ngược gì từ `features/`. Lớp đổi sang giữ chữ, nơi chứa và lượt chưa rõ **theo từng kho**, và nơi chứa không bắt buộc có đích gắn; cả hai chỗ ghi ý cùng theo luật này. Chữ dở của hộp này và của ô ghi ý ở con trỏ là **hai** đoạn riêng, vì Esc ở hai chỗ có nghĩa ngược nhau.
- Phím lấy mặc định từ `shortcuts.ts`; nghe phím tác giả đã đổi là việc của phiếu Cài đặt.
- Bấm ra ngoài không đóng hộp, như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** ô ghi ý một dòng cạnh con trỏ (P-E29, giữ luật «Esc là bỏ»); phím khi app không ở trước.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 6 đỏ trước khi sửa. Ở `pending-saves.spec.js` chỉ được đổi ca 6 của P-E60: lượt sau khi kho bận nay dùng lại `op_id` cũ, và đổi màn thì giữ chữ.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1384 đã duyệt Đạt).
- [ ] **Người kiểm:** ca 1 bằng Telex trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1384 đã duyệt Đạt.

## Không làm

Đổi hình trang Ý tưởng.

## Bàn giao

- **Đã đọc** 10/10, `ma-ts` 1/1, báo cáo mô phỏng #1370.
- **Đã xong**
  - `IdeaCapture` dời sang `lib/workspace/`, giữ chữ, nơi chứa và lượt chưa rõ theo từng kho; ô ở con trỏ và cột Ý tưởng theo cùng luật. `idea-writes.ts` giữ `answered`, `message`, `mayBeWritten`; `idea-text.ts` giữ `ideaText`.
  - `CaptureDialog` dùng chung cho trang Ý tưởng và vỏ app, chữ ở `capture-desk.svelte.ts`. Phím lấy từ `DEFAULT_BINDINGS`.
  - Ca 4b sửa ở gốc: lượt từng mất phản hồi giữ `op_id` qua lúc kho bận, ở `IdeaCapture`, `PendingOp`, `IdeaEditor`.
  - Ca 9: `ModalFocus` vào trường đầu, con trỏ ở cuối chữ có sẵn.
- **Hộp đổi chỗ đặt focus** (trước vào ×): Ghi ý; đặt tên tag; gắn ý; đổi tên và mục tiêu ở Hành trình viết; bìa; ghi lần đăng, thêm đích đăng; dữ kiện; lượt mệnh đề; thêm, sửa, gỡ quan hệ; tạo cảnh, Timeline mới, cảnh và tuyến ở Timeline; thuật ngữ bản dịch; đối chiếu bản dịch; tạo phiên bản; phục hồi kho; Gắn nhãn, Thêm hoặc bỏ mục, Tách ở Wiki. Hộp tự đặt focus giữ nguyên.
- **Quyết định TL 30/12 trên #1384**
  - Mục lục đọc của P-F20, P-F25, P-F38, P-F41, P-F45, P-E46, P-E61 đã sửa số dòng theo mã mới. P-F12 để TL sửa.
  - Gõ dở ở kho A rồi đóng cửa sổ ở kho B: giữ cách hỏi trước khi bỏ.
  - `wiki-browse/pending-op.ts`: P-E30 làm.
- **Kiểm** `idea-dialog.spec.js` 18 ca (15 đỏ trên mã cũ; ca 7, ca 8 «có hộp khác» và hộp chỉ có nút là hồi quy), `idea-capture.test.js` 5 ca, thêm bước vào hộp Tách ở `wiki-edit.spec.js` (đỏ trên mã cũ), đổi ca 6 của P-E60 như Nghiệm thu cho phép. Cả bộ: xem thân PR.
- **Sửa góp ý vòng 1** (chỉ bộ thử). Ca 6 chờ thứ chỉ màn mới có rồi mới bấm phím; chậm 4 giây thì ca cũ đỏ đúng lỗi CI, ca mới xanh. Ca 8 thêm bước ở trang Truyện khi Ý tưởng tắt. Lấy main, dời số dòng mục lục của P-F38, P-F45.
- **Chỗ lệch bản sao** A26 không vẽ hộp này ngoài trang Ý tưởng; dùng lại hộp có sẵn, thêm dòng «Đoạn ghi dở lúc trước».
- **Còn mở** Ô Người kiểm. Phần hình: [P-F11](../phat-trien/no-hinh/P-F11.md).
- **Tiêu hao** 3 phiên; không có số đo hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1384 đã gộp vào `main` qua PR ghép #1500. Không còn câu.
