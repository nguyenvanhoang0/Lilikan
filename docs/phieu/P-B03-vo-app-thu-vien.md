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

- **Người làm** claude (nguyenvanhoang0), nhánh `lam/P-B03-vo-app-thu-vien`. Commit mã `793503f`.
- **Lượt duyệt trên bản nháp** (`166243a`, 06/12) không tính là vòng 1 (quyết định của chủ dự án). Bốn mục B03-1..4 đã làm:

| Mục | Đã làm | Bộ thử chứng minh |
|---|---|---|
| B03-1 | `app/src/app/Navbar.svelte` (Thư viện · Tìm kiếm · Trở lại vùng viết · Cài đặt, `aria-current`; ba mục chưa có trang ở trạng thái Tắt), `router.ts` (hash `#/library`, `#/story/<id>`, `#/story/<id>/volume/<id>`), `App.svelte` | `tests/library.spec.js` › B03-1 |
| B03-2 | `features/library/LibraryPage.svelte`: Truyện trên, Bản thảo độc lập dưới; Dropdown "Mỗi trang", Trang trước/sau; trang và cỡ giữ ở vỏ để quay lại đúng chỗ | › B03-2 |
| B03-3 | `StoryPage.svelte` (bìa, tên, thể loại, tổng Quyển · Chương · chữ, Chương ngoài Quyển, Quyển mở sẵn bằng `details open`), `VolumePage.svelte`, `ChapterList.svelte`; đang tải, rỗng, lỗi, không thấy, cửa sổ 760 px; `null` hiện "Chưa có số chữ", 0 hiện "0 chữ" (D01-1) | › B03-3 (4 ca) |
| B03-4 | 22 khóa `loi.<code>` viết cho tác giả; `ErrorState` dùng đường mặc định, nơi gọi vẫn ghi đè bằng `message` | `app/src/app/error-messages.test.js` (3 ca, chạy bằng `node --test`) |

- **Duyệt vòng 1** (`2216b52`, 06/12): ba mục Chặn và một mục Nên sửa, sửa ở `8c1bf97`.

| Mục | Bất biến (mỗi bất biến một ca trong `tests/library.spec.js`) | Đã sửa |
|---|---|---|
| B03-R1 · quay lại Kệ mất focus và vị trí cuộn | (a) giữ trang và cỡ trang (ca B03-2); (b) focus về thẻ Truyện vừa mở; (c) vị trí cuộn như lúc rời (ca B03-R1, mở và trở về bằng phím) | `LibraryPage.svelte` ghi `ShelfReturn` (thẻ, vị trí cuộn) khi mở Truyện, giữ ở vỏ; khôi phục sau khi danh sách đúng trang dựng xong |
| B03-R2 · thiếu hai chuyển đổi bố cục theo bề rộng | (a) ≥ 1.024 px giữ kiểu đã chọn, < 1.024 px kiểu Phẳng, rộng ra thì áp lại; (b) ≥ 840 px thanh có nhãn, < 840 px Gọn chỉ biểu tượng, tên truy cập giữ (ca B03-R2 ở 1.024/1.023/840/839/760 px và ca nới rộng) | `main.ts` áp kiểu theo `matchMedia` chỉ cho vỏ (catalog tự chọn kiểu); `Navbar.svelte` có biểu tượng, `aria-label`, `title`, và quy tắc Gọn dưới 840 px |
| B03-R3 · trang Thư viện chưa ráp hộp thoại lỗi | (a) `hien = dialog` mở Dialog P-B07, đóng thì lỗi còn trên trang (ca B03-R3 ở Kệ, Truyện, Quyển); (b) mức khác giữ `ErrorState` (ca toast `db.busy`); (c) giá trị ngoài danh mục coi là `internal.bug` qua `isAppError` sinh sẵn (MHT-03) | `features/library/LoadError.svelte` dùng chung cho ba trang; `?sample=error&code=<mã>` chọn mã lỗi mẫu khi chạy dev |
| Nên sửa · `/#/story/%` trắng trang | Hash không giải mã được mở trang "Không có trang này" | `router.ts` bắt lỗi giải mã, trả `not_found` |

  - Ca đỏ trước khi sửa: `library.spec.js` (18 ca) trên `2216b52` cho **11 failed, 7 passed**. Bảy ca đạt là sáu ca B03-1..3 cũ và ca toast `db.busy`, là hành vi đúng cần giữ. Sau khi sửa: 18/18.
  - Ảnh chụp cập nhật, thêm `thu-vien-loi-hop-thoai.png` (lỗi mức hộp thoại) và `thu-vien-1000.png` (kiểu Phẳng, thanh có nhãn).
