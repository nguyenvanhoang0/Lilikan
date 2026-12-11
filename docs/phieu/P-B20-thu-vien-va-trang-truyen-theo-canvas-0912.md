# P-B20 · Thư viện và trang Truyện theo canvas 09/12

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B20`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A0 trên canvas gốc (Kệ, trang Truyện có Quyển và chưa có Quyển, khổ hẹp).

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/README.md` | 09/12 · Thư viện và trang Truyện (A0) | 20–31 | 279 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Câu hỏi cho chủ dự án › khối B10-Q3 · Kệ hẹp. | 185–185 | 47 |
| 3 | `app/src/lib/features/library/StoryPage.svelte` | toàn tệp | 1–298 | 763 |
| 4 | `app/src/lib/features/library/LibraryPage.svelte` | toàn tệp | 1–309 | 900 |
| 5 | `app/src/lib/features/library/library-adapter.ts` | toàn tệp | 1–90 | 402 |

## Mục tiêu

Đưa Kệ và trang Truyện về đúng canvas A0 bản `1796777652-0773` (09/12). Canvas đổi sau khi P-B03, P-B10 đã gộp, nên phần này chưa có trong app:

1. **Bìa 2:3 và lưới thẻ Kệ.** App đã có bìa 2:3 (chỗ giữ chỗ). Còn đổi lưới thẻ: cột tối thiểu 156 px, khoảng cách 18 px (app hiện `calc(var(--space-8) * 3)` và `--space-4`). Dùng biến khoảng cách gần nhất trong bộ UI chung; thiếu biến thì ghi vào Bàn giao, không viết số cứng.
2. **Bộ chọn kiểu xem Quyển: Cột / Lưới.** Nhóm radio hai lựa chọn ở đầu mục Quyển, chỉ hiện khi Truyện có ít nhất một Quyển; mặc định Cột.
3. **Kiểu Cột.** Giữ danh sách hiện có; thêm bìa nhỏ rộng 46 px, tỉ lệ 2:3 bên trái dòng tiêu đề. Bấm bìa mở trang Quyển; bấm tiêu đề mở hoặc thu danh sách Chương như hiện nay.
4. **Kiểu Lưới.** Mỗi Quyển một thẻ (cột tối thiểu 150 px, khoảng cách 18 px). Bìa 2:3 ghi ba dòng: tên Truyện, "Quyển N", tên Quyển hoặc "Chưa đặt tên". Dưới bìa: tên, số Chương, nút "+ Chương cuối Quyển N" (tạo Chương mới trong Quyển đó, cùng đường `createChapter` với `volume_id`). Bấm bìa mở trang Quyển.
5. **Bìa chưa có ảnh** dùng bìa mặc định như hiện nay (B10-Q3: chưa giải được `cover_asset_id`; `Story` chưa có trường màu nên chưa dùng được màu chuyển theo Truyện như canvas).

Ví dụ: Truyện có 3 Quyển, chọn Lưới → 3 thẻ, thẻ thứ hai ghi "Quyển 2" và tên Quyển; bấm "+ Chương cuối Quyển 2" → Chương mới có `volume_id` của Quyển 2, mở trình viết. Truyện 0 Quyển → không có bộ chọn, mục Quyển hiện chữ trống như hiện nay.

## Đã chốt (09/12, TL)

- **Thanh tiến độ Quyển.** **Chốt: bỏ thanh ở v0, chỉ hiện số Chương.** Canvas có thanh và chữ tiến độ dưới mỗi thẻ Lưới. v0 không có mục tiêu chữ cho Quyển, và `Chapter` không có số chữ. Đề xuất TL: bỏ thanh ở v0, chỉ hiện số Chương; thêm khi có mục tiêu (cần lệnh hoặc trường mới).
- **Nơi nhớ kiểu xem.** **Chốt: v0 chỉ giữ trong phiên** (mở lại về Cột); thiết lập phạm vi máy qua N6 để phiếu sau khi cần. Canvas nhớ một giá trị chung trên máy. Đề xuất TL: một thiết lập phạm vi máy qua N6 (cần mã thiết lập mới trong `danh_muc_ma.toml`), không lưu theo từng Truyện. Nếu chưa muốn thêm mã, v0 chỉ giữ trong phiên (mở lại về Cột).
- **"Một mạch".** **Chốt: giữ mục "Ngoài Quyển", không thêm thẻ "Một mạch" ở v0.** Canvas hiện thẻ "Một mạch" (không bấm được) khi Truyện chưa chia Quyển; app hiện có mục riêng "Ngoài Quyển" cho Chương không thuộc Quyển. Đề xuất TL: giữ mục "Ngoài Quyển" như app, không thêm thẻ "Một mạch" ở v0.
- **Hàng tab cuộn ngang thay dropdown.** **Không thuộc phiếu này, không chặn `san_sang`;** chốt ở phiếu thêm tab. Canvas bỏ dropdown khi hẹp cho ba hàng tab Thư viện. Trái quy tắc `AGENTS.md` "nhóm lựa chọn đơn trên 3 mục dùng dropdown". App hiện chưa có hàng tab nào trong Thư viện nên phiếu này không làm; cần chủ dự án chốt ngoại lệ "tab điều hướng không đổi thành dropdown, cuộn ngang khi hẹp" trước phiếu thêm tab.

