# P-E18 · Khung cửa sổ: thanh cuộn nằm dưới dải khung, ba nút 46 × 36 px

- **Tạo lúc** 2026-12-28 13:37 (UTC+07:00)
- **Ảnh hưởng đến** mọi trang của app (chỗ cuộn), dải khung.
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 13:32; tách từ kết quả [P-T22](P-T22-duyet-no-hinh-lo-1.md) (#976). Sửa 28/12 (TL) theo mô phỏng #1007, chủ dự án đồng ý 28/12 21:11: vùng cuộn riêng chiếm hết bề rộng, danh sách chỗ dính, màn chưa vào vỏ, bàn phím, token 46 px. [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 11; câu 3 của [P-E16](P-E16-sua-hinh-cai-dat-du-lieu.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1007 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) (đang sửa lưới vỏ và Soạn thảo); ([P-B23](P-B23-khung-cua-so-rieng.md), [P-B38](P-B38-thanh-cuon-gon-va-che-do-thanh-cuon.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E18`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 70–70 | 70–70 | 64 |
| 2 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 9–63 | 9–63 | 872 |
| 3 | `app/src/app/App.svelte` | dòng 1322–1451 | 1322–1451 | 337 |
| 4 | `app/src/app/TitleBar.svelte` | dòng 233–334 | 233–334 | 224 |
| 5 | `app/src/lib/ui/token/scrollbars.css` | dòng 1–78 | 1–78 | 178 |
| 6 | `app/tests/window-frame.spec.js` | dòng 222–250 | 222–250 | 100 |

## Mục tiêu

Trang Truyện dài hơn cửa sổ. Thanh cuộn bắt đầu dưới dải khung; nút Đóng vẫn chạm góc trên phải, đưa chuột hết góc rồi bấm là trúng.

Sửa dòng 17 của sổ nợ hình, và đưa ba nút khung về 46 × 36 px theo canvas đổi 21/12 (quyết định #94).

## Bất biến

1. **Chỉ đổi hình.** Không đổi hành vi, dữ liệu, bàn phím, tên đọc cho trình đọc màn hình, trừ chỗ bảng dưới nói rõ. Ca thử cũ chỉ sửa khi nó đang so đúng con số hay chữ bị đổi; ghi từng ca ở PR.
2. **Màu và cỡ qua token** ở `tokens.css`, không ghi mã màu trong màn. Token mới có đủ sáu chủ đề và dùng được ở Tương phản cao.
3. **Giá trị lấy từ sổ nợ hình**, không cần mở canvas. Chỗ sổ ghi khác bảng «Đã chốt» dưới đây thì theo «Đã chốt».
4. **Chữ vẫn đọc được:** chữ thường 4,5:1, viền điều khiển và vòng focus 3:1, ở cả sáu chủ đề (ca tương phản sẵn có).

## Đã chốt

| Chỗ | Chốt |
|---|---|
| Dòng 17 | Vùng trang tự cuộn trong khung nhìn còn lại dưới dải, `body` không cuộn. Rãnh thanh cuộn không làm đổi bề rộng dải khung. Vùng cuộn là một lớp bọc rộng hết cột phải, thanh cuộn sát mép phải cửa sổ; **không** đặt cuộn lên `main.content` vì nó bị giới hạn bề rộng. Dùng `100dvh`. |
| Màn chưa vào vỏ | Chưa mở kho, sự cố, phục hồi (`.window`) theo cùng bố cục. |
| Màn tự cuộn | Tìm kiếm, Cài đặt, Soạn thảo đã tự chiếm chiều cao còn lại: lớp bọc không cuộn ở ba màn này, để không có hai thanh cuộn. |
| Chỗ đang cộng `--frame-height` | Cuộn dưới dải rồi thì bỏ phần cộng, nếu không sẽ hở 36 px: `WikiProfile`, `ProfileEditor` (cả `--bar-offset`), `IdeaDetail`, `VaultIdeas`, `DocEditor` (`.find-hit`). Lớp phủ như `CommandPalette` giữ nguyên. |
| Chỗ gọi cửa sổ cuộn | `WikiProfile` gọi `scrollTo` của cửa sổ khi mở; `VersionCompare` đọc `scrollY`. Đổi sang vùng cuộn mới. Tệp `*Sample` chỉ sửa khi bộ thử của nó đỏ. |
| Bàn phím | Lớp bọc có `tabindex="-1"` và nhận focus khi đổi trang nếu trang không tự đặt focus; không vẽ viền, không giành focus của vùng viết, ô nhập, hộp thoại. |
| Chỗ dính, chỗ nhớ vị trí | Trước khi sửa, liệt kê ở Bàn giao mọi chỗ dựa vào cửa sổ cuộn: `position: sticky` theo `--frame-height`, `window.scrollTo`, `scrollY`, `scrollIntoView`, `scroll-margin`. Mỗi chỗ có ca thử hoặc lý do không ảnh hưởng. |
| Ba nút | Mỗi nút 46 × 36 px, rê thì cả ô đổi nền, không bo (bỏ `inset` và bo góc của `button::before`). Bề rộng là token mới `--frame-button-width: 46px`. Tương phản cao: viền nằm trong ô, không bị cắt ở mép cửa sổ. Nút Đóng dùng `--frame-close` sẵn có. |
| Phóng to | Nút Đóng chạm góc trên phải. Vùng ghép cửa sổ của Windows 11 khi rê nút phóng to: app **chưa có** (`src-tauri` không xử lý `WM_NCHITTEST`), **không** làm thêm trong phiếu này. |
| Tiêu đề khung ở Cài đặt › Dữ liệu | Đoạn «Kho và sao lưu» không còn từ P-E16: đối chiếu bản sao, có thì thêm lại, không thì ghi Chỗ lệch. |

## Phạm vi sửa

`app/src/app/App.svelte`, `TitleBar.svelte`, chỗ dính ở các màn có trong danh sách, `app/src/lib/ui/token/scrollbars.css` nếu cần, `app/src/lib/ui/token/tokens.css` (một token), `app/tests/window-frame.spec.js` và bộ thử của màn bị chạm; các ca đang đọc hay đặt cuộn của cửa sổ ở `editor`, `library`, `transfer`, `toolset`, `translation`, `vault-gate`, `wiki-browse` đổi sang vùng cuộn mới. Không sửa sổ nợ hình (TL ghi kết quả khi đóng phiếu, tránh xung đột giữa năm phiếu).

## Hợp đồng

Không đổi lệnh, kiểu dữ liệu, danh mục, migration. Chữ mới thêm vào tệp chữ của màn đó, chỉ những câu nêu ở «Đã chốt».

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; cửa sổ 1.440, 840 và 360 px.
- Ngoài miền: máy khách không phải Windows; phóng chữ của trình duyệt quá 200%.

## Tiến độ

- [x] Ca đỏ cho các dòng Rõ
- [x] Sửa theo bảng
- [ ] Ảnh, bảng đo, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Trang ngắn, trang dài, đổi qua lại: ba nút đứng yên từng pixel; mép phải nút Đóng trùng mép cửa sổ.
- [x] Tìm kiếm, Cài đặt chỉ có một thanh cuộn; trang hẹp hơn cửa sổ thì thanh cuộn vẫn sát mép phải.
- [x] Trang Ý tưởng, hồ sơ Wiki, trang soạn hồ sơ: thanh dính cách mép trên cửa sổ đúng một dải khung, không hở.
- [x] Thanh định dạng, thanh tìm, thanh điều hướng vẫn dính đúng chỗ khi cuộn.
- [x] Quay lại trang trước, F5, mở đúng đoạn từ Tìm kiếm: vị trí cuộn như trước khi sửa.
- [x] PageUp, PageDown, Home, End, phím cách, con lăn cuộn được ngay khi vừa mở trang.
- [x] Hộp thoại mở: trang nền không cuộn. Ẩn thanh cuộn (`data-sb="hide"`) và Tương phản cao vẫn đúng.
- [x] Gõ ở cuối Chương dài: dòng đang viết không chui dưới dải khung hay thanh định dạng.
- [x] Bộ thử của P-B23, P-B38 và `editor.spec.js` đạt; số 44 px trong ca cũ đổi thành 46 px.
- [ ] Ảnh trước và sau ở 1.440 px của mỗi dòng trong bảng đặt ở thân PR, chủ đề Sáng; ba dòng Rõ nhất thêm chủ đề Tối. Không commit ảnh.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1176 đã duyệt Đạt).
- [x] Bảng ở Bàn giao: mỗi dòng của sổ, giá trị đo được sau khi sửa (`getComputedStyle` hoặc kích thước hộp).
- [ ] `pnpm` (check, lint, format:check, build), Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1176 đã duyệt Đạt.
- [ ] **Người kiểm:** xem trên app Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Vùng ghép của Windows; đổi màu, logo, chữ trên dải; dòng 31 (P-E16).

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 `ma-ts`, 6/6 mục phiếu, báo cáo mô phỏng #1007. Đọc thêm `router.ts`, bản sao B4 (tiêu đề khung) và CSS ba màn tự cuộn.
- **Đã xong** Trang cuộn trong `[data-scroll-pane]`, cả khi chưa vào vỏ; tiêu đề khung có lại «Kho và sao lưu». Trình duyệt chỉ nhớ vị trí cuộn của cửa sổ, nên `page-scroll.ts` nhớ theo mục lịch sử.

| Đo ở 1.440 px, trang dài | Trước | Sau |
|---|---|---|
| Mép phải nút Đóng | 1.432 | 1.440 |
| Thanh cuộn bắt đầu từ | 0 | 36 |
| Nút · ô nền khi rê · bo góc | 44 × 36 · 32 × 26 · 8 | 46 × 36 · 46 × 36 · 0 |

- **Chỗ dựa vào cửa sổ cuộn**
  - Bỏ phần cộng dải khung: `WikiProfile`, `ProfileEditor`, `IdeaDetail`, `VaultIdeas`, `DocEditor` (E18-4, `wiki-edit`, `editor`).
  - Cuộn vùng mới: `WikiProfile`, `WikiBrowse`, `LibraryPage`, `VersionCompare` (ca sẵn có).
  - Không ảnh hưởng: `ArcColumn`, `Pane`, `ResumeSample` dính ở mép 0; `AnswerBoard`, `ConflictTable`, `FindBar` có vùng cuộn riêng; `PropositionsTab` tự tìm vùng cuộn; `scrollIntoView` chạy với mọi vùng cuộn; tệp `*Sample` còn đọc `scrollY`, ca vẫn xanh.
- **Ngoài phạm vi** `ReviewQueue`: vùng cuộn giữ focus thay `body` nên chỗ hỏi «không gì giữ focus» phải nhận cả hai. Khoảng 25 bộ thử đo tràn ngang bằng cửa sổ đã đổi sang vùng cuộn, nếu không sẽ luôn xanh.
- **Chỗ lệch phiếu**
  1. Lớp bọc vẫn cuộn được ở Tìm kiếm, Cài đặt: Cài đặt đang nhờ trang cuộn («Phím tắt» ở 1.440 × 500 dài hơn 217 px; mọi nhóm dưới 840 px), tắt đi thì mất phần cuối. E18-3 đo mỗi lúc chỉ một thanh.
  2. `tabindex="-1"` chỉ có trong lúc vùng cuộn giữ focus. Để sẵn thì bấm chỗ trống cũng đưa focus về đó, trang tạo hồ sơ không tạo được.
- **Câu hỏi cho TL**
  1. Con lăn khi trỏ ở thanh điều hướng hay dải khung không còn cuộn trang. Có giữ vậy không?
  2. Vừa mở trang, Tab đầu tiên vào nội dung thay vì thanh điều hướng, vì vùng cuộn nhận focus. Có giữ vậy không?
- **Kiểm** Ca mới ở `page-scroll.spec.js`; E18-4, E18-5, E18-6 là hồi quy. Ảnh chưa đính được: API GitHub không nhận ảnh.
- **Tiêu hao** không đọc được hạn mức; 1 phiên.

**Đóng phiếu (TL, 29/12):** PR #1176 đã gộp vào `main` qua PR ghép #1201. TL trả lời: câu 1 giữ, con lăn trên thanh điều hướng không cuộn trang; câu 2 giữ, Tab đầu vào nội dung. Phím cuộn khi focus ở `body` và ca chập chờn làm ở [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md) hàng 14.
