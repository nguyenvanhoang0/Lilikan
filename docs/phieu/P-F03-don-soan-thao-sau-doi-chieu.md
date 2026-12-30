# P-F03 · Dọn Soạn thảo và thêm định dạng ở thanh nổi, menu chuột phải

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Gộp P-F04 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md), HD-38, HD-41 (tên nút), HD-42, HD-43, HD-45, HD-46. TL sửa 30/12 theo mô phỏng vòng 2 [#1278](https://github.com/nguyenvanhoang0/Lilikan/pull/1278), chốt nốt.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1278 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F05](P-F05-menu-tai-lieu-du-lenh.md), [P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md)

## Mục lục đọc

**21 mục · khoảng 4.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F03`; không mở cả tệp. Đọc đủ 21/21 mục trước khi sửa, ghi "Đã đọc 21/21" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 180–240 | 180–240 | 232 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 1548–1588 | 1548–1588 | 86 |
| 3 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 57–66 | 57–66 | 164 |
| 4 | `app/src/lib/features/scene-forms/SceneLayer.svelte` | dòng 60–338 | 60–338 | 976 |
| 5 | `app/src/lib/editor/FormatBar.svelte` | dòng 1–165 | 1–165 | 804 |
| 6 | `app/src/lib/ui/overlay/ContextMenu.svelte` | dòng 1–80 | 1–80 | 378 |
| 7 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 50–56 | 50–56 | 117 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3975–3985 | 3975–3985 | 206 |
| 9 | `app/src/app/DocPane.svelte` | dòng 575–635 | 575–635 | 125 |
| 10 | `app/src/lib/ui/overlay/placement.ts` | dòng 30–55 | 30–55 | 174 |
| 11 | `app/src/lib/editor/SelectionBar.svelte` | dòng 1–103 | 1–103 | 391 |
| 12 | `app/src/lib/editor/create-editor.ts` | dòng 105–125 | 105–125 | 77 |
| 13 | `app/src/lib/editor/format.ts` | dòng 100–150 | 100–150 | 139 |
| 14 | `app/src/lib/shell/ViewStateNotice.svelte` | dòng 1–45 | 1–45 | 175 |
| 15 | `app/tests/live-scenes.spec.js` | dòng 454–486 | 454–486 | 119 |
| 16 | `app/tests/studio-frames.spec.js` | dòng 730–752 | 730–752 | 66 |
| 17 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 202–225 | 202–225 | 63 |
| 18 | `app/src/app/StudioPage.svelte` | dòng 1289–1408 | 1289–1408 | 270 |
| 19 | `app/src/app/App.svelte` | dòng 362–373 | 362–373 | 64 |
| 20 | `app/tests/live-scenes.spec.js` | dòng 191–214 | 191–214 | 86 |
| 21 | `app/tests/studio-palette.spec.js` | dòng 199–217 | 199–217 | 87 |

## Mục tiêu

Mỗi hàng dưới đây hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Kho chỉ đọc: chữ nhỏ ở góc, đọc như thể khung khác sửa được | dải `loi.vault.read_only` như các trang khác |
| 2 | Nút định dạng mờ, chú giải vẫn là «Đậm (Ctrl+B)» | thêm lý do: kho chỉ đọc, hoặc quyền sửa đang ở khung khác; nút vẫn nhận focus |
| 3 | F6, Shift+F6 chỉ qua tab, thanh định dạng, vùng viết | qua đủ thanh điều hướng, tab, thanh định dạng, từng khung, cột công cụ, thanh trạng thái; vùng không hiện thì bỏ qua |
| 4 | Bôi chữ rồi Ctrl+F: thanh nổi còn nằm trên bài, che chỗ khớp | ẩn khi thanh Tìm mở, hoặc focus ra **ngoài** khung chứa bài, thanh nổi và hộp mở từ chính thanh nổi (hộp «Tạo cảnh» đóng thì focus về đúng nút). Khung chỉ đọc xét theo vùng chọn còn hay hết, không xét focus |
| 5 | Viền «Kiểu đoạn» và ô Tìm nhạt | `--color-control-line` |
| 6 | «← Thư viện» 16 px, to hơn tên Chương | không lớn hơn cỡ chữ thân |
| 7 | ⋯ tên «Thao tác Chương» cả khi mở bản thảo | «Lệnh của tài liệu» |
| 8 | Trên ray công cụ, ↑ ↓ và Esc không làm gì | T4 §4: ↑ ↓ đi giữa các nút, Enter mở, Esc trả focus về vùng viết; không khung nào sửa được thì về khung đang xem; đang mở lớp «Sắp xếp và ẩn» thì đóng lớp trước. ↑ ↓ đi qua cả «Sắp xếp và ẩn» |
| 9 | Chọn chữ bằng bàn phím rồi mở Bảng lệnh ngay, chạy «Đậm»: đôi khi chữ không đậm (`studio-palette.spec.js:199` đỏ chập chờn trên `main`, #1224, #1247, #1248) | lần nào cũng đậm: chốt vùng chọn của trang vào trình soạn trước khi mở Bảng lệnh. Tìm ra nguyên nhân khác thì ghi ở Bàn giao; không nới hạn chờ của ca |

## Phạm vi sửa

`app/src/app/` (`DocPane`, `StudioPage`), `app/src/lib/editor/` (`FormatBar`, `FindBar`), `app/src/lib/features/studio-tabs/StudioTabs.svelte`, `app/src/lib/features/tool-rail/ToolRail.svelte` (phím), `app/src/lib/features/scene-forms/SceneLayer.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Cộng Phạm vi sửa của các phần sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thêm lệnh vào ⋯ ([P-F05](P-F05-menu-tai-lieu-du-lenh.md)).

## Phần 2 · Bôi chữ có Đậm, Nghiêng, Ngoặc; chuột phải trong bài có menu của app (từ P-F04 cũ)

### Mục tiêu

Bôi «gió chướng»: thanh nổi có Đậm, Nghiêng, Ngoặc, rồi «Tạo cảnh từ vùng chọn…». Bấm Nghiêng, vùng bôi còn nguyên. Chuột phải lên chữ: Cắt, Chép, Dán và đúng các lệnh ấy, không phải menu của trình duyệt.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và bằng phím menu, Shift+F10 | như Mục tiêu; ở khung chỉ đọc phím menu chạy khi focus ở khung |
| 2 | Ngoặc `( )`, `[ ]`, `“ ”`, `« »`, `— chữ —` | bọc vùng chọn, bỏ khoảng trắng hai đầu trước khi bọc; bọc xong vùng chọn vẫn là chữ cũ; Hoàn tác một bước |
| 3 | Bôi giữa bài; bôi sát mép trên | thanh nằm **trên** vùng chọn (nay ở dưới); sát mép thì lật xuống dưới, không che dòng con trỏ |
| 4 | Esc | đóng thanh hay menu, vùng chọn còn |
| 5 | Khung chỉ đọc | thanh chỉ có một nút **Chép**; menu cũng chỉ có Chép («Tìm», «Mở khóa» của T2 ghi Chỗ lệch) |
| 6 | Dán bị hệ thống từ chối | báo, nhắc Ctrl+V |
| 7 | Chuột phải ngoài vùng chọn | con trỏ tới chỗ bấm, như ô nhập thường |
| 8 | Đang ghép Telex | không mở thanh nổi giữa lúc ghép |
| 9 | Truyện tắt Timeline; bản thảo độc lập | thanh vẫn có định dạng, **ẩn** lệnh Cảnh |
| 10 | Vùng chọn qua nhiều đoạn, bấm Ngoặc | mở ở đoạn đầu, đóng ở đoạn cuối |
| 11 | Phím menu trong Chương dài | menu cạnh con trỏ, không ra ngoài tầm nhìn |

### Phạm vi sửa

`app/src/lib/editor/`, `app/src/lib/features/scene-forms/SceneLayer.svelte`, `app/src/app/DocPane.svelte`, `app/src/lib/ui/overlay/` (`ContextMenu`, `Floating`, `placement.ts`: một tùy chọn ưu tiên phía trên, mặc định như nay), `app/src/lib/features/scene-forms/SelectionBar.svelte` và màn mẫu dùng nó, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

### Hợp đồng

- Thanh nổi thành chỗ chung của trình soạn; lệnh Cảnh cắm vào đó, để Wiki và Ghi chú cắm sau. Tối đa 7 nút.
- Dùng lại lệnh và điều kiện của thanh định dạng, không viết bản thứ hai.
- Cắt, Chép, Dán đi đúng đường dán của P-B25 (lọc mã nhúng, giữ định dạng): Dán đọc clipboard rồi gọi `view.pasteHTML` hoặc `pasteText`; bị từ chối thì báo. `execCommand("paste")` không chạy.
- Vỏ thanh nổi dời từ `scene-forms/` về `lib/editor/`. Bấm vào chính thanh không được làm nó tự ẩn.
- **F6** đi theo đúng thứ tự ở hàng 3; điểm dừng là mục có `aria-current` ở thanh điều hướng, không có thì liên kết đầu («Thư viện»), nút công cụ đang mở hoặc nút đầu, nút nhìn thấy đầu tiên của thanh trạng thái. `StudioPage` đưa ba vùng này vào `StudioTabs`; `StudioPage` tìm thanh điều hướng trên trang, không sửa `App.svelte`. `Navbar`, `StatusBar` chỉ đọc; `ToolRail` chỉ thêm phím của hàng 8 và một thuộc tính gọi về vùng viết, như `onleave` của `StudioStatus`. Vùng `inert` thì bỏ qua.
- Nút định dạng mờ vì lý do khác hai trường hợp ở hàng 2 thì giữ chú giải như nay.
- Menu của app thay menu gốc nên không còn gợi ý chính tả của WebView2; gạch chân vẫn hiện. Chủ dự án đồng ý 29/12 23:05.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Liên kết, gạch chân ([P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín hàng đạt; hàng 1, 2, 3, 4, 8 có ca đỏ trước khi sửa. Hàng 9: ca ở `studio-palette.spec.js` lặp 100 lần không đỏ.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [x] Phần 2: Mọi ca của Bảng ca; bộ thử của P-B48, P-B71, P-B75 đạt. Chỉ đổi kỳ vọng ở ba ca: «with Timeline off the scenes stay and every command is dim» (thanh nổi ẩn lệnh Cảnh, nút trong cột giữ mờ), «a read-only vault shows scenes and has no bar» (thành «không có lệnh ghi»), «F6 goes from the tab strip…». Sáu chỗ gọi tên «Thao tác Chương» ở `chapter-export`, `draft-move`, `rename` đổi tên.
- [ ] Phần 2: **Người kiểm:** chuột phải và Dán trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1294 đã duyệt Đạt.

## Không làm

Đổi thứ tự nút trên thanh định dạng.

## Bàn giao

- **Đã đọc 21/21.** Đọc thêm: `ArrangeTools`, `StatusBar`, `FormatMenu`, `scene-book` (chỗ nối); `prosemirror-view` (nguyên nhân hàng 9).
- **Đã làm:** chín hàng và 11 hàng của Phần 2. Thanh nổi và menu chuột phải ở `lib/editor/SelectionLayer.svelte`, dùng lại lệnh và điều kiện của thanh định dạng; lệnh Cảnh cắm vào qua `SelectionCommand`, Wiki và Ghi chú cắm sau cùng cách.
- **Hàng 9 có hai nguyên nhân.** (a) Trình duyệt báo đổi vùng chọn trễ một nhịp, Bảng lệnh lấy mất focus trước đó. (b) Trong 200 ms sau khi nhận focus, ProseMirror trả con trỏ vừa về đầu bài lại chỗ cũ, nên nuốt phím Home; sửa (a) xong vẫn đỏ 6/100. Sửa cả hai: 100/100. Phần (b) đặt `view.input.lastFocus`, thuộc tính không công khai.
- **Ca:** `app/tests/studio-selection.spec.js`, tên «1.n», «2.n» theo hai Bảng ca; đều đỏ trên `main` cũ.
- **Lỗi có sẵn, cần phiếu riêng:** Enter ở **đầu** đoạn đưa ID cũ sang đoạn rỗng mới, đoạn chữ nhận ID mới; neo cảnh và chỗ Viết tiếp có thể theo nhầm đoạn rỗng. Ca `editor.spec.js:381` xanh chỉ vì phím Home bị nuốt theo (b); chờ 400 ms rồi bấm thì đỏ trên `main`, và lặp 80 lần đã đỏ 4. Phiếu này không sửa; vì vậy (b) chỉ áp trong Soạn thảo.
- **Chỗ lệch bản sao:** khung chỉ đọc không có «Tìm», «Mở khóa» của T2 (theo phiếu); thanh dùng nền lớp nổi chung, A0 nền tối; bỏ chữ «Đoạn đang chọn» của A25; menu bày năm loại ngoặc thành nhóm vì chưa có menu con.
- **Ngoài Phạm vi sửa:** `studio-tabs/focus-region.ts` (kiểu chung của `StudioPage`, `StudioTabs`).
- **Câu hỏi cho TL:**
  1. Dấu ngoặc lấy định dạng của chữ kề nó trong vùng bôi. Giữ không?
  2. Chưa biết Timeline bật hay tắt thì chưa hiện «Tạo cảnh». Giữ không?
- **Người kiểm xem kỹ:** Dán bằng menu trên WebView2 có hỏi quyền clipboard không; phím Menu có mở thêm menu gốc không.
- **Sửa vòng 1:** ca «1.9 Home…» chập chờn vì bấm phím trước lượt đối chiếu vùng chọn 20 ms của ProseMirror; máy bận thì lượt đó trễ và trả con trỏ về cuối bài. Chỉ sửa ca thử: chờ qua lượt đó rồi mới bấm, vẫn trong 200 ms của (b). Máy bận: ca đã sửa lặp 100 lần không đỏ; tắt `trustCaretKey` thì đỏ 10/10. Đã lấy `main` mới, gỡ xung đột ở `StudioPage.svelte` (phần khai báo của P-E84).
- **Tiêu hao:** hai phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1294 đã gộp vào `main` qua PR ghép #1377. (1), (2) giữ. Khi ghép đợt, nút ⋯ ở đầu bài đổi tên thành «Lệnh của tài liệu», bốn ca thử cũ theo tên mới.