- **Duyệt vòng 2** (`a503959`, 06/12): hai mục Chặn sửa chưa đúng và một mục Nên sửa, sửa ở `c395223`. Mã commit ghi theo nhánh sau lần rebase lên `7a2457e` ở vòng 3.

| Mục | Bất biến (mỗi bất biến một ca trong `tests/library.spec.js`) | Đã sửa |
|---|---|---|
| B03-R1 · đổi bề rộng khi đang ở Truyện | (a) giữ trang và cỡ trang (ca B03-2); (b) focus về thẻ vừa mở và (c) cùng bố cục thì cuộn như lúc rời (ca B03-R1 vòng 1); (d) bố cục đổi thì thẻ có focus nằm trong khung nhìn (ca `B03-R1 returning after a resize…`, ca tái hiện 20 mục, 1.280 → 760 px) | `ShelfReturn` lưu khoảng cách từ đỉnh khung nhìn tới thẻ (`viewportTop`) thay vì `scrollY`. Khi trở về, đặt thẻ về đúng khoảng cách đó; nếu thẻ vẫn ra ngoài khung thì `scrollIntoView({ block: "nearest" })` |
| B03-R2 · vùng bấm thanh Gọn | Thanh Gọn rộng 56 px, mỗi mục 40 × 40 px, bấm cách mép trái 44 px vẫn trúng mục (ca `B03-R2 compact navbar at 839/760 px…`) | `Navbar.svelte` dưới 840 px: `--rail-compact-target` = 32 + 8 px, thanh = 40 + 2 × 8 px (L3 §2, A1 quyết định 18) |
| Nên sửa · focus rơi về BODY | Đóng hộp thoại tự mở khi phần tử mở nó đã rời trang thì focus về đích trên trang lỗi (ca `dialog error falls back…`) | `LoadError` nhận `focusFallback`: liên kết quay lại ở Truyện, Quyển; tiêu đề `tabindex="-1"` ở Kệ |

  - Ca đỏ trước khi sửa: `library.spec.js` (22 ca) trên `72db934` cho **4 failed, 18 passed**: thẻ ra ngoài khung; thanh 48 px thay vì 56 (hai ca); focus `inactive`. Sau khi sửa: 22/22.
