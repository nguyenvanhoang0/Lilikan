# P-B40 · Màu thanh điều hướng, dải tiêu đề và toast theo chủ đề

- **Tạo lúc** 2026-12-16 15:50 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/lib/ui/token/tokens.css` (bộ màu thanh của năm chủ đề), `app/src/app/Navbar.svelte`, `app/src/app/TitleBar.svelte`, `app/tests/`, [A1.2 mục 5](../thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md) và [README thiết kế](../thiet-ke/README.md) mục «16/12 chiều» (nguồn thiết kế).
- **Bản sửa của** Không có. Cập nhật phần mã giao diện đã gộp ở [P-B02](P-B02-bo-ui-chung.md) cho khớp quyết định 16/12 của chủ dự án: kiểu thanh đi kèm chủ đề, không có thiết lập chọn riêng.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — (P-B02 đã gộp); **Mở khóa** các màn dùng toast và nút chính theo chủ đề (chưa viết)

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B40`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 230–235 | 230–235 | 185 |
| 2 | `app/src/lib/ui/token/tokens.css` | dòng 63–247 | 63–247 | 552 |
| 3 | `app/src/app/TitleBar.svelte` | dòng 128–143 | 128–143 | 65 |

Ngoài bảng: `app/src/app/Navbar.svelte` dòng 108–135 (nền, chữ, logo); `docs/thiet-ke/README.md` mục «16/12 chiều · … thanh theo chủ đề»; `app/src/lib/ui/catalog/` để xem thanh ở năm chủ đề.

## Mục tiêu

Mỗi chủ đề mang sẵn bộ màu thanh điều hướng, dải tiêu đề cửa sổ, logo và toast của mình, đúng bảng dưới; đổi chủ đề là đổi luôn thanh, không thêm thiết lập nào. Kiểm bằng ca Playwright đọc màu tính ra và tỉ lệ tương phản.

## Việc cần làm

1. **Bảng màu theo chủ đề** (TL 16/12: chữ thanh của Ngà đổi `#5F6F62` → `#5C6C5F` vì bản canvas chỉ đạt 4,43 : 1; canvas cần sửa theo) (lấy từ bộ `TOKENS` của A0 phiên bản canvas `1797408574-7b73`; ánh xạ `sys`=Sáng và Tối theo hệ thống, `giay_am`=Giấy ấm, `nga`=Ngà, `dong_co`=Đồng cỏ, `dark`=Tối):

   | Chủ đề | Thanh (`--color-rail`) | Chữ thanh | Mục đang mở | Chữ mục mở | Nền logo | Chữ logo | Đường kẻ thanh | Toast | Chữ toast |
   |---|---|---|---|---|---|---|---|---|---|
   | Sáng (`sys`) | `#233D32` | `rgb(235 242 230 / .82)` | `rgb(210 231 201 / .22)` | `#FFFFFF` | `rgb(255 255 255 / .09)` | `#F3EFE3` | trong suốt | `#233D32` | `#FFFFFF` |
   | Giấy ấm | `#EAE1CC` | `#5C6558` | `#3C624F` | `#FFFFFF` | `#3C624F` | `#FFFFFF` | `rgb(44 51 42 / .09)` | `#2C332A` | `#FFFAEE` |
   | Ngà | `#EFEADA` | `#5C6C5F` | `#3E6B56` | `#FFFFFF` | `#3E6B56` | `#FFFFFF` | `rgb(50 74 57 / .09)` | `#26382C` | `#FFFCF4` |
   | Đồng cỏ | `#DEE8D7` | `#56655C` | `#3E6B56` | `#FFFFFF` | `#3E6B56` | `#FFFFFF` | `rgb(36 49 43 / .09)` | `#24312B` | `#FCFAF4` |
   | Tối (`dark`, và `sys` khi hệ thống Tối) | `#12231C` | `rgb(231 239 232 / .84)` | `rgb(231 239 232 / .2)` | `#FFFFFF` | `rgb(255 255 255 / .07)` | `#F3EFE3` | trong suốt | `#ABD2B8` | `#12231C` |

