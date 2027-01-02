# Đối chiếu giao diện · Timeline của Truyện và Arc · 31/12/2026 21:12 (UTC+07:00)

- **Main** 5dbef206b9dc51aaa25bd75e4c85f46c79042ea8
- **Chuẩn dùng** theo bản sao, không mở canvas gốc: A25 mục 1, 3, 6, 8, 9; A1.1 mục 6 và hàng «Danh sách»; A1.2 #121.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu, dữ liệu đặt thêm cho đủ ca. Lượt hai: từ lượt trước, P-F26, P-F27, P-F73 đã đổi gần hết màn này.
  - 1440 × 900 và 1100 × 900; Sáng và Tối. Tương phản viền đo thêm ở Ngà, Đồng cỏ, Giấy ấm.
  - Tab Timeline: hai Quyển, cảnh đã viết và dự kiến, Chưa phân bổ; Bản đồ Chương 60 Chương; cột Arc với 1 đến 40 Arc; lọc theo Arc, loại cảnh, phạm vi Quyển; tên Arc 17 đến 103 ký tự. Timeline độc lập. Danh sách Timeline ở Thư viện và ở `#/p/timelines`.
  - Tình huống: thường, đang tải, lỗi đọc, đọc lại lỗi sau khi lưu, chỉ đọc, Timeline tắt, ID lạ, chưa có cảnh, chưa có Timeline.
  - Mọi menu ⋯; hộp thêm, sửa, chuyển, xóa cảnh; Arc của cảnh, của Chương; tạo, sửa, xóa Arc; Timeline mới. Mở cảnh ở Soạn thảo rồi quay lại. Tab, Enter, Esc, chuột phải, Shift+F10, chỗ con trỏ về, Hoàn tác.
- **Chưa xem** Windows/WebView2; kho thật; gõ Telex thật; Tương phản cao; 3.000 Chương; danh sách ở vùng hẹp dưới 860 px. Bộ lịch, Gắn thời gian, trục thế giới là màn khác trong danh mục.
- **Tóm tắt** Lệch đáng sửa nhất: chọn một Arc tên dài thì tên cảnh bị ép còn vài chữ, có dòng cao 1.098 px. 🔴 0 · 🟠 2 · 🟡 3.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/timeline/`, trừ khi ghi khác. «A25», «A1.1» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là tệp ở `docs/thiet-ke/bang/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

### HD-395 · 🟠 · Chọn Arc tên dài: tên cảnh bị ép còn vài chữ, dòng cảnh cao vọt

- **Thiết kế** A25 HTML dòng 282–287: tên cảnh lấy phần rộng còn lại của dòng, dòng phụ 12 px. Đề xuất đã nhận ở HD-178: chữ Arc giữ một dòng, cắt bằng dấu ba chấm.
- **App** P-F27 đã sửa ở dòng Chương, chưa sửa ở dòng **cảnh**: `.mark` của `SceneRow.svelte:128, 218–227` được xuống dòng nhưng không có giới hạn bề rộng, nên chiếm chỗ của tên. Cảnh «Ông Sáu ở đầu cầu», cột Arc mở:

  | Tên Arc | Cửa sổ | Dòng cảnh cao | Tên cảnh rộng |
  |---|---|---|---|
  | 17 ký tự | 1100 | 52 px | 335 px |
  | 45 ký tự | 1100 | 68 px | 176 px |
  | 60 ký tự | 1100 | 102 px (cảnh dự kiến 152 px) | 83 px (cảnh dự kiến 28 px) |
  | 103 ký tự | 1100 | 756 px | 0 px, mỗi hàng một chữ cái |
  | 103 ký tự | 1440 | 68 px | 163 px |

  Tên cảnh dài hơn thì dòng cao tới 1.098 px, hơn cả màn hình. Dòng Chương thuộc cùng Arc vẫn 40 px ở mọi ca.
- **Hại** Không đọc được tên cảnh đúng lúc đang xem Arc. Ở 1.100 px, tên Arc 45 ký tự đã bắt đầu lệch.
- **Cách thấy lại** Arc «Lá thư cha để lại trong ngăn kéo chiếc tủ thờ bằng gỗ bên cửa sổ» có một cảnh, cửa sổ 1100 × 900, ⋯ › «Arc…», bấm Arc đó.
- **Đề xuất** Dùng lại đúng kiểu của dòng Chương (`TimelineTab.svelte`, `.end` và `.mark`): tối đa nửa dòng, một dòng, dấu ba chấm, kèm chú giải tên đủ.
- **Phiếu đã dựng** P-F27.

### HD-396 · 🟠 · «Chỉ hiện Arc này» với Arc chưa có thành viên: cả Timeline trống, không một câu

