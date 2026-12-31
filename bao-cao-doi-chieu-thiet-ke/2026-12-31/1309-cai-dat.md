# Đối chiếu giao diện · Cài đặt chung · 31/12/2026 13:09 (UTC+07:00)

- **Main** 110cfc3913a8a29db33d70cc7482e701ccc03a85
- **Chuẩn dùng** theo bản sao: A22 mục 2, 6, 7; Cài đặt của A0; P10b cho nguyên tắc chung. Canvas gốc nay là `1798684671-ae2a`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, bộ dữ liệu mẫu. Lượt hai của màn này.
  - 1440 × 900 và 1100 × 900; thêm 1366 × 768, 1100 × 600. Sáng, Tối cho cả trang; hộp giấy phép ở năm chủ đề; Tương phản cao mô phỏng bằng `forced-colors`.
  - Ba nhóm Giao diện, Phím tắt, Trợ giúp; kho đủ dữ liệu, kho rỗng, kho chỉ đọc; tải danh sách giấy phép chậm và lỗi. `?sample=error` không đổi gì ở màn này.
  - Menu Chủ đề, Nhóm lệnh; bốn nút «?»; ô tìm với 13 câu; ba hộp ở Trợ giúp và toàn văn một giấy phép. Tab hết một vòng, mũi tên, Enter, Esc, chỗ con trỏ về.
  - Đổi Chủ đề, Liền khung, mục trên thanh trạng thái rồi về Soạn thảo; tải lại trang.
- **Chưa xem** Windows/WebView2; đọc và lưu thiết lập lỗi (lượt 30/12 đã xem, lượt này không mở lại); bên trong nhóm Dữ liệu (mục soát riêng); nhóm Soạn thảo (P-E57 chưa làm).
- **Tóm tắt** Không có lệch nặng mới; đáng sửa nhất là ở Tương phản cao, cột trái không cho biết đang ở nhóm nào. 🔴 0 · 🟠 0 · 🟡 3. Phần nặng của màn vẫn là các mục cũ, chờ P-F33.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/settings-general/` nếu không ghi khác. «HTML» là `docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-350 · 🟡 · Tương phản cao: cột trái không cho biết đang ở nhóm nào

- **Thiết kế** HTML dòng 129: nhóm đang mở có nền riêng và vạch màu nhấn 3 px bên trái. A0 dòng «Chủ đề»: chế độ Tương phản của Windows luôn được ưu tiên.
- **App** `SettingsGeneral.svelte:311` chỉ dùng nền và `box-shadow`, cả hai mất ở Tương phản cao. Đo ở ba nhóm: `box-shadow: none`, viền 0 px, cùng độ đậm chữ; nhóm đang mở và ba nhóm kia trông giống hệt nhau. Rê chuột (dòng 306) cũng không đổi gì.
- **Cách thấy lại** Mô phỏng `forced-colors: active`, bấm «Trợ giúp», nhìn cột trái. Tiêu đề lớn bên phải vẫn cho biết nhóm, nên để mức 🟡.
- **Đề xuất** Trong `@media (forced-colors: active)`: nhóm đang mở có `outline` hoặc vạch trái màu `Highlight`; rê chuột có viền 1 px. Nên vào P-F42, cùng các hàng 2 đến 2i.
- **Phiếu đã dựng** P-B77, P-E03. P-F33 chỉ nhắc Tương phản cao ở ô Người kiểm; P-F42 chưa kể cột này.

### HD-351 · 🟡 · Danh sách giấy phép 362 mục không có cách tìm

- **Thiết kế** A22 không vẽ danh sách này (cả hai nút cùng mở hộp giấy phép phông), nên đây là chỗ bảng còn thiếu: **nên vẽ thêm vào A22**. B4 dòng 205 đã đặt lệ «trên 7 mục có ô lọc» cho danh sách thả xuống.
- **App** `HelpGroup.svelte:129`: 362 mục, mỗi hàng 39 px, trong khung 312 px, tức thấy 8 hàng một lúc. Không có ô lọc; gõ «tauri» khi đang ở danh sách thì vẫn đứng ở «acorn» (`SelectableList.svelte:45` chỉ nhận mũi tên, Home, End, Enter, Space). Page Down cuộn danh sách nhưng mục đang chọn vẫn ở đầu.
  - Muốn tới Tauri là hàng 248, Svelte hàng 242, SQLite hàng 236: đúng những tên P-C39 nêu ở Mục tiêu.
  - Chữ lùi 48 px so với mép hàng vì cột dấu đầu hàng để trống; nợ hình P-C39 đã ghi chỗ này là chưa đối chiếu.
- **Đề xuất** Thêm ô lọc theo tên phía trên danh sách, bỏ cột trống. P-F70 Phần 3 đang sửa đúng hộp này nên vào đó.
- **Phiếu đã dựng** P-C39. P-F70 Phần 3 chưa kể việc này.

### HD-352 · 🟡 · Hai câu nói điều màn không có

