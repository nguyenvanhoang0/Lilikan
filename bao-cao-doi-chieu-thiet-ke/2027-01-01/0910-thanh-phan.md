# Đối chiếu giao diện · Thành phần chung: nút, ô, menu, hộp, bộ chọn · 01/01/2027 09:10 (UTC+07:00)

- **Main** 6b3e87f7928f3bb2ccc64c098b4c6a72bfb17e81
- **Chuẩn dùng** theo bản sao, chưa mở canvas gốc: Hệ thiết kế, A12, A11, Trạng thái; A1.1 hàng «Danh sách», A1.2 #121, `P-danh-sach-moi`, A20, A25, A26 cho khung danh sách.
- **Đã xem** Lượt hai, tập trung vào phần mới từ 31/12: khung «Danh sách và trang đọc» (`ListReader`, P-F73) và hộp chọn Truyện (`StoryDialog`, P-F16). Chạy bằng `pnpm run dev` trên Chromium.
  - Cỡ và chủ đề: bảng mẫu `#/catalog` chụp ở 1.440 và 1.100 px, Sáng và Tối; khung danh sách thêm 900 px và Tương phản cao giả lập.
  - `ListReader`: thường, 3.000 mục, đang đọc, danh sách lỗi, trang đọc lỗi, trống, tìm có và không có kết quả, cất mục đang chọn, vùng hẹp. Màn thật: `#/p/timelines` thường, lỗi, rỗng; 900 đến 1.100 px.
  - `StoryDialog`: mở từ ⋯ của hồ sơ Wiki, với 0, 6 và 30 Truyện; dùng trong Truyện, sao chép; kho chỉ đọc.
  - Phím: Tab, ↑ ↓ ← →, Home, End, Enter, Esc, gõ chữ đầu, chỗ focus về.
  - Đo lại các mục cũ của màn này, trừ HD-297.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; gõ Telex thật; `StoryDialog` khi đang tải, khi đọc hay ghi lỗi; bốn chủ đề sáng còn lại; A3 (form) không đối chiếu riêng. Không chạy lại `Dropdown`, `Picker`, `Dialog`, khung xem ảnh ở mọi trạng thái, vì mã của chúng không đổi từ lượt trước.
- **Tóm tắt** Lệch đáng sửa nhất: tìm trong khung danh sách thì trang đọc vẫn giữ mục cũ không có trong kết quả, và các nút vẫn tác động lên mục đó. 🔴 0 · 🟠 1 · 🟡 3.

## Sai lệch

App ở `app/src/lib/ui/list-reader/ListReader.svelte`. «HTML» là tệp trong `docs/thiet-ke/bang/`. Hiện chỉ danh sách Timeline dùng khung này, chưa dùng ô tìm và chấm; HD-449, HD-450 mới thấy ở bảng mẫu. Các phiếu P-F65, P-F67, P-E82, P-E91, P-F57, P-F76, P-F08 sẽ dựng trên khung, nên sửa trước thì rẻ hơn.

### HD-449 · 🟠 · Đang tìm: trang đọc và nút vẫn thuộc mục đã bị lọc mất

- **Thiết kế** `P-danh-sach-moi` (HTML dòng 651 đến 653) và `lsMk` ở A20, A26: danh sách đã lọc mới dùng để tìm mục đang xem; mục cũ không khớp thì mục khớp đầu tiên được chọn và hiện ở trang đọc. Không có kết quả thì trang đọc trống, «Chưa chọn mục nào».
- **App** `search()` (dòng 441) chỉ đổi danh sách; `previewItem` (dòng 170) lấy từ mọi mục, không theo kết quả tìm. Đo ở bảng mẫu, đang xem Chương 5:

| Làm | Danh sách | Trang đọc |
|---|---|---|
| Gõ «zzz» | «Không có mục nào khớp» | vẫn Chương 5, đủ «Cất mục này», «Mở Chương» |
| Gõ «75» | một hàng, Chương 75, không hàng nào được chọn | vẫn Chương 5 |
| Rồi Tab tới hàng 75 | vòng focus ở 75, vẫn không được chọn (`onitemfocus`, dòng 399) | vẫn Chương 5 |
| Bấm nút «Mở Chương» khi danh sách không còn mục đang xem | | mở mục cũ |

