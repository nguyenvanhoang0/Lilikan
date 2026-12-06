# P-B06 · Thành phần cơ bản: nút, trường, danh sách, tab và các trạng thái

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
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
- **Commit** (sau rebase lên `main` ngày 06/12) `21c48e5` nhận phiếu; `1a44d11` thành phần, catalog, khóa dịch, bộ thử; `a089b79` Bàn giao; `a41a43f`, `c82986d`, `c114230` ba vòng thử vá bộ thử vòng focus; `697a917` ghi chỗ vướng; `66cbf6f` sửa sau duyệt vòng 1; commit cuối nhánh điền mục này.
- **Đã làm** (`app/src/lib/ui/basic/`)
  - `Button`: vai trò `primary` (đích chính) và `secondary` theo He-thiet-ke; có biểu tượng; chỉ biểu tượng (nhãn thành `aria-label` và `title`); đang chạy (`aria-busy`, giữ focus, bỏ qua lần bấm, vòng chờ); tắt.
  - `TextField` (nhãn bền vững, dấu bắt buộc, giải thích và lỗi sát trường qua `aria-describedby`, `aria-invalid`), `Checkbox` (ô gốc, chỉ Space), `Switch` (`role="switch"`).
  - `SelectableList` (`listbox`, một điểm dừng Tab, mũi tên lên/xuống, Home/End, đi vòng; Enter/Space hoặc bấm chuột mở mục) và `Tabs` (`tablist`, mũi tên trái/phải đổi tab ngay, Home/End; nhãn dài cắt cuối, `title` đủ tên; tab đang chọn biến mất thì chọn tab kề, hết tab thì không có `tabpanel`). Phím dùng chung ở `roving.ts`, kiểu dữ liệu ở `types.ts`.
  - `EmptyState`, `LoadingState` (`role="status"`), `ErrorState`, `Spinner` (giảm chuyển động thì đứng yên).
  - `ErrorState` nhận giá trị lỗi, kiểm bằng `isAppError` sinh sẵn ở `bridge/gen` (MHT-03: ngoài danh mục coi là `internal.bug`), hiện theo `presentation` sinh từ `hien`: `inline` dòng cảnh báo, `banner` khung cảnh báo, `toast` thẻ `role="status"` (nơi dùng đặt vị trí), `dialog` tạm hiện như `banner`, ráp với hộp thoại P-B07 ở nơi dùng (P-B03, P-B05). Câu mặc định theo khóa `loi.<code>`, nơi gọi ghi đè bằng câu theo ngữ cảnh; mã chưa có khóa thì dùng câu chung. "Thử lại" chỉ khi mã có `retry` và nơi gọi truyền `onretry`; "Xem chi tiết" khi có `ondetails`.
  - Mỗi thành phần một tệp `*.catalog.svelte`; chỉ dùng biến token P-B02; vòng focus bằng `outline` để còn thấy ở tương phản cao.
  - 36 khóa trong khối `ui.basic.*` cuối `vi.json`, xếp theo chữ.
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
  8. Bộ thử Playwright trên CI hỏng ở lần nạp trang đầu: đã xử lý ở mục Sửa sau duyệt vòng 1 (B06-1).