2. **Token.** Giữ `--color-rail`, `--color-rail-text`, `--color-rail-active` đã có (đổi giá trị theo bảng); thêm `--color-rail-active-text`, `--color-logo-bg`, `--color-logo-text`, `--color-rail-line`, `--color-toast`, `--color-on-toast`. Không dùng tên của canvas (`--rail`…). Không thêm `--tbar`: quy tắc A1.2 «dải tiêu đề luôn cùng màu với thanh» thỏa bằng cách dải tiêu đề dùng đúng `--color-rail` và `--color-rail-text`. Màu mới nằm trong `tokens.css`, không số màu cứng ở `.svelte`.
3. **Áp vào vỏ.** Navbar và TitleBar dùng token mới: mục đang mở đổi nền và chữ theo cột «Mục đang mở», logo theo hai cột logo, đường kẻ 1 px ở mép thanh phía vùng trang (`--color-rail-line`; thanh dọc kẻ mép phải, trên kẻ mép dưới, dưới kẻ mép trên). Mục đang mở vẫn phân biệt bằng nền và hình ô bo góc, không chỉ bằng màu. Các vỏ khác đang dùng `--color-rail*` (`VaultGate`, `IncidentOpening`, `IncidentWindow`) giữ hiển thị đọc được ở cả năm chủ đề.
4. **Nút đóng cửa sổ.** Đưa `--frame-close` (và hai màu nhấn, rê) đang ghi cứng trong `TitleBar.svelte` vào `tokens.css` (nợ hình P-B23).
5. **Toast.** Chỉ khai token `--color-toast` và `--color-on-toast` để các phiếu màn sau dùng; chưa có thành phần toast thì không dựng.
6. **Tương phản cao Windows** (`forced-colors: active`): thanh, dải tiêu đề, mục đang mở dùng màu hệ thống (`Canvas`, `ButtonText`, `Highlight`), không theo bảng.
7. **Catalog.** Thêm mẫu thanh ngang và thanh dọc (mục thường, mục đang mở, logo) hiện ở năm chủ đề.

Ví dụ: chủ đề Giấy ấm → thanh `#EAE1CC`, chữ `#5C6558`, mục đang mở nền `#3C624F` chữ trắng; đổi sang Tối → thanh `#12231C` ngay, không tải lại trang.

## Phạm vi sửa

`app/src/lib/ui/token/tokens.css`, `app/src/app/Navbar.svelte`, `app/src/app/TitleBar.svelte` (và vỏ khác chỉ khi chữ hoặc nền hiện sai; ghi lý do trong PR), `app/src/lib/ui/catalog/`, `app/tests/`. Không chạm `src-tauri/`, `crates/`, `docs/phat-trien/`.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu, schema hay mã thiết lập. **Không** có mã thiết lập kiểu thanh (quyết định 16/12): Cài đặt không có điều khiển này.

## Dữ liệu

Không migration, không bảng mới.

## Miền hỗ trợ

- Trong miền: WebView2 trên Windows 10 và 11; năm chủ đề; `sys` theo `prefers-color-scheme`; chế độ Tương phản của Windows; bốn vị trí Navbar được kiểm trong catalog. Vỏ thật đặt thanh bên trái theo quyết định TL trên PR #355.
- **Ngoài miền:** thành phần toast thật; màu thanh của các màn chưa dựng; thanh trên hệ điều hành khác Windows (chỉ cần không vỡ); đo hiệu năng.

## Tiến độ

- [x] Bảng màu và token trong `tokens.css`
- [x] Navbar, TitleBar, vỏ khác, Tương phản cao
- [x] Catalog, ca Playwright, Bàn giao

## Nghiệm thu

