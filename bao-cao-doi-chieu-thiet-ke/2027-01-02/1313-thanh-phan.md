# Đối chiếu giao diện · Thành phần chung: nút, ô, menu, hộp, bộ chọn · 02/01/2027 13:13 (UTC+07:00)

- **Main** a3fd6bab1b38651d1b5c03e0967680bd6725a9df
- **Chuẩn dùng** theo bản sao, chưa mở canvas gốc: Hệ thiết kế, A12, A11, Trạng thái; L3 mục thanh điều hướng cho nhãn nổi. Dòng dẫn theo bản chữ `docs/thiet-ke/van-ban/`.
- **Đã xem** Lượt ba, tập trung vào phần đổi từ 01/01: nhãn nổi của nút chỉ có hình (`iconTip`, P-F88), chữ chờ hiện trễ (`LoadingState`, P-E79), mục thụt bậc của `Dropdown` (P-F43), `SelectableList` không cột đầu (P-F88); thêm hộp chọn Truyện (`StoryDialog`) lúc tải, lúc lỗi, là phần lượt trước chưa xem. Chạy bằng `pnpm run dev` trên Chromium.
  - Nhãn nổi: rê và Tab ở Soạn thảo, thanh Tìm, thanh nổi khi bôi chữ, Thư viện, trang Truyện, Cài đặt; màn mẫu Tiến độ, Cần xử lý, Timeline, Soạn hồ sơ Wiki. Năm chủ đề ở 1.440 px; Tương phản cao giả lập ở 1.100 px.
  - `StoryDialog`: «Dùng trong Truyện…» ở Ý tưởng với 25 Truyện: đang đọc, đọc lỗi (Tối, 1.100 px), gửi lỗi, thử lại.
  - Hộp «Giấy phép phần mềm»: 1.440 px Sáng, 1.100 px Tối. Ô «Trong» ở Tìm kiếm: mở, lọc.
  - Đo lại các mục cũ của màn này ở `#/catalog`, trừ HD-297.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; gõ Telex thật; chú giải `title` của trình duyệt chỉ đọc được thuộc tính, không chụp được; A3 (form) không đối chiếu riêng. `StoryDialog` chỉ mở ở Ý tưởng, không mở lại ở Wiki. Không chạy lại `Picker`, khung xem ảnh, vì mã không đổi.
- **Tóm tắt** Lệch đáng sửa nhất: hộp «Giấy phép phần mềm» vừa có ô lọc nhưng mở ra con trỏ ở ×, gõ tên không vào ô, Enter thì đóng hộp. 🔴 0 · 🟠 0 · 🟡 4.

## Sai lệch

Tệp app nằm ở `app/src/lib/ui/` nếu không ghi khác. Mục nào cũng đã thấy ở hai lần mở.

### HD-556 · 🟡 · Hộp giấy phép: mở ra con trỏ ở ×, gõ tên không vào ô lọc

- **Thiết kế** A11 mục 4, «Bàn phím đầy đủ»: mở là focus vào ô tìm.
- **App** Mở bằng chuột (1.440 px) và bằng Enter (1.100 px) đều như nhau: 600 ms sau khi bấm, danh sách 373 mục đã hiện, focus ở nút × («Đóng»). Gõ «svelte»: ô lọc vẫn trống, danh sách vẫn 373 mục. Bấm Enter: hộp đóng.
- **Nguyên nhân** (đọc mã) Ô lọc chỉ được vẽ sau khi đọc xong danh sách (`features/settings-general/HelpGroup.svelte`, khối `{#if … && shown}`), còn `overlay/modal.ts` (`focusFirst`) tìm ô nhập ngay lúc mở. P-F88 ca 22 thêm một lượt tìm lại nhưng chỉ cho nhóm nút chọn.
- **Cách thấy lại** `#/settings/help` › «Xem danh sách», gõ ngay.
- **Đề xuất** Vẽ ô lọc từ đầu, để danh sách tới sau. Cách này không phải đổi `modal.ts`. Nên vào P-C53.
- **Phiếu đã dựng** P-F88 hàng 15b.

### HD-557 · 🟡 · Hộp chọn Truyện: «Thử lại» xong mất con trỏ; hộp nhảy cỡ khi đọc xong

