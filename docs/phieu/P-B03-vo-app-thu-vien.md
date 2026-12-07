# P-B03 · Navbar, Thư viện, trang Truyện và Quyển trên dữ liệu mẫu

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B06](P-B06-thanh-phan-co-ban.md), [P-B07](P-B07-lop-phu-va-bo-chon.md), [P-D01](P-D01-bo-du-lieu-mau-vo.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Vỏ app và màn hình N2 dựng bằng adapter mẫu (cùng kiểu với adapter thật sẽ nối ở P-B05).

## Đọc

- [16 · Thư viện](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md#thu-vien)
- Bảng A0, A1.x, F1, F9 ở `docs/thiet-ke/`

## Phạm vi sửa

`app/src/app/`, `app/src/lib/features/library/`, `app/src/lib/i18n/vi.json` (khối khóa `loi.*`)

## Hợp đồng

Dùng kiểu sinh từ P-A03 nếu đã có, chưa có thì kiểu tạm cùng tên trong `app/src/lib/samples/`.

## Dữ liệu

Bộ mẫu P-D01.

## Tiến độ

- [x] Vỏ app: navbar, định tuyến
- [x] Thư viện
- [x] Trang Truyện
- [x] Trang Quyển và các trạng thái rỗng, lỗi, cửa sổ hẹp
- [x] Câu lỗi `loi.<code>` cho đủ 22 mã của `loi.toml` (thêm 06/12, câu hỏi B06-Q9)

## Nghiệm thu

- [x] Thư viện: danh sách Truyện trên, các mục khác dưới; phân trang chọn cỡ
- [x] Bấm Truyện mở chi tiết: bìa, tên, thể loại, tổng Chương/chữ, Quyển mở sẵn
- [ ] **Người kiểm:** ảnh chụp trạng thái thường, rỗng, lỗi, cửa sổ hẹp đính vào PR
- [x] Mỗi mã trong `docs/phat-trien/hop-dong/loi.toml` có khóa `loi.<code>` trong `vi.json`: câu viết cho tác giả, theo nghĩa của `mo_ta` nhưng không lộ chi tiết kỹ thuật (tên bảng, PRAGMA, `application_id`). Một bộ thử đối chiếu danh sách mã sinh (`codes.ts`) với các khóa, để mã mới thiếu câu thì đỏ. Nơi gọi vẫn ghi đè được bằng câu theo ngữ cảnh (Tổng hợp quyết định XII, dòng 06/12)
- [x] Mọi chữ hiện cho tác giả đi qua `t()` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5), khóa thêm vào `vi.json`
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không nối lõi thật.

## Bàn giao

- **Người làm** claude (nguyenvanhoang0), nhánh `lam/P-B03-vo-app-thu-vien`. Commit mã `3ce0273`.
- **Lượt duyệt trên bản nháp** (`166243a`, 06/12) không tính là vòng 1 (quyết định của chủ dự án). Bốn mục B03-1..4 đã làm:

| Mục | Đã làm | Bộ thử chứng minh |
|---|---|---|
| B03-1 | `app/src/app/Navbar.svelte` (Thư viện · Tìm kiếm · Trở lại vùng viết · Cài đặt, `aria-current`; ba mục chưa có trang ở trạng thái Tắt), `router.ts` (hash `#/library`, `#/story/<id>`, `#/story/<id>/volume/<id>`), `App.svelte` | `tests/library.spec.js` › B03-1 |
| B03-2 | `features/library/LibraryPage.svelte`: Truyện trên, Bản thảo độc lập dưới; Dropdown "Mỗi trang", Trang trước/sau; trang và cỡ giữ ở vỏ để quay lại đúng chỗ | › B03-2 |
| B03-3 | `StoryPage.svelte` (bìa, tên, thể loại, tổng Quyển · Chương · chữ, Chương ngoài Quyển, Quyển mở sẵn bằng `details open`), `VolumePage.svelte`, `ChapterList.svelte`; đang tải, rỗng, lỗi, không thấy, cửa sổ 760 px; `null` hiện "Chưa có số chữ", 0 hiện "0 chữ" (D01-1) | › B03-3 (4 ca) |
| B03-4 | 22 khóa `loi.<code>` viết cho tác giả; `ErrorState` dùng đường mặc định, nơi gọi vẫn ghi đè bằng `message` | `app/src/app/error-messages.test.js` (3 ca, chạy bằng `node --test`) |

- **Duyệt vòng 1** (`2216b52`, 06/12): ba mục Chặn và một mục Nên sửa, sửa ở `72396e7`.

| Mục | Bất biến (mỗi bất biến một ca trong `tests/library.spec.js`) | Đã sửa |
|---|---|---|
| B03-R1 · quay lại Kệ mất focus và vị trí cuộn | (a) giữ trang và cỡ trang (ca B03-2); (b) focus về thẻ Truyện vừa mở; (c) vị trí cuộn như lúc rời (ca B03-R1, mở và trở về bằng phím) | `LibraryPage.svelte` ghi `ShelfReturn` (thẻ, vị trí cuộn) khi mở Truyện, giữ ở vỏ; khôi phục sau khi danh sách đúng trang dựng xong |
| B03-R2 · thiếu hai chuyển đổi bố cục theo bề rộng | (a) ≥ 1.024 px giữ kiểu đã chọn, < 1.024 px kiểu Phẳng, rộng ra thì áp lại; (b) ≥ 840 px thanh có nhãn, < 840 px Gọn chỉ biểu tượng, tên truy cập giữ (ca B03-R2 ở 1.024/1.023/840/839/760 px và ca nới rộng) | `main.ts` áp kiểu theo `matchMedia` chỉ cho vỏ (catalog tự chọn kiểu); `Navbar.svelte` có biểu tượng, `aria-label`, `title`, và quy tắc Gọn dưới 840 px |
| B03-R3 · trang Thư viện chưa ráp hộp thoại lỗi | (a) `hien = dialog` mở Dialog P-B07, đóng thì lỗi còn trên trang (ca B03-R3 ở Kệ, Truyện, Quyển); (b) mức khác giữ `ErrorState` (ca toast `db.busy`); (c) giá trị ngoài danh mục coi là `internal.bug` qua `isAppError` sinh sẵn (MHT-03) | `features/library/LoadError.svelte` dùng chung cho ba trang; `?sample=error&code=<mã>` chọn mã lỗi mẫu khi chạy dev |
| Nên sửa · `/#/story/%` trắng trang | Hash không giải mã được mở trang "Không có trang này" | `router.ts` bắt lỗi giải mã, trả `not_found` |

  - Ca đỏ trước khi sửa: `library.spec.js` (18 ca) trên `2216b52` cho **11 failed, 7 passed**. Bảy ca đạt là sáu ca B03-1..3 cũ và ca toast `db.busy`, là hành vi đúng cần giữ. Sau khi sửa: 18/18.
  - Ảnh chụp cập nhật, thêm `thu-vien-loi-hop-thoai.png` (lỗi mức hộp thoại) và `thu-vien-1000.png` (kiểu Phẳng, thanh có nhãn).
- **Duyệt vòng 2** (`a503959`, 06/12): hai mục Chặn sửa chưa đúng và một mục Nên sửa, sửa ở `614cb42`. Nhánh rebase lên `main` `3f7cdfe` trước khi sửa (không xung đột), nên các commit trước đổi mã: vòng nháp `3ce0273`, vòng 1 `72396e7`.

| Mục | Bất biến (mỗi bất biến một ca trong `tests/library.spec.js`) | Đã sửa |
|---|---|---|
| B03-R1 · đổi bề rộng khi đang ở Truyện | (a) giữ trang và cỡ trang (ca B03-2); (b) focus về thẻ vừa mở và (c) cùng bố cục thì cuộn như lúc rời (ca B03-R1 vòng 1); (d) bố cục đổi thì thẻ có focus nằm trong khung nhìn (ca `B03-R1 returning after a resize…`, ca tái hiện 20 mục, 1.280 → 760 px) | `ShelfReturn` lưu khoảng cách từ đỉnh khung nhìn tới thẻ (`viewportTop`) thay vì `scrollY`. Khi trở về, đặt thẻ về đúng khoảng cách đó; nếu thẻ vẫn ra ngoài khung thì `scrollIntoView({ block: "nearest" })` |
| B03-R2 · vùng bấm thanh Gọn | Thanh Gọn rộng 56 px, mỗi mục 40 × 40 px, bấm cách mép trái 44 px vẫn trúng mục (ca `B03-R2 compact navbar at 839/760 px…`) | `Navbar.svelte` dưới 840 px: `--rail-compact-target` = 32 + 8 px, thanh = 40 + 2 × 8 px (L3 §2, A1 quyết định 18) |
| Nên sửa · focus rơi về BODY | Đóng hộp thoại tự mở khi phần tử mở nó đã rời trang thì focus về đích trên trang lỗi (ca `dialog error falls back…`) | `LoadError` nhận `focusFallback`: liên kết quay lại ở Truyện, Quyển; tiêu đề `tabindex="-1"` ở Kệ |

  - Ca đỏ trước khi sửa: `library.spec.js` (22 ca) trên `1c4076b` cho **4 failed, 18 passed**: thẻ ra ngoài khung; thanh 48 px thay vì 56 (hai ca); focus `inactive`. Sau khi sửa: 22/22.
- **Ca đỏ trước khi sửa, vòng nháp** (phien-code.md §6):
  - B03-1..3: `tests/library.spec.js` chạy trên mã trước khi sửa (giữ bộ thử, cất mã mới): **6 failed** (không thấy thanh điều hướng, Kệ, Dropdown, trang Truyện, trạng thái rỗng/lỗi). Sau khi sửa: 6 passed.
  - B03-4: `node --test src/app/error-messages.test.js` trên `vi.json` cũ: `not ok 1 - every generated error code has an author-facing message` (thiếu 19 khóa). Sau khi sửa: 3/3 đạt.
- **Kiểm đã chạy** (ở `614cb42`; vòng nháp và vòng 1 cũng đạt):
  - `cargo fmt --check`: đạt. `cargo clippy` và `cargo test` chạy cho `lilikan-core` (đạt, 234 bộ thử); máy phiên thiếu thư viện GTK nên không dựng được `src-tauri`. PR không đổi mã Rust; CI chạy đủ workspace.
  - `kiem_tra.py`: Đạt 1866 · Lỗi 0. `kiem_hop_dong.py`: Đạt 211 · Lỗi 0. `check_boundaries.py`: Đạt 140 · Lỗi 0. `check_generated_ts.py`: khớp.
  - `pnpm run check`, `lint`, `format:check`, `build`: đạt. `node --test`: 11/11. Playwright: 106/106.
- **Chạm ngoài phạm vi phiếu** (ghi lý do theo AGENTS.md):
  - `vi.json`: ngoài khối `loi.*` thêm khối `library.*` và `shell.nav.*`, `shell.not_found.*`, vì Nghiệm thu yêu cầu mọi chữ qua `t()`.
  - `app/tests/`: thêm `library.spec.js`; `vault.spec.js` mở `#/vault-status` (màn thử P-B01 dời khỏi `/` để vỏ chiếm đường gốc) và cùng `basic.spec.js` đổi câu mong đợi theo câu `loi.*` mới.
  - `app/screenshots/P-B03/`: ảnh trạng thái thường, rỗng, lỗi, không thấy, cửa sổ hẹp (1.280 × 900 và 760 × 600).
- **Ghi chú cho phiên kế**
  - Adapter chọn ở `features/library/sample-adapters.ts`; khi chạy dev `?sample=empty` và `?sample=error` dựng trạng thái rỗng và lỗi. P-B05 thay bằng adapter thật cùng kiểu `LibraryAdapter`.
  - Chương và bản thảo trên các trang chỉ đọc; mở vào Soạn thảo là việc của P-B05. Màn `#/vault-status` của P-B01 còn giữ cho bộ thử IPC; P-B05 quyết định bỏ hay giữ.
  - Ca chập chờn `catalog.spec.js` đã được P-B08 (#53) cô lập; phiên này chạy lại cả bộ Playwright đạt 90/90.
- **Câu hỏi cho chủ dự án**
  1. Phiếu chưa có mục **Miền hỗ trợ**. Đề xuất: MHT-01 cho số trang, cỡ trang và số liệu; MHT-03 cho trạng thái lỗi; ba chủ đề, bàn phím và cửa sổ hẹp như P-B06. Ghi vào phiếu là việc của chủ dự án hoặc phiếu TL.
  2. Cận dưới cửa sổ hẹp cho vỏ: bộ thử dùng 760 px như P-B07 (L3 đổi bố cục dưới 840 px). Có cần bề rộng nhỏ hơn?
  3. Cỡ trang: 16 §3 ghi 10/20/50, danh mục chốt mặc định `lib.page_size` = 24. Mã lấy cỡ mặc định từ adapter và thêm vào lựa chọn, nên lần tải đầu có 10/20/24/50; chọn cỡ khác thì 24 rời danh sách. Người duyệt vòng 1 hỏi cùng ý: 24 là giá trị khởi tạo kèm cách trở về mặc định, hay là cỡ chọn thứ tư luôn có mặt? Chưa đổi mã, chờ quyết định.
- **Phiếu kế**: P-B05.
- **Hạn mức đã dùng**: không đo được trong phiên.
