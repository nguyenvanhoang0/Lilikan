# P-B02 · Token, chủ đề, kiểu trình bày và trang catalog

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** xong · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B01](P-B01-dung-vo-tauri-svelte.md) · **Mở khóa** [P-B06](P-B06-thanh-phan-co-ban.md), [P-B07](P-B07-lop-phu-va-bo-chon.md)

## Mục tiêu

`app/src/lib/ui/`: token màu, chữ, khoảng cách, bo góc, bóng cho 3 chủ đề và 3 kiểu trình bày; hạ tầng chữ giao diện `t()` ở `app/src/lib/i18n/`; trang catalog tự gom ví dụ của từng thành phần, đổi chủ đề và kiểu trình bày ngay trên trang.

## Đọc

- [Hệ thiết kế](../thiet-ke/van-ban/He-thiet-ke.md), [L3 · Quy tắc bố cục](../thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md) phần chủ đề và kiểu trình bày
- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §5
- [Quy ước mã](../quy-trinh/quy-uoc-ma.md) §5 (chữ hiện cho tác giả)
- [04 · Đa ngôn ngữ](../hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) §2 (ngôn ngữ giao diện tách khỏi ngôn ngữ tài liệu)

## Phạm vi sửa

`app/src/lib/ui/token/`, `app/src/lib/ui/catalog/`, `app/src/lib/i18n/`, route catalog trong `app/src/app/`.

## Hợp đồng

Không đổi. Quy ước để P-B06 và P-B07 làm song song không đụng tệp:

- Token là biến CSS dưới `:root[data-chu-de][data-kieu]`; thành phần chỉ dùng biến, không mã màu cứng.
- `t(key, params?)` đọc `app/src/lib/i18n/vi.json` (khóa tiếng Anh `<vùng>.<thành phần>.<ý>`); khóa thiếu trả chính khóa và ghi cảnh báo khi dev. Chưa cần bản tiếng Anh, cấu trúc phải thêm được `en.json` mà không sửa thành phần. Chọn thư viện nhẹ hoặc tự viết, ghi lý do.
- Catalog gom mọi `app/src/lib/ui/**/*.catalog.svelte` bằng `import.meta.glob`; không có tệp danh sách chung, không barrel `index.ts` chung.

## Dữ liệu

—

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Token và 3 chủ đề
- [x] 3 kiểu trình bày
- [x] Trang catalog tự gom, có bộ đổi chủ đề và kiểu
- [x] Bộ thử tương phản
- [x] Hạ tầng `t()` và `vi.json`; chữ trên trang catalog đi qua `t()`

## Nghiệm thu

- [x] Bộ thử tính tương phản: chữ chính và chữ phụ ≥ 4,5:1 trên nền tương ứng ở cả 3 chủ đề
- [x] Đổi chủ đề, kiểu trình bày trên catalog áp ngay, không tải lại
- [x] Bộ thử `t()`: khóa có, khóa thiếu, tham số
- [x] Thêm một tệp `*.catalog.svelte` mẫu thì catalog hiện mà không sửa tệp khác
- [ ] **Người kiểm:** ảnh chụp catalog ở 3 chủ đề × 3 kiểu đính vào PR (chờ người kiểm)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm thành phần (P-B06, P-B07), không làm màn hình.

## Bàn giao

- **Người làm** claude (nguyenvanhoang0), nhánh `lam/P-B02-token-chu-de-catalog`.
- **Commit** (sau rebase lên `main` 5163a8e) `83beeba` nhận phiếu; `95e23ff` token, catalog, `t()`, bộ thử, ảnh; `1429e00` Bàn giao; `cc3ff30` kết quả CI vòng 1; `7d7bdea` sửa sau duyệt vòng 1; commit cuối nhánh cập nhật mục này.
- **Đã làm**
  - `app/src/lib/ui/token/tokens.css`: biến CSS dưới `:root[data-chu-de][data-kieu]`. Màu cho `sys` (Sáng, và Tối khi Windows đang Tối), `giay_am`, `dark` lấy từ He-thiet-ke và L1; chữ giao diện, vùng viết, khoảng cách, bo góc, bóng; hình khối của `paper`, `floating`, `flat` theo L3 §8b và L1. `appearance.ts` giữ danh sách giá trị (mã `ui.theme`, `ui.layout_style` của danh mục) và `applyAppearance()`.
  - `app/src/lib/ui/catalog/`: trang `/#/catalog` (chỉ khi chạy dev, không vào bản build), gom mọi `app/src/lib/ui/**/*.catalog.svelte` bằng `import.meta.glob`, bộ đổi chủ đề và kiểu dạng nhóm chọn 3 mục. Ví dụ mẫu `token/Tokens.catalog.svelte`.
  - `app/src/lib/i18n/translate.ts`: `t(key, params?)` tự viết (chỉ cần tra khóa và thay `{tham_so}`, chưa cần số nhiều nên không thêm thư viện). Mỗi ngôn ngữ là một tệp `<mã>.json` gom bằng glob; thêm `en.json` không sửa thành phần.
  - `app/src/app/main.ts`: nạp token, đặt chủ đề và kiểu mặc định theo `mac_dinh` của danh mục (`sys`, `paper`), dựng catalog ở `/#/catalog`. `app/src/app/shell-text.ts` chuyển sang `t()` mới thay bản tạm của P-B01 (chú thích bản tạm ghi chờ P-B02).
