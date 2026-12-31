# P-E70 · Dọn các lỗi nhỏ sau duyệt ngày 29/12: Viết tiếp, cảnh, thẻ xuất, thuật ngữ, phím cuộn, Tìm và thay

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** các màn nêu ở Hợp đồng.
- **Bản sửa của** Không có. Gộp P-E89 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL gom 29/12 từ mục Nên sửa của duyệt [#1153](https://github.com/nguyenvanhoang0/Lilikan/pull/1153), [#1137](https://github.com/nguyenvanhoang0/Lilikan/pull/1137), [#1156](https://github.com/nguyenvanhoang0/Lilikan/pull/1156), câu hỏi của [#1158](https://github.com/nguyenvanhoang0/Lilikan/pull/1158), ca chập chờn ở [#1139](https://github.com/nguyenvanhoang0/Lilikan/pull/1139) và MD-04 của [đối chiếu 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md). Hàng 14, 15 từ duyệt [#1176](https://github.com/nguyenvanhoang0/Lilikan/pull/1176), [#1166](https://github.com/nguyenvanhoang0/Lilikan/pull/1166). Tách 29/12 19:50 theo mô phỏng [#1221](https://github.com/nguyenvanhoang0/Lilikan/pull/1221): hàng thuật ngữ, phím cuộn, Tìm và thay sang [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md); lỗi Enter ở đầu đoạn sang [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1240 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E26](P-E26-noi-viet-tiep.md), [P-B48](P-B48-noi-timeline-canh.md), [P-E17](P-E17-sua-hinh-vung-viet-va-thanh-phan-chung.md) đã gộp #1185) ([P-E12](P-E12-thuat-ngu-ban-dich.md) đã gộp #1156) ([P-E18](P-E18-sua-hinh-khung-cua-so.md) đã gộp #1176) ([P-E56](P-E56-don-loi-nho-tren-man.md) đã gộp #1166); **Mở khóa** —

## Mục lục đọc

**18 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E70`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 120–200 | 120–200 | 302 |
| 2 | `app/src/app/StudioStatus.svelte` | dòng 190–227 | 190–227 | 95 |
| 3 | `app/src/app/LiveResumeCard.svelte` | dòng 1–124 | 1–124 | 452 |
| 4 | `app/src/lib/features/scene-forms/NewTimelineDialog.svelte` | dòng 40–75 | 40–75 | 111 |
| 5 | `app/src/lib/features/scene-forms/ChapterScenes.svelte` | dòng 55–110 | 55–110 | 261 |
| 6 | `app/src/app/StudioPage.svelte` | dòng 395–440 | 395–440 | 184 |
| 7 | `app/src/app/StudioPage.svelte` | dòng 606–634 | 606–634 | 112 |
| 8 | `app/src/app/StudioPage.svelte` | dòng 1114–1153 | 1114–1153 | 156 |
| 9 | `app/src/app/StudioPage.svelte` | dòng 1411–1445 | 1411–1445 | 107 |
| 10 | `app/src/lib/features/transfer/export-session.ts` | dòng 84–97 | 84–97 | 70 |
| 11 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 460–500 | 460–500 | 184 |
| 12 | `app/src/lib/features/translation-terms/TermsPage.svelte` | dòng 253–274 | 253–274 | 121 |
| 13 | `app/src/lib/features/translation-terms/TermsPage.svelte` | dòng 363–396 | 363–396 | 107 |
| 14 | `app/src/lib/features/translation-terms/ProfileCombo.svelte` | dòng 46–120 | 46–120 | 291 |
| 15 | `app/src/app/App.svelte` | dòng 1170–1184 | 1170–1184 | 34 |
| 16 | `app/src/lib/editor/FindBar.svelte` | dòng 98–111 | 98–111 | 87 |
| 17 | `app/src/app/StudioPage.svelte` | dòng 1040–1113 | 1040–1113 | 259 |
| 18 | `app/src/lib/workspace/studio-context.ts` | dòng 1–40 | 1–40 | 327 |

## Mục tiêu

Mỗi hàng ở bảng dưới hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thanh trạng thái: «Thử lại» lưu xong thì focus rơi, chữ gõ tiếp bị mất | focus về vùng viết, chữ gõ tiếp vào đúng chỗ |
| 2 | Thẻ Viết tiếp ghi «Điểm trên máy này» khi `point_source` là `main_pane` | `point_source` là `main_pane`: máy chưa có điểm thì «Bản viết gần nhất · máy này chưa có điểm đã lưu»; điểm có mà Chương đã mất (`reason` khác rỗng) thì «Bản viết gần nhất · chỗ viết trước không còn mở được». Cầu mẫu trả `main_pane` qua lỗi giả đặt sẵn, không đổi mặc định |
| 3 | Bản thảo không tên ở thẻ Viết tiếp ghi «Bản thảo chưa đặt tên» | lấy dòng đầu, như danh sách bản thảo |
| 4 | Hai chỗ chưa có ca: thanh trạng thái theo khung Phụ đang sửa; lưu lỗi có dấu định dạng rồi gõ tiếp và thử lại | có ca, mỗi dấu gửi đúng một lần |
| 5 | Đang mở **bản thảo trong Truyện**, đọc danh sách Chương lỗi thì cột Cảnh báo «Truyện chưa có Chương» | báo lỗi kèm Thử lại, bằng một trường lỗi riêng ở `DocHome`; tài liệu là Chương thì cột Cảnh vẫn dùng được như nay |
| 6 | Cột Cảnh trên kho thật chưa có ca «Truyện chưa có Chương», «Bản thảo này chưa thuộc Chương nào…», «Dự kiến của Quyển» | có đủ ba ca (cầu mẫu lưu trữ Quyển thật để [P-E33](P-E33-luu-tru-tu-trang-truyen.md)) |
| 7 | Thẻ xuất Markdown lỗi ở Soạn thảo chỉ có «Đóng» | thêm «Đổi nơi lưu…», «Thử lại», theo cách của `export-session.ts`: chưa có trả lời thì gửi lại đúng `op_id`; việc đã hỏng thì là lượt mới, để không xuất lại bản chữ cũ; đổi nơi lưu luôn là lượt mới; hộp chọn thư mục lỗi thì «Thử lại» mở lại hộp chọn; gửi lại giữ cả lựa chọn ghi đè |
| 8 | Hộp tạo Timeline trên kho chưa có Truyện chọn sẵn «Thuộc Truyện», nút Tạo mờ | chọn sẵn «Độc lập» |

## Phạm vi sửa

`app/src/lib/features/{resume,scene-forms}/`, `app/src/app/` (`StudioStatus`, `LiveResumeCard`, `StudioPage` gồm cả đọc danh sách Chương), `app/src/lib/workspace/autosave.test.js`, `studio-context.ts`; `LiveResumeCard` chung với [P-E82](P-E82-sap-lai-trang-truyen.md), `StatusBar`, `StudioStatus` chung với [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md): bên gộp sau lấy `main`; `app/src/lib/bridge/` (chỉ cầu mẫu), `app/src/lib/i18n/vi.json`, bộ thử tương ứng ở `app/tests/`. Cộng Phạm vi sửa của các phần sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi hình.

## Phần 2 · Dọn lỗi nhỏ sau duyệt 29/12: thuật ngữ, phím cuộn, Tìm và thay (từ P-E89 cũ)

### Mục tiêu

Mỗi hàng ở bảng dưới hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

### Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thuật ngữ: bỏ gắn hồ sơ đã xóa vĩnh viễn rồi Hoàn tác thì dừng ở bước đầu | trả nội dung và trạng thái, không gắn lại, câu báo «Đã hoàn tác. Hồ sơ Wiki không còn nên mục này không gắn lại.»; mục đã bị gỡ hẳn cũng trả `notfound.object`: phải phân biệt |
| 2 | Thuật ngữ: đổi cặp mà đọc lỗi thì hiện cả lỗi lẫn «Chưa có thuật ngữ» | chỉ hiện lỗi |
| 3 | Ô chọn hồ sơ của thuật ngữ: tìm xong trước khi trang đầu về thì trùng hàng, màn hỏng | mỗi hồ sơ một hàng |
| 4 | Ca `keeps row height and readable labels` ở `picker.spec.js` có thể đo chủ đề mặc định | đặt chủ đề sau khi app đã áp chủ đề đã lưu; ca kiểm đúng chủ đề đang đo |
| 5 | Vừa mở trang, focus ở `body` hoặc ở thanh điều hướng: Page Down, Space, End không cuộn trang; ca `E18-6 scroll keys` ở `page-scroll.spec.js` chập chờn khi máy tải nặng | Page Up, Page Down, Home, End, Space cuộn vùng chính khi focus ở `body` hoặc thanh điều hướng (Space trên nút thì bấm nút); bỏ qua khi phím đã được xử lý, có hộp thoại, hoặc ở Soạn thảo; ca `E18-6` đạt 50/50 lượt có tải |
| 6 | Tìm và thay: thay chỗ khớp cuối cùng rồi giữ Enter thì chèn đoạn trống vào bài (`FindBar.svelte`) | Enter bị giữ không tới vùng viết; focus chỉ về bài sau khi nhả phím |

### Phạm vi sửa

`app/src/lib/features/translation-terms/`, `app/src/app/App.svelte`, `app/src/lib/shell/scroll-pane.ts`, `app/src/lib/editor/FindBar.svelte`, `app/src/lib/i18n/vi.json`, bộ thử tương ứng ở `app/tests/`.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi hình.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Tám hàng đạt; hàng 1, 2, 3, 5, 7, 8 có ca đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1259 đã duyệt Đạt).
- [ ] Phần 2: Sáu hàng đạt; hàng 1, 2, 3, 5, 6 có ca đỏ trước khi sửa. Bấm Thay bằng chuột thì focus vẫn về bài ngay. Home, End ở dải tab không cuộn trang.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1259 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1259 đã duyệt Đạt.

## Không làm

Mã lõi.

## Bàn giao

**Trạng thái:** chờ duyệt vòng 2, PR #1259. Đủ 14 hàng. Đã đọc 18/18.

**Sửa vòng 1 · phím cuộn (phần 2, hàng 5)**

- Bất biến: vừa bấm vào chỗ trống thì phím cuộn đúng vùng trình duyệt vốn cuộn; chưa bấm, hay focus ở thanh điều hướng, thì vùng chính của trang; không có gì để cuộn thì không chặn phím.
- `scroll-pane.ts` nhớ chỗ bấm chuột gần nhất rồi tìm từ đó trở ra. Vùng trang không tràn thì vùng chính là vùng cuộn đầu tiên theo thứ tự đọc: `.settings-content`, `.results`.
- Vùng nhỏ trong trang cuộn được cũng bị như người duyệt đoán, sửa cùng chỗ; ca dùng một vùng dựng thử ở Thư viện, chưa thử riêng từng màn `AnswerBoard`, `FactsGrid`, Ý tưởng.
- 12 ca mới ở `page-scroll.spec.js`, cả 12 đỏ trên `82dbc016`. Tắt `scrollByKey` (như mã trước PR) thì các ca focus ở `body` xanh, các ca ở thanh điều hướng đỏ.

**Ca và mã cũ**

- Đỏ trên mã cũ, phần chính: hàng 1, 2 (hai câu mới), 3, 5, 7, 8. Phần 2: hàng 1, 2, 3, 5, 6.
- Hồi quy, xanh trên mã cũ: hàng 4, hàng 6, cột Cảnh của Chương khi danh sách lỗi, điểm mất phiên bản, mục thuật ngữ đã gỡ, bấm Thay bằng chuột, phím cuộn nhường nút, hộp thoại, dải tab.
- Phần 2 hàng 4: nay chờ trang danh mục dựng xong mới đặt chủ đề, và kiểm chủ đề cả sau khi đo.

**Điểm đáng xem**

- Phím cuộn đặt thẳng vị trí, không còn hiệu ứng trượt, vì trình duyệt bỏ phím bấm khi hiệu ứng của phím trước đang chạy. TL đã chấp nhận (29/12, trên PR).
- Giữ Enter ở hộp «Thay tất cả» cũng chèn đoạn vào bài, sửa cùng một chỗ.
- Hoàn tác bỏ gắn: lõi trả `notfound.object` cho cả hồ sơ mất và mục đã gỡ, nên gửi lại không kèm hồ sơ; chỉ mục đã gỡ mới lỗi lần nữa.
- Đọc dòng đầu của bản thảo lỗi thì thẻ Viết tiếp vẫn hiện, ghi «Bản thảo chưa đặt tên».

**Câu hỏi cho TL:** không còn.

**Chạm** #1235 ở `App.svelte`, `StudioPage.svelte`; #1248 ở `App.svelte`: bên gộp sau lấy main. Không thêm khóa vào `app/src/lib/i18n/vi.json`.

**Phần hình:** [nợ hình](../phat-trien/no-hinh/P-E70.md).

**Tiêu hao:** hai phiên; % hạn mức không đo được.

**Đóng phiếu (TL, 30/12):** PR #1259 đã gộp vào `main` qua PR ghép #1355. TL trả lời: không còn câu nào.
