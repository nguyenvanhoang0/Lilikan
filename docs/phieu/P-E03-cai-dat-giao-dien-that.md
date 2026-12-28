# P-E03 · Cài đặt giao diện chạy thật: chủ đề, thanh cuộn, số mục mỗi trang

- **Tạo lúc** 2026-12-25 09:40 (UTC+07:00)
- **Ảnh hưởng đến** trang Cài đặt của app thật, màu của toàn app; phiếu nối nhóm Soạn thảo và phiếu đổi phím (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md). App thật hiện chỉ có nhóm Dữ liệu và luôn theo màu của Windows. Chủ dự án đồng ý 25/12 09:36. Sửa 25/12 (TL) theo mô phỏng #847, chủ dự án đồng ý 15:37: chốt cách xử lý hàng ghi nối nhau, kho chỉ đọc, chỗ dựng nhóm Dữ liệu.

- **Làn** B · **Bước** Đợt 3 (bước 4) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #847 đã duyệt 25/12 · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md) đã gộp #747; `cfg_local_get`, `cfg_local_set` đã có); **Mở khóa** nối nhóm Soạn thảo (sau [P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md)); đổi phím (dự kiến)

## Mục lục đọc

**16 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E03`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-general/SettingsGeneral.svelte` | dòng 22–226 | 22–226 | 555 |
| 2 | `app/src/lib/features/settings-general/settings.ts` | dòng 1–91 | 1–91 | 332 |
| 3 | `app/src/lib/features/settings-general/AppearanceGroup.svelte` | dòng 19–163 | 19–163 | 260 |
| 4 | `app/src/lib/features/settings-general/ShortcutsGroup.svelte` | dòng 22–139 | 22–139 | 339 |
| 5 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 10–96 | 10–96 | 260 |
| 6 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 36–76 | 36–76 | 131 |
| 7 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 471–519 | 471–519 | 90 |
| 8 | `app/src/app/App.svelte` | dòng 524–570 | 524–570 | 181 |
| 9 | `app/src/app/App.svelte` | dòng 906–939 | 906–939 | 103 |
| 10 | `app/src/app/router.ts` | dòng 16–57 | 16–57 | 313 |
| 11 | `app/src/app/main.ts` | dòng 27–69 | 27–69 | 216 |
| 12 | `app/src/lib/ui/token/appearance.ts` | dòng 1–38 | 1–38 | 147 |
| 13 | `app/src/lib/bridge/tauri-backup.ts` | dòng 84–108 | 84–108 | 136 |
| 14 | `src-tauri/src/configuration.rs` | dòng 53–108 | 53–108 | 155 |
| 15 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 255–270 | 255–270 | 316 |
| 16 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 20–62 | 20–62 | 263 |


## Mục tiêu

Trong app thật, tác giả mở Cài đặt, đổi Chủ đề sang Ngà: màu đổi ngay. Gõ «thanh cuon» trong ô tìm, tới đúng dòng Thanh cuộn, chọn «Hiện khi rê». Đặt 48 mục mỗi trang: Thư viện hiện 48. Tắt app mở lại: mọi lựa chọn còn nguyên, và cửa sổ lên đúng màu Ngà ngay từ đầu, không nháy màu khác. Nhóm Dữ liệu vẫn là màn Kho và sao lưu như cũ.

## Phạm vi sửa

`app/src/lib/features/settings-general/` (kèm `vi.json`), `app/src/lib/features/settings/SettingsPage.svelte` (một prop), `app/src/lib/features/library/LibraryPage.svelte` (báo khi đổi cỡ trang), `app/src/lib/bridge/commands.ts` và `sample-commands.ts` (hai lệnh thiết lập cho cả app), `app/src/app/` (`App.svelte`, `main.ts`, `router.ts`), `app/src/lib/i18n/vi.json`, `app/tests/`. Không đổi Rust, không đổi danh mục.

## Hợp đồng