- **Kiểm đã chạy** (cục bộ, Linux)
  - `cargo fmt --check` đạt; `cargo clippy --all-targets -- -D warnings` đạt; `cargo test` đạt, kiểu TS sinh ra không đổi.
  - `kiem_tra.py` Đạt 1858 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 97 · Lỗi 0; `check_generated_ts.py` khớp.
  - `pnpm run check` 0 lỗi; `pnpm run lint` đạt; `pnpm run format:check` đạt; `pnpm run build` đạt.
  - `pnpm test` (Playwright) 13/13 đạt, gồm 7 bộ thử mới ở `app/tests/catalog.spec.js`: tương phản cho `sys` Sáng, `sys` Tối, `giay_am`, `dark` ở cả 3 kiểu (chữ, chữ phụ trên nền và giấy; thêm chữ trên nút nhấn, lỗi, đất nung); đổi chủ đề/kiểu không tải lại; tự gom tệp `*.catalog.svelte` thêm lúc chạy; `t()` khóa có, khóa thiếu (trả khóa, cảnh báo dev), tham số. Máy này cần trỏ `executablePath` tới Chromium có sẵn vì bản Playwright của dự án chưa tải trình duyệt.
  - Ảnh: `app/screenshots/P-B02/` gồm 9 ảnh `<chủ đề>-<kiểu>.png` (`sys-sang` là `sys` khi hệ thống Sáng), thêm `sys-toi-paper.png` và `narrow-giay_am-paper.png` (760 px). Chụp trên Linux nên dùng phông dự phòng thay Segoe UI và Source Serif 4.
- **CI** Vòng 1: commit `cbcfe7e` đạt 5/5 check. Vòng sửa: commit `c82e809` đạt 5/5 check (Lõi Rust và Giao diện trên ubuntu-latest, windows-latest; Hợp đồng dữ liệu và giao tiếp). CI chưa chạy `pnpm test` (P-C06).
- **Câu hỏi cho chủ dự án**
  1. Phiếu nói 3 chủ đề; He-thiet-ke có 3 bảng màu Sáng, Giấy ấm, Tối; danh mục `ui.theme` có `sys, nga, dong_co, giay_am, dark` và không có mã cho Sáng. Đã chọn cách hẹp: `sys` mang bảng Sáng (và Tối khi Windows Tối, đổi ngay qua `prefers-color-scheme`), cùng `giay_am`, `dark`. `nga`, `dong_co` chưa có token và không hiện trên catalog. Có cần mã `light` riêng trong danh mục, và token Ngà, Đồng cỏ thuộc phiếu nào?
  2. Tương phản Windows không có mã trong `ui.theme`. Đã chỉ làm phần tối thiểu ở token: `forced-colors: active` tắt bóng, viền focus dùng `Highlight`. Việc tự chuyển sang Phẳng khi Tương phản Windows hoặc dưới 1.024 px (L3 §8b) chưa làm vì thuộc vỏ/workspace.
  3. Thiết kế không ghi thang khoảng cách; đã chọn bội 4: 4, 8, 12, 16, 24, 32, 48, 72 px (72 là khoảng giữa phần trong He-thiet-ke). Cần chốt lại nếu bảng thiết kế có thang khác.
  4. Chưa đóng gói phông Source Serif 4 cho dùng ngoại tuyến (He-thiet-ke, phần Chữ); token chỉ khai tên phông và dự phòng Georgia. Việc đóng gói thuộc phiếu nào?
  5. CI (`kiem.yml`) chưa chạy `pnpm test`, nên các bộ thử nghiệm thu ở trên chỉ chạy cục bộ. Có thêm bước Playwright vào CI ở một phiếu làn C không?
  6. `shell-text.ts` nằm ở `app/src/app/` nhưng không phải route catalog; đã sửa để dùng `t()` mới, bỏ bản tạm. Nếu phạm vi chỉ cho route thì tách thành phiếu TL.
