# P-B06 · Thành phần cơ bản: nút, trường, danh sách, tab và các trạng thái

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B02](P-B02-bo-ui-chung.md) · **Mở khóa** [P-B03](P-B03-vo-app-thu-vien.md)

## Mục tiêu

`app/src/lib/ui/basic/`: nút (các vai trò, có icon, đang chạy), trường chữ, ô chọn, công tắc, danh sách có chọn, tab, trạng thái rỗng, lỗi, đang tải; mỗi thành phần có tệp `*.catalog.svelte`.

## Đọc

- [Hệ thiết kế](../thiet-ke/van-ban/He-thiet-ke.md) phần thành phần
- [Trạng thái](../thiet-ke/van-ban/Trang-thai.md)
- [L3 · Quy tắc bố cục](../thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md) phần tab
- Mục Hợp đồng của [P-B02](P-B02-bo-ui-chung.md)

## Phạm vi sửa

`app/src/lib/ui/basic/`

## Hợp đồng

Không đổi. Chỉ dùng biến token của P-B02.

## Dữ liệu

—

## Miền hỗ trợ
- Trong miền: các chủ đề P-B02 đã dựng (`sys`, `giay_am`, `dark`); bàn phím; cửa sổ thường và hẹp; lỗi là `AppError` theo `loi.toml` (MHT-03).
- Ngoài miền: chế độ tương phản cao của Windows chỉ cần không mất focus và không mất chữ, chưa cần màu riêng (đến phiếu vỏ).
- Đã chốt 05/12 ([Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) XII): ba chủ đề `sys`, `giay_am`, `dark`; thang khoảng cách 4–72 px; khóa dịch trong khối `ui.basic.*` của `vi.json` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5).

## Tiến độ

- [x] Nút, trường, ô chọn, công tắc
- [x] Danh sách có chọn, tab
- [x] Trạng thái rỗng, lỗi, đang tải
- [x] Tệp catalog cho từng thành phần

## Nghiệm thu

- [x] Bàn phím: Tab đi qua mọi thành phần; mũi tên đổi tab và mục danh sách; Space/Enter kích hoạt
- [x] Vòng focus thấy rõ ở cả 3 chủ đề
- [x] Trạng thái lỗi nhận một `AppError` và hiện theo `hien` trong `loi.toml`
- [x] `svelte-check` không cảnh báo a11y
- [ ] **Người kiểm:** ảnh chụp catalog các thành phần ở chủ đề sáng và tối (chờ người kiểm)
- [x] Mọi chữ hiện cho tác giả đi qua `t()` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5), khóa thêm vào `vi.json`
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm dropdown, dialog, menu (P-B07).

## Bàn giao

- **Người làm** claude (nguyenvanhoang0), nhánh `lam/P-B06-thanh-phan-co-ban`.
- **Commit** `6486bf3` nhận phiếu; `6fc5bc4` thành phần, catalog, khóa dịch, bộ thử; commit cuối nhánh điền mục này.
- **Đã làm** (`app/src/lib/ui/basic/`)
  - `Button`: vai trò `primary` (đích chính) và `secondary` theo He-thiet-ke; có biểu tượng; chỉ biểu tượng (nhãn thành `aria-label` và `title`); đang chạy (`aria-busy`, giữ focus, bỏ qua lần bấm, vòng chờ); tắt.
  - `TextField` (nhãn bền vững, dấu bắt buộc, giải thích và lỗi sát trường qua `aria-describedby`, `aria-invalid`), `Checkbox` (ô gốc), `Switch` (`role="switch"`).
  - `SelectableList` (`listbox`, một điểm dừng Tab, mũi tên lên/xuống, Home/End, đi vòng; Enter/Space hoặc bấm chuột mở mục) và `Tabs` (`tablist`, mũi tên trái/phải đổi tab ngay, Home/End; nhãn dài cắt cuối, `title` đủ tên). Phím dùng chung ở `roving.ts`, kiểu dữ liệu ở `types.ts`.
  - `EmptyState`, `LoadingState` (`role="status"`), `ErrorState`, `Spinner` (giảm chuyển động thì đứng yên).
  - `ErrorState` nhận giá trị lỗi, kiểm bằng `isAppError` sinh sẵn ở `bridge/gen` (MHT-03: ngoài danh mục coi là `internal.bug`), hiện theo `presentation` sinh từ `hien`: `inline` dòng cảnh báo, `banner` khung cảnh báo, `toast` thẻ `role="status"` (nơi dùng đặt vị trí), `dialog` hiện như `banner` (câu hỏi 2). "Thử lại" chỉ khi mã có `retry` và nơi gọi truyền `onretry`; "Xem chi tiết" khi có `ondetails`.
  - Mỗi thành phần một tệp `*.catalog.svelte`; chỉ dùng biến token P-B02; vòng focus bằng `outline` để còn thấy ở tương phản cao.
  - 33 khóa trong khối `ui.basic.*` cuối `vi.json`, xếp theo chữ.