- [x] Ca: với mỗi chủ đề trong năm, màu nền thanh điều hướng tính ra bằng bảng và dải tiêu đề cùng màu với thanh.
- [x] Ca: ở cả năm chủ đề, tính trên màu tính ra của trang: chữ thanh ≥ 4,5 : 1 và biểu tượng ≥ 3 : 1 trên nền tương ứng, cả khi rê mục thường; chữ và biểu tượng của mục đang mở trên **nền mục đang mở** ≥ 4,5 : 1. Nền mục đang mở so với nền thanh không đo (Sáng, Tối chỉ khoảng 1,8 : 1); mục đang mở được phân biệt bằng hình theo ca kế.
- [x] Ca: mục đang mở khác mục thường cả về nền lẫn hình (bo góc), không chỉ màu.
- [x] Ca: `sys` theo hệ thống Sáng ra thanh Sáng, hệ thống Tối ra thanh Tối; đổi chủ đề không tải lại trang.
- [x] Ca: `forced-colors: active` → thanh, dải tiêu đề và mục đang mở dùng màu hệ thống.
- [x] Ca: cả bốn vị trí thanh điều hướng có đường kẻ đúng mép phía vùng trang ở chủ đề có đường kẻ, và không kẻ ở Sáng, Tối.
- [ ] **Người kiểm:** chủ dự án xem năm chủ đề trên Windows (thanh, dải tiêu đề, logo hài hòa với nền); phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md), không chặn `xong` ([phien-code.md](../quy-trinh/phien-code.md) §1). Chuyển sang nợ hình (quyết định 16/12 của chủ dự án, phien-code.md §1).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Thiết lập chọn kiểu thanh; thành phần toast; màu thanh ở các bảng chưa dựng; màn Soạn thảo (N7) và menu nổi; đổi hợp đồng.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 3/3 mục phiếu. Xem thêm `duyet-pr.md` §1 và log Rust Windows của PR và `main` để đối chiếu lỗi chặn vòng 2.
- **Đã xong** Rebase lên `f714594`. `git range-diff` xác nhận nội dung sáu bản vá P-B40 giữ nguyên. Bản sửa tương phản khi rê sau rebase là `07f2b9a`. [Ảnh catalog Giấy ấm](../../app/tests/fixtures/p-b40/warm-catalog.png).
- **Kiểm** Ca `legible at rest and on hover` đã đỏ trên `d2a426c` ở 4,00/4,03/4,16 : 1 và xanh ở 8,57/9,00/9,17 : 1. Sau rebase, Rust fmt/clippy/test, SQLite, hợp đồng, `tools/check_*.py`, check/lint/format, Node 149/149 và Playwright liên quan 40/40 đều đạt. [CI của PR](https://github.com/nguyenvanhoang0/Lilikan/pull/355/checks).
- **Đã gộp** PR #355 (`085dd99`), lethihaha Đạt vòng 3 trên `f70e8d5`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50214091118).
- **Còn mở** Rust Windows trên `main` tại `f714594` tái hiện B17 hết hạn 15 giây chờ `job-ready` và B33 hết giờ ở `close-busy` mẫu 1. Theo dõi B17 ở [#327](https://github.com/nguyenvanhoang0/Lilikan/issues/327). Chủ dự án xem hình trên WebView2 theo [nợ hình](../phat-trien/Lilikan-No-hinh.md). [Log CI của `main`](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50211835296/job/154858014110)
- **Tiêu hao** 3 phiên. Cloud thiếu số đo hạn mức 5 giờ và đỉnh ngữ cảnh.

### Bảng khối

| Khối | Cha | Hình và token chính |
|---|---|---|
| Thanh điều hướng | Vỏ cạnh trang | Kẻ 1 px sát trang · `--color-rail-line` |
| Logo | Đầu thanh | 38 × 38 px, bo 11 px · `--color-logo-*` |
| Các mục, khoảng giãn, Cài đặt | Thanh điều hướng | Giữ thứ tự A0. Ô đang mở bo 12 px · `--color-rail-active*` |
| Dải tiêu đề | Hàng trên của vỏ | Cao 36 px · dùng cùng token thanh |
| Logo, tiêu đề, trạng thái lưu | Dải tiêu đề | Logo 22 px, ẩn khi thanh bên trái. Trạng thái lưu lấy màu mục đang mở |
| Khoảng kéo và ba nút | Cuối dải tiêu đề | Vùng bấm 44 × 36 px · `--frame-close*` |

### Chỗ lệch bản sao

A0/A19 bản `1797472615-e7f8`, bộ màu chốt từ `1797408574-7b73`. Chữ thanh Ngà dùng `#5C6C5F` theo TL. A0 có nhiều cỡ thanh và đặt nhãn dưới biểu tượng ở cỡ lớn. Phiếu đổi màu nên giữ cỡ và nhãn bên cạnh của P-B03. Catalog hiện bốn phía, vỏ hiện gắn thanh trái.

**Quyết định TL** Ba vị trí còn lại giao phiếu tiếp nối vỏ P-B03. [Quyết định trên PR #355](https://github.com/nguyenvanhoang0/Lilikan/pull/355#issuecomment-7810460944).
