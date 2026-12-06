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

- **Commit:** `e01e374` (mã, bộ thử, ảnh; sau rebase lên `main` 06/12), commit nhận phiếu và commit bàn giao trên nhánh `lam/P-B07-lop-phu-bo-chon`.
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

### Sửa sau duyệt vòng 1 (06/12)

Rebase lên `main` (`23a562d`), giữ câu chữ của `main` ở `docs/phieu/README.md` rồi áp lại trạng thái P-B07. Bản sửa: commit `f25c714`. Không thêm tệp mới, feature hay phụ thuộc.

| Lỗi | Bất biến phải giữ (mỗi bất biến một bộ thử) | Sửa | Bộ thử hồi quy |
|---|---|---|---|
| B07-1 | Enter/Space chỉ kích hoạt mục đang có focus thật; mục bị tắt không bao giờ kích hoạt | `MenuList`: phím xử lý theo mục nhận sự kiện, `onfocus` đồng bộ chỉ số | `menu ignores Enter/Space on a disabled item focused by mouse` |
| B07-2 | Phím đang được bộ gõ xử lý (`isComposing`, keyCode 229) không chọn, không đóng lớp phủ hay dialog | `keyboard.ts` `isComposing`; dropdown và menu bỏ qua; dialog chặn yêu cầu đóng mặc định khi Esc trong tổ hợp | `Enter that commits an IME composition…`, `Escape that cancels an IME composition…` |
| B07-3 | Khung lớp nổi luôn nằm trong lề cửa sổ, với mọi vị trí neo | `placeFloating` giới hạn chiều cao theo cửa sổ và kẹp `top` | `placement stays inside the window when the anchor is outside it` (hàm thuần), `open dropdown stays inside the window after scrolling past its anchor` |
| B07-4 | Lớp nổi còn mở thì Esc luôn đóng và giữ giá trị; đóng do bấm ra ngoài thì focus về nút mở, trừ khi đích bấm nhận focus | `Floating`: bấm chỗ không nhận focus trong lớp nổi không lấy focus; sau khi đóng từ ngoài, focus rơi về body thì trả về `returnFocus` | `Escape still closes a dropdown after clicking its padding`, `clicking empty space outside returns focus to the opener` |

- **Đỏ trước khi sửa** (`pnpm exec playwright test tests/overlay.spec.js --workers 1` trên `7db6df3` cộng bộ thử mới): 8 ca mới đều đỏ. B07-1 "Received: Đã chọn: Xóa"; B07-2 dropdown đã đóng và dialog đã đóng; B07-3 `top` = −2 (hàm thuần) và −180 (sau cuộn); B07-4 Esc không đóng (còn 1 `:popover-open`), focus không về nút mở. Sau khi sửa: 16/16 đạt.
- Lượt sửa đầu của B07-4 chặn mọi lần bấm trong lớp nổi lấy focus, làm B07-1 đỏ lại (focus ở "Xóa" nên Enter chạy "Xóa"). Đã thu hẹp: chỉ chặn khi bấm vào chỗ không nhận focus.
- **Kiểm sau sửa:** `cargo fmt --check` đạt; `cargo clippy`/`cargo test` của `lilikan-core` đạt (119 đạt, 1 bỏ qua; `src-tauri` cần GTK, chờ CI). `kiem_tra.py` Đạt 1864 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 112 · Lỗi 0; `check_generated_ts.py` khớp; `git diff --check` sạch. `pnpm run check` 0 lỗi 0 cảnh báo, `lint`, `format:check` đạt. Playwright 2 worker: 62/62 đạt. 3 worker: 61/62, ca đỏ là `catalog.spec.js` "applies theme and layout style changes" của P-B02, lỗi chập chờn đã giao P-B08.
- **CI sau sửa** (commit `c9b5156`): 5/5 check đạt: Lõi Rust (ubuntu, windows), Giao diện (ubuntu, windows), Hợp đồng dữ liệu và giao tiếp.
- **Đã có quyết định của chủ dự án (06/12):** bỏ dấu trong bộ chọn làm ở P-B09, PR này giữ so khớp có dấu; Tab ở dropdown đóng, giữ giá trị, focus đi tiếp (như mã hiện tại).
- **Nên sửa của vòng 1** (cỡ A11 và token, tách catalog, ca ngưỡng 3/4 và ba chủ đề, ổn định khi chạy song song, nối dialog vào vỏ P-B01): người duyệt xếp vào phiếu TL dọn dẹp của đợt; chưa làm ở bản sửa này.
- **Câu hỏi cho chủ dự án:** B07-3 chọn cách kẹp lớp nổi vào cửa sổ khi neo đã cuộn ra ngoài (lớp nổi vẫn mở, tách khỏi neo), không tự đóng. Có cần đóng lớp nổi khi neo ra khỏi cửa sổ không?

### Sửa sau duyệt vòng 2 (06/12)

Rebase lên `main` (`e65deab`, đã có P-B06, P-A03, P-A04, P-A06, P-A10, P-C07). Chỉ xung đột ở `docs/phieu/README.md`: giữ câu chữ của `main` rồi áp lại trạng thái P-B07. Sau rebase, các commit trên ghi theo mã cũ: `e01e374` → `92cc058`, `f25c714` → `6a05f0e`, `c9b5156` → `c6aa391`. Bản sửa vòng 2: commit `d42b3b8`. Không thêm tệp mới, feature hay phụ thuộc.

| Lỗi | Bất biến phải giữ (mỗi bất biến một bộ thử) | Sửa | Bộ thử hồi quy |
|---|---|---|---|
| B07-5 | Mục đang trỏ bằng phím luôn nằm trong vùng nhìn thấy của lớp nổi | `Floating`: sự kiện cuộn phát từ chính lớp nổi không gọi `update()` (đo lại đặt `scrollTop` về 0); `scrollIntoView` của dropdown giữ được vị trí | `arrow keys keep the active option visible inside a scrolling dropdown` |
| B07-5 | Cuộn bên trong lớp nổi giữ vị trí; chỉ cuộn khung khác hoặc đổi cỡ mới tính lại vị trí | Như trên | `wheel scrolling inside a dropdown keeps its scroll position` |

- **Đỏ trước khi sửa** (`pnpm exec playwright test tests/overlay.spec.js -g "scrolling dropdown|wheel scrolling" --workers 1`, `Floating.svelte` của `6a05f0e`): mục đang trỏ ở y = 691 trong khi lớp nổi kết thúc ở y = 592; `scrollTop` = 0 sau con lăn. Sau khi sửa: 2/2 đạt. Ca B07-3 (cuộn khung cha) vẫn đạt.
- **Nên sửa vòng 2:** bỏ dòng trắng thừa cuối phiếu.
- **Ca thử ô lọc** (`dropdown with more than seven options filters as you type`) đỏ ổn định sau rebase, vì catalog P-B06 cũng có một listbox tên "Chương". Đã đổi ca thử sang tìm listbox theo `aria-controls` của nút; mã không đổi.
- **Kiểm sau sửa:** `cargo fmt --check` đạt; `cargo clippy`/`cargo test` của `lilikan-core` đạt (199 đạt; `src-tauri` cần GTK, chờ CI). `kiem_tra.py` Đạt 1865 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 126 · Lỗi 0; `check_generated_ts.py` khớp; `git diff --check origin/main` sạch. `pnpm run check` 0 lỗi 0 cảnh báo, `lint`, `format:check` đạt. Playwright 2 worker: 78/79. Ca đỏ là ca đổi chủ đề của P-B02 (`catalog.spec.js`: `.catalog` bị null khi trang dựng lại); chạy riêng 6 lần đạt 4. Đây là lỗi chập chờn thuộc P-B08, không sửa ở đây. Theo quyết định cho P-B06, CI đỏ chỉ vì ca này thì chạy lại job.
- **CI sau sửa** (commit `c918793`, [run 47631251925](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47631251925)): Lõi Rust (ubuntu, windows) và Hợp đồng đạt. Giao diện lần đầu đỏ trên cả hai hệ, chỉ ở ca đổi chủ đề của P-B02 (78/79). Chạy lại job lỗi một lần: windows đạt; ubuntu đỏ lại đúng ca đó (78/79). Mọi ca của P-B07 đạt. Ca này chờ P-B08.
- **Câu hỏi cho chủ dự án** (còn mở từ vòng 1, người duyệt vòng 2 cũng hỏi): khi nút neo cuộn ra khỏi cửa sổ, giữ lớp nổi mở (kẹp vào lề, như mã hiện tại) hay đóng nó?