- **Thanh trạng thái** Chú giải «?» ghi «Ngôn ngữ khi Truyện có từ 2 ngôn ngữ» (`vi.json:162`), nhưng mười ô bên dưới không có ô Ngôn ngữ: P-E26 đã ẩn mục chưa có nguồn số liệu (`resume/status.ts`, `UNSOURCED_ITEMS`). A0 dòng 4593 có câu này vì A0 có ô đó.
- **Kho chỉ đọc** Dải trên ghi «các thiết lập của kho chưa đổi được», ngay dưới tiêu đề lại ghi «Thay đổi áp dụng ngay cho kho đang mở trên máy này.» (`SettingsGeneral.svelte:201`). Câu này là của app, A22 không có.
- **Đề xuất** Bỏ vế Ngôn ngữ khi mục đó đang ẩn; ẩn câu dẫn của nhóm Giao diện khi kho chỉ đọc. Nên vào P-F33.
- **Phiếu đã dựng** P-E03, P-E26.

## Đã khớp

- **Khung:** tiêu đề «Cài đặt» 30 px phông Source Serif; khối, dòng, nút «?» và điều khiển bên phải đúng thứ tự A22; không cuộn ngang ở 1100 px, kể cả với câu tìm 70 ký tự.
- **Chủ đề:** sáu lựa chọn, đổi là thấy ngay, con trỏ về nút; về Soạn thảo và tải lại trang vẫn giữ.
- **Khoảng cách giữa các khung** (dòng mới từ P-F10): chọn «Liền khung» thì hai khung cách nhau một đường kẻ; tải lại vẫn giữ. Chữ và chú giải theo A0, bỏ câu nói số px.
- **Mục trên thanh trạng thái, Số mục mỗi trang:** bật Số ký tự, Độ dài, Lần sao lưu thì hiện ngay ở thanh; chọn 12 thì kệ Truyện ghi «12 mục», 3 trang.
- **Phím tắt:** lọc không dấu, lọc theo phím, câu báo không khớp; số «11 lệnh» là tổng, giống cách đếm của A22.
- **Giấy phép phần mềm:** mũi tên, Home, End, Enter mở toàn văn, «Về danh sách» trả con trỏ đúng mục, Esc về nút «Xem danh sách». Năm chủ đề: chữ từ 11,3 : 1, số phiên bản từ 4,5 : 1, vòng focus từ 4,8 : 1.
- **Kho chỉ đọc:** điều khiển mờ và không nhận Tab, nút «?» vẫn đọc được, Trợ giúp vẫn mở.
- **Nợ hình:** P-C39 đã xem trên Chromium danh sách, toàn văn, «Về danh sách», năm chủ đề: khớp Hợp đồng của phiếu, trừ cột trống (HD-351). Còn Windows.
- **Đã có phiếu, không ghi:** «Thử lại» ở hộp giấy phép xong thì focus về `body` (P-F70 Phần 3 việc 6; đã thấy lại); chữ «và Ảnh» trong «Bắt đầu với Lilikan», phiên bản, Thư viện chức năng (P-F70); hộp mở với con trỏ ở nút × và dấu × mất ở Tương phản cao, màu dải chỉ đọc (P-F42); F6 (P-F33); nhóm Soạn thảo (P-E57).
- **Đã chốt khác thiết kế, không ghi:** không có Ngôn ngữ, múi giờ, chuyển động (HD-111); Phím tắt chỉ để xem, chữ ở nút «Trở lại» (P-E03); dòng Khoảng cách khóa khi kho chỉ đọc, đổi được ở menu Bố cục (P-F10).

## Mục cũ của màn này

- **Đã sửa** HD-106 (P-C39, #1366): hộp hiện 362 mục, có Tauri, Svelte, Tiptap, SQLite.
- **Sửa một phần** HD-110: màu chữ nay theo chủ đề (`rgb(32, 48, 42)` ở Sáng). Còn cỡ 16 px ở tên nhóm, tên dòng, câu dẫn, ô tìm; lề phải 16 px; phím cách mép dòng 124 px. Thêm một hậu quả: chữ gợi ý ở ô tìm cần 185 px mà ô chỉ có 145 px, nên hiện cụt «Tìm cài đặt, ví dụ “phím».
- **Còn, chờ P-F33** (phiếu này chờ P-E57):
  - HD-102: «sao lưu», «phục hồi», «xuất markdown», «ctrl+b», «tối», «màu», thêm «liền» đều ra «Không có thiết lập khớp».
  - HD-103: sau Ctrl+, gõ chữ thì ô tìm vẫn trống; Enter và ↓ trong ô tìm không làm gì.
  - HD-104: danh sách nay 11 lệnh, thêm Ctrl+Shift+F; mười phím nêu lần trước vẫn thiếu.
  - HD-105: vòng focus vẫn cùng màu nền ô đang chọn (`rgb(50, 95, 75)` ở Sáng, `rgb(171, 210, 184)` ở Tối).
  - HD-107: đổi sang Ngà không có dấu, nút ↺ hay thông báo. HD-108: Esc vẫn ở Cài đặt.
  - HD-109: ở 1366 × 768 và 1100 × 600, nút «Trở lại» ở y 845, dưới mép cửa sổ; cuộn hết trang thì tiêu đề «Cài đặt» ở y −61 và −229.
- **Bỏ** HD-111 (TL chốt 30/12).