- **Hại** Ở Lưu trữ hay Cần xử lý, tác giả gõ tên, thấy một hàng đúng, bấm nút bên phải thì việc rơi vào mục khác.
- **Cách thấy lại** `#/catalog` › ListReader: bấm hàng 5, gõ «75» vào ô tìm.
- **Đề xuất** Khi đang tìm mà mục chọn không khớp, trang đọc theo mục khớp đầu tiên, không có thì trống. Bỏ tìm thì trở lại mục trước đó, để giữ đúng ca 7 của P-F73 («bỏ tìm thì mục đang chọn còn chọn»). Nên vào P-F67: phiếu đã có `ui/list-reader/` trong Phạm vi và có ô «Tìm việc» (ca 15); P-F65 cũng cần.
- **Kèm theo, không tính là lệch** Ở ô tìm, ↓ và Enter không làm gì; phải Tab hai lần, qua nút «Thêm». Bản thử không vẽ phím này. Nên làm cùng cách với HD-361 (P-F45 hàng 9c).
- **Phiếu đã dựng** P-F73.

### HD-450 · 🟡 · Tương phản cao: chấm «Xong nháp», «Đang viết», «Chưa viết» giống hệt nhau

- **Thiết kế** A1.2 #121: trạng thái Chương ở danh sách là chấm màu, chữ chỉ hiện khi rê chuột. `.ls-d` (A20, HTML dòng 500): xong và đang viết là chấm đặc, dự kiến là viền chấm. Hệ thiết kế: trạng thái không dựa vào mình màu.
- **App** `.dot` (dòng 882 đến 902) phân biệt bằng màu nền; phần `forced-colors` (dòng 972) không nhắc tới chấm. Tương phản cao bỏ màu nền, nên ba loại đầu thành cùng một vòng tròn rỗng; chỉ loại `planned` còn khác. Chụp phóng ba lần thấy rõ.
- **Cách thấy lại** Bật `forced-colors: active`, mở `#/catalog` › ListReader, so hàng 1, 3, 4.
- **Đề xuất** Thêm vào P-F42, cạnh hàng 2f2 và 2i là cùng loại lỗi chấm: xong là đặc `CanvasText`, đang viết khác hình (ví dụ nửa đặc). Phạm vi phiếu chưa có `ui/list-reader/`.
- **Phiếu đã dựng** P-F73.

### HD-451 · 🟡 · Vùng hẹp: dòng kéo hết bề ngang; ô tìm thiếu kính lúp

- **Thiết kế** A25 (HTML dòng 429, 503), A20 cũng vậy: dưới 860 px, đầu cột và danh sách rộng tối đa 720 px, đứng giữa. Ô tìm có kính lúp bên trái (`.sbox .ico`, `P-danh-sach-moi` dòng 564; A20 dòng 574).
- **App** Không có giới hạn bề rộng. Danh sách Timeline: cửa sổ 1.050 px thì dòng rộng 802 px, 1.080 px thì 832 px; số cảnh nằm xa tên. Ô tìm (dòng 479 đến 490) không có biểu tượng.
- **Cách thấy lại** `#/p/timelines` ở 1.050 px; ô tìm ở `#/catalog`.
- **Đề xuất** Giới hạn 720 px và canh giữa khi `.narrow`; thêm kính lúp. Vào cùng phiếu với HD-449.
- **Nợ hình** `no-hinh/P-F73.md` chưa kể hai chỗ này.

### HD-452 · 🟡 · Đọc danh sách lỗi: chỉ một câu chữ thường, không nói dữ liệu còn nguyên