- **Kiểm đã chạy** (cục bộ, Linux)
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` đạt; `cargo test` 118 đạt; `kiem_tra.py` Đạt 1860 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 111 · Lỗi 0; `check_generated_ts.py` khớp.
  - `pnpm run check` 0 lỗi, 0 cảnh báo (gồm a11y); `lint`, `format:check`, `build` đạt.
  - Playwright `tests/basic.spec.js` 12/12: Tab qua mọi thành phần; mũi tên ở tab và danh sách; Space/Enter ở nút, nút đang chạy, công tắc, ô chọn, mục danh sách; vòng focus ≥ 2 px, tương phản ≥ 3 : 1 với nền và giấy ở `sys` (Windows sáng và tối), `giay_am`, `dark`; tương phản cao giữ focus và chữ; lỗi theo `hien` của `loi.toml` và ca ngoài danh mục; không thiếu khóa dịch; khối khóa `ui.basic.*`; cửa sổ 360 px không tràn ngang. Đã thử làm hỏng (bỏ viền focus của Switch, mũi tên không đi tới): bộ thử đỏ đúng chỗ.
  - Toàn bộ Playwright `--repeat-each 2`: 114 đạt, 2 hỏng ở `catalog.spec.js` "applies theme and layout style changes without reloading" (của P-B02): đọc `.catalog` trước khi trang dựng xong. Trên `main` không có thay đổi của phiếu này cũng hỏng 1/6 lần; không sửa vì ngoài phạm vi (câu hỏi 6).
- **Câu hỏi cho chủ dự án**
  1. Sửa ngoài `app/src/lib/ui/basic/`: `app/src/lib/i18n/vi.json` (khối `ui.basic.*`, phiếu yêu cầu) và `app/tests/basic.spec.js` (Playwright chỉ chạy trong `app/tests/`).
  2. `hien = "dialog"`: hộp thoại thuộc P-B07, nên `ErrorState` tạm hiện mức này như `banner` (`role="alert"`) để lỗi luôn thấy được. P-B07 hoặc P-B03 có nối sang hộp thoại không?
  3. Câu báo lỗi: `ErrorState` nhận câu theo ngữ cảnh từ nơi gọi, bỏ trống dùng câu chung `ui.basic.error_state.message`. Không dùng khối `loi.*` có sẵn vì các câu đó viết riêng cho màn hình thử kho. Có cần khối câu theo mã lỗi dùng chung không, và thuộc phiếu nào?
  4. Nghiệm thu ghi "Space/Enter kích hoạt": ô chọn gốc chỉ nhận Space nên đã thêm Enter; công tắc là nút nên nhận cả hai. Windows thường không cho Enter bật ô chọn: giữ hay bỏ?
  5. Nhãn tab dài cắt ở cuối kèm chú giải. L3 §6 nói "cắt giữa" cho tab soạn thảo; cắt giữa cần đo chữ, để phiếu vỏ nhiều tab làm?
  6. Bộ thử chập chờn của P-B02 ở câu kiểm trên: sửa bằng phiếu TL nhỏ (chờ `.catalog` hiện trước khi đọc).
  7. Ảnh chụp: ba ảnh catalog (Giấy ấm, Tối, cửa sổ 360 px) đã chụp cục bộ nhưng không đính được vào PR từ phiên này; ca Người kiểm vẫn cần ảnh chụp trên Windows.
  8. Bộ thử Playwright trên CI hỏng ở lần nạp trang đầu (mục Đang vướng): sửa cấu hình Vite hoặc phần chờ trang chung bằng phiếu TL hay trong phiếu này?
- **Miền hỗ trợ** MHT-03 (giá trị lỗi ngoài danh mục coi là `internal.bug`, có bộ thử). Tương phản cao của Windows ngoài miền: chỉ kiểm không mất focus, không mất chữ.
- **CI** PR nguyenvanhoang0/Lilikan#43 (nháp). Lõi Rust (ubuntu, windows) và Hợp đồng đạt. **Giao diện (ubuntu, windows) hỏng** ở bộ thử vòng focus của `tests/basic.spec.js`, CI nay chạy Playwright (P-C06).
- **Đang vướng** (dừng theo quy tắc: cùng một lỗi đã sửa ba vòng)
  - Cục bộ `tests/basic.spec.js` đạt ổn định (`--repeat-each 4 --workers 4`: 48/48). Trên CI, "shows a visible focus ring" hỏng ở ca chạy đầu, mỗi lần một chủ đề khác nhau.
  - Ba vòng đã thử: (1) focus bằng script sau phím Shift: CI báo `:focus-visible` sai; (2) lùi một bước rồi Tab: CI báo trang `inactive`; (3) ép `:focus-visible` qua DevTools `CSS.forcePseudoState`, có lấy lại nút: CI báo `Could not find node with given id` (`4fca967`, `0eb27af`, `73e578d`).
  - Giả thuyết chưa kiểm: trên CI trang tải lại một lần ngay sau khi mở (Vite tối ưu thư viện ở lần nạp đầu của checkout mới), làm cũ nút DevTools và mất focus cửa sổ. Bộ thử `catalog.spec.js` của P-B02 hỏng cùng kiểu trên windows ở `73e578d` (đọc `.catalog` trước khi trang dựng xong), nên nhiều khả năng là chung một nguyên nhân. Nếu đúng, cách sửa là cấu hình `optimizeDeps` của Vite hoặc chờ trang ổn định trong bộ thử dùng chung, ngoài phạm vi phiếu này: cần chủ dự án quyết định (câu hỏi 8).

- **Còn mở** Câu hỏi 1–8; ca Người kiểm; CI Giao diện hỏng (mục Đang vướng).
- **Phiếu kế** P-B03 (cần thêm P-B07, P-D01).
- **Hạn mức đã dùng** Không đo được trong phiên.
