# P-B38 · Thanh cuộn gọn 8 px và ba chế độ Thanh cuộn

- **Tạo lúc** 2026-12-15 16:05 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/lib/ui/token/` (kiểu thanh cuộn, chế độ trên gốc), `app/src/lib/ui/catalog/`, `app/tests/`, [README thiết kế](../thiet-ke/README.md) mục 15/12 (nguồn thiết kế), `docs/phat-trien/sqlite/danh_muc_ma.toml` (mã `ui.scrollbar`, TL đã thêm).
- **Bản sửa của** Không có. Sửa phần mã giao diện đã gộp ở [P-B02](P-B02-bo-ui-chung.md) cho khớp canvas 15/12; điều khiển trong Cài đặt › Giao diện thuộc phiếu riêng.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — (P-B02 đã gộp); **Mở khóa** phiếu trang Cài đặt › Giao diện (chưa viết), dùng lại hàm đặt chế độ

## Mục lục đọc

**4 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B38`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1327–1341 | 1327–1341 | 68 |
| 2 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3746–3747 | 3746–3747 | 60 |
| 3 | `docs/thiet-ke/README.md` | 15/12 · Đồng bộ toàn bộ canvas (B4, B5, N12, thanh cuộn) | 20–32 | 355 |
| 4 | `app/src/lib/ui/token/appearance.ts` | toàn tệp | 1–33 | 152 |

Ngoài bảng: `app/src/lib/ui/token/tokens.css` (tên token màu chữ và màu nhấn của năm chủ đề, để ánh xạ `--ink`, `--accent` của canvas); `app/src/lib/ui/catalog/CatalogPage.svelte` (cách thanh công cụ đổi chủ đề); `docs/phat-trien/sqlite/danh_muc_ma.toml` dòng `ui.scrollbar`.

## Mục tiêu

Mọi vùng cuộn trong app có thanh cuộn mảnh 8 px, không mũi tên, màu theo chủ đề; một thuộc tính trên gốc đổi được giữa ba chế độ (Gọn, Hiện khi rê, Ẩn) theo mã thiết lập `ui.scrollbar`. Kiểm bằng ca Playwright đo bề rộng thanh và bảng Nghiệm thu.

## Việc cần làm

1. **Kiểu thanh cuộn gọn** (mặc định, `thin`) ở lớp token, áp cho mọi vùng cuộn: rộng và cao 8 px; nền rãnh và góc trong suốt; không nút mũi tên; ngón cuộn bo tròn, viền trong suốt 2 px, màu chữ chính của chủ đề pha 26 %, rê 44 %, đang kéo màu nhấn pha 70 %. Màu lấy qua token đang có, không số màu cứng. Trình duyệt không có `::-webkit-scrollbar`: dự phòng `scrollbar-width: thin` và `scrollbar-color`.
2. **Ba chế độ trên gốc.** Thuộc tính `data-sb` nhận đúng ba giá trị của mã `ui.scrollbar`: `thin`, `hover`, `hide`; thêm hằng `SCROLLBARS` và hàm đặt chế độ vào `appearance.ts` (không đổi chữ ký `applyAppearance` đã có). Giá trị lạ thì dùng `thin`. `hover`: ngón cuộn trong suốt, hiện khi con trỏ hoặc tiêu điểm ở trong vùng cuộn; `hide`: không thanh, vẫn cuộn bằng bánh xe, bàn di, phím.
3. **Chế độ Tương phản của Windows** (`forced-colors: active`): cả ba chế độ giữ khe 8 px trên trục có cuộn, ngón luôn hiện bằng `CanvasText`. Tắt Tương phản áp lại lựa chọn đã giữ.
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

- [x] Kiểu thanh cuộn gọn và dự phòng
- [x] Ba chế độ, hàm đặt chế độ, Tương phản Windows
- [x] Catalog, ca Playwright, Bàn giao

## Nghiệm thu

