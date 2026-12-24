# P-B92 · Logo chính thức thay chữ L, logo là nút Thư viện

- **Tạo lúc** 2026-12-23 23:40 (UTC+07:00)
- **Ảnh hưởng đến** thanh điều hướng, dải tiêu đề, màn mở lại, cửa sổ Sự cố, tệp icon của app; [P-T22](P-T22-duyet-no-hinh-lo-1.md): làm xong phiếu này thì hết dòng 1 và 5 của bảng «Chỗ lệch cần sửa» lô 1 (PR #633), và lô 2 mới duyệt được P-B40.
- **Bản sửa của** Không có. Sửa phần hình đã gộp ở P-B03, P-B21, P-B23, [P-B40](P-B40-mau-thanh-theo-chu-de.md) theo quyết định A1.2 #113, #114 (chủ dự án chốt 23/12, canvas `1798042426-8033`, PR #708). Chủ dự án đồng ý mở phiếu 23/12 23:29. Sửa 24/12 (TL) theo mô phỏng #711, chủ dự án đồng ý 08:26: thứ tự cỡ trong `icon.ico`, bốn ca cũ phải sửa, chỗ kiểm dải tiêu đề, nguồn SVG theo cỡ.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #711 đã duyệt 24/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-B90](P-B90-chu-de-sang.md) (cùng sửa `tokens.css` và `rail-theme.spec.js`); **Mở khóa** —

## Mục lục đọc

**16 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B92`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A29-Logo-Lilikan.md` | dòng 10–23 | 10–23 | 197 |
| 2 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 123–124 | 123–124 | 249 |
| 3 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 58–61 | 58–61 | 181 |
| 4 | `app/src/app/Navbar.svelte` | dòng 36–99 | 36–99 | 103 |
| 5 | `app/src/app/Navbar.svelte` | dòng 183–275 | 183–275 | 205 |
| 6 | `app/src/app/TitleBar.svelte` | dòng 55–67 | 55–67 | 22 |
| 7 | `app/src/app/TitleBar.svelte` | dòng 150–177 | 150–177 | 58 |
| 8 | `app/src/app/IncidentOpening.svelte` | dòng 1–46 | 1–46 | 90 |
| 9 | `app/src/app/IncidentWindow.svelte` | dòng 54–57 | 54–57 | 7 |
| 10 | `app/src/app/IncidentWindow.svelte` | dòng 128–157 | 128–157 | 49 |
| 11 | `app/tests/rail-theme.spec.js` | dòng 114–149 | 114–149 | 97 |
| 12 | `app/tests/rail-theme.spec.js` | dòng 230–245 | 230–245 | 78 |
| 13 | `app/tests/incident.spec.js` | dòng 97–154 | 97–154 | 234 |
| 14 | `app/tests/rail-theme.spec.js` | dòng 149–208 | 149–208 | 189 |
| 15 | `app/tests/rail-theme.spec.js` | dòng 463–499 | 463–499 | 116 |
| 16 | `app/src/app/App.svelte` | dòng 660–705 | 660–705 | 143 |

Ngoài bảng: tìm `--color-logo-` trong `app/src/lib/ui/token/tokens.css` để thấy mọi khối chủ đề (P-B90 đã gộp 24/12, `sang` dùng chung khối với `sys`). Không cần mở HTML của A0, A19, A29: hai bản vẽ đã chép ở Hợp đồng.

## Mục tiêu

Mở app ở Thư viện: đầu thanh điều hướng là logo «Lili gáy sách», bấm vào là về Thư viện; không còn ô chữ L và không còn icon kệ sách nằm riêng. Dải tiêu đề, màn mở lại, cửa sổ Sự cố và biểu tượng app trên Windows dùng cùng logo đó.

## Phạm vi sửa

`app/src/app/` (`Navbar.svelte`, `TitleBar.svelte`, `IncidentOpening.svelte`, `IncidentWindow.svelte`, thành phần mới `LogoMark.svelte`), `app/src/lib/ui/token/tokens.css`, khóa `shell.nav.logo` ở `app/src/lib/i18n/vi.json` (bỏ), `src-tauri/icons/`, `app/tests/`, một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không sửa mã Rust và `tauri.conf.json`.

## Hợp đồng

**Hai bản vẽ**, đặt ở một chỗ là `LogoMark.svelte`, không chép nét vào từng màn. Gáy sách tô `currentColor`; hai chấm tô theo biến màu của nơi dùng; không có nét viền; `aria-hidden="true"`.

- **Bản đủ**, cho cỡ trên 24 px, `viewBox="0 0 64 64"`.
  - Gáy: `M10 9h6a2 2 0 0 1 2 2v42a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V11a2 2 0 0 1 2-2ZM23 25h6a2 2 0 0 1 2 2v26a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V27a2 2 0 0 1 2-2ZM36 9h6a2 2 0 0 1 2 2v42a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V11a2 2 0 0 1 2-2ZM49 25h6a2 2 0 0 1 2 2v26a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V27a2 2 0 0 1 2-2Z`
  - Chấm: `M20.5 14.5a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0ZM46.5 14.5a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0Z`
- **Bản nhỏ**, cho cỡ từ 24 px trở xuống, `viewBox="0 0 16 16"`, luôn vẽ đúng 16 × 16 px.
  - Gáy: `M1 2h2v12H1ZM5 6h2v8H5ZM9 2h2v12H9ZM13 6h2v8h-2Z`
  - Chấm: `M5 2h2v2H5ZM13 2h2v2h-2Z`

**Bốn chỗ dùng**

| Chỗ | Bản, cỡ | Nền ô | Gáy | Chấm |
|---|---|---|---|---|
| Nút Thư viện (`Navbar`) | đủ, 28 px | không có ô riêng | màu chữ của nút | `#C4764C`; khi đang ở Thư viện `#E0AE8A` |
| Dải tiêu đề (`TitleBar`, khi thanh không ở bên trái) | nhỏ, 16 px | ô 22 px đang có | `--color-logo-text` | `--color-logo-dot` |
| Cửa sổ Sự cố (`IncidentWindow`) | nhỏ, 16 px | ô 22 px, bo 7 px, viền `--color-logo-line` như dải tiêu đề | `--color-logo-text` | `--color-logo-dot` |
| Màn mở lại (`IncidentOpening`) | đủ, 40 px | ô 56 px, bo 16 px đang có, nền `--color-logo-tile` | `--color-logo-text` | `--color-logo-dot` |

**Nút Thư viện**

- Logo thay icon kệ sách trong chính mục Thư viện đang có. Bỏ ô `.logo` và khóa `shell.nav.logo`. `href`, `aria-current`, tên cho trình đọc màn hình, chú giải khi rê và nhãn vẫn là «Thư viện».
- Logo 28 px chiếm chỗ bằng icon của các mục khác (lề âm), nên nút không cao thêm và nhãn «Thư viện» thẳng cột với các nhãn dưới. Dưới 840 px nút vẫn vuông 40 px, logo ở giữa.
- Kho chưa mở (`vaultClosed`): không có nút Thư viện nên không có logo, như hiện nay.
- Dải tiêu đề giữ logo để nhận diện, không bấm.

**Token**

- Thêm `--color-rail-logo-dot` (`#C4764C`, mọi chủ đề) và `--color-logo-tile`. `--color-logo-tile` là `var(--color-rail)` ở `sys`, `sang`, `dark`; là `var(--color-logo-bg)` ở `giay_am`, `nga`, `dong_co`. Lý do: ở ba chủ đề sau thanh có màu sáng, đặt gáy sách trắng lên đó thì không thấy. Quyết định 23/12 ở PR #633, câu 3; sẽ chép vào A1.2 #113 khi canvas gốc sửa.
- Nút đang ở Thư viện dùng lại `--color-logo-dot` (`#E0AE8A`).
- Bỏ `--rail-logo-size`, `--rail-logo-radius`, `--rail-logo-font-size` khi không còn nơi dùng.
- Tương phản của Windows (`forced-colors`): chấm cùng màu với gáy ở cả bốn chỗ (nút đang chọn là `HighlightText`): `LogoMark` tô chấm bằng `currentColor`, vì hai màn Sự cố để Windows tự ép màu chữ; `--color-logo-tile` là `Canvas`.
- Chấm `#C4764C` trên ba thanh sáng đạt 2,7 đến 2,9 : 1. Chấp nhận, vì chấm là trang trí, gáy sách và nhãn đã đủ để nhận ra nút. Không tự đổi màu.

**Tệp icon**

- Nguồn: lưu trong `src-tauri/icons/` bảy tệp SVG đã đặt cỡ, hoặc hai bản vẽ kèm một tệp ghi bảng cỡ và bo góc, vì tỉ lệ bo góc khác nhau theo cỡ. Không dùng `tauri icon` (lệnh đó thu nhỏ từ một ảnh). Thư mục chỉ có `icon.ico`, `icon.png` và tệp nguồn. Nền `#233D32`, gáy `#F3EFE3`, chấm `#E0AE8A`, ngoài góc bo là trong suốt.
- `icon.ico` có đúng bảy cỡ, xếp theo thứ tự **32, 16, 24, 48, 64, 128, 256**: trên Windows, Tauri lấy ảnh **đầu tiên** của tệp làm icon cửa sổ (`tauri-codegen` 2.6.3, `image.rs` dòng 57); tệp hiện có để 16 đứng đầu. Cỡ 16 và 24 dùng bản nhỏ 16 px, nét nằm trọn trên điểm ảnh. Cỡ từ 32 dùng bản đủ, rộng 74 % ô, ở giữa.
- Bo góc theo cỡ: 16 → 4, 24 → 5, 32 → 7, 48 → 11, 64 → 14, 128 → 28, 256 → 56 px. `icon.png` là cỡ 256.
- Từng cỡ vẽ thẳng từ SVG, không thu nhỏ từ ảnh 256. Lệnh đã dùng ghi ở Bàn giao; không thêm gói phụ thuộc vào app.

## Miền hỗ trợ

- Trong miền: sáu chủ đề (gồm `sang` của P-B90); bốn vị trí thanh; cửa sổ trên và dưới 840 px; Tương phản của Windows; WebView2 trên Windows 10 và 11.
- Ngoài miền: icon cho hệ điều hành khác; tỉ lệ màn hình lẻ làm nét 16 px bị nhòe; icon của trình cài đặt (chưa có bộ cài).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] `LogoMark`, nút Thư viện, ba chỗ còn lại, token
- [x] Tệp icon
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca: ở trang Tìm kiếm, bấm logo thì về Thư viện. Thanh có đúng một mục tên «Thư viện», không còn phần tử tên «Lilikan»; Tab từ đầu thanh vào thẳng nút Thư viện.
- [x] Ca: logo rộng và cao 28 px; nút Thư viện cao bằng nút Tìm kiếm; mép trái hai nhãn lệch nhau không quá 0,5 px. Ở cửa sổ 760 px nút là 40 × 40 px, logo ở giữa.
- [x] Ca: ở từng chủ đề, gáy sách cùng màu chữ của nút; chấm `#C4764C` khi ở trang khác, `#E0AE8A` khi đang ở Thư viện.
- [x] Ca: `forced-colors: active` → chấm cùng màu gáy, cả khi nút đang được chọn.
- [x] Ca: ở `/#/vault-status` (chưa vào vỏ), dải tiêu đề có logo 16 × 16 px trong ô 22 px, kể cả khi thanh đặt ở trái; trong vỏ, thanh ở trái thì dải tiêu đề không có logo. App chưa cho đổi vị trí thanh, nên bốn vị trí của `Navbar` đo ở Catalog.
- [x] Ca: màn mở lại ở cả sáu chủ đề, gáy sách trên nền ô đạt từ 4,5 : 1, đo màu `fill` của gáy, không đo `color` của ô. Đây là ca hồi quy (chữ L nay đã đạt). Ca hiện có trong `incident.spec.js` chỉ chạy Sáng và Tối nên không bắt được lỗi ở ba chủ đề thanh sáng.
- [x] Bốn ca cũ trong `rail-theme.spec.js` được sửa theo logo mới: dòng 120 và 230 tìm logo bằng `getByRole("img")`; dòng 169 đọc `stroke` của mọi icon trên thanh (nút Thư viện nay đo `fill` của gáy); dòng 463 tìm chữ «L» ở dải tiêu đề. Không xóa phần kiểm màu của thanh, dải tiêu đề và toast.
- [x] Tìm `>L<` trong `app/src/app/` không còn dòng nào. `icon.ico` đọc ra đúng bảy cỡ, đúng thứ tự, 32 đứng đầu; dán kết quả vào PR kèm ảnh phóng to cỡ 16 và 24.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** trên Windows, xem icon ở thanh tác vụ, Alt+Tab và tệp `.exe` trong Explorer; xem thanh điều hướng ở sáu chủ đề. Phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md).

