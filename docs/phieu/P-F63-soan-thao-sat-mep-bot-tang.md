# P-F63 · Soạn thảo sát mép, bớt một tầng: thanh trên ghi chỗ đang viết, nút lệnh về hàng tab

- **Tạo lúc** 2026-12-30 11:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, dải khung cửa sổ.
- **Bản sửa của** Không có. Chủ dự án góp ý 30/12 11:18 trên app Windows, chốt hướng ba tầng 11:21. TL đã đo: vùng trang có lề 32 px ở trên và hai bên, và có thêm một hàng đầu trang mà A0 không vẽ khi có dải tab. TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 30/12 theo mô phỏng [#1483](https://github.com/nguyenvanhoang0/Lilikan/pull/1483). TL chốt 30/12 theo mô phỏng vòng 2 [#1492](https://github.com/nguyenvanhoang0/Lilikan/pull/1492).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1492 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F63`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/StudioPage.svelte` | dòng 1659–1726 | 1659–1726 | 256 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 2015–2060 | 2015–2060 | 209 |
| 3 | `app/src/app/App.svelte` | dòng 479–492 | 479–492 | 45 |
| 4 | `app/src/app/App.svelte` | dòng 2056–2099 | 2056–2099 | 117 |
| 5 | `app/src/app/TitleBar.svelte` | dòng 1–225 | 1–225 | 730 |
| 6 | `app/src/lib/features/studio-tabs/TabStrip.svelte` | dòng 222–368 | 222–368 | 313 |
| 7 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 20–48 | 20–48 | 455 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1386–1402 | 1386–1402 | 63 |
| 9 | `app/src/app/StudioPage.svelte` | dòng 990–1059 | 990–1059 | 243 |
| 10 | `app/src/app/DocTitle.svelte` | dòng 1–77 | 1–77 | 285 |
| 11 | `app/src/lib/features/studio-tabs/PaperHead.svelte` | dòng 1–38 | 1–38 | 146 |
| 12 | `app/src/app/StudioPage.svelte` | dòng 664–676 | 664–676 | 70 |

## Mục tiêu

Mở Chương 12 để viết: thanh trên cùng ghi «Mùa gió chướng · Quyển 2 · Chương 12 · Cầu Bến Gió», ngay dưới là hàng tab, rồi thanh định dạng, rồi trang giấy. Trang giấy, cột công cụ chạm mép vùng trang. Nay thanh trên chỉ ghi «Lilikan», dưới nó là khoảng hở 32 px, một hàng «← Truyện · tên Chương · ⋯», rồi mới tới tab; hai bên cũng hở 32 px như có một lớp đệm.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Lề 32 px ở trên, trái, phải của Soạn thảo; cột công cụ lơ lửng cách mép | hàng tab sát dải khung, vùng khung sát thanh điều hướng, cột công cụ sát mép phải; lề của chữ trong trang giấy không đổi |
| 2 | Hàng đầu trang riêng | bỏ. Nút «←» (tên «Về Truyện» hay «Về Quyển», về đúng nơi như nay) đứng đầu hàng tab, có vạch ngăn; ⋯ «Lệnh của tài liệu» đứng cuối hàng tab |
| 3 | Hai nút ⋯: của tài liệu và của tab | một nút, hai nhóm có tên: tài liệu, tab. Chuột phải trên tab vẫn chỉ ra nhóm tab |
| 4 | Dải khung ghi «Lilikan» khi đang viết; trang Truyện, trang Quyển ghi «Thư viện» | «Truyện · Quyển · Chương 12 · tên»; ngoài Quyển thì bỏ phần đó; bản thảo thì «Truyện · tên» hay «Bản thảo · tên»; trang Truyện, trang Quyển ghi tên của chúng, đọc chưa xong thì «Thư viện». Dài thì phần đầu co trước, hết rồi mới cắt cuối tên Chương bằng «…»; tên đủ nằm ở tên cửa sổ. Tên 200 ký tự ở 840 px: ba nút cửa sổ vẫn thấy và bấm được |
| 5 | Đổi tên Chương, Truyện; đổi tab, đổi khung đang sửa | dải khung và tên cửa sổ trên thanh tác vụ theo ngay; theo tài liệu của khung vừa viết |
| 6 | Bấm tên ở đầu trang, F2 hay lệnh «Đổi tên» của Bảng lệnh để đổi tên; đây là ô đổi tên **duy nhất** trong Soạn thảo | dời ô đó (`DocTitle`) vào tên trên trang giấy của khung Chính; chuột, F2, Bảng lệnh đều dùng được, có ca cho từng lối |
| 6b | Bản chính là Chương 12, đang viết Chương 3 ở khung phụ; ⋯ › Sao chép, Xuất nay làm trên Chương 12 | nhóm tài liệu làm trên đúng tài liệu mà dải khung đang ghi; tiêu đề nhóm nêu tên tài liệu đó |
| 7 | Dải báo chỉ đọc, «đang ở bản khác», lỗi đọc nằm giữa đầu trang và tab | nằm giữa hàng tab và khung viết, có lề 16 px; không có dải nào thì không để khe |
| 8 | Cửa sổ 1.100 px và 840 px, 12 tab, tên dài | «←», bố cục, ⋯ luôn thấy; tab thừa vào nút gom như nay |
| 9 | Chưa có bản chính; tab của Tìm kiếm, Timeline | dải khung ghi tên màn; «←» về nơi đã mở Soạn thảo |
| 10 | Đang viết giữa Chương dài khi app đổi sang bố cục này; Liền khung và Có khe | con trỏ, chỗ cuộn đã lưu còn đúng; Có khe thì khe chỉ ở giữa các khung, không ở mép ngoài |

## Phạm vi sửa

`app/src/app/` (`App.svelte`, `StudioPage.svelte`, `TitleBar.svelte`, `DocTitle.svelte`), `app/src/lib/features/studio-tabs/`, `app/src/lib/features/tool-rail/` (chỉ lề), `app/src/lib/features/resume/` (lề của dải báo, thanh trạng thái), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust. Thêm `app/src/app/DocPane.svelte` (ô đổi tên; `PaperHead.svelte` và `vi.json` của `studio-tabs/` đã nằm trong thư mục trên), `app/src/lib/features/library/StoryPage.svelte`, `VolumePage.svelte` (chỉ báo tên lên vỏ app).

## Hợp đồng

- Theo A0: khi có dải tab thì không có hàng `.wh`; `.tx-l` giữ nút về, `.tx-r` giữ bố cục và ⋯. Hàng tab cao 44 px.
- **Không đưa tab lên dải khung:** chủ dự án chọn ba tầng, để dải khung còn chỗ kéo cửa sổ và ghi đường dẫn.
- Tiêu đề cấp 1 của trang giữ cho trình đọc màn hình (ẩn khỏi mắt), vẫn là đích focus như nay.
- Đường dẫn lấy từ kết quả đọc vị trí tài liệu đã có (`LibDocPlaceGetRes`), **số Chương** từ danh sách Chương mà `StudioPage` đã đọc; không thêm lệnh. Danh sách chưa về thì tạm bỏ «Chương N». Chưa đọc xong thì giữ chữ cũ, không nháy qua «Lilikan».
- Dải khung vẫn là vùng kéo: chữ đường dẫn không bấm được.
- Thanh trạng thái sát mép là việc chung với [P-F01](P-F01-bam-giay-trong-la-viet-duoc.md) (HD-74): phiếu nào gộp trước thì làm, phiếu sau bỏ phần đó.
- [P-E87](P-E87-che-do-tap-trung.md), [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md), [P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) cũng sửa `StudioPage.svelte`: bên gộp sau lấy `main`. #1377, #1388 đã gộp.
- Ô đổi tên đưa vào `PaperHead` bằng một snippet từ `DocPane`, vì `features/` không import `app/`. `DocTitle` ở đó là đoạn chữ thường (truyền `tag="p"`, vì `EditableTitle` mặc định `h1`), bỏ `id="studio-title"`: ID này thuộc tiêu đề ẩn của trang.
- **⋯ gộp:** «Ghi ý» đứng cuối menu, sau vạch ngăn. Tab của Tìm kiếm, Timeline thì không có nhóm tài liệu; khung bản cũ chỉ có Sao chép và Xuất.
- `TitleBar.svelte`: phần đuôi đang không co, phải cho cắt bằng «…» (ca 4). A19 §2 ghi «cắt ở giữa»: ca 4 thắng, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 840, 1.100 và 1.440 px; tỉ lệ 100, 125, 150 %; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đưa tab lên dải khung; menu cửa sổ ở dải khung.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 4 đỏ trước khi sửa. Có một ca đo khoảng từ mép trên cửa sổ tới trang giấy trước và sau ở 1.440 px: giảm từ 70 px trở lên.
- [x] Bộ thử của Soạn thảo đạt, chỉ đổi chỗ tìm nút về, ⋯ và tên trang; kể ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1521 đã duyệt Đạt.
- [ ] **Người kiểm:** xem trên Windows ở 125 %, kéo cửa sổ bằng dải khung.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi trang giấy, thanh định dạng.

## Bàn giao

- **Đã đọc** 12/12; ngoài mục lục: `StudioTabs.svelte`, `layout.ts`, `EditableTitle.svelte`, `ToolRail.svelte` (nơi nối).
- **Kết quả:** thanh định dạng ở 1.440 px từ 158 px lên 80 px. Dải khung và tên cửa sổ theo khung vừa viết của tab đang mở; tab Cần xử lý, Tiến độ của trang Truyện ghi «Thư viện · tên Truyện» (TL 30/12). ⋯ và Bảng lệnh (Sao chép, Xuất) làm trên đúng tài liệu đó. Kiểu chữ của tên bài ở lớp chung `.title` của `PaperHead`; tờ giấy bên trong khung để P-F01.
- **Nối với `main`:** «← Về Chương N đang viết» (P-E81) đứng cạnh «←». Cột nằm đè (P-F14) bắt đầu dưới hàng tab, vì nó che mất ⋯ ở 900 px (ca «export card» đỏ trước khi sửa).
- **Bộ thử:** `studio-flush.spec.js`: 12 ca đỏ trên mã cũ; «mười hai tab», «chỗ cuộn trong Chương dài» và «tên bài hai khung giống nhau» là hồi quy; ca bản cũ chưa chạy trên mã cũ. F2 từ vùng viết: ca đỏ trước (HD-275). `navbar.spec.js:145` đỏ ở CI, nay xanh, không sửa ca.
- **Bộ thử cũ đã đổi:** chỗ tìm nút về, ⋯, ô tên. Ngoài chỗ tìm: tiêu đề nhóm của ⋯; Shift+Tab từ vùng viết qua tên và bút trước; số đo kiểu Có khe giảm 32 px (`layout.test.js`, `tabs.test.js`, `studio-tabs.spec.js`). `tool-column.spec.js`: vùng viết rộng thêm 64 px nên ở 1.100 px cột mặc định đứng cạnh (vùng viết còn trên 560 px); ba ca nằm đè chuyển sang 1.036 px, thêm ca 1.100 px.
- **Chỗ lệch bản sao:** A19 §2 ghi cắt ở giữa, mã cắt phần đầu trước rồi cuối tên (ca 4). Khung So sánh chỉ đứng cạnh bài khi đủ chỗ cho Ba cột, thiếu thì sang tab riêng.
- **Chưa kiểm:** Windows, tỉ lệ 125 và 150 %, sáu chủ đề, Telex và VNI thật; hình theo canvas ([nợ hình](../phat-trien/no-hinh/P-F63.md)).
- **Câu hỏi cho TL:**
  1. Ngưỡng So sánh theo Ba cột có đúng ý không?
  2. «Xuất» ở khung bản cũ xuất Chương hiện tại, vì lệnh xuất không nhận mốc. Giữ hay ẩn?
  3. Trang Truyện ghi «Mùa gió chướng», tab của nó ghi «Thư viện · Mùa gió chướng»: có muốn một kiểu không?
  4. Quyển chưa đặt tên hiện «Chưa đặt tên» trên dải khung. Cần số Quyển không?
- **Tiêu hao:** 2 phiên.

**Đóng phiếu (TL, 30/12):** PR #1521 đã gộp vào `main` qua PR ghép #1608. Bốn câu ở Bàn giao: ngưỡng So sánh theo P-F69 (`planComparison`); khung bản cũ giữ Xuất; đường dẫn và «Chưa đặt tên» giữ như đã làm. Các ca thử còn thiếu sang P-F88.