- **Thiết kế** A26 (HTML dòng 600 đến 610, `a_isErr`): khối có dòng đậm «Kho đang bận. Thử lại sau giây lát.», dưới là «Danh sách chưa đọc xong; chưa có gì bị đổi.», rồi «Thử lại». A25 không vẽ riêng lỗi của danh sách Timeline.
- **App** `ListReader.svelte:494–501`: một dòng 14 px, đậm 400, cùng màu chữ thường, rồi «Thử lại»; thiếu câu thứ hai. Lỗi ở trang đọc (dòng 639) cũng là chữ thường, nằm đúng chỗ của đoạn văn.
- **Cách thấy lại** `?sample=error#/p/timelines`; `#/catalog` › ListReader › «Trang đọc lỗi».
- **Đề xuất** Dòng lỗi đậm, thêm câu thứ hai, làm một lần ở khung để bảy màn sau dùng chung.

## Đã khớp

- **Khung danh sách** Cột trái 36 %, từ 380 px (đo 380 và 424 px); ngưỡng 860 px đo theo vùng khung; dòng 38 px; cột số 28 px; tên 16,5 px phông viết; vạch nhấn 3 px ở mục chọn; đầu trang đọc 52 px; tên 27 px; cột chữ 620 px.
- **Phím của khung** ↑ ↓, Home, End đổi mục; ← gập nhóm và focus lên đầu nhóm; → mở lại; Enter làm việc chính; vùng hẹp có «Danh sách», Esc về đúng hàng. Cất mục thì mục kế được chọn và giữ focus.
- **Trạng thái của khung** Trang đọc đọc lâu: tên và nút còn nguyên, chỉ thân báo «Đang tải…». Tương phản cao: hàng chọn có viền và vạch.
- **Hộp chọn Truyện** 480 px đúng cửa sổ vừa của A11; mở vào ô tìm; Truyện không chọn được mờ kèm lý do; lọc mất mục đã chọn thì nút chính khóa lại; Esc về nút ⋯; sao chép xong focus ở «Xong». Kho chỉ đọc: hai mục trong ⋯ mờ kèm lý do.
- **1.100 px** Bảng mẫu không tràn ngang.
- **Nợ hình** P-F73: đã xem thường, chưa chọn, trống, đang đọc, lỗi từng nửa, vùng hẹp, Tương phản cao giả lập; lệch ở HD-450 đến HD-452. P-F16, P-F12: hộp chọn Truyện, hộp sau khi sao chép không có trong bản sao, khớp khuôn A11 ở Sáng và Tối.

## Không ghi là lệch

- Đã có phiếu hoặc đã ghi: danh sách Timeline mở ra chưa chọn mục nào (HD-398, P-G68); `StoryDialog` không nhận ↓, Enter từ ô tìm (HD-361, P-F45), mục chọn không có ✓ (HD-362, P-F42); màu chữ gợi ý, viền ô nhập (P-F42 hàng 4).
- Đã ghi ở Bàn giao P-F73: khung có viền và cao theo cửa sổ, tên dài cắt một dòng, vùng hẹp Enter mở mục.
- Lề đầu cột 24 thay vì 20 px, cách ô 8 thay vì 10 px: theo thang khoảng cách chung.

## Mục cũ của màn này

Còn cả bảy. P-F42 và P-F54 đều chưa làm (`san_sang`).

| Mục | Kết quả | Chờ |
|---|---|---|
| HD-292 | còn: cả năm mục của «Sắp xếp» có ✓, bấm ↓ không thấy đổi | P-F42 |
| HD-293 | còn: cả ba tab gạch chân 2 px đen; nút ‹ ở giới hạn cùng màu nút thường | P-F42 |
| HD-294 | còn: `Button`, `Dropdown`, `Tabs`, nút đoạn, số trang, danh sách, thẻ chọn, nút menu không đổi khi rê; `Picker` có đổi | P-F42 |
| HD-295 | còn: thẻ chưa chọn viền `--color-line`, 1 px | P-F42 |
| HD-296 | còn: ở ⋯ của hồ sơ Wiki, bấm Home rồi «d» thì tới «Dùng trong Truyện…», bỏ qua «Đổi tên…» | P-F42 |
| HD-297 | chưa mở lại màn; `RemoveDialog.svelte:59` không đổi từ lượt trước | P-F42 |
| HD-298 | còn: số trang `auto 1px`, nút › `solid 2px` | P-F54 |
