# P-B63 · Soạn thảo: thanh tab và bố cục khung

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; mọi màn `place: "tab"` ([P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-B72](P-B72-hanh-trinh-viet.md), [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md)).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 22/12 theo mô phỏng [#566](https://github.com/nguyenvanhoang0/Lilikan/pull/566), chủ dự án đồng ý 16:25; cách co tỷ lệ khi hẹp chốt 16:51.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** phiếu nối tab với Doc thật (dự kiến)

## Mục lục đọc

**13 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B63`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 4 · Vai trò khung | 45–58 | 276 |
| 3 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 5 · Đổi vai trò, đổi chỗ, đóng | 59–72 | 292 |
| 4 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 6 · Tab soạn thảo | 73–80 | 182 |
| 5 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 7 · Bố cục trong tab | 81–94 | 262 |
| 6 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 10 · Phím tắt | 135–147 | 100 |
| 7 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 66–112 | 66–112 | 381 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1893–1897 | 1893–1897 | 236 |
| 9 | `docs/thiet-ke/bang/L2-Studio-nhieu-tab.dc.html` | dòng 322–330 | 322–330 | 202 |
| 10 | `app/src/lib/ui/overlay/menu.ts` | toàn tệp | 1–19 | 134 |
| 11 | `app/src/lib/ui/overlay/MenuList.svelte` | dòng 80–112 | 80–112 | 83 |
| 12 | `app/src/lib/ui/basic/roving.ts` | toàn tệp | 1–21 | 140 |
| 13 | `app/src/lib/editor/DocEditor.svelte` | dòng 15–31 | 15–31 | 62 |

## Mục tiêu

Trên dữ liệu mẫu, tác giả đang viết Chương 12, bấm ＋ mở thêm tab Timeline, đổi tab viết sang Hai cột để đặt Chương 11 bên cạnh chỉ đọc, kéo khe cho khung chính rộng hơn, rồi Ctrl+W đóng tab Timeline. Lúc nào cũng thấy rõ khung nào đang giữ quyền sửa.

## Phạm vi sửa

`app/src/lib/features/studio-tabs/` (mới), `app/tests/studio-tabs.spec.js` (mới), `app/src/lib/ui/overlay/menu.ts` và `MenuList.svelte` (chỉ thêm mục có dấu chọn và tiêu đề nhóm, menu cũ không đổi), một dòng nợ hình. Không chạm `StudioPage.svelte`, `writing-session.ts`, `SearchPage.svelte`, `SettingsPage.svelte`: Soạn thảo thật giữ một Doc cho tới phiếu nối. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A0-Trang-tong.dc.html`: dải tab, menu ＋, menu Bố cục (dòng 1784–1788), khe và Liền khung (436, 547–553), lưới năm bố cục (3809–3810). `L2-Studio-nhieu-tab.dc.html` dòng 328–329: khe kéo (chỉ L2 có) và «Khung trống». `L3-Quy-tac-bo-cuc.dc.html` mục 4–7, 10. `A24-Lenh-cua-so-phien-ban.dc.html` mục 3 (tên tab, ⋯ khung Phụ). A0 nặng, tìm theo dòng, không mở cả tệp.

## Hợp đồng

- **Không chờ [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md):** làm mô hình và thành phần trước; thêm `register.sample.ts` (`studio`, `page`) khi P-B62 gộp, trước khi mời duyệt. Bộ thử Playwright và ảnh chụp cũng chờ tới lúc đó; mô hình và bộ thử Node thì không. Chữ khóa `studio_tabs.`.
- **Mô hình** ở `tabs.ts`, hàm thuần không phụ thuộc Svelte: mở, đóng, đổi tên tab; đổi bố cục; đổi vai trò, đổi chỗ khung; chuyển quyền sửa. Phiếu nối dây dùng lại nguyên mô hình.
- **Hai điều luôn đúng:** cả không gian có tối đa một khung Chính; tối đa một khung giữ quyền sửa.
- **Năm bố cục** theo L3 mục 7, tối đa ba khung một tab. Tab mới là Hai cột với ô «Khung trống»; đóng tab cuối thì còn một tab trống như vậy.
- **Đủ chỗ hay không đo trên vùng khung** (phần còn lại sau thanh điều hướng và cột công cụ), không theo cửa sổ. Bố cục hiện được khi ô lớn nhất (bằng nhau thì ô đầu) còn ≥ 560 px và mọi ô còn lại ≥ 320 px. Tỷ lệ đầu chỉ là điểm xuất phát: ô nào hụt mức tối thiểu ở tỷ lệ đó thì giữ đúng mức tối thiểu, phần thiếu lấy từ ô còn dư. Tỷ lệ đã chọn không bị ghi đè, đủ rộng lại thì trở về. Không đủ cho mọi mức tối thiểu thì lần lượt thử Hai cột rồi Một khung; khung thừa thành tab con của ô cuối, không bị đóng, bố cục đã chọn không bị ghi đè; rộng lại thì trở về. Vùng khung tối thiểu:

| Bố cục | Có khe | Liền khung |
|---|---|---|
| Hai cột; Một lớn, hai chồng; Hai trên, một dưới | 928 px | 881 px |
| Ba cột | 1.264 px | 1.202 px |

- **Khe** kéo được, nhận focus, mũi tên đổi 5 %, Home và nhấp đúp về tỷ lệ đầu. Kéo hay bấm phím đều dừng ở bề rộng tối thiểu trên.
- **Khoảng cách giữa các khung** (A1.2 #98): Có khe (mặc định) hoặc Liền khung, chọn ở menu Bố cục; giá trị là `frameGap: "gap" | "line"` của không gian trong `tabs.ts`, [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md) dùng cùng hai giá trị. Có khe: khe và lề 16 px (`--space-4`), bản sao là 18 px, ghi lệch vào nợ hình. Liền khung: đường kẻ 1 px, không lề, không bo, không bóng; khung giữ quyền sửa có chấm màu nhấn ở đầu khung thay viền.
- **＋ ở dải tab** liệt kê mọi màn `featureViews("tab")`; mở màn đã có tab thì chuyển tới tab đó. Nhóm «Trang ứng dụng» có Tìm kiếm và Cài đặt (A1.2 #99), mỗi loại một tab; nội dung hai tab này ở phiếu này là chỗ trống có tên trang. Phần bỏ tiêu đề lớn và nút Quay lại do [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md) làm.
- **Đổi tên tab** tại chỗ: nhấp đúp hoặc ⋯; Enter chốt, Esc hủy; xóa hết chữ hoặc chỉ còn dấu cách thì về tên tài liệu. Bộ gõ đang ghép chữ thì Enter, Esc và các phím dưới đây thuộc bộ gõ.
- **Phím:** Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+1…9, `Ctrl+\`, Ctrl+Shift+M, Ctrl+Shift+E, F6, Shift+F6. Nghĩa từng phím ở L3 mục 10. Đóng tab chứa khung Chính, kể cả khi khung đó đang là tab con, thì hỏi trước. Đóng khung Chính xong thì không khung nào giữ quyền sửa.
- **Đặt làm chính** khi khung Chính ở tab khác: hộp nêu tên bản và tab đang giữ, đồng ý mới chuyển (L3 mục 5). Nút ⇥ và «Tách cửa sổ» của bản sao hiện mờ.
- **Không dùng `Tabs.svelte`** cho dải tab: nó dựng lại nội dung khi đổi tab, mất lịch sử hoàn tác. Đổi tab rồi quay lại thì hoàn tác và vị trí cuộn còn nguyên.
- **Bản mẫu** ở `sample.ts` của thư mục: Doc «Cầu Bến Gió» (nhãn «Chương 12 · Cầu Bến Gió») và một Doc Chương 11, không sửa `workspace.json`.
- Khung viết dùng `DocEditor` với bản mẫu; khung không giữ quyền sửa thì chỉ đọc.

## Miền hỗ trợ

- Trong miền: 1 tới 12 tab; cửa sổ từ 840 tới 1.920 px; tên tab dài cắt giữa, đủ chữ ở chú giải.
- Ngoài miền: lưu Doc thật, một Doc mở ở hai khung (N6, phiếu nối dây); giữ tab giữa hai lần mở app; tách cửa sổ riêng; kéo khung sang tab khác; nhiều hơn 12 tab.

## Tiến độ

- [x] Mô hình `tabs.ts` và bộ thử Node
- [x] Dải tab, menu ＋ và ⋯
- [x] Năm bố cục, khe, Liền khung
- [x] Đăng ký theo P-B62, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu chạy bằng chuột và chạy lại chỉ bằng bàn phím.
- [x] Đặt khung Phụ làm chính: khung cũ thành Phụ, không lúc nào có hai khung Chính hay hai khung sửa được.
- [x] Ba cột, Có khe, theo bề rộng vùng khung: 1.344 px hiện 640 : 320 : 320; 1.264 px vẫn ba cột 560 : 320 : 320; 1.263 px còn hai khung và một tab con; 928 px còn hai khung 560 : 320; 927 px còn một khung và hai tab con; rộng lại 1.344 px thì về ba cột 640 : 320 : 320 đúng thứ tự.
- [x] Đo hình học (± 1 px): Hai cột 60 : 40 khi vùng khung từ 982 px (Có khe), hẹp hơn thì ô lớn giữ 560 px; khung chính ≥ 560 px, khung phụ ≥ 320 px; Liền khung cách nhau đúng 1 px, không lề; Có khe cách nhau và lề 16 px.
- [x] Đổi tên tab thành rỗng rồi Enter: hiện lại «Cầu Bến Gió».
- [x] Ctrl+W ở tab có khung Chính: có hộp hỏi, Hủy giữ nguyên tab và focus.
- [x] Gõ ở tab Viết, sang tab Timeline rồi quay lại, Ctrl+Z: vẫn hoàn tác được chữ vừa gõ.
- [x] Ảnh chụp năm bố cục, hai kiểu khoảng cách, chủ đề Sáng và Tối; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm` ở `docs/quy-trinh/phien-code.md` mục 4 và bộ thử Node, Playwright của `app/` đạt; CI xanh.
  - Để trống theo quy tắc tạm ở `duyet-pr.md` §1: job Lõi Rust Windows chỉ đỏ `b17`, `b33` sau một lần chạy lại ([nhật ký](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51242047574/job/158295053655)), PR không đổi tệp Rust. Chủ dự án cho gộp 23/12 14:41 (PR #570, duyệt vòng 2 Đạt, gộp `f437648`).
- [ ] **Người kiểm:** xem hình trên Windows; thử Ctrl+T, Ctrl+W, Ctrl+Tab trong app Windows. (chờ người kiểm)

## Không làm

Cột công cụ ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md)); thanh trạng thái ([P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md)); thanh định dạng ([P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md)); nội dung từng loại tab; nối Doc thật.

## Bàn giao

**Đã đọc** 12/12 mục bước, 13/13 mục phiếu, 1/1 mục `ma-ts`, 5/5 mục `tiep-tuc`; Quyết định TL ở [#570](https://github.com/nguyenvanhoang0/Lilikan/pull/570). Đọc thêm: A0 dòng 418–571, 1970–1990, 3816–4000 (đầu khung, hộp hỏi, menu ＋); báo cáo mô phỏng; `registry.ts`, `FeatureFrame.svelte` để đăng ký màn.

**Đã xong:** đủ Hợp đồng, xem ở `#/p/studio`. Phiếu nối dây dùng `tabs.ts`, `layout.ts` và `StudioTabs.svelte`. Bốn quyết định TL đã làm: hàng giữ 20 %; đóng khung Phụ đang sửa thì quyền về bản chính; đóng khung Chính không hỏi, đóng tab có bản chính mới hỏi; F6 qua dải tab và các khung đang thấy. `MenuItem` dùng chung `checked` của P-B74, thêm `radio`, `heading`.

**Kiểm:** Node 217/217; Playwright 481/489, gồm 35/35 ca của phiếu. Tám ca `scrollbar.spec.js` không mở được trình duyệt vì máy thiếu bản Chromium ghim, chờ CI. `check`, `lint`, `format:check`, `cargo fmt`, `clippy` và các bộ kiểm Python đạt. `cargo test`: xem CI, phiếu không đổi Rust; tại máy 3 ca `rebuild_faults` đỏ vì chạy quyền root. Ảnh: `app/screenshots/P-B63/`.

**Ca đỏ:** `playwright test studio-tabs` trên `41e49f79`: `reading_position_survives_*` 6/12 đỏ (C1), `typing_after_moving_main…` và `edit_and_swap…` đỏ; `rename_without_edit…` đỏ khi bỏ điều kiện mới. Nay xanh cả.

**Chỗ lệch bản sao** (A0, L2, A24, canvas `1797928071-7cbb`):

- Khe và lề 16 px, bản sao 18 px (phiếu chốt).
- Đóng khung Chính không có hộp hỏi như A0 (TL chốt theo L3 mục 5).
- Menu ＋ và Bố cục không có biểu tượng, dòng mô tả: `MenuItem` chưa có, ngoài phạm vi.
- Một khung vẫn có đầu khung, A0 không có: cần chỗ đặt ×, vai trò và chấm quyền sửa.
- ⋯ trên dải là lệnh của tab; menu tài liệu của A0 thuộc phiếu khác.
- Bản mẫu thêm «Ghi chép về Bến Gió» để đủ ba khung; tab Timeline là chỗ trống tới P-B70.

**Còn mở:** cửa sổ hẹp che khung chỉ đọc đang có tiêu điểm thì cần F6 để vào lại. xem hình và thử phím trên Windows. Dải tab giả của `FeatureFrame.svelte` nên bỏ ở phiếu sau, vì tệp ngoài phạm vi.

**Tiêu hao:** 3 lượt trong 1 phiên; không đo được % hạn mức và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án:** không còn.