- **Thiết kế** A1.1 dòng 168: không khớp lọc thì ghi «Không có mục khớp bộ lọc.» và có nút «Bỏ lọc».
- **App** Đang bật «Chỉ hiện Arc này» cho một Arc, bấm «+ Arc», đặt tên «Bờ xa», Lưu: thông báo «Đã tạo Arc «Bờ xa».», còn mọi Chương và cảnh biến mất, từ 5 dòng về 0. Arc mới được chọn sẵn (`TimelineTab.svelte:549`) trong khi công tắc vẫn bật.
  - Chọn một Arc trống rồi bật công tắc, hoặc gỡ cảnh cuối cùng khỏi Arc đang lọc, cũng vậy. Ca gỡ cảnh còn làm con trỏ về `body`.
  - Chỉ lọc theo loại cảnh mới có câu («Không có cảnh nào thuộc loại này.», `TimelineTab.svelte:673`), và câu đó cũng không có «Bỏ lọc».
- **Hại** Tạo Arc trước rồi mới gán Chương là cách làm thường gặp, và ngay lúc đó màn trông như mất hết dữ liệu.
- **Đề xuất** Tạo Arc mới thì tắt công tắc, như khi thêm cảnh mới đã làm. Mọi ca lọc ra trống hiện một câu kèm nút «Bỏ lọc»; gỡ cảnh cuối thì con trỏ vào nút đó. P-F82 ca 4 đã có «Bỏ lọc» cho ô «Tìm cảnh» trong cùng thư mục, nên vào phiếu đó.
- **Phiếu đã dựng** P-F27.

### HD-397 · 🟡 · Từ khoảng 9 Arc, công tắc, ô lọc và «+ Arc» trôi khỏi màn hình · nên sửa cả thiết kế

- **Thiết kế** A25 HTML dòng 302, 312: cả cột cuộn chung, nút «+ Arc» nằm sau danh sách. Bản thử chỉ có ba Arc nên không lộ. Ô «Loại cảnh» và công tắc chưa vẽ ở đâu.
- **App** Ba thứ này đều nằm dưới danh sách Arc (`ArcColumn.svelte:144–155`). Ở 1440 × 900, chưa cuộn trang:

  | Số Arc | «Loại cảnh» ở y | Công tắc ở y | «+ Arc» ở y |
  |---|---|---|---|
  | 6 | 663 | 703 | 743 |
  | 8 | 787 | 827 | 867 |
  | 10 | 903 | 935 | 975 |
  | 40 | 2.763 | 2.795 | 2.835 |

  Số đo gồm khoảng 48 px thanh đầu của bản dev. Bấm một Arc ở đầu cột thì công tắc «Chỉ hiện Arc này» hiện ra ở chỗ không thấy. Với 40 Arc, từ Arc thứ ba tới «Loại cảnh» là 76 lần Tab. Khi cột phải cuộn, hai ô chọn còn bị bóp từ 32 xuống 24 px, ô «Tìm Arc» vẫn 32 px.
- **Đề xuất** Chỉ danh sách Arc cuộn; phạm vi, tìm, loại cảnh đứng trên, công tắc và «+ Arc» đứng ở chân cột. Ô chọn không co lại. Vẽ vào A25 cùng lượt P-T25.
- **Phiếu đã dựng** P-B70, P-F27.

### HD-398 · 🟡 · Danh sách Timeline mở ra chưa chọn mục nào, nửa phải trống

- **Thiết kế** A25 HTML dòng 814 (`'tl0'`) và 633: mở ra là Timeline đầu tiên đã được chọn, trang đọc có nội dung ngay. «Chưa chọn mục nào» chỉ dành cho danh sách không có mục.
- **App** Cả ở Thư viện › Timeline lẫn `#/p/timelines`, lần đầu mở không có mục nào được chọn; bên phải là «Chưa chọn mục nào» (`app/src/lib/ui/list-reader/ListReader.svelte:645–650`). Kho chỉ có một Timeline cũng phải bấm thêm một lần. Mở rồi quay lại thì nhớ đúng mục.
- **Đề xuất** Lần đầu chọn sẵn mục đầu, con trỏ không đổi chỗ. Khung này còn dùng cho P-F65, P-F67, P-F76, nên thêm thành một lựa chọn của khung.
- **Phiếu đã dựng** P-F73 (nợ hình có ghi «chưa chọn» là chỗ chưa đối chiếu).

### HD-399 · 🟡 · Tạo Timeline xong, con trỏ không vào tên Timeline mới