- **Thiết kế** A11 mục 4: mở là focus vào ô tìm, Tab ở trong hộp, đóng thì trả focus. Trạng thái tải, lỗi của hộp này chưa có bảng nào vẽ.
- **App** `overlay/StoryDialog.svelte`, hàm `read()`:
  - Đọc lỗi, Tab tới «Thử lại», Enter: danh sách hiện ra, focus về `body`. Tab kế tiếp vào Truyện đầu tiên và Esc vẫn đóng được, nên không kẹt; nhưng gõ tên Truyện thì không vào ô tìm.
  - Đang đọc hộp cao 315 px, đọc xong 511 px. Hộp đứng giữa cửa sổ nên mép trên từ y 293 lên 195, «Hủy» và «Dùng» tụt xuống chừng 98 px.
  - «Đang đọc Truyện…» hiện ngay (thấy ở 60 ms), không qua khoảng chờ 200 ms mà P-E79 đã đặt chung ở `LoadingState`.
- **Cách thấy lại** Ghi một ý vào Thư viện › «Dùng trong Truyện…». Lỗi: móc `lilikanSample` cho `cfgScopeGet` lượt kế trả `db.busy`; đang đọc: giữ lượt đó.
- **Đề xuất** Thử lại thì đưa focus về ô tìm; giữ sẵn chiều cao danh sách lúc đọc; dùng `LoadingState`. P-F45 (#1940) sửa cùng tệp nhưng không chạm ba điều này, nên vào P-C53 sau khi #1940 gộp.
- **Phiếu đã dựng** P-F12, P-F16.

### HD-558 · 🟡 · Nhãn nổi bị cất ngay khi phím đưa tới nút ở ngoài tầm nhìn

- **Thiết kế** P-F88 hàng 18: nhãn hiện khi rê chuột và khi nhận focus. L3 (dòng 19) nói vậy cho thanh điều hướng.
- **App** `overlay/IconTipLayer.svelte`: mọi cú cuộn đều cất nhãn (`onscrollcapture={hideTip}`). Shift+Tab tới nút ⋯ nằm dưới mép cửa sổ thì trình duyệt tự cuộn nút vào tầm nhìn, cú cuộn đó cất luôn nhãn vừa hiện:

| Màn mẫu | Cửa sổ cao | Nút | y trước → sau | Nhãn |
|---|---|---|---|---|
| Timeline | 700 | «Lệnh cho cảnh Chuyện cũ trong quán» | 1.268 → 634 | không |
| Timeline | 600 | nút trên | 1.268 → 534 | không |
| Tiến độ | 600 | «Thêm lệnh của Chương 17 · Chợ nổi» | 837 → 461 | không |
| Timeline, Tiến độ | 700 | các nút ⋯ đã nằm trong tầm nhìn | không đổi | có |

- **Mức hại** Nhỏ: đi xuôi bằng Tab thì tên hàng đã kéo hàng vào trước, nên chủ yếu gặp khi đi ngược. Trình đọc màn hình vẫn đọc đúng tên.
- **Cách thấy lại** `#/p/progress-sample`, cửa sổ cao 600 px: đặt focus sau hàng cuối, cuộn về đầu, Shift+Tab.
- **Đề xuất** Khi cuộn thì đặt lại chỗ nhãn theo nút nếu nút đang giữ focus; chỉ cất khi nhãn do chuột. Nên vào P-F54 hàng 20c, cùng cơ chế với HD-528.
- **Phiếu đã dựng** P-F88 hàng 18.

### HD-559 · 🟡 · Nút chỉ có hình còn hai kiểu nhãn; đi bằng phím thì nhiều nút không có tên

- **Thiết kế** Hệ thiết kế (dòng 28), A12 (dòng 72): nút hình luôn có chú giải khi rê. Chú giải khi đi bằng phím là yêu cầu của P-F88 hàng 18, trong Soạn thảo; hàng đó kể tên từng nút và không kể các nút dưới đây.
- **App** `iconTip` mới có ở `MenuButton`, thanh định dạng, đầu khung và một nút ở ray. Các chỗ sau còn dùng `title` của trình duyệt, Tab tới thì không hiện gì:

| Chỗ | Mã | Đã thấy |
|---|---|---|
| Thanh Tìm: ‹, ›, × | `basic/Button.svelte:65` | Tab: không nhãn; nút ⋯ nằm giữa thì có |
| Thanh nổi khi bôi chữ: Đậm, Nghiêng, Ngoặc | `editor/SelectionLayer.svelte:363`, `380`, `419` | chỉ có `title`; «Đậm» ở thanh định dạng thì dùng nhãn nổi |
| Số trang: «Trang trước», «Trang sau» | `basic/Button.svelte:65` | Tiến độ, Cần xử lý: không nhãn |
| × của mọi hộp | `overlay/Dialog.svelte:93` | đọc mã |

- **Tác giả gặp** Cùng một thanh Tìm, Tab qua ⋯ thì hiện «Tùy chọn tìm», qua ‹ › thì không có gì. Phím tắt Enter, Shift+Enter của ‹ › chỉ ghi trong chú giải đó.
- **Cách thấy lại** Mở Chương, Ctrl+F, gõ chữ, Tab năm lần.
- **Đề xuất** Dùng `iconTip` trong `Button` khi `iconOnly`, và ở `SelectionLayer`. × của hộp thì tùy TL: hình đã quen, mà nhiều hộp mở ra với focus ở đó nên nhãn sẽ hay bật. Làm sau khi P-F42 (#1667, cũng sửa `Button`) gộp.
- **Phiếu đã dựng** P-F88 hàng 18; P-B06 (`Button`).

## Đã khớp

- **Nhãn nổi** 12,5 px, bo 8 px, nền và chữ theo bộ màu toast của từng chủ đề; chữ trên nền từ 9,85 : 1 (Tối) tới 12,99 : 1 (Đồng cỏ). Nằm trọn trong cửa sổ, có đường bao ở Tương phản cao, kèm phím tắt («Bố cục của tab: Một khung · Ctrl+\»).
- **Chữ chờ** Tab Wiki đọc chậm: 60 ms chưa hiện và giữ sẵn 32 px, 400 ms hiện «Đang đọc hồ sơ…» với vai trạng thái.
- **Ô «Trong»** Quyển thụt 16 px dưới đúng Truyện đang chọn, cả tên lẫn dòng mô tả; lọc «quyen» không dấu ra đúng hai Quyển.
- **Danh sách giấy phép** Ô lọc có kính lúp; hàng không còn cột trống ở đầu; không tràn ngang ở 1.100 px.
- **Hộp chọn Truyện** Mở vào ô tìm; gửi lỗi thì hộp ở lại, nút chính thành «Thử lại» và giữ focus; gửi lại xong thì về nút đã mở.
- **Nợ hình đã xem trên Chromium, theo bản sao**
  - P-F88: nhãn nổi trong Soạn thảo khớp, lệch ở HD-558, HD-559; ô lọc ở hộp giấy phép khớp hình, lệch con trỏ ở HD-556. Các chỗ khác của tệp này không thuộc màn.
  - P-F43: chỉ xem danh sách «Trong» thụt một bậc, khớp phiếu.
  - P-E79: chỉ xem chữ chờ chung, khớp phiếu.

## Không ghi là lệch

- Bảng mẫu `#/catalog` không hiện nhãn nổi, vì là trang riêng không gắn `IconTipLayer`; chỉ có ở bản dev. Ai xem `MenuButton` ở đó thì đừng kết luận là thiếu nhãn.
- Danh sách «Trong» rộng 795 px vì tên Truyện dài: HD-496, P-F42 hàng 6c. `StoryDialog` không nhận ↓, Enter từ ô tìm: HD-361, đang sửa ở #1940.

## Mục cũ của màn này

P-F42 đang sửa ở #1667, chưa gộp. P-F54 và P-F67 chưa gộp. HD-351 (Cài đặt chung) đã sửa, thấy trong lượt này.

| Mục | Trên `main` | Chờ |
|---|---|---|
| HD-292 | còn: Tương phản cao, cả năm mục đầu có ✓ cùng màu, mục đang trỏ không có viền | P-F42 |
| HD-293 | còn: ba tab đều gạch chân 2 px đen; không đo lại nút tới giới hạn | P-F42 |
| HD-294 | còn: bảy thành phần đo lại đều không đổi nền, viền, chữ khi rê | P-F42 |
| HD-295 | còn: viền thẻ chưa chọn `rgba(32, 48, 42, 0.16)`, 1 px | P-F42 |
| HD-296 | còn: Home rồi «d» tới «Dời sang Quyển khác», bỏ qua «Đổi tên» | P-F42 |
| HD-297 | chưa mở lại màn; `RemoveDialog.svelte` không đổi từ lượt trước | P-F42 |
| HD-298 | còn: số trang `auto 1px`, nút › `solid 2px` | P-F54 |
| HD-449 | còn: gõ «zzz» thì danh sách trống mà trang đọc vẫn Chương 5, đủ hai nút | P-F67 hàng 18 |
| HD-450 | còn: chấm `done`, `active`, `none` cùng nền trắng, viền 1 px đen | P-F67 hàng 19 |
| HD-451 | còn: cửa sổ 1.050 px, dòng rộng 800 px; ô tìm không có biểu tượng | P-F67 hàng 20 |
| HD-452 | còn: lỗi chỉ có «Kho đang bận. Thử lại sau giây lát.» và «Thử lại» | P-F67 hàng 21 |
