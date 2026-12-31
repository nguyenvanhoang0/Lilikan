# P-F01 · Tờ giấy trong Soạn thảo: bấm chỗ trống là viết được, đứng giữa, chỉ có viền, cuối bài có khoảng trống

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Gộp P-F02, P-E98 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md), HD-34, HD-35, HD-36. **Làm sớm:** Chương mới, bấm giữa trang rồi gõ thì chữ không vào đâu. TL sửa 30/12 theo mô phỏng [#1357](https://github.com/nguyenvanhoang0/Lilikan/pull/1357). TL sửa 31/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0330.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1357 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**18 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F01`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/DocEditor.svelte` | dòng 68–105 | 68–105 | 142 |
| 2 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 139–179 | 139–179 | 99 |
| 3 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 293–311 | 293–311 | 33 |
| 4 | `app/src/app/DocPane.svelte` | dòng 187–218 | 187–218 | 257 |
| 5 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 64–64 | 64–64 | 132 |
| 6 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 209–271 | 209–271 | 291 |
| 7 | `app/src/lib/features/studio-tabs/PaperHead.svelte` | dòng 1–38 | 1–38 | 148 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3940–3946 | 3940–3946 | 58 |
| 9 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4410–4420 | 4410–4420 | 253 |
| 10 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 77–77 | 77–77 | 97 |
| 11 | `app/src/lib/ui/token/tokens.css` | dòng 326–419 | 326–419 | 346 |
| 12 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 134–134 | 134–134 | 51 |
| 13 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 130–130 | 130–130 | 78 |
| 14 | `app/src/lib/editor/create-editor.ts` | dòng 158–181 | 158–181 | 165 |
| 15 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 73–86 | 73–86 | 45 |
| 16 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 184–224 | 184–224 | 96 |
| 17 | `app/src/app/DocPane.svelte` | dòng 736–830 | 736–830 | 230 |
| 18 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3799–3805 | 3799–3805 | 176 |

## Mục tiêu

Tạo Chương mới, bấm vào giữa trang giấy, gõ «Hạnh»: chữ vào bài. Viết ở cuối Chương dài: dòng đang gõ không dính mép dưới. Không còn hộp viền 2 px bao quanh chữ suốt buổi viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bấm chỗ trống dưới bài | con trỏ về cuối bài |
| 2 | Bấm hai bên chữ, ngang một dòng | con trỏ về dòng đó |
| 3 | Kéo chuột từ lề vào chữ để bôi | bôi được, không nhảy về cuối |
| 4 | Khung chỉ đọc, khung không giữ quyền sửa, kho chỉ đọc | như nay |
| 5 | Bài kết bằng dấu phân cảnh, bấm vào giấy trắng dưới dấu | thêm một đoạn trống sau dấu và đặt con trỏ vào đó, không xóa hay chọn dấu; Ctrl+Z một lần thì bỏ đoạn; chỉ thêm khi khung đang giữ quyền sửa. Gõ Telex ngay sau cú bấm: chữ nằm **sau** dấu (nay gõ khi đang chọn dấu thì chữ vào cảnh trước) |
| 6 | Bấm vào thanh Tìm, nút, liên kết trong khung | không cướp focus |
| 7 | Gõ ở cuối Chương 30 đoạn | dưới dòng đang gõ còn khoảng 1/3 chiều cao khung. Chỉ thêm khoảng trống thì **chưa đủ** (mô phỏng: dòng gõ vẫn cách mép 5 px): đổi cả lề cuộn dưới, **chỉ khi con trỏ ở đoạn cuối** |
| 7b | Gõ giữa bài gần mép dưới; mở lại Chương ở chỗ viết trước | không nhảy khác nay; con trỏ vẫn trong khung nhìn |
| 8 | Đi bằng phím tới vùng viết; Tương phản cao | con trỏ nháy và dấu khung đang sửa đủ thấy; Tương phản cao vẫn có viền |
| 9 | Gõ Telex ngay sau cú bấm ở ca 1 | đủ chữ |

## Phạm vi sửa

`app/src/lib/editor/DocEditor.svelte`, `app/src/lib/features/studio-tabs/DocFrame.svelte`, `app/src/app/DocPane.svelte`, `app/src/lib/editor/create-editor.ts` (lề cuộn), `app/src/lib/features/tool-rail/reading-place.ts` (điểm đo khi có đệm), `FrameArea.svelte`, `StudioPage.svelte`, `App.svelte`, `CommandPalette.svelte` (ba chỗ Hợp đồng cho phép), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Khoảng trống cuối bài thuộc vùng cuộn, không vào nội dung, không đổi vị trí cuộn đã lưu. Hàng «Chương sau» của [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md) đứng ngay sau chữ cuối, khoảng trống nằm dưới hàng đó.
- Bỏ viền ở `.ProseMirror:focus-visible`, trừ trong `forced-colors`. `DocEditor` dùng chung với ô viết của trang hồ sơ Wiki: thử cả ô đó khi trống, con trỏ phải còn thấy được (HD-158).
- **Chỉ đổi ở Soạn thảo.** `DocEditor` còn dùng ở thân hồ sơ Wiki và Đối chiếu bản dịch: hai nơi đó giữ viền focus và đệm như nay, đặt kiểu qua một prop hoặc ở `DocPane`. Riêng tiêu đề đậm 600 áp chung.
- Gợi ý từ mô phỏng: kéo `.ProseMirror` ra hết bề ngang giấy bằng đệm thì ca 1, 2, 3 đạt mà không cần tự bắt chuột.
- Một khung thì không vẽ viền nhấn quanh khung (ca 8): con trỏ nháy là đủ.
- **Thanh trạng thái** chạy hết bề ngang vùng trang, sát mép và sát khung viết: nay hở 32 px hai bên, 16 px phía trên, do lề của `.content` và khe của `.studio` ([đối chiếu 23:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2311-viet-tiep.md), HD-74). Cho phép sửa hai chỗ đó.
- **Mở nhanh không làm khung viết nhảy:** khối đo rỗng của `CommandPalette` ăn một khoảng `gap` của trang, nên mở ra thì vùng khung thấp đi 16 px. Cho phép sửa `CommandPalette.svelte` hoặc chỗ đặt nó ([#1261](https://github.com/nguyenvanhoang0/Lilikan/pull/1261), câu 3). Có một ca đo, gồm cả Ctrl+Enter khi vùng khung cao 528 đến 543 px: nay đo lúc bảng chưa rời trang nên hụt 16 px và báo «Không đủ chỗ để mở thêm khung» dù còn đủ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** giữ dòng đang gõ ở giữa màn (Tập trung, [P-E87](P-E87-che-do-tap-trung.md)).

## Phần 2 · Một khung vẫn là một tờ giấy đứng giữa; tiêu đề trong bài đúng độ đậm (từ P-F02 cũ)

### Mục tiêu

Mở một Chương ở cửa sổ 1.440 px: tờ giấy rộng khoảng 827 px đứng giữa nền bàn, viền 1 px, chữ 685 px. Cửa sổ hẹp hơn tờ giấy thì giấy chiếm hết chỗ, không còn lề. Tiêu đề 1, 2 trong bài đậm 600.

### Phạm vi sửa

`app/src/lib/features/studio-tabs/` (`layout.ts`, `DocFrame.svelte`, `PaperHead.svelte`), `app/src/lib/editor/DocEditor.svelte`, `app/src/lib/ui/token/tokens.css`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

### Hợp đồng

- Chỉ đổi khi vùng khung còn **một ô**, gồm cả cửa sổ hẹp có tab con (cờ `flat` nay); hai khung trở lên giữ như nay. Một khung mà đang chọn «Liền khung» vẫn có viền. Chỗ trống hai bên giấy vẫn bấm để viết được theo P-F01.
- Độ rộng giấy tính bằng CSS từ `--writing-measure` cộng đệm trong; không ghi cứng số.
- Khoảng trên tiêu đề giữ 32 px của app (dễ đọc hơn A0): ghi Chỗ lệch để sửa thiết kế. Dòng nhỏ 11 px, tên bài đậm 500, cách dưới 18 px theo A0, đổi ở **một lớp chung** trong `PaperHead` dùng cho cả hai loại thẻ, vì [P-F63](P-F63-soan-thao-sat-mep-bot-tang.md) đổi tên bài ở khung Chính sang thẻ khác: có ca đo tên bài ở khung Chính và khung phụ giống nhau. Không đổi biến chung vì bản dịch cũng dùng.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** hai trang giấy.

## Phần 3 · Trang giấy và khung chỉ có viền, bỏ đổ bóng (từ P-E98 cũ)

### Mục tiêu

Mở Soạn thảo ở sáu chủ đề: trang giấy và các khung tách nhau bằng viền 1 px, không còn quầng bóng. Bìa Truyện, bìa Quyển, ảnh, menu, hộp thoại, thông báo vẫn có bóng.

### Phạm vi sửa

`app/src/lib/ui/token/tokens.css`, `app/src/lib/features/studio-tabs/DocFrame.svelte`, `app/src/lib/ui/token/Tokens.catalog.svelte`, bộ thử liên quan, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

### Hợp đồng

- `--shadow-paper` và `--shadow-chrome` là `none` ở Trang giấy và Phẳng, mọi chủ đề. Kiểu Bàn nổi đã có trong mã, chưa có chỗ chọn: giữ nguyên bóng của nó, giữ hai biến.
- Giữ `--shadow-overlay`, `--shadow-thumb`, `--shadow-cover`, `--shadow-cover-hover`. Bóng khi rê ở thẻ Kệ giữ, vì A0 bản mới còn vẽ.
- Bỏ bóng xong mà viền không đủ tách ở chủ đề nào (tương phản viền với nền dưới 3:1) thì ghi số đo ở Bàn giao, không tự đổi màu, không dừng. Đã biết: 1,22 đến 1,87, không chủ đề nào tới 3:1.

### Miền hỗ trợ

- Trong miền: sáu chủ đề và Tương phản cao; 1.100 và 1.440 px.
- **Ngoài miền:** làm kiểu Bàn nổi.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 7 đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1606 đã duyệt Đạt).
- [ ] **Người kiểm:** ca 1, 9 trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Phần 2: Đo ở 1.440, 1.100, 760 px, sáu chủ đề: bề rộng giấy, viền, tâm; đổi giữa một và hai khung không mất con trỏ, chỗ cuộn.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1606 đã duyệt Đạt).
- [ ] Phần 2: **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Phần 3: Đo `box-shadow` của trang giấy, khung chính, khung phụ, thanh ở sáu chủ đề: `none`. Menu, hộp, thông báo, bìa không đổi.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1606 đã duyệt Đạt).
- [ ] Phần 3: **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1606 đã duyệt Đạt.