- **Thiết kế** A25 dòng 278: «Tạo xong focus tên Timeline mới».
- **App** Mở đúng Timeline vừa tạo, nhưng con trỏ ở khung cuộn của cả trang, không phải tiêu đề. Thấy ở cả Timeline độc lập và Timeline của Truyện. Tiêu đề đã nhận được con trỏ (`tabindex="-1"`, dùng khi «Thử lại»), chỉ chưa được gọi lúc này (`scene-forms/Timelines.svelte:27`).
- **Đề xuất** Mở từ hộp «Timeline mới» thì đưa con trỏ vào tiêu đề. P-G68 sửa cùng màn, có thể vào đó.
- **Phiếu đã dựng** P-E01, P-F73.

## Đã khớp

- **Dòng cảnh, dòng Chương:** cảnh đã viết nằm dưới đúng Chương, có số «12.1»; chấm 10 px, tên đậm, dòng phụ 12 px; cảnh dự kiến viền đứt.
- **Menu ⋯ của cảnh:** «Sửa cảnh…» đứng đầu, «Xóa cảnh…» cuối và có vạch ngăn; mở được bằng chuột phải, Shift+F10; Esc về đúng nút ⋯. «Lên», «Xuống» mờ ở đầu và cuối nhóm.
- **Dời, chuyển, xóa cảnh, đổi Arc:** con trỏ theo cảnh hoặc sang mục kế; Hoàn tác trả về đúng chỗ, đúng thứ tự.
- **Mọi hộp:** con trỏ vào ô đầu tiên hoặc «Hủy», không còn vào nút ×; Esc trả về nút đã mở.
- **Bấm cảnh:** mở Chương 12, tô đúng một đoạn; «Về Timeline» về đúng dòng.
- **Cột Arc:** rộng 300 px, đứng yên khi cuộn trang; lọc theo Quyển thu cả danh sách lẫn số cảnh.
- **Danh sách Timeline:** hai nhóm «Thuộc Truyện», «Độc lập»; dòng 38 px; cột trái 380 px trở lên; bấm một lần để xem, Enter để mở.
- **Tình huống:** chỉ đọc có một dải, nút và ⋯ mờ, chuột phải không mở menu; lỗi đọc có «Thử lại», xong con trỏ vào tiêu đề; ID lạ, chưa có Timeline có câu. Không cuộn ngang ở 1.100 px.
- **Nợ hình đã xem**, ở Sáng và Tối trên Chromium; ngoài các mục trên thì khớp:
  - P-F26: số cảnh, nền Chương vừa tới, đoạn được tô. Chưa xem nhãn «Cần gắn lại», gạch chân khi rê vào tên.
  - P-F27: menu, ba hộp mới, ô «Đặt ở», ô «Loại cảnh», công tắc, viền Bản đồ Chương, Timeline độc lập. Nhóm «Chưa phân bổ» ở cột Soạn thảo thuộc màn Ray và cột công cụ.
  - P-F73: danh sách thường, chưa chọn, trống, lỗi, chỉ đọc. Chưa xem vùng hẹp và Tương phản cao.

## Đã có phiếu hoặc đã chốt, không ghi

- Timeline tắt (P-F62); đang tải mất thanh công cụ (P-F78); đổi tên, cất Timeline độc lập (P-G68); tìm cảnh (P-F82); Lịch, giờ, «Xem» (P-E40).
- Đã chốt hoặc đã ghi ở Chỗ lệch: Timeline là trang riêng; dòng Chương 40 px vì có ⋯; không ghi «đang ở Chương 12» (P-E19); hộp xóa không nêu số của mô-đun khác (P-B70); tạo Timeline không có Hoàn tác (P-E01); «Cảnh cuối theo thứ tự kể» và không có giờ (P-F73).

## Mục cũ của màn này

- **HD-170** đã sửa (P-F27): thông báo ghi «Đã lưu cảnh … Chưa đọc lại được danh sách.» kèm «Hoàn tác», «Thử lại»; thử lại xong tên mới hiện ra, còn Hoàn tác.
- **HD-171** còn, chờ P-F62.
- **HD-172** còn; nay ở P-F78, không phải P-E79.
- **HD-173** đã sửa (P-F26): dòng Chương vừa tới được tô nền.
- **HD-174** đã sửa (P-F27): năm loại Hoàn tác và «Thử lại» đều trả con trỏ về đúng mục. Còn một ca mới, ghi ở HD-396.
- **HD-175** đã sửa (P-F27): «Quyển 2 · Gió chướng».
- **HD-176** đã sửa (P-F27): «Thuộc Arc: 3 cảnh»; chưa có Arc thì không còn câu mời chọn.
- **HD-177** đã sửa (P-F27): viền Bản đồ Chương và các ô từ 3,42 đến 5,60 : 1 ở năm chủ đề.
- **HD-178** sửa một phần: dòng Chương xong, dòng cảnh chưa (HD-395).