- [x] Ca: `thin` → vùng cuộn mẫu có thanh rộng đúng 8 px (đo `offsetWidth − clientWidth` trừ viền), không nút mũi tên; mặc định khi chưa đặt là `thin`.
- [x] Ca: `hover` → thanh chiếm 8 px, ngón hiện khi rê hoặc có tiêu điểm. Rời vùng trong sang vùng ngoài chỉ ẩn ngón của vùng trong, đưa tiêu điểm vào vùng trong làm ngón hiện lại.
- [x] Ca: `hide` → bề rộng thanh 0, vẫn cuộn bằng bánh xe và bàn phím.
- [x] Ca: `forced-colors: active` → cả ba chế độ giữ khe 8 px và luôn hiện ngón bằng `CanvasText`, kể cả khi con trỏ và tiêu điểm ở ngoài. Tắt Tương phản áp lại chế độ đang chọn.
- [x] Ca: giá trị lạ → `thin`; đổi chế độ không tải lại trang.
- [ ] **Người kiểm:** chủ dự án xem năm chủ đề trên Windows (màu ngón cuộn đọc được, rê và kéo đúng); phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md). (chờ người kiểm)
  - Chuyển sang nợ hình (quyết định 16/12 của chủ dự án, [phien-code.md](../quy-trinh/phien-code.md) §1).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Điều khiển Thanh cuộn trong Cài đặt › Giao diện › Chung (phiếu trang Giao diện, chưa viết; canvas P10b chưa có dòng này); đọc và ghi thiết lập qua `cfg_local_*`; chữ `vi.json` của ba lựa chọn (đi cùng điều khiển); chỉnh bề rộng khác 8 px; đổi hợp đồng.

## Bàn giao

- Đã đọc 6/6 mục bước + 4/4 mục phiếu. Đọc thêm phiếu, API công khai của `Dropdown`, nhóm khóa `vi.json` và các ca catalog/thanh cuộn để xử lý góp ý. Tra #232 để xác định chỗ theo dõi CI Rust Windows.
- Phiên bản canvas đã dựng theo: A0 `1797323672-45cb`.
- Đã xong: ba chế độ áp cho viewport và vùng lồng nhau. Catalog dùng `Dropdown` của P-B07 cho năm chủ đề và gọi `t()` cho các nhãn. `vi.json` chỉ thêm khóa catalog theo góp ý. Ảnh thử có trên PR [#267](https://github.com/nguyenvanhoang0/Lilikan/pull/267).
- Kiểm: Playwright catalog/thanh cuộn đạt 17/17. Ca dropdown và `t()` đỏ trước sửa. Ca lồng nhau đỏ khi mô phỏng ngón trong hiện sai. Python và `cargo fmt` đạt. Cloud thiếu `glib-2.0` để chạy Rust toàn workspace. Xem CI trên PR.
- Tự kiểm §4: đã đọc quyết định TL vòng 1. Ca đỏ chạm đúng lỗi. Dùng lại bộ chọn và bản dịch chung. Đã đối chiếu hành vi trong phạm vi với nghiệm thu.
- Đã gộp: PR #267, mã `f96e520`, Hà Đạt vòng 2, CI 5/5. Còn mở: ca Người kiểm trên WebView2 nằm ở nợ hình; ca khóa kho chập chờn theo dõi ở [#232](https://github.com/nguyenvanhoang0/Lilikan/issues/232). Phiếu Cài đặt › Giao diện nối thiết lập.
- Tiêu hao: 2 phiên. Cloud thiếu số đo % hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh.

| Khối | Cha | Kích thước, token hoặc trạng thái |
|---|---|---|
| Rãnh, góc | Vùng cuộn, hai trục | 8 px, trong suốt |
| Ngón, nút | Rãnh | Bo 8 px, viền 2 px, `--color-text` 26/44%, `--color-accent` 70%, nút 0 px |
| Bộ chọn | Thanh công cụ Catalog | Gọn → Hiện khi rê → Ẩn, theo token điều khiển |
| Mẫu | Nội dung Catalog | Một vùng nhận tiêu điểm và tràn hai chiều, nền giấy |

**Chỗ lệch bản sao.** `data-sb` đặt trên `:root` để bao cả viewport. Theo TL vòng 1, Tương phản luôn hiện cả khe 8 px và ngón `CanvasText` ở ba chế độ. Khi tắt Tương phản, chế độ đã chọn áp lại ngay. Bộ chọn Thanh cuộn ở Catalog theo phiếu. Năm chủ đề dùng dropdown chung.

**Câu hỏi cho chủ dự án.** Khi làm trang Giao diện, lựa chọn Sáng riêng trong A0 có cần mã danh mục? Catalog dùng `sys` để thử Sáng khi hệ thống ở chế độ Sáng.