### Sửa sau duyệt vòng 3 (06/12)

Rebase lên `main` (`16e5db0`, đã có P-B08 và TL #55). Chỉ xung đột ở `docs/phieu/README.md`: giữ câu chữ của `main` rồi áp lại trạng thái P-B07. Bản sửa: commit `dfe866e`. Không thêm tệp mới, feature hay phụ thuộc.

**Ba bất biến của lớp nổi** (chủ dự án chốt 06/12, Tổng hợp quyết định XII):

1. Khi lớp nổi đang mở, không bao giờ tháo giới hạn chiều cao của phần tử cuộn. Chiều cao nội dung đọc bằng `scrollHeight` (cộng viền); chỗ trống tính từ khung của nút neo và cửa sổ.
2. Sau mọi lần đặt lại vị trí, mục đang trỏ nằm trong vùng nhìn thấy: `Floating.update()` gọi `scrollIntoView({block: "nearest"})` trên mục có `data-overlay-active` (dropdown, menu). Lọc ở dropdown cũng cuộn mục đang trỏ vào vùng nhìn thấy.
3. `scrollTop` chỉ đổi do người dùng hoặc do bước 2. Cuộn bên trong lớp nổi là thao tác của người dùng, không gọi đặt lại vị trí.

| Bất biến | Bộ thử |
|---|---|
| 1, 2 · đổi cỡ | `keeps the active option visible after a window resize` (760×600 → 760×601 sau ArrowUp tới Chương 11, rồi Enter) |
| 1, 2 · cuộn khung cha | `keeps the active option visible after a parent scroll` (cuộn 24 px tại (743, 300) sau ArrowUp, rồi Enter) |
| 2 · mũi tên | `arrow keys keep the active option visible inside a scrolling dropdown` (giữ từ vòng 2) |
| 3 · con lăn | `wheel scrolling inside a dropdown keeps its scroll position` (giữ từ vòng 2) |

- **Đỏ trước khi sửa** (`pnpm exec playwright test tests/overlay.spec.js -g "after a " --workers 1` trên `b1af213` cộng bộ thử mới): đổi cỡ, mục kết thúc ở y = 691 trong khi khung kết thúc ở y = 593; cuộn khung cha, mục kết thúc ở y = 667 trong khi khung kết thúc ở y = 592. Sau khi sửa: 20/20 ca của `overlay.spec.js` đạt.
- **Nút neo cuộn hẳn ra ngoài:** chủ dự án chốt giữ như hiện tại, lớp nổi bám mép và vẫn mở. Câu hỏi đã đóng.
- **Nên sửa:** bỏ dòng trắng thừa cuối phiếu (thêm lại ở commit ghi CI vòng 2).
- **Kiểm sau sửa:** `cargo fmt --check` đạt; `cargo clippy`/`cargo test` của `lilikan-core` đạt (199; `src-tauri` cần GTK, chờ CI). `kiem_tra.py` Đạt 1865 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 126 · Lỗi 0; `check_generated_ts.py` khớp. `pnpm run check` 0 lỗi 0 cảnh báo, `lint`, `format:check` đạt. Playwright 2 worker: 81/81 đạt.
- **CI sau sửa** (commit `a7d1f67`): 5/5 check đạt ngay lần đầu, không chạy lại: Lõi Rust (ubuntu, windows), Giao diện (ubuntu, windows), Hợp đồng dữ liệu và giao tiếp.
