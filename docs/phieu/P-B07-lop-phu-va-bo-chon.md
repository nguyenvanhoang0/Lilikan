# P-B07 · Lớp phủ và bộ chọn: dropdown, dialog, menu

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B02](P-B02-bo-ui-chung.md) · **Mở khóa** [P-B03](P-B03-vo-app-thu-vien.md)

## Mục tiêu

`app/src/lib/ui/overlay/`: lớp đặt vị trí nổi dùng chung, dropdown chọn một (có tìm khi danh sách dài), dialog, menu ngữ cảnh và menu nút; theo các mẫu chọn một của A12. Mỗi thành phần có tệp `*.catalog.svelte`.

## Đọc

- [A12 · Mẫu bộ chọn](../thiet-ke/van-ban/A12-Mau-bo-chon.md)
- [Hệ thiết kế](../thiet-ke/van-ban/He-thiet-ke.md) phần thành phần
- [A11 · Các dạng cửa sổ](../thiet-ke/van-ban/A11-Cac-dang-cua-so.md) phần hộp thoại
- Mục Hợp đồng của [P-B02](P-B02-bo-ui-chung.md)

## Phạm vi sửa

`app/src/lib/ui/overlay/`

## Hợp đồng

Không đổi. Chỉ dùng biến token của P-B02. Có thể chạy song song P-B06 (khác thư mục, catalog tự gom).

## Dữ liệu

—

## Miền hỗ trợ
- Trong miền: như P-B06; thêm cửa sổ hẹp tới bề rộng tối thiểu của vỏ.
- Ngoài miền: như P-B06.
- Đã chốt 05/12: như P-B06, khóa dịch trong khối `ui.overlay.*`.
- Đã chốt 05/12: cửa sổ hẹp để kiểm là **760 px** bề rộng (dưới ngưỡng 840 px của L3, cùng mức người duyệt P-B02 đã dùng).

## Tiến độ

- [x] Lớp đặt vị trí nổi (lật khi sát mép cửa sổ)
- [x] Dropdown chọn một
- [x] Dialog có bẫy focus
- [x] Menu ngữ cảnh, menu nút

## Nghiệm thu

- [x] Nhóm lựa chọn đơn trên 3 mục dùng dropdown; catalog có ví dụ đúng và sai
- [x] Dialog: focus vào trong khi mở, Tab không thoát ra ngoài, Esc đóng, đóng trả focus về nút mở
- [x] Dropdown, menu: mũi tên chọn, gõ chữ nhảy tới mục, Esc đóng không đổi giá trị
- [x] Lớp nổi không tràn khỏi cửa sổ hẹp (760 px)
- [ ] **Người kiểm:** ảnh chụp dropdown, dialog, menu ở cửa sổ thường và hẹp (760 px) (chờ người kiểm)
- [x] Mọi chữ hiện cho tác giả đi qua `t()` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5), khóa thêm vào `vi.json`
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt (CI đạt ở Linux và Windows; cục bộ thiếu GTK cho `src-tauri`)

## Không làm

Không làm bộ lọc nhiều chọn, bảng màu, thanh nấc (đợt sau nếu màn hình cần).

## Bàn giao