- **Duyệt vòng 3** (`3f2fcab`, 07/12): B03-R1, B03-R2 đạt; hai mục Chặn mới (B03-R4, B03-R5) và một mục Nên sửa, sửa ở `9e564f3`. Người duyệt ghi Dừng vá; chủ dự án chốt hướng 07/12 (Xử lý duyệt đợt 4 mục 5, PR #66): vòng 4 sửa theo **hai bất biến của vỏ** (Tổng hợp quyết định XII), là vòng cuối. Trước khi sửa, nhánh rebase lên `main` `7a2457e`; xung đột ở `docs/phieu/README.md` giữ câu chữ của `main`, chỉ áp lại dòng P-B03.

| Mục | Bất biến | Đã sửa |
|---|---|---|
| B03-R4 · bộ chọn chưa dùng cỡ đã chốt | Bất biến vỏ 1: bộ chọn luôn đúng tập {12, 24, 48}, mặc định 24 từ `lib.page_size` qua adapter (ca `B03-R4 page size choices…`: chọn 12, 48 rồi quay lại 24, kiểm tập lựa chọn sau mỗi lần). Ca B03-2 và B03-R1 vòng 1 đổi sang 12 mục | `page-size.ts`: `PAGE_SIZE_CHOICES = [12, 24, 48]`, bỏ việc ghép cỡ mặc định vào lựa chọn |
| B03-R5 · thanh có nhãn cao 32 px | Bất biến vỏ 2: mọi mục điều hướng có vùng bấm ít nhất 40 × 40 px ở mọi cỡ (ca `B03-R5 … at 760/839/840/1280 px`: đo `getBoundingClientRect()` từng mục, bấm ở trung điểm mép dưới và mép trái vùng 40 px quanh tâm mục Thư viện) | `Navbar.svelte`: token `--rail-target` (32 + 8 px) làm `min-inline-size`, `min-block-size` của mọi mục; thanh Gọn dùng cùng token |
| Nên sửa · focus dự phòng kiểm quá sớm | Đóng hộp thoại tự mở khi phần tử mở nó đã rời trang thì focus về đích trên trang lỗi; focus đã hợp lệ thì giữ | `LoadError.svelte`: bắt `close` ở pha capture trên vỏ bọc `display: contents`, kiểm sau khi mọi trình xử lý của lượt đóng chạy xong |

  - Ca đỏ trước khi sửa: `library.spec.js` (27 ca) trên `dfd691a` cho **5 failed, 22 passed**: B03-2, B03-R1 vòng 1, B03-R4 (cỡ cũ) và B03-R5 ở 840, 1.280 px. Ở 760 và 839 px vùng bấm đã đạt từ vòng 2. Sau khi sửa: 27/27.
  - Mục Nên sửa chỉ tái hiện trên Chromium hệ thống 156 của người duyệt; Chromium của phiên (bản Playwright cài sẵn) không tái hiện được nên không có ca đỏ. Ca `dialog error falls back…` chạy lặp 20 lượt đều đạt.
- **Ca đỏ trước khi sửa, vòng nháp** (phien-code.md §6):
  - B03-1..3: `tests/library.spec.js` chạy trên mã trước khi sửa (giữ bộ thử, cất mã mới): **6 failed** (không thấy thanh điều hướng, Kệ, Dropdown, trang Truyện, trạng thái rỗng/lỗi). Sau khi sửa: 6 passed.
  - B03-4: `node --test src/app/error-messages.test.js` trên `vi.json` cũ: `not ok 1 - every generated error code has an author-facing message` (thiếu 19 khóa). Sau khi sửa: 3/3 đạt.
- **Kiểm đã chạy** (ở `9e564f3`; các vòng trước cũng đạt):
  - `cargo fmt --check`: đạt. `cargo clippy` và `cargo test` chạy cho `lilikan-core` (đạt, 234 bộ thử); máy phiên thiếu thư viện GTK nên không dựng được `src-tauri`. PR không đổi mã Rust; CI chạy đủ workspace.
  - `kiem_tra.py`: Đạt 1866 · Lỗi 0. `kiem_hop_dong.py`: Đạt 211 · Lỗi 0. `check_boundaries.py`: Đạt 140 · Lỗi 0. `check_generated_ts.py`: khớp.
  - `pnpm run check`, `lint`, `format:check`, `build`: đạt. `node --test`: 11/11. Playwright: 111/111.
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
  2. Cận dưới cửa sổ hẹp (đã chốt): chủ dự án chọn 760 px, không thêm mốc hẹp hơn (06/12).
  3. Cỡ trang (đã chốt): chủ dự án chọn 12/24/48, mặc định 24 theo `lib.page_size`; đã áp ở vòng 3 (B03-R4).
- **Phiếu kế**: P-B05.
- **Hạn mức đã dùng**: không đo được trong phiên.