## Phạm vi sửa

`app/src/lib/features/library/`, `app/src/lib/i18n/vi.json`, `app/tests/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi (trừ khi chốt thêm mã thiết lập kiểu xem; khi đó ghi mã vào `danh_muc_ma.toml` trong cùng PR).

## Miền hỗ trợ

- Trong miền: Truyện có 0 đến 50 Quyển, tên Quyển rỗng hoặc dài; khổ cửa sổ từ hẹp nhất app cho phép tới toàn màn hình.
- Ngoài miền: ảnh bìa thật (B10-Q3); như P-B10.

## Tiến độ

- [x] Lưới thẻ Kệ theo canvas
- [x] Bộ chọn Cột / Lưới, bìa nhỏ ở Cột
- [x] Thẻ Quyển ở Lưới, nút thêm Chương cuối Quyển
- [x] Ảnh chụp đặt cạnh bảng A0 (Kệ rộng, Kệ hẹp, trang Truyện Cột, trang Truyện Lưới)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Ca: bộ chọn chỉ hiện khi có Quyển; đổi Lưới rồi Cột giữ trạng thái mở / thu của từng Quyển
- [x] Ca: "+ Chương cuối Quyển N" tạo Chương có `volume_id` đúng và mở trình viết
- [x] Ca: bàn phím: Tab tới bộ chọn, mũi tên đổi lựa chọn; bìa nhỏ và bìa thẻ có tên đọc được (`aria-label` theo `t()`)
- [x] Ảnh chụp khớp canvas ở bốn khổ trên
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (máy: đạt; CI xem trên PR)

## Không làm

Hàng tab trong Thư viện; ảnh bìa thật; thanh tiến độ (trừ khi chốt khác); thẻ "Một mạch".

## Bàn giao

- **Đã đọc** 12/12 mục bước + 5/5 mục phiếu + 1/1 `ma-ts`. Đọc thêm: bảng A0 trên canvas (bản `1796798517-d115`, A0 trùng sha `ee463c3a…` của bản sao); `sample-commands.ts` để dựng Truyện nhiều Quyển trong bộ thử; `tokens.css`.
- **Đã xong:** lưới Kệ 156 px / 18 px; bộ chọn radio Cột / Lưới (chỉ khi có Quyển, mặc định Cột, giữ trong lần chạy); Cột có bìa nhỏ 46 px mở trang Quyển, trạng thái mở / thu giữ qua đổi kiểu; Lưới có thẻ 150 px / 18 px, bìa ba dòng, tên đầy đủ "Quyển N · tên", số Chương, "+ Chương cuối Quyển N". (cả ở Cột, như canvas). Ca B20-1…B20-3 (`app/tests/story-volumes.spec.js`, 4 ca) đỏ trên mã cũ, xanh trên mã mới.
- **Kiểm:** cargo fmt/clippy/test, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `check_*.py`, pnpm check/lint/format:check, Playwright 139/139.
- **Ảnh:** `app/screenshots/P-B20/canh-*.png` (canvas trái, app phải), thêm `truyen-chua-co-quyen.png`. (ngoài Phạm vi sửa, theo lệ P-B03, P-B10).
- **Chỗ lệch canvas còn lại, có lý do:** (1) thẻ Kệ: tên dưới bìa, không dòng phụ, thanh, chữ cuối: B10-Q3, phiếu chỉ đổi lưới; (2) bìa dùng bìa mặc định, không màu chuyển: `Story` chưa có trường màu (mục 5); (3) không thanh, chữ tiến độ Quyển; dòng phụ chỉ số Chương: Đã chốt, `Chapter` không có số chữ; (4) bộ chọn nằm ở hàng tiêu đề "Quyển" vì app chưa có hàng tab (Không làm); (5) không có token cho 156, 150, 18, 46 px: dựng từ thang khoảng cách; bo góc bìa dùng `--radius-control` (8 px, canvas 5 và 10 px); chữ bìa nhỏ `--font-size-label` 12 px (canvas 10 px); (6) canvas không chụp được ở khổ hẹp (khung xem cố định 1200 px): khổ hẹp của app đối chiếu với lưới `auto-fill` của canvas.
- **Sửa sau duyệt vòng 1 (quyết định TL 09/12 và 11/12):** Đã đọc 6/6 mục bước `sua-gop-y` + 5/5 mục phiếu. Rebase lên `main` (`47c4e10`), không xung đột.
  - **C2 · bìa Quyển tên dài.** Bất biến: bìa Quyển (thẻ Lưới và bìa nhỏ Cột) cao đúng 1,5 lần chiều rộng với mọi độ dài tên Quyển và tên Truyện; chữ không tràn khỏi bìa; tên đầy đủ đọc được qua tên truy cập của bìa. Nguyên nhân: `aspect-ratio` để chiều cao tối thiểu theo nội dung khi `overflow` là `visible`. Sửa: `.volume-cover` thêm `overflow: hidden`, tên Truyện cắt 2 dòng, tên Quyển cắt 4 dòng (bìa nhỏ nhất 150 × 225 px chứa đủ). Bìa nhỏ Cột vốn đúng, không đổi. Ca `B20-4` (`app/tests/story-volumes.spec.js`, 760 và 1280 px; tên rỗng, ngắn, rất dài, một từ 120 ký tự không ngắt, tên Truyện dài).
  - **C3 · hàng thẻ Kệ chồng nhau.** Bất biến: thẻ nằm gọn trong ô lưới, hai hàng cách nhau đúng 18 px. Nguyên nhân: `.card` có `block-size: 100%` cộng đệm và viền mà không `border-box`. Sửa: `box-sizing: border-box`. Ca `B20 shelf rows keep an 18 px gap` (`app/tests/library.spec.js`, 760 và 1280 px, Kệ mẫu và Truyện tên rất dài).
  - **Đỏ trước khi sửa:** `npx playwright test -g "B20-4|B20 shelf"`: 6 đỏ (thẻ Kệ dư 25,5 px so với ô; bìa lệch 2:3 tới 88,25 px ở 760 px và 40,77 px ở 1280 px). Sau sửa: 6 xanh.
  - **C1:** không sửa theo quyết định TL 09/12 (không phải lỗi). **Nên sửa** (tên ảnh tiếng Anh, khối nút lặp, trạng thái tạm khóa, hàng nút Chương kiểu Cột): dồn vào phiếu dọn dẹp theo quyết định TL. Ảnh mới của vòng này đặt tên tiếng Anh.
  - **Kiểm vòng này:** cargo fmt/clippy/test, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `check_*.py`, pnpm check/lint/format:check, Playwright 149/149 (Chromium cài sẵn qua cấu hình tạm, không commit).
  - **Ảnh sau sửa (chỉ app, 760 px trừ khi ghi khác):** `app/screenshots/P-B20/story-grid-long-name-narrow.png` (Lưới, Quyển tên dài), `shelf-narrow.png`, `shelf-wide.png` (1280 px). Ảnh `canh-ke-*.png` cũ còn chụp lỗi C3; duyệt hình không làm ở PR này (quyết định TL 11/12, ghi vào sổ nợ hình).
- **Còn mở:** không.
- **Tiêu hao:** 1 phiên; % hạn mức 5 giờ không đo được trong phiên; ngữ cảnh cao nhất khoảng 120k.
- **Câu hỏi cho chủ dự án:**
  - Q1. Nhãn "Quyển N" theo vị trí trong mạch, như canvas. Bộ mẫu có Quyển tên "Quyển 2" ở vị trí 1 nên hiện "Quyển 1 · Quyển 2". Giữ, hay sửa bộ mẫu ở phiếu D?
  - Q2. Thêm token cho cỡ cột thẻ (156, 150 px), khoảng cách 18 px, bìa nhỏ 46 px, chữ 10 px ở phiếu bộ UI chung?
  - Q3. Thẻ Kệ kiểu canvas (tên trên bìa, dòng phụ) cần lệnh hoặc trường mới (B10-Q3): mở phiếu riêng?
  - Q4. `tools/setup_env.sh` không tải được Chromium (máy chặn `cdn.playwright.dev`) mà vẫn kết thúc mã 0; phiên dùng Chromium cài sẵn qua cấu hình tạm, không commit.