- **Commit:** `ff157a5` (mã, bộ thử, ảnh), commit nhận phiếu và commit bàn giao trên nhánh `lam/P-B07-lop-phu-bo-chon`.
- **Đã làm** trong `app/src/lib/ui/overlay/`: `placement.ts` (hàm thuần đặt vị trí, lật lên khi dưới không đủ chỗ, kẹp vào lề), `Floating.svelte` (lớp nổi qua thuộc tính `popover`, tính lại khi đổi cỡ, cuộn; bấm ngoài thì đóng), `Dropdown.svelte` (mẫu P6, ô lọc từ 8 lựa chọn, dòng mô tả), `Dialog.svelte` (`<dialog>` modal, bẫy Tab, Esc = Hủy, trả focus), `MenuButton.svelte`, `ContextMenu.svelte` (chuột phải, Shift+F10, phím Menu), `MenuList.svelte`, `keyboard.ts`, `choice.ts` (`usesDropdown`: từ 4 lựa chọn), `menu.ts`; catalog `Dropdown`, `Dialog`, `Menu` (gồm menu nút và menu ngữ cảnh).
- **Ngoài phạm vi sửa** (ghi lý do trong PR): `app/src/lib/i18n/vi.json` (khối `ui.overlay.*`, phiếu yêu cầu), `app/tests/overlay.spec.js` (bộ thử Playwright, cùng chỗ bộ thử của P-B02), `app/screenshots/P-B07/` (ảnh cửa sổ 1280 px và 760 px).
- **Kiểm đã chạy (cục bộ, Linux):**
  - `cargo fmt --check`: đạt. `cargo clippy --all-targets -- -D warnings` và `cargo test` toàn workspace: dừng ở `gdk-sys` của `src-tauri` vì máy thiếu GTK (không liên quan phiếu). Chạy riêng `-p lilikan-core`: clippy đạt, test 113 đạt, 1 bỏ qua.
  - `kiem_tra.py`: Đạt 1860 · Lỗi 0. `kiem_hop_dong.py`: Đạt 211 · Lỗi 0. `check_boundaries.py`: Đạt 111 · Lỗi 0. `check_generated_ts.py`: khớp.
  - `pnpm run check`: 0 lỗi, 0 cảnh báo. `pnpm run lint`: đạt. `pnpm run format:check`: đạt.
  - Playwright toàn bộ (`tests/*.spec.js`): 54 đạt, trong đó 8 ca mới của P-B07. Máy này phải trỏ `executablePath` tới Chromium cài sẵn bằng cấu hình tạm (không commit).
- **CI** ([PR #47](https://github.com/nguyenvanhoang0/Lilikan/pull/47), commit `7b43c01`): 5/5 check đạt: Lõi Rust (ubuntu, windows), Giao diện (ubuntu, windows), Hợp đồng dữ liệu và giao tiếp.
- **Câu hỏi cho chủ dự án:**
  1. Cỡ dialog 420/480/640 px (A11 §1) đang khai làm biến CSS cục bộ trong `Dialog.svelte` vì token P-B02 chưa có cỡ cửa sổ. Có chuyển thành token ở một phiếu TL không?
  2. Bề rộng tối thiểu menu lấy `3 × --space-8` = 216 px, gần mức 220 px của A11 §1 mà không đặt số mới. Chấp nhận hay cần token riêng?
  3. Nhảy theo chữ cái đầu và ô lọc dropdown so không phân biệt hoa thường nhưng **phân biệt dấu** ("o" không khớp "ô", "d" không khớp "đ"). Chưa có bản TypeScript của `bo_dau.py` v1. Ô lọc có phải dùng bộ bỏ dấu v1 không (cần phiếu port)?
  4. Tab khi dropdown đang mở: đóng mà không đổi giá trị (cách hẹp nhất; mẫu APG thì chọn mục đang trỏ). Giữ vậy?
  5. Bấm ra ngoài nền dialog không đóng dialog (A11 chỉ nói Esc, Hủy, ×). Giữ vậy?
  6. ESLint của `app/` chưa khai biến toàn cục trình duyệt cho tệp `.svelte` (`no-undef` với `window`, `document`); mã đi qua `ownerDocument`/`defaultView`. Có thêm `globals.browser` ở một phiếu TL không?
  7. Nền mờ sau dialog dùng `rgb(var(--shadow-rgb) / 0.32)`; độ mờ chưa có token.
  8. `Floating` (lớp đặt vị trí) không có catalog riêng, được minh họa qua dropdown và menu; `Menu.catalog.svelte` gom menu nút và menu ngữ cảnh. Có cần tách mỗi thành phần một tệp không?
- **Phần còn mở:** ca **Người kiểm** (ảnh chụp ở cửa sổ thường và 760 px) chờ người kiểm; ảnh tham khảo ở `app/screenshots/P-B07/`.
- **Phiếu kế:** P-B03 (còn chờ P-B06).
- **Hạn mức đã dùng:** không đo được trong phiên.