## Không làm

Chữ «Lilikan» ghép cạnh logo; logo ở màn trống của Thư viện; nút cửa sổ 46 × 36 px và các chỗ lệch khác mà P-T22 đã ghi; tra trùng nhãn hiệu (NP-02); đổi cỡ Gọn, Vừa, Lớn của thanh.

## Bàn giao

- **Đã đọc:** 12/12 mục bước `bat-dau`, 16/16 mục Mục lục đọc P-B92. Ngoài mục lục: `Navbar.svelte`, `TitleBar.svelte`, `IncidentWindow.svelte`, `tokens.css`, `vi.json` dòng 10–25, `Navbar.catalog.svelte`, `rail-theme.spec.js`, `incident.spec.js` dòng 1–30 và 250–330, `App.svelte` dòng 785–835, `docs/thiet-ke/README.md` (lấy phiên bản canvas `1798042426-8033`), `docs/phat-trien/Lilikan-No-hinh.md`, bình luận duyệt PR mô phỏng #711.
- **Chế độ khung tạm:** dựng theo bản sao canvas `1798042426-8033` (A29, A1.1, A1.2); đã thêm dòng P-B92 cho PR #768 vào `docs/phat-trien/Lilikan-No-hinh.md`. Không có chỗ lệch so với hợp đồng của phiếu.
- **Đã đổi:** thêm `app/src/app/LogoMark.svelte`; sửa `Navbar.svelte`, `TitleBar.svelte`, `IncidentOpening.svelte`, `IncidentWindow.svelte`, `tokens.css` (thêm `--color-rail-logo-dot`, `--color-logo-tile`; bỏ `--rail-logo-size/radius/font-size`), bỏ `shell.nav.logo` ở `vi.json`; sinh 7 tệp SVG nguồn + `icon.ico` (7 cỡ thứ tự `32, 16, 24, 48, 64, 128, 256`) + `icon.png` (256) trong `src-tauri/icons/`; cập nhật `rail-theme.spec.js`, `incident.spec.js`; thêm ảnh ở `app/screenshots/P-B92/`. Không sửa Rust, `tauri.conf.json`, `tools/`, CI.
- **Cách sinh icon:** script Python sinh `logo-{16,24,32,48,64,128,256}.svg` (16/24 dùng bản nhỏ đặt ở `(0,0)` và `(4,4)`; ≥ 32 dùng bản đủ rộng 74% ở giữa; bo góc 4/5/7/11/14/28/56) → Playwright Chromium (`deviceScaleFactor: 1`, `omitBackground: true`) kết xuất thẳng từng SVG ra PNG → Python `struct` đóng gói PNG-in-ICO đúng thứ tự `[32, 16, 24, 48, 64, 128, 256]` vào `icon.ico` và chép cỡ 256 sang `icon.png`.
- **Ca đỏ trước khi sửa:** `rail-theme.spec.js` và `incident.spec.js` fail đúng 12 ca trên mã cũ (4 ca `incident.spec.js`, 8 ca `rail-theme.spec.js` trước khi lệnh chạy tràn).
- **Kiểm cục bộ:** `svelte-check` 0 lỗi/cảnh báo; `eslint` đạt; `prettier --check` đạt; Playwright `rail-theme.spec.js` + `incident.spec.js` (36/37 ở lượt đầy đủ; ca Tab sửa điểm bắt đầu ở dải tiêu đề rồi chạy lại `-g B92` 2/2 đạt), `library.spec.js` 31/31 đạt; `kiem_tra.py` 2372/0, `kiem_hop_dong.py` 513/0, `check_boundaries.py` 358/0, `check_generated_ts.py` đạt; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` đạt; `src-tauri` 264 đạt / 0 lỗi / 2 bỏ qua (`error_catalog` 1/1). `>L<` trong `app/src/app/`: 0 dòng.
- **Còn mở / chờ:** chờ CI xanh và Người kiểm trên Windows (icon thanh tác vụ, Alt+Tab, `.exe`, thanh ở sáu chủ đề; đã ghi nợ hình). Không có câu hỏi cho TL.
- **Tiêu hao:** không đo được % hạn mức 5 giờ · 1 phiên tự động.