## Không làm

Đổi cỡ chữ, độ rộng cột chữ.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 18/18 mục phiếu, 1/1 TypeScript, mô phỏng #1357. Ngoài mục lục: `caret.ts` (mở lại), `extensions.ts` (dấu phân cảnh), `scrollbars.css` (bề rộng thanh cuộn).
- **Đã xong** Phần 1: `.ProseMirror` rộng hết khung bằng đệm, không tự bắt chuột; `endRoom` (1/3 khung) vừa là đệm cuối vừa là lề cuộn dưới, chỉ khi con trỏ ở khối cuối; bấm dưới dấu phân cảnh cuối bài thêm một đoạn. Thanh trạng thái sát mép và Mở nhanh không đẩy khung: P-F63 vào `main` trước đã làm, ở đây chỉ giữ ca đo. Phần 2: tờ giấy `data-sheet` 827 px đứng giữa, chữ 685 px. Phần 3: hai biến bóng là `none` ở Trang giấy và Phẳng.
- **Kiểm** Ca mới `studio-paper.spec.js` (24), `studio-palette` 1, `wiki-edit` 1, đều 10/10. Trên mã cũ đỏ đúng lỗi: ca 1, 2, 3, 5, 7, 8, 9, giấy một khung, bóng, thanh trạng thái, Mở nhanh; hồi quy xanh: ca 6, 7b, ô Wiki. Ca Ctrl+Enter ở vùng cao 503 px, ca hai khung và ca đổi một hay hai khung viết sau khi sửa, chưa chạy trên mã cũ. Toàn bộ thử giao diện đạt trước khi lấy P-F63; sau đó chạy lại nhóm Soạn thảo, đạt. Rust chạy trước khi lấy `main` lần cuối (PR không sửa Rust): đạt, trừ ba ca `p_c13_…` chỉ đỏ khi chạy bằng root.
- **Sửa vòng 1** Lề cuộn 1/3 khung không còn áp cho giao dịch do chuột (cờ `pointer` của ProseMirror): bấm, kéo, bấm đúp ở đoạn cuối gần mép dưới không cuộn, gõ thì vẫn cuộn. Ca đo giấy so với `70ch` đo tại máy, không ghi cứng px. Shift+bấm dưới dấu phân cảnh cuối bài thì bôi, không thêm đoạn. Thêm 8 ca; 7 đỏ trên commit `aa6f2ac1` (năm kiểu bôi, bấm rồi gõ, Shift+bấm dưới dấu), ca kho chỉ đọc là hồi quy. Bề rộng giấy và bóng khung phụ đo ở sáu chủ đề.
- **Tương phản viền** với nền bàn 1,22 đến 1,87 (số của mô phỏng, màu không đổi), không chủ đề nào tới 3:1.
- **Điểm nối** [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md): khoảng trống cuối bài nằm trong đệm của `.ProseMirror`, nên hàng «Chương sau» phải chuyển biến `--end-room` xuống dưới hàng đó. Kiểu tên bài ở lớp `.title` của `PaperHead`, dùng chung hai loại thẻ.
- **Còn mở** Ba ô Người kiểm; [nợ hình](../phat-trien/no-hinh/P-F01.md).
- **Tiêu hao** Một phiên; không có số đo hạn mức.
- **Câu hỏi cho TL** Khung một ô đang hiện hồ sơ Wiki cũng nằm trong tờ giấy 827 px. Có cần chừa ngoại lệ không?

### Chỗ lệch bản sao

- Đệm giấy: A0 trái 76, phải 64 px; mã chia đều 70 px, vì app không có đường lề đỏ và phiếu đòi đứng giữa.
- Khoảng trên tiêu đề trong bài: A0 10 px; mã giữ 32 px theo phiếu.
- Một khung: A0 vẽ viền nhấn quanh khung; mã không vẽ, theo phiếu.

**Đóng phiếu (TL, 1/1):** PR #1606 đã gộp vào `main` qua PR ghép #1680. Tờ giấy trong Soạn thảo, bấm chỗ trống là viết được. Hồ sơ Wiki mở một mình sẽ dùng hết bề ngang: hàng 8 của P-F91.
