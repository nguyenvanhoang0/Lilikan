# P-B38 · Thanh cuộn gọn 8 px và ba chế độ Thanh cuộn

- **Tạo lúc** 2026-12-15 16:05 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/lib/ui/token/` (kiểu thanh cuộn, chế độ trên gốc), `app/src/lib/ui/catalog/`, `app/tests/`, [README thiết kế](../thiet-ke/README.md) mục 15/12 (nguồn thiết kế), `docs/phat-trien/sqlite/danh_muc_ma.toml` (mã `ui.scrollbar`, TL đã thêm).
- **Bản sửa của** Không có. Sửa phần mã giao diện đã gộp ở [P-B02](P-B02-bo-ui-chung.md) cho khớp canvas 15/12; điều khiển trong Cài đặt › Giao diện thuộc phiếu riêng.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** linhLan22
- **Cần có trước** — (P-B02 đã gộp); **Mở khóa** phiếu trang Cài đặt › Giao diện (chưa viết), dùng lại hàm đặt chế độ

## Mục lục đọc

**4 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B38`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1327–1341 | 1327–1341 | 68 |
| 2 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3746–3747 | 3746–3747 | 60 |
| 3 | `docs/thiet-ke/README.md` | 15/12 · Đồng bộ toàn bộ canvas (B4, B5, N12, thanh cuộn) | 20–32 | 355 |
| 4 | `app/src/lib/ui/token/appearance.ts` | toàn tệp | 1–23 | 138 |

Ngoài bảng: `app/src/lib/ui/token/tokens.css` (tên token màu chữ và màu nhấn của năm chủ đề, để ánh xạ `--ink`, `--accent` của canvas); `app/src/lib/ui/catalog/CatalogPage.svelte` (cách thanh công cụ đổi chủ đề); `docs/phat-trien/sqlite/danh_muc_ma.toml` dòng `ui.scrollbar`.

## Mục tiêu

Mọi vùng cuộn trong app có thanh cuộn mảnh 8 px, không mũi tên, màu theo chủ đề; một thuộc tính trên gốc đổi được giữa ba chế độ (Gọn, Hiện khi rê, Ẩn) theo mã thiết lập `ui.scrollbar`. Kiểm bằng ca Playwright đo bề rộng thanh và bảng Nghiệm thu.

## Việc cần làm

1. **Kiểu thanh cuộn gọn** (mặc định, `thin`) ở lớp token, áp cho mọi vùng cuộn: rộng và cao 8 px; nền rãnh và góc trong suốt; không nút mũi tên; ngón cuộn bo tròn, viền trong suốt 2 px, màu chữ chính của chủ đề pha 26 %, rê 44 %, đang kéo màu nhấn pha 70 %. Màu lấy qua token đang có, không số màu cứng. Trình duyệt không có `::-webkit-scrollbar`: dự phòng `scrollbar-width: thin` và `scrollbar-color`.
2. **Ba chế độ trên gốc.** Thuộc tính `data-sb` nhận đúng ba giá trị của mã `ui.scrollbar`: `thin`, `hover`, `hide`; thêm hằng `SCROLLBARS` và hàm đặt chế độ vào `appearance.ts` (không đổi chữ ký `applyAppearance` đã có). Giá trị lạ thì dùng `thin`. `hover`: ngón cuộn trong suốt, hiện khi con trỏ hoặc tiêu điểm ở trong vùng cuộn; `hide`: không thanh, vẫn cuộn bằng bánh xe, bàn di, phím.
3. **Chế độ Tương phản của Windows** (`forced-colors: active`): `hide` vẫn hiện thanh 8 px.
4. **Catalog.** Thanh công cụ catalog thêm bộ chọn Thanh cuộn (ba giá trị) và một vùng cuộn dài cả hai chiều để xem từng chế độ ở năm chủ đề.

Ví dụ: chế độ `thin` → vùng cuộn dọc chiếm 8 px bên phải; `hide` → 0 px nhưng bánh xe vẫn cuộn; Windows bật Tương phản và `hide` → lại 8 px.

## Phạm vi sửa

`app/src/lib/ui/token/` (tokens.css hoặc tệp CSS mới cùng thư mục, `appearance.ts`), `app/src/lib/ui/catalog/`, `app/tests/`. Không chạm `src-tauri/`, `crates/`, `docs/phat-trien/`.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu hay schema. Mã thiết lập `ui.scrollbar` (theo máy, `thin` · `hover` · `hide`, mặc định `thin`) TL đã thêm vào `danh_muc_ma.toml` và `codes.ts` đã sinh lại; dùng hằng đó, không tự đặt mã.

## Dữ liệu

Không migration, không bảng mới. Chưa đọc hay ghi thiết lập: nối `cfg_local_get`, `cfg_local_set` đi cùng phiếu trang Giao diện.

## Miền hỗ trợ

- Trong miền: WebView2 trên Windows 10 và 11; vùng cuộn dọc và ngang, kể cả vùng lồng nhau; năm chủ đề; chế độ Tương phản của Windows.
- **Ngoài miền:** hệ điều hành khác Windows (chỉ cần không vỡ, dùng dự phòng `scrollbar-width`); thanh cuộn của cửa sổ hệ điều hành ngoài WebView; chỉnh bề rộng khác 8 px.

## Tiến độ

- [ ] Kiểu thanh cuộn gọn và dự phòng
- [ ] Ba chế độ, hàm đặt chế độ, Tương phản Windows
- [ ] Catalog, ca Playwright, Bàn giao

## Nghiệm thu

- [ ] Ca: `thin` → vùng cuộn mẫu có thanh rộng đúng 8 px (đo `offsetWidth − clientWidth` trừ viền), không nút mũi tên; mặc định khi chưa đặt là `thin`.
- [ ] Ca: `hover` → thanh vẫn chiếm 8 px, ngón cuộn trong suốt khi con trỏ ở ngoài, hiện khi rê hoặc khi tiêu điểm trong vùng.
- [ ] Ca: `hide` → bề rộng thanh 0 và bánh xe vẫn cuộn; bật `forced-colors` thì lại 8 px.
- [ ] Ca: giá trị lạ → `thin`; đổi chế độ không tải lại trang.
- [ ] **Người kiểm:** chủ dự án xem năm chủ đề trên Windows (màu ngón cuộn đọc được, rê và kéo đúng); phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md).
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Điều khiển Thanh cuộn trong Cài đặt › Giao diện › Chung (phiếu trang Giao diện, chưa viết; canvas P10b chưa có dòng này); đọc và ghi thiết lập qua `cfg_local_*`; chữ `vi.json` của ba lựa chọn (đi cùng điều khiển); chỉnh bề rộng khác 8 px; đổi hợp đồng.

## Bàn giao

- Đã đọc: 4/4 (ghi phần đọc thêm và lý do)
- Phiên bản canvas đã dựng theo: (ghi phiên bản trong README thiết kế)
- Đã xong:
- Kiểm:
- Còn mở:
- Tiêu hao:
