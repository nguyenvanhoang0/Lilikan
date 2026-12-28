# P-B94 · Menu mờ hết vẫn đóng được bằng Esc, hộp thoại không kéo focus

- **Tạo lúc** 2026-12-24 14:00 (UTC+07:00)
- **Ảnh hưởng đến** mọi màn dùng `MenuButton`, `ContextMenu`, `Dialog` chung; Bảng lệnh ([P-B83](P-B83-bang-lenh-va-mo-nhanh.md)); sổ đăng ký màn ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md)).
- **Bản sửa của** Không có. Gom hai câu hỏi ở Bàn giao của [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md) và câu 1, 3 của P-B83. Chủ dự án đồng ý 24/12 13:50. TL đã chạy lại hai lỗi đầu trên `main` `24d3af7` và thử hướng sửa ở Hợp đồng.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — (#679 đã gộp 24/12, `Dialog` có thêm cỡ `wide`); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B94`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/overlay/MenuList.svelte` | dòng 24–90 | 24–90 | 241 |
| 2 | `app/src/lib/ui/overlay/keyboard.ts` | dòng 24–59 | 24–59 | 244 |
| 3 | `app/src/lib/ui/overlay/Dialog.svelte` | dòng 37–74 | 37–74 | 144 |
| 4 | `app/tests/overlay.spec.js` | dòng 166–232 | 166–232 | 263 |
| 5 | `app/tests/overlay.spec.js` | dòng 376–403 | 376–403 | 135 |
| 6 | `app/src/lib/shell/registry.ts` | dòng 16–28 | 16–28 | 74 |
| 7 | `app/src/lib/features/command-palette/commands.ts` | dòng 1–37 | 1–37 | 179 |
| 8 | `app/src/lib/features/command-palette/commands.ts` | dòng 104–141 | 104–141 | 134 |
| 9 | `app/src/lib/features/command-palette/CommandPaletteSample.svelte` | dòng 27–52 | 27–52 | 127 |
| 10 | `app/src/lib/features/command-palette/palette.test.js` | dòng 174–188 | 174–188 | 42 |

## Mục tiêu

Kho chỉ đọc, mở ⋯ của một Chương ở trang Tiến độ bằng Enter: thấy hai lệnh mờ, nghe được tên từng lệnh, Esc thì menu đóng và focus về nút ⋯. Đóng một hộp thoại rồi sang ngay ô khác: con trỏ ở lại ô đó. Tắt Wiki hoặc tắt Timeline thì Bảng lệnh không còn «Wiki × Timeline».

## Nguyên nhân

- **Menu:** `MenuList` chỉ đưa focus vào mục làm được. Mọi mục đều mờ thì không mục nào nhận focus, focus ở lại nút, mà Esc và Tab chỉ được xử lý ở từng mục. Chạy lại: `#/p/progress?state=read_only`, Enter ở ⋯ rồi Esc, menu vẫn mở.
- **Hộp thoại:** `<dialog>` gốc đã tự trả focus về nơi mở ngay trong `close()`. `Dialog` trả thêm một lần ở sự kiện `close`, tới sau đó, nên kéo focus khỏi nơi nó vừa sang.

## Phạm vi sửa

`app/src/lib/ui/overlay/MenuList.svelte`, `app/src/lib/ui/overlay/Dialog.svelte`; `app/src/lib/shell/registry.ts` (một trường); `app/src/lib/features/command-palette/`; `register.sample.ts` của `wiki-browse` và `wiki-usage` (một dòng mỗi tệp); `app/tests/overlay.spec.js`, `app/tests/command-palette.spec.js`. Không thêm khóa chữ.

## Hợp đồng

- **Menu mờ hết:** khi **mọi** mục đều mờ, coi như không bỏ qua mục nào: mở là focus mục đầu (↑ thì mục cuối), ↑ ↓ Home End và chữ cái đầu đi qua các mục mờ, Esc và Tab đóng như thường. Enter, Space, bấm chuột vẫn không làm gì. Còn ít nhất một mục làm được thì giữ y như nay: bỏ qua mục mờ.
- **Hộp thoại:** ở sự kiện `close`, chỉ trả focus về nơi mở khi chưa phần tử nào khác nhận focus, tức focus đang ở `body` hoặc còn trong hộp. Giữ hai điều đã có: hộp vừa mở lại thì bỏ qua `close` trễ (#737); nơi mở đã rời trang thì không trả.
- **Lệnh cần nhiều tính năng:** một lệnh ghi được nhiều mã `[feature]`; tắt một mã bất kỳ thì lệnh không hiện. «Wiki × Timeline» cần `wiki.prof` và `tl.lin`. Các lệnh khác giữ nguyên mã.
- **Màn cần tham số:** `FeatureView` có thêm trường tùy chọn `needsParams`, nghĩa là mở không kèm tham số thì màn không có gì để hiện. `wiki-profile`, `wiki-usage` đặt `true`. Bảng lệnh loại màn theo trường này, bỏ danh sách `NEEDS_PARAMS`.

## Miền hỗ trợ

Trong miền: chuột và bàn phím; menu nút và menu ngữ cảnh; hộp thoại mở từ nút, từ menu, từ hộp khác. Ngoài miền: menu không có mục nào (nơi gọi không vẽ nút), các mục đổi từ làm được sang mờ trong lúc menu đang mở.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Menu, hộp thoại
- [x] Lệnh nhiều tính năng, màn cần tham số
- [x] Bàn giao

## Nghiệm thu

- [x] Menu mọi mục đều mờ, mở bằng Enter: focus ở mục đầu; mở bằng ↑: mục cuối; ↓ và Home đi được; Enter không gọi `onselect` và menu vẫn mở; Esc đóng, focus về nút. Ca đỏ trên mã cũ ở bước Esc.
- [x] Cùng menu đó: Tab đóng menu.
- [x] Menu ngữ cảnh mọi mục đều mờ: Esc đóng được.
- [x] Hồi quy: menu có một mục mờ vẫn bỏ qua mục đó khi đi bằng phím («menu button navigates…», «menu ignores…» giữ nguyên và xanh).
- [x] Hộp vừa ẩn, focus đã sang nút khác trước khi sự kiện `close` tới: focus ở lại nút đó. Ca đỏ trên mã cũ (khuôn: ca «a late close event…»).
- [x] Hồi quy: đóng bằng Esc, ×, nút trong chân thì focus về nơi mở; hộp mở từ một hộp khác thì về đúng nút ở hộp ngoài.
- [x] Tắt `wiki.prof`: «Wiki × Timeline» không hiện, «Timeline» vẫn hiện. Tắt `tl.lin`: cả hai không hiện. Ca đầu đỏ trên mã cũ.
- [x] Bảng lệnh không có «Mở» của `wiki-profile`, `wiki-usage`; không còn danh sách mã màn viết cứng trong `CommandPaletteSample.svelte`.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #792, duyệt vòng 1 Đạt; CI xanh, gộp `d220eec` 25/12) Hình chỉ khác ở viền focus trên mục mờ, không cần ghi nợ hình.
  Đã đạt cục bộ phần giao diện, Python và `cargo fmt --check`; chưa chạy `clippy`/`cargo test` (không sửa Rust), chờ CI trên PR #792.

## Không làm

Lớp «Sắp xếp và ẩn», `Dropdown`, `Picker`; đổi chữ hay màu của mục mờ; nối lệnh thật vào Bảng lệnh.

## Bàn giao

- **Đã đọc:** 12/12 mục bước `bat-dau`, 10/10 mục P-B94. Đọc thêm (kiểm chỗ gọi và ca thử): `MenuList.svelte` dòng 1–25, 85–160; `Dialog.svelte` dòng 1–38, 75–115; `MenuButton.svelte` và `ContextMenu.svelte` dòng 1–45; `CommandPaletteSample.svelte` dòng 1–60; `palette.test.js` dòng 1–85, 140–194; `wiki-browse/register.sample.ts`, `wiki-usage/register.sample.ts`, `wiki-browse/vi.json`, `wiki-usage/vi.json`; `Menu.catalog.svelte`, `overlay.spec.js`, `command-palette.spec.js`, `progress.spec.js`; `editor.spec.js` dòng 1025–1045 (mẫu dựng Svelte runtime); `danh_muc_ma.toml` (xác nhận `wiki.prof`, `tl.lin`).
- **Đã xong:**
  - `MenuList.svelte`: thêm `allDisabled` và `skip = !allDisabled && disabled` cho focus đầu/cuối, `↑↓ Home End`, gõ chữ cái đầu; `activate` vẫn chặn mục mờ.
  - `Dialog.svelte`: `onClose` chỉ trả focus khi `activeElement` là `null`, `body` hoặc còn trong `dialog`; giữ chặn `close` trễ khi hộp mở lại và kiểm `opener?.isConnected`.
  - `registry.ts`: thêm `needsParams?: boolean`; đặt `true` ở `wiki-profile` và `wiki-usage` (`register.sample.ts`).
  - `command-palette/`: `PaletteCommand.feature` nhận `string | readonly string[] | null`; `tab.wiki_timeline` cần `["wiki.prof", "tl.lin"]`; `availableCommands` lọc theo `.every()`; `CommandPaletteSample.svelte` bỏ `NEEDS_PARAMS`, lọc `!needsParams`.
  - Khung tạm: không dùng bản sao canvas, không cần ghi nợ hình.
- **Kiểm:**
  - Ca đỏ trước sửa: `palette.test.js:190` (`wiki.prof` không ẩn `tab.wiki_timeline`); `overlay.spec.js` ca `late close` khi focus rời sang nút khác và ca hộp lồng (`false`); ca `all-disabled` menu nút và menu ngữ cảnh (mục đầu giữ `tabindex="-1"`, không nhận focus). Ca rơi về `body` xanh sẵn.
  - Sau sửa: `node --test src/lib/features/command-palette/palette.test.js` (10/10); `pnpm run check` (0 lỗi, 0 cảnh báo); `pnpm run lint` đạt; `pnpm run format:check` đạt; Playwright `overlay.spec.js` + `command-palette.spec.js` + `progress.spec.js` (81/81 đạt).
  - Repo: `cargo fmt --check`, `kiem_tra.py` (2392/0), `kiem_hop_dong.py` (513/0), `check_boundaries.py` (358/0), `check_generated_ts.py`, `check_phieu_doc.py` (272/0), `kiem_bo_tep.py`, `kiem_tim_mau.py` (52/52), `tools/test_*.py` (22/22) đều đạt.
- **Còn mở:** chờ người duyệt/TL duyệt PR #792 và CI xanh.
- **Tiêu hao:** không đọc được % hạn mức Antigravity, 1 phiên.

**Câu hỏi cho chủ dự án:** Không có.
- **TL ghi khi đóng:** điều kiện trả focus nay ở `ModalFocus.restore` (`modal.ts`), dùng chung cho Dialog và khung xem ảnh. Để phiếu dọn dẹp: chú thích `needsParams` ở `registry.ts`, một ca `close` đến trễ cho khung xem ảnh.