- **Chỉ hiện thứ chạy được.** Trong app thật nhóm Giao diện có đúng ba dòng: Chủ đề (`ui.theme`), Thanh cuộn (`ui.scrollbar`), Số mục mỗi trang (`lib.page_size`). Năm dòng còn lại chưa có khóa trong danh mục hoặc chưa có tác dụng: không hiện, và ô tìm không ra chúng; khối không còn dòng nào thì ẩn cả khối. Nhóm Soạn thảo chưa có nội dung thì không hiện trong cột nhóm. Màn nhận danh sách dòng được hiện qua prop; bản mẫu `#/p/settings-general` giữ đủ.
- **Ghi ngay khi chọn:** áp lên màn trước, rồi `cfg_local_set`. Chọn nhanh nhiều lần thì các lượt ghi nối nhau, giá trị cuối thắng, `op_id` mới cho mỗi lựa chọn. Lượt hết hạn chờ gửi lại cùng `op_id` trước khi chạy lượt sau. Lượt cũ lỗi mà đã có lựa chọn mới hơn đang chờ thì bỏ qua lỗi đó và chạy lượt mới. Lượt **cuối** lỗi thì màn về giá trị **đã ghi gần nhất trong kho** và báo bằng `showToast`, cả khi đổi từ Thư viện.
- **Đọc** ba khóa một lần khi kho vừa mở. Giá trị lạ (bản sau ghi) thì dùng mặc định, **không** ghi đè. Đọc cả ở kho chỉ đọc.
- **Không nháy màu lúc khởi động.** Thiết lập nằm trong kho nên chưa đọc được trước khi mở kho. Giữ một bản chép chủ đề và thanh cuộn gần nhất ở `localStorage` (đọc, ghi trong `try/catch`; hỏng hay trống thì dùng mặc định), áp ở `main.ts` trước khi dựng app, cả ở cửa sổ sự cố. Giá trị trong kho luôn thắng khi đọc được, và bản chép đổi theo kho vừa mở, kể cả kho chỉ đọc; mở kho thất bại thì giữ bản chép cũ.
- **Kiểu trình bày** khi cửa sổ qua mốc 1.024 px giữ như nay, chủ đề không đổi theo.
- **Số mục mỗi trang** ở Cài đặt và bộ chọn ở Thư viện là **một** giá trị: đổi ở đâu cũng lưu và nơi kia theo. Đổi thì về trang 1.
- **Nhóm Dữ liệu** là `SettingsPage` hiện có, thêm prop bỏ cột nhóm của nó (khác `embedded`). Lượt sao lưu, phục hồi hay hộp đang mở **không mất** khi đổi nhóm hoặc rời Cài đặt: trang này được dựng một lần như nay ở `App.svelte`, **ngoài** snippet `data` của `SettingsGeneral` (snippet bị gỡ khi đổi nhóm), chỉ đổi `active`, và bỏ tiêu đề trùng.
- **Địa chỉ:** `#/settings` mở nhóm xem gần nhất trong lần mở app, lần đầu là Giao diện; `#/settings/data` mở thẳng Dữ liệu. Thanh điều hướng dùng địa chỉ đầu; dòng nhắc chọn nơi sao lưu và mọi chỗ khác đang trỏ tới Dữ liệu dùng địa chỉ sau. Nút quay lại như nay; trên dải khung ghi tên nhóm đang xem.
- **Phím tắt** trong app thật chỉ để xem: không có nút Gán, Về mặc định, bộ lọc «Cần chú ý». Chỉ liệt kê lệnh app đang nhận thật (người làm đối chiếu từng phím với mã, ghi danh sách ở Bàn giao); phiếu khác thêm phím thì thêm một dòng ở cùng danh sách.
- **Ctrl+,** mở Cài đặt từ mọi màn khi kho đã mở, đi qua cổng kết phiên như bấm thanh điều hướng; không chạy khi có hộp đang mở hoặc đang ghép chữ.
- **Trợ giúp:** giấy phép phần mềm lấy từ `app/public/THIRD-PARTY-NOTICES.txt`; tệp nay chỉ có phần của phông và những gì đã ghi, nên hiện nguyên văn tệp, không hiện danh sách mẫu. Đọc bằng `fetch` từ chính gói app khi mở hộp nên không cần mạng; đọc lỗi thì hiện một câu và nút thử lại, có ca mở hộp đọc đúng nội dung tệp.
- **Kho chỉ đọc:** ba dòng mờ, Trợ giúp và Phím tắt vẫn đọc.
- [P-B97](P-B97-xuat-markdown-that.md) đã gộp #833: khối Nhập và xuất của nó nằm trong nhóm Dữ liệu, giữ nguyên.

## Miền hỗ trợ

