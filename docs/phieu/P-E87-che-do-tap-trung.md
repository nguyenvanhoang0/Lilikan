# P-E87 · Chế độ Tập trung: F11 cất mọi thanh, chỉ còn trang giấy

- **Tạo lúc** 2026-12-29 19:30 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 19:11: có ở bản đầu, một mức; trả lời câu 2 của [đối chiếu mục đích 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1811-viet-hang-ngay.md), MD-08. ED-06 xếp P0. Vòng 2 [#1291](https://github.com/nguyenvanhoang0/Lilikan/pull/1291): TL chốt nốt.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1291 đã duyệt 30/12 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F03](P-F03-don-soan-thao-sau-doi-chieu.md), [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md), [P-E18](P-E18-sua-hinh-khung-cua-so.md) đã gộp #1201); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**20 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E87`; không mở cả tệp. Đọc đủ 20/20 mục trước khi sửa, ghi "Đã đọc 20/20" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md` | dòng 110–120 | 110–120 | 135 |
| 2 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 58–62 | 58–62 | 140 |
| 3 | `docs/thiet-ke/van-ban/Trang-thai.md` | dòng 14–22 | 14–22 | 100 |
| 4 | `docs/thiet-ke/van-ban/Ke-thua-Altair.md` | dòng 80–88 | 80–88 | 107 |
| 5 | `app/src/app/App.svelte` | dòng 1299–1345 | 1299–1345 | 113 |
| 6 | `app/src/app/StudioPage.svelte` | dòng 1312–1399 | 1312–1399 | 280 |
| 7 | `app/src/app/StudioStatus.svelte` | dòng 185–227 | 185–227 | 115 |
| 8 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 1–118 | 1–118 | 423 |
| 9 | `app/src/app/App.svelte` | dòng 1684–1824 | 1684–1824 | 324 |
| 10 | `app/src/app/DocPane.svelte` | dòng 607–630 | 607–630 | 82 |
| 11 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 171–275 | 171–275 | 206 |
| 12 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 203–271 | 203–271 | 152 |
| 13 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 438–487 | 438–487 | 240 |
| 14 | `app/src/app/StudioPage.svelte` | dòng 1009–1060 | 1009–1060 | 234 |
| 15 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 410–438 | 410–438 | 151 |
| 16 | `app/src/lib/editor/FindBar.svelte` | dòng 111–149 | 111–149 | 125 |
| 17 | `app/src/lib/features/scene-forms/SceneLayer.svelte` | dòng 98–98 | 98–98 | 4 |
| 18 | `app/src/lib/features/scene-forms/SceneLayer.svelte` | dòng 320–326 | 320–326 | 25 |
| 19 | `app/src/app/TitleBar.svelte` | dòng 72–78 | 72–78 | 12 |
| 20 | `app/src/app/TitleBar.svelte` | dòng 142–147 | 142–147 | 35 |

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

`app/src/app/` (`App.svelte`, `TitleBar.svelte`, `StudioPage.svelte`, `StudioStatus.svelte`, `DocPane.svelte`), `app/src/lib/features/resume/StatusBar.svelte`, `app/src/lib/features/command-palette/`, `studio-tabs/`, `tool-rail/`, `app/src/lib/editor/`, `app/src/lib/features/scene-forms/SceneLayer.svelte` (chỉ để hỏi «đang mở không» và đóng), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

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

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bất biến 1 đo vị trí dòng con trỏ trước và sau ở đầu, giữa, cuối một Chương dài.
- [ ] Vào ra 50 lần liền: không lượt lưu thừa, không lệch cuộn dồn.
- [ ] **Người kiểm:** gõ Telex trên Windows với F11, Esc, mép trên; Snap Layout của Windows 11 còn chạy ở dải trượt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của Soạn thảo thường.

## Bàn giao

Điền trước khi mở PR.