- **Miền hỗ trợ** Không mã MHT nào áp dụng: phiếu không có IPC và SQLite. Phần báo lỗi của `shell-text.ts` giữ nguyên hành vi với MHT-03.
- **Trả lời của chủ dự án (05/12, PR #26 và PR #30)** Q1 giữ `sys`, `giay_am`, `dark`; Q2 catalog cho xem thử mọi kiểu, quy tắc tự chuyển thuộc phiếu vỏ; Q3 đóng gói phông thuộc phiếu đóng gói Windows; Q4 thang khoảng cách 4–72 px và 1.180 px thành giá trị chung cho P-B06, P-B07; Q5 giữ `/#/catalog` chỉ ở dev; Q6 giữ `{name}` và cảnh báo console ở dev (đã làm); Q7 nhận việc chuyển `shell-text.ts`; Q8 một tệp `vi.json`, mỗi phiếu thêm khóa trong khối tiền tố của mình; Q9 Playwright vào CI ở P-C06.
- **Sửa sau duyệt vòng 1** (phien-code §6)
  - **B02-1 (Chặn)** Bộ thử tự gom xóa đệ quy `app/src/lib/ui/catalog-probe/`, làm mất ví dụ catalog có sẵn ở đó. Bất biến của cơ chế tệp mẫu, mỗi bất biến một bộ thử trong `app/tests/catalog.spec.js`:
    - I1 tệp và thư mục có trước lượt chạy còn nguyên: `keeps catalog examples that existed before the run`;
    - I2 thư mục tạm do lượt chạy tạo bị xóa, kể cả khi phần kiểm lỗi: `removes its own probe folder even when the check fails`;
    - I3 tệp mẫu nằm trong glob `lib/ui/**/*.catalog.svelte` và catalog hiện nó: `collects a newly added catalog file`.
  - **Đỏ trước khi sửa** Tách logic cũ thành `withCatalogProbe()` giữ nguyên hành vi, thêm ca I1, chạy `npx playwright test tests/catalog.spec.js` (Chromium có sẵn qua cấu hình ngoài repo): `keeps catalog examples that existed before the run` thất bại với `ENOENT: … catalog-probe/Existing.catalog.svelte`, 1 failed · 7 passed.
  - **Xanh sau khi sửa** `withCatalogProbe()` tạo thư mục bằng `fs.mkdtemp` dưới `lib/ui/` và chỉ xóa thư mục đó. Ca I1 chỉ xóa tệp nó tạo và dùng `rmdir` (không đệ quy) cho thư mục nó tạo. `pnpm test` 15/15 đạt, không còn thư mục thừa dưới `lib/ui/`.
  - **Q6** `format()` giữ nguyên `{name}` khi thiếu giá trị và ghi `missing i18n param: <tên> in <khóa>` ở bản dev; bộ thử `t()` kiểm cảnh báo này và không cảnh báo khi tham số đủ.
  - **Mục Nên sửa và Gợi ý của vòng 1** chuyển sang phiếu TL dọn dẹp của đợt theo kết luận người duyệt; PR này không sửa: listener `hashchange` và `color-scheme` ngoài route, viền nhóm chọn và tương phản Windows trên catalog, giãn dòng tiêu đề Trang giấy và chú thích 1.180 px, phông theo `:lang()`, bộ đo tương phản khi token thiếu, tên biến/hậu tố ảnh/khóa dịch, khối Tối chép hai lần và đường dẫn bộ thử trong chú thích, Bàn giao vòng 1, giữ `format`/`lookup`/`toEntry` nội bộ.
  - **Kiểm vòng sửa** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` đạt; `kiem_tra.py` Đạt 1859 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 97 · Lỗi 0; `check_generated_ts.py` khớp; `pnpm run check`, `lint`, `format:check`, `build` đạt; `pnpm test` 15/15 đạt.
- **Còn mở** Tương phản Windows và tự chuyển kiểu: phiếu vỏ (Q2). Phông ngoại tuyến đã đóng gói ở [P-B31](P-B31-phong-chu-viet-dau-chong.md); ca gõ và dán trên WebView2 chờ người kiểm. Playwright trong CI: P-C06 (Q9). Các mục Nên sửa vòng 1: phiếu TL dọn dẹp của đợt. Ảnh 3 × 3 chờ người kiểm.
- **Phiếu kế** P-B06 và P-B07 (song song, khác thư mục; catalog tự gom ví dụ của cả hai).
- **Hạn mức đã dùng** Không đo được trong phiên.