- Trong miền: sáu chủ đề; cửa sổ từ 840 px; hai kho có chủ đề khác nhau; MHT-05, MHT-06.
- **Ngoài miền:** đổi phím; vị trí thanh điều hướng, kiểu xem, mục thanh trạng thái, nơi mở Tìm kiếm, khoảng cách khung (chờ khóa trong danh mục); ngôn ngữ giao diện; hai cửa sổ app cùng lúc.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [x] Đọc, ghi, áp ba thiết lập; bản chép lúc khởi động
- [x] Khung Cài đặt chung, nhóm Dữ liệu, địa chỉ, Ctrl+,
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; tải lại trang thì khung hình đầu tiên đã có `data-chu-de="nga"`.
- [x] Kho A chủ đề Ngà, kho B Tối: mở B thì đổi sang Tối, về A lại Ngà.
- [x] `cfg_local_set` trả lỗi: màu và nút trở về giá trị cũ, có câu báo.
- [x] Đổi chủ đề ba lần liền khi lượt ghi đầu còn chờ: giá trị cuối trên màn và trong kho là một.
- [x] `localStorage` ném lỗi hoặc chứa chữ lạ: app mở bình thường.
- [x] Đang sao lưu, sang nhóm Giao diện, sang Thư viện rồi về: tiến độ còn, không chạy lại.
- [ ] Dòng nhắc chọn nơi sao lưu mở đúng nhóm Dữ liệu; `backup-settings`, `backup-b28`, `drafts`, `settings-general`, `export-markdown` (`*.spec.js`) đạt, chỉ đổi đường vào khi cần.
- [x] Đổi cỡ trang ở Thư viện rồi mở Cài đặt, và ngược lại: khớp nhau.
- [x] Ô tìm không ra dòng nào đang ẩn. Mỗi phím trong danh sách có một ca nhấn thật.
- [x] Ctrl+, khi Chương còn chữ chưa lưu: lưu rồi mở; lưu lỗi thì ở lại.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** trên Windows, đặt Tối, đóng, mở lại: không nháy trắng. (chờ người kiểm)

## Không làm

Thêm khóa thiết lập (TL); nhóm Soạn thảo; Thống kê sử dụng; danh sách giấy phép sinh tự động.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 16/16 mục phiếu, ma-ts 1/1, sửa góp ý 6/6 (dùng lại 5 mục trùng). Đọc thêm A22, B4, README thiết kế để đối chiếu khối. Tra SO_HUU, danh mục, hợp đồng, tham số, mẫu PR và nợ hình. Xem App, router, main, cầu mẫu, Dropdown, LibraryPage, SettingsPage, StudioPage, extensions và bộ thử để nối kho và kiểm phím. Tra keepOld vì lỗi focus, autosave và writing-session để dùng lại hạn IPC, library-adapter để lấy cỡ trang mặc định.
- **Đã xong** Ba dòng Giao diện theo kho. Thư viện dùng chung cỡ trang. Giữ phiên Dữ liệu, lọc tìm kiếm, đọc giấy phép từ gói. Phím đã nhấn thật gồm Ctrl+N, Ctrl+phẩy, Ctrl+F, Ctrl+H, Ctrl+B, Ctrl+I, Ctrl+Z, Ctrl+Y.
- **Kiểm** Rust fmt, clippy, test, SQLite, hợp đồng, ba check_*.py, pnpm check, lint, format:check, Node đạt. Playwright toàn bộ trước vòng sửa đạt 1.420/1.421 sau kiểm lại. Ca đỏ ban đầu dừng ở Ctrl+phẩy. `playwright test settings-recovery` trên e5f5ee43 đỏ 6 ca (B1 lấy giá trị kho A, B2 thiếu gửi lại hoặc kẹt), op.timeout xanh hồi quy. Ca kề hoàn tất muộn đỏ khi cầu mẫu ghi đè Tối bằng Ngà. Sau sửa đạt 9/9 ca của vòng này và 135/135 ca liên quan (gồm 9 ca trên).
- **Chỗ lệch bản sao** A22, B4 phiên bản 1798123671-83e7. Ẩn Soạn thảo, năm dòng chưa chạy và nút đổi phím theo hợp đồng. Dữ liệu dùng chung cột 272 px. [Ảnh](../../app/tests/screenshots/P-E03) và [nợ hình](../phat-trien/no-hinh/P-E03.md).
- **Còn mở** Chờ kiểm Windows và CI. export-markdown.spec.js:416 mất focus sau «Giữ tệp cũ» trên Chromium 156, tái hiện trên main 61bde896.
- **Tiêu hao** 1 phiên, có tiếp tục. Không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh đỉnh.
- **Câu hỏi cho chủ dự án** Tách lỗi focus thành phiếu riêng? Khi mất phản hồi, hiện gửi lại một lần cùng op_id rồi đọc lại kho. Có dùng ngân sách ba lần của vòng lưu bản thảo không?
