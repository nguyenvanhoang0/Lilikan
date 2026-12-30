# P-E87 · Chế độ Tập trung: F11 cất mọi thanh, chỉ còn trang giấy

- **Tạo lúc** 2026-12-29 19:30 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 19:11: có ở bản đầu, một mức; trả lời câu 2 của [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), MD-08. ED-06 xếp P0. Vòng 2 [#1291](https://github.com/nguyenvanhoang0/Lilikan/pull/1291): TL chốt nốt.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1291 đã duyệt 30/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md), [P-E18](P-E18-sua-hinh-khung-cua-so.md) đã gộp #1201) ([P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) đã gộp #1324) ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) đã gộp #1294); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**19 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E87`; không mở cả tệp. Đọc đủ 19/19 mục trước khi sửa, ghi "Đã đọc 19/19" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md` | dòng 110–120 | 110–120 | 135 |
| 2 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 58–62 | 58–62 | 140 |
| 3 | `docs/thiet-ke/van-ban/Trang-thai.md` | dòng 14–22 | 14–22 | 100 |
| 4 | `docs/thiet-ke/van-ban/Ke-thua-Altair.md` | dòng 80–88 | 80–88 | 107 |
| 5 | `app/src/app/App.svelte` | dòng 1454–1500 | 1454–1500 | 64 |
| 6 | `app/src/app/StudioPage.svelte` | dòng 1621–1737 | 1621–1737 | 223 |
| 7 | `app/src/app/StudioStatus.svelte` | dòng 194–237 | 194–237 | 120 |
| 8 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 1–124 | 1–124 | 447 |
| 9 | `app/src/app/App.svelte` | dòng 1889–2029 | 1889–2029 | 414 |
| 10 | `app/src/app/DocPane.svelte` | dòng 714–744 | 714–744 | 71 |
| 11 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 183–287 | 183–287 | 207 |
| 12 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 205–273 | 205–273 | 152 |
| 13 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 462–511 | 462–511 | 235 |
| 14 | `app/src/app/StudioPage.svelte` | dòng 1278–1326 | 1278–1326 | 178 |
| 15 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 433–461 | 433–461 | 169 |
| 16 | `app/src/lib/editor/FindBar.svelte` | dòng 139–177 | 139–177 | 115 |
| 17 | `app/src/app/TitleBar.svelte` | dòng 72–78 | 72–78 | 12 |
| 18 | `app/src/app/TitleBar.svelte` | dòng 142–147 | 142–147 | 15 |
| 19 | `app/src/lib/editor/SelectionLayer.svelte` | dòng 150–170 | 150–170 | 67 |

## Mục tiêu

Đang viết Chương 12, tác giả nhấn F11: thanh điều hướng, dải khung, đầu trang, dải tab và cột công cụ biến mất; còn trang giấy, thanh định dạng và một dòng ở chân với số tiếng, trạng thái lưu, «Thoát tập trung · Esc». Con trỏ và dòng đang viết đứng yên. Nhấn Esc: mọi thứ về đúng như trước.

## Bất biến

1. **Vào, ra không đụng bản văn:** con trỏ, vùng chọn, chữ đang ghép, Hoàn tác, chữ chưa lưu còn nguyên; dòng có con trỏ đứng yên trên màn hình, lệch không quá một dòng. Ở đầu Chương không bù được bằng cuộn (đo: lệch 126 px): chừa khoảng trống tạm ở đầu trang giấy, bỏ khi tác giả cuộn qua hoặc thoát. **Khi thoát,** dòng nằm dưới các thanh vừa hiện thì cuộn vừa đủ để thấy (đo: con trỏ cách mép trên dưới 143 px là bị che). Con trỏ đang ở ngoài màn hình thì giữ dòng đầu tiên đang thấy.
2. **Trạng thái lưu và lỗi lưu luôn thấy** (Hệ thiết kế). Lỗi hiện ở đầu vùng viết, có «Thử lại».
3. **Luôn có lối ra** bằng chuột và bằng phím, thấy được trên màn hình.
4. Tab, bố cục, khung, cột công cụ chỉ bị cất, không bị gỡ: ra là về đúng như trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, vào bằng F11, bằng Bảng lệnh, bằng ⋯ tài liệu | như Mục tiêu; vào bằng ⋯ xong gõ được ngay |
| 2 | Đang hai khung, khung phụ đang sửa | chỉ còn **khung đang xem**: khung đang sửa nếu ở tab này, không có thì khung có focus; ra thì đủ hai khung, đúng tỷ lệ |
| 3 | Đang ghép Telex «tieens» rồi nhấn F11; nhấn Esc khi đang ghép | chữ không mất; Esc phục vụ bộ gõ trước |
| 4 | Esc khi đang mở menu, thanh Tìm, hộp | đóng thứ đó trước; Esc lần nữa mới ra |
| 5 | Lưu lỗi khi đang Tập trung, kể cả đứng ở cuối Chương dài | dải lỗi hiện, gõ tiếp được; Thử lại xong focus về vùng viết |
| 6 | Đưa chuột lên mép trên 4 px, hoặc nhấn Alt | dải khung trượt xuống đè lên giấy, dùng được ba nút cửa sổ; rời 1,2 giây thì ẩn. Bài không nhảy |
| 7 | Mở Tìm kiếm, Mở nhanh sang Chương khác, đổi trang, Alt+F4 | mở Chương khác vẫn Tập trung; rời Soạn thảo thì ra; đóng cửa sổ qua cổng như nay, đang lưu trước khi đóng thì dải khung tự hiện vì câu báo chỉ có ở đó |
| 8 | Thông báo Hoàn tác, thẻ việc nền, hộp hỏi, thẻ xuất thu nhỏ | hiện như thường, không bị cất, không che nút Thoát (nút ở bên trái hàng chân) |
| 9 | Kho chỉ đọc, khung chỉ xem | vào được để đọc |
| 10 | F11 ngoài Soạn thảo | không làm gì, không bật toàn màn hình của WebView2 |
| 11 | Mở nhanh tới Chương đang mở sẵn ở khung phụ | khung đang xem đổi sang Chương đó, số tiếng ở chân theo khung đang xem |
| 12 | Đổi tab bằng phím sang một màn hoặc tab trống; mở màn từ Bảng lệnh | thoát Tập trung |

## Phạm vi sửa

`app/src/app/` (`App.svelte`, `TitleBar.svelte`, `StudioPage.svelte`, `StudioStatus.svelte`, `DocPane.svelte`), `app/src/lib/features/resume/StatusBar.svelte`, `app/src/lib/features/command-palette/`, `studio-tabs/`, `tool-rail/`, `app/src/lib/editor/`, `app/src/lib/features/scene-forms/SceneLayer.svelte`, `app/src/lib/editor/SelectionLayer.svelte` (chỉ để hỏi «đang mở không» và đóng), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Một cờ ở vỏ app; các phần cần cất tự ẩn bằng CSS, không gỡ khỏi trang, và không nhận focus khi đang ẩn (`inert`). Cất thanh điều hướng thì đổi cả cột lưới của vỏ: để nguyên lưới thì vùng viết còn 0 px.
- **Giữ dòng** tính theo tọa độ con trỏ sau khi bố cục ổn định, không cộng trừ chiều cao thanh. Kho chỉ đọc không có con trỏ thì giữ dòng đầu tiên đang thấy.
- **Dòng lỗi lưu** do [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) ghim ở đầu vùng viết; phiếu này dùng lại và thêm «Thử lại».
- **Phím của tab:** đổi tab và mở Chương vẫn chạy, giữ Tập trung; Ctrl+T, Ctrl+\ thoát Tập trung rồi mới chạy; Ctrl+W như nay. F6 bỏ qua vùng `inert`. Lệnh cần đầu trang hay dải tab (đổi tên tài liệu, đổi tên tab, tab mới, mọi lệnh bố cục, «Đặt làm chính», «Đổi chỗ») thoát Tập trung trước rồi mới chạy.
- **Alt** chỉ mở dải khung khi nhấn rồi thả một mình (Alt+Z của bộ gõ, Alt+Tab, Alt+F4 không tính); ẩn khi nhấn Alt lần nữa, hoặc sau 1,2 giây nếu chuột không ở trên dải.
- Tab đang mở là một màn (Timeline, Wiki): F11 không làm gì, lệnh ẩn.
- **Dòng ở chân** luôn có số tiếng, trạng thái lưu, lỗi sao lưu nếu có, nút Thoát; các mục khác và nút chọn mục ẩn; không đổi lựa chọn đã lưu.
- **Esc:** thanh nổi, rồi thanh Tìm, rồi mới thoát; xét trạng thái đang mở, không dựa vào thứ tự gắn bộ nghe.
- Bảng lệnh: «Tập trung» chỉ hiện khi chưa Tập trung, «Bình thường» chỉ hiện khi đang.
- **Một mức:** Bảng lệnh nối `writing_mode.focus_1` thành «Tập trung» và `writing_mode.normal`; «Đơn giản», «Tập trung 2» chưa nối nên không hiện. Phím lấy từ `focus_mode` ở bảng phím tắt.
- Trang giấy giữ bề rộng cột chữ như thường, canh giữa. Thanh định dạng giữ như thường.
- Cửa sổ giữ nguyên cỡ: không chuyển toàn màn hình của hệ điều hành.
- Không nhớ qua lần mở app: mở lại luôn ở Bình thường.
- Trình đọc màn hình: vào, ra có một câu báo; vùng mốc bị cất không đọc ra.
- Windows xin giảm chuyển động thì dải khung hiện, ẩn ngay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Thêm cửa sổ cao 600 px.
- **Ngoài miền:** Đơn giản, Tập trung 2; ẩn thanh định dạng; tự cất khi gõ; làm mờ đoạn khác.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; bất biến 1 đo vị trí dòng con trỏ trước và sau ở đầu, giữa, cuối một Chương dài.
- [x] Vào ra 50 lần liền: không lượt lưu thừa, không lệch cuộn dồn.
- [ ] **Người kiểm:** gõ Telex trên Windows với F11, Esc, mép trên; Snap Layout của Windows 11 còn chạy ở dải trượt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của Soạn thảo thường.

## Bàn giao

- **Đã đọc** 19/19 và 12/12; đọc thêm `reading-place.ts` (cũng giữ chỗ đọc khi khung đổi bề rộng, phải chạy sau nó).
- **Đã xong** F11, Bảng lệnh và ⋯ vào Tập trung; Esc, F11, nút ở chân và «Bình thường» ra. Phép giữ dòng ở `app/src/app/focus-mode.ts`.
- **Kiểm** `app/tests/focus-mode.spec.js`, 37 ca xanh; 26 ca đầu đều đỏ trên mã cũ vì chưa có chế độ này. Ba ca `p_c13` (chỉ mục chỉ đọc) đỏ khi chạy quyền root, chạy tài khoản thường thì xanh.
- **Đo** (Chromium, 1.440 × 800): dòng con trỏ lệch dưới 32 px khi vào, không quá 1 px khi ra; sau 50 vòng lệch không quá 1 px, không có lượt lưu.
- **Sửa sau duyệt vòng 1** (báo cáo ở `55e23571`):
  - Chặn R1: Esc tới lớp nổi đang mở (ô ghi ý) trước, lần nữa mới thoát. Ba ca «Esc belongs to the quick idea box» đỏ trên mã cũ.
  - Khung đã xem khi Tập trung giữ chỗ vừa cuộn tới. Ca «keeps its new place» đỏ trên mã cũ (về 0 thay vì 1.200).
  - Thêm ca hồi quy, xanh cả trên mã cũ: Hoàn tác, hộp hỏi đóng tab, mở Timeline, lớp nổi bị cất cùng cột công cụ.
  - Còn hẹp: bấm ra bài đúng lúc ô đang ghi rồi ghi lỗi thì ô ở lại, Esc từ bài chưa đóng ô; bấm vào bài, F11, nút Thoát vẫn được.
- **Sửa sau duyệt vòng 2** (báo cáo ở `2b181296`), Chặn R2: lớp mở sẵn rồi bị cất cùng cột công cụ vẫn giữ Esc. Nay chỉ lớp nhìn thấy được mới giữ phím, cả menu và hộp. Hai ca «a layer still open but out of sight» đỏ chắc chắn trên mã cũ, không tùy tốc độ máy. Chạy lại R2 12 lượt ở mỗi mức chậm 1, 6, 15 lần: lớp còn mở 31/36 lượt, không kẹt lượt nào.
- **CI Tauri Windows** ở `55e23571` đỏ `b17_close_ack_hides_a_visible_native_incident`, chạy lại đỏ `b33_native_close_latency`: nhóm quy tắc tạm, PR không đổi Rust.
- **Chỗ lệch bản sao:** ghi ở [nợ hình](../phat-trien/no-hinh/P-E87.md).
- **Đổi ở bộ thử cũ:** nhãn «Tập trung 1» thành «Tập trung»; menu ⋯ của Chương thêm một mục và một vạch.
- **Còn mở:** Người kiểm trên Windows (Telex, mép trên, Snap Layout, Alt đứng một mình). Chỉ thử trên Chromium với phím giả.
- **Tiêu hao** không đo được % hạn mức; 3 phiên, phiên đầu vượt mốc 150k token.

**Câu hỏi cho TL**

1. **Ngoài Tập trung, Esc không đóng thanh nổi khi focus đang ở bài.** ProseMirror tự chặn Esc nên `SelectionLayer` bỏ qua; `main` cũng vậy. Phiếu này chỉ xử lý khi Tập trung. Đề xuất: một phiếu sửa riêng.
2. **Đang lưu lỗi ở khung đang sửa mà Tập trung vào khung khác:** hàng chân giữ trạng thái lưu của khung đang sửa, số tiếng theo khung đang xem. Dòng lỗi ở đầu vùng viết của khung đang sửa thì không thấy. Đã chọn vậy vì hàng chân luôn có lỗi và «Thử lại».