- **Miền hỗ trợ** MHT-03 (giá trị lỗi ngoài danh mục coi là `internal.bug`, có bộ thử). Tương phản cao của Windows ngoài miền: chỉ kiểm không mất focus, không mất chữ.
- **Sửa sau duyệt vòng 1** (duyệt commit `6062213`; quyết định chủ dự án 06/12 trên PR). Commit `66cbf6f`.
  - **B06-1 (Chặn) · Bất biến của phép đo vòng focus** (phien-code.md §6): I1 đo đúng phần tử đang hiển thị, tìm lại ở mỗi lần thử; I2 phần tử bị thay giữa lúc đo (catalog dựng lại khi bộ thử khác tạo tệp catalog, Vite cập nhật nóng) không làm hỏng phép đo hay bước dọn; I3 số đo đọc trên chính phần tử đã ép `:focus-visible`. Bộ thử hồi quy "measures the focus ring when the catalog re-renders mid-measure" thay nút bằng bản sao ngay lúc trang đọc kiểu đã tính.
  - **Đỏ trước khi sửa** (`npx playwright test tests/basic.spec.js`, bộ thử mới trên mã `6062213`): 6 hỏng, 9 đạt. B06-1 hỏng đúng lỗi của CI `CSS.forcePseudoState: Could not find node with given id`; Q3 ô chọn đổi khi Enter; Q2 ca dialog và câu mặc định; Q4 hai ca đóng tab; ca Tab đếm thêm nút đóng tab mới của catalog.
  - **Sửa**: `focusRing` đánh dấu mới qua locator ở mỗi lần thử, đo bằng `Runtime.callFunctionOn` trên chính phần tử đã ép, phần tử đã rời trang thì đo lại; bước dọn bỏ qua phần tử đã bị thay. Q2: câu mặc định `loi.<code>`, ca thử đổi tên "routes each AppError by loi.toml, dialog as a temporary banner", ca dialog dùng `vault.not_found` và kiểm không có `role="dialog"`. Q3: bỏ Enter ở `Checkbox`. Q4: `Tabs` chọn tab kề (bên phải, hết thì bên trái), cập nhật `bind:selected`, chuyển focus khi focus đang trong `Tabs`; catalog có nút đóng tab và phím Delete trên tab để kiểm.
  - **Xanh sau khi sửa**: `tests/basic.spec.js` 15/15, `--repeat-each 3 --workers 4` 45/45. Toàn bộ Playwright `--workers 2 --repeat-each 3` (cấu hình như CI, có bộ thử tạo tệp catalog của P-B02 chạy song song): 182 đạt, 1 hỏng ở `catalog.spec.js` "applies theme and layout style changes without reloading" của P-B02, giao phiếu P-B08 theo quyết định Q1.
  - **Kiểm khác**: `cargo test` 124 đạt; `kiem_tra.py` Đạt 1864 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 112 · Lỗi 0; `check_generated_ts.py` khớp; `pnpm run check` 0 lỗi 0 cảnh báo, `lint`, `format:check`, `build`, `git diff --check` đạt.
  - **Câu hỏi 1–8 đã có trả lời** (06/12): Q1 lỗi `.catalog` thuộc P-B08, CI chỉ đỏ ở ca đó thì chạy lại job; Q2 câu mặc định `loi.<code>`, ráp hộp thoại ở P-B03/P-B05; Q3 ô chọn chỉ Space, công tắc Space và Enter, nút cả hai; Q4 như mục Sửa. Câu 1, 5, 7 của vòng đầu giữ như ghi chú cho nơi dùng; câu 8 (CI) thay bằng mục này.
  - **Nên sửa chuyển phiếu TL dọn dẹp của đợt** (theo người duyệt): chú giải nhìn thấy khi dùng Tab cho nút biểu tượng và tab, cắt giữa cho tab soạn thảo (P-B03 và vỏ tab); `ErrorState` gắn `fields` của `input.invalid` vào `TextField` khi nối; phân biệt bật/tắt của `Switch` ở tương phản cao (phiếu vỏ); `16rem` và cỡ biểu tượng `19` trong catalog dùng token; dùng chung phép đo tương phản với `catalog.spec.js` và đo trên nền thực của trạng thái (hàng đang chọn).
  - **Câu hỏi mới**: 9. Mã lỗi chưa có khóa `loi.<code>` (19/22 mã) hiện câu chung `ui.basic.error_state.message` và cảnh báo thiếu khóa khi dev; các câu `loi.*` hiện có viết cho màn hình thử kho. Viết đủ khối `loi.*` ở phiếu nào?
- **CI** commit `dea7995`: 5/5 check đạt (Lõi Rust và Giao diện trên ubuntu-latest, windows-latest; Hợp đồng dữ liệu và giao tiếp). Giao diện Windows chạy Playwright 61/61 đạt. Giao diện Ubuntu lần đầu hỏng ở bước `actions/setup-node` (`manifest.filter is not a function`, trước khi chạy bộ thử); chạy lại job thì đạt.
- **Còn mở** Câu hỏi 9; ca Người kiểm; mục Nên sửa ở phiếu TL; lỗi `.catalog` ở P-B08.
- **Phiếu kế** P-B03 (cần thêm P-B07, P-D01).
- **Hạn mức đã dùng** Không đo được trong phiên.
