# Đối chiếu giao diện · Ray và cột công cụ, cột Timeline (lượt ba) · 01/01/2027 15:11 (UTC+07:00)

- **Main** 05a5dea128648b68aa59a3370a5b5b219946a92d
- **Chuẩn dùng** theo bản sao: A0 (ray, cột, thanh trạng thái), T4, A25 mục 2, A24 mục 3, A11, A1.2 #95. Canvas gốc không đọc được ở phiên chạy tự động.
- **Vì sao soát lại** từ lượt 31/12 08:10, màn có thêm: nhóm «Chưa phân bổ» (P-F27), cất cột khi Tập trung (P-E87), cột nằm đè chừa hàng tab (P-F63), ba lệnh của cột ở Bảng lệnh (P-F70).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Cỡ và chủ đề: 1440 × 900 Sáng, 1100 × 900 Tối; thêm 1100 Sáng và 860 Tối với cột 420 px nằm đè. Tương phản cao giả lập ở 1440 px.
  - Tình huống: Chương trong Quyển có hai cảnh viết, cảnh dự kiến của Quyển và cảnh «Chưa phân bổ»; 30 cảnh dự kiến kèm 40 cảnh chưa phân bổ; tên 113 ký tự; cảnh nhiều phần; cảnh mất chỗ gắn; đang tải; lỗi đọc; lỗi chuyển cảnh; kho chỉ đọc; bản thảo độc lập; Chương kề.
  - Đã mở: ⋯ của bảng và của cảnh, cửa sổ lớn, «Sắp xếp và ẩn», hộp xóa cảnh, Bảng lệnh, Tập trung.
  - Bàn phím: Tab hết cột, Enter, Esc, End ở tay kéo, Ctrl+Shift+L, Ctrl+Shift+P, F11, Ctrl+Z.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; Telex, VNI; Ngà, Đồng cỏ, Giấy ấm (khớp ở lượt 31/12); cột bên trái (app thật chưa đổi được); Chương ở Lưu trữ; bên trong cột Kiểm tra, Ý tưởng, Phiên bản có lượt soát riêng.
- **Tóm tắt** Lệch đáng sửa nhất: đang Tập trung mà gọi «Thêm cảnh dự kiến» thì tên cảnh tác giả gõ tiếp rơi vào bản văn. 🔴 0 · 🟠 3 · 🟡 1. Mười một mục cũ còn chờ phiếu, cả mười một đều có phiếu nhận.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`; bảng khác là bản chữ. Mỗi mục đều thấy ở 1440 Sáng và 1100 Tối, mỗi cỡ một lần mở app riêng.

### HD-472 · 🟠 · Đang Tập trung: lệnh mở cột chạy ở cột đang cất, tên cảnh gõ tiếp rơi vào bản văn

- **Thiết kế** Bản sao chưa vẽ ca này. Phiếu P-E87: bất biến 4 «cột công cụ chỉ bị cất, không bị gỡ: ra là về đúng như trước»; mục Hợp đồng cho lệnh cần phần đang cất «thoát Tập trung trước rồi mới chạy». P-F14 hàng 4: thêm cảnh dự kiến thì «tên mở sẵn để gõ».
- **App** Ba lối đổi cột mà màn không cho thấy cột:

| Làm khi đang Tập trung | Thấy gì | Thật ra |
|---|---|---|
| Bảng lệnh › «Thêm cảnh dự kiến» | chỉ có «Đã thêm cảnh dự kiến.» | cảnh đã tạo tên «Cảnh dự kiến 3», ô tên không mở, con trỏ vẫn ở bài; gõ «Đèn tắt» thì chữ vào bản văn |
| Bảng lệnh › «Phiên bản…» | không có gì | cột Phiên bản mở trong phần đang cất, thoát ra mới thấy |
| Ctrl+Shift+L | không có gì | cột mở hoặc đóng ngầm; thoát ra thì khác lúc vào |

  «Gắn cảnh» ở cùng nhóm lệnh thì đúng: thoát Tập trung rồi mở hộp.
- **Vì sao** (đọc mã) `attachScene` đi qua `outsideFocus` (`app/src/app/StudioPage.svelte:2018`), còn `openVersions`, `planScene` (dòng 2013, 2014) thì không. `onToggleKey` (`app/src/lib/features/tool-rail/ToolRail.svelte:165`) không xét `tucked`.
- **Cách thấy lại** Mở một Chương, F11, Ctrl+Shift+P, gõ «cảnh dự kiến», Enter, gõ tiếp một tên.
- **Đề xuất** Cho hai lệnh đi qua `outsideFocus` như «Gắn cảnh». Ctrl+Shift+L: cũng thoát Tập trung, hoặc không làm gì khi cột đang cất. Nên vào P-F91 Phần 2, phần đang sửa Tập trung.
- **Phiếu đã dựng** P-E87, P-F70.

### HD-473 · 🟠 · Cửa sổ lớn của Timeline che thông báo, không Hoàn tác được

- **Thiết kế** A11 (dòng 51): «Cảnh vào Lưu trữ: hoàn tác ngay từ thông báo, hoặc khôi phục ở Lưu trữ.» P-F14 hàng 4: «Hoàn tác ở thông báo luôn bỏ cảnh».
- **App** Xóa cảnh, thêm cảnh dự kiến hay «Chuyển vào Quyển này» ngay trong cửa sổ lớn: thông báo hiện ở y 808, nằm sau hộp, nên không đọc được và không bấm được «Hoàn tác». Nó tự tắt sau khoảng 8 giây dù cửa sổ còn mở. Ctrl+Z trong cửa sổ không trả lại cảnh. Cảnh vừa xóa chỉ còn lấy lại ở Lưu trữ.
- **Cách thấy lại** ⋯ của bảng › Mở cửa sổ lớn › ⋯ của một cảnh › Xóa cảnh….
- **Đề xuất** P-B69 đã gặp đúng chuyện này ở cột Ý tưởng và cho kết quả hiện ngay trong bảng kèm nút. Làm một lần ở cửa sổ lớn cho mọi công cụ: dòng kết quả và «Hoàn tác» đứng cạnh «Đóng về bảng». Nên vào P-F79 Phần 2 cùng ca 3.
- **Phiếu đã dựng** P-B64, P-F14, P-F27.

### HD-474 · 🟠 · Đã ẩn nút khỏi ray thì «v1 · bản chính», «26 tiếng» bấm không ra gì

- **Thiết kế** HTML dòng 4468, 4482: hai mục này luôn mở bảng Phiên bản, Kiểm tra, không xét nút có đang ẩn khỏi ray hay không. Dòng 4125: ẩn là «ẩn khỏi ray».
- **App** Bỏ dấu Phiên bản và Kiểm tra ở «Sắp xếp và ẩn» rồi bấm hai mục đó: cột không mở, không câu nào. Chú giải vẫn ghi «Mở cột Phiên bản», con trỏ vẫn là bàn tay. Nguyên nhân: `show` bỏ qua công cụ đã ẩn (`ToolRail.svelte:143`), gọi từ `StudioPage.svelte:2660`. Lúc này Bảng lệnh cũng không tìm ra «Phiên bản…».
- **Cách thấy lại** Ray › Sắp xếp › bỏ dấu Phiên bản › Esc › bấm «v1 · bản chính» ở thanh trạng thái.
- **Đề xuất** Theo A0: gọi từ nơi khác thì vẫn mở cột, nút trên ray vẫn ẩn. Nếu giữ luật nay thì mục phải mờ kèm câu «Cột này đang ẩn. Mở Sắp xếp để hiện lại.» như P-F94 hàng 7 đã chốt cho Thư viện chức năng. Hàng đó nên kể thêm thanh trạng thái.
- **Phiếu đã dựng** P-E25, P-E27.

### HD-475 · 🟡 · Không đọc được nhóm «Chưa phân bổ» thì mất cả cột

- **Thiết kế** Nhóm này chưa vẽ. P-F27 hàng 9b coi nó là nhóm phụ, thu sẵn. A1.1 mục 6: câu báo và «Thử lại» đứng tại chỗ bị lỗi.
- **App** Chương trong Quyển: cảnh của Chương đọc xong, chỉ `tl_view_get` lỗi (kho bận). Cả cột còn «Kho đang bận. Thử lại sau giây lát.» và «Thử lại»; đầu cột, cảnh đã viết, dải «Chưa gắn cảnh» đều mất. Hai lượt đọc nằm chung một khối (`app/src/lib/features/scene-forms/scene-book.svelte.ts:117` đến `126`). Thử lại được thì cột trở lại đủ.
- **Cách thấy lại** Đặt lỗi `db.busy` cho lượt `tlViewGet` kế tiếp, mở cột Timeline ở một Chương thuộc Quyển.
- **Đề xuất** Giữ cảnh của Chương; lỗi của nhóm phụ chỉ hiện ở chỗ nhóm đó, kèm «Thử lại». Nên vào P-F79 Phần 2 cùng ca 1.
- **Phiếu đã dựng** P-F27.

## Đã khớp

- **Nhóm «Chưa phân bổ»:** thu sẵn, có số, mở bằng chuột và Enter; dòng cao 32 px, cùng lề 16 px với danh sách. «Chuyển vào Quyển này» đưa cảnh xuống cuối nhóm của Quyển, con trỏ theo cảnh, cả khi có 70 cảnh; Hoàn tác trả đúng chỗ. Lỗi `db.busy`, `conflict.state` có câu báo, con trỏ ở lại.
- **Tên dài:** tên cảnh, tên Quyển, tóm tắt ba dòng xuống dòng gọn, cột không cuộn ngang.
- **Cảnh nhiều phần:** mỗi phần một dòng, phần mất ghi «Cần gắn lại»; bấm thì tô «đoạn 1, 4».
- **Cột nằm đè (P-F63):** bắt đầu ở y 80, hàng tab và ⋯ còn bấm được ở 1100 và 860 px; Esc đóng cột, con trỏ về nút trên ray.
- **Tập trung (P-E87):** vào bằng F11 thì ray và cột biến mất; ngoài ba lối ở HD-472, thoát ra thì cột về như cũ.
- **Bảng lệnh (P-F70)** khi không Tập trung: «Thêm cảnh dự kiến» mở cột và ô tên; ẩn nút Timeline thì lệnh cũng ẩn.
- **Kho chỉ đọc:** không còn ⋯ và nút ghi, nhóm «Chưa phân bổ» vẫn mở xem được.
- **Tương phản cao giả lập:** viền liền, viền đứt, nút đang mở trên ray đều phân biệt được.

**Nợ hình nay đã xem** (Chromium; chưa thay lượt duyệt trên Windows): P-F27, nhóm «Chưa phân bổ» ở cột, khớp phiếu, bản sao chưa vẽ; P-F14, tóm tắt ba dòng, khớp; P-F63, cột nằm đè dưới hàng tab, khớp.

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** danh sách gọn thay khối theo độ dài (P-F14, A0 chờ P-T25); «Dự kiến của <Quyển>» không kèm số Quyển (P-E70); bảng Ghi chú (P-G01); bảng Tài liệu (P-T25); giờ của cảnh (P-E40); nhãn «Phiên bản» hai dòng trên ray (đã khớp ở lượt trước).

## Mục cũ của màn này

- **Còn, đã thử lại:** HD-323, HD-324, HD-325, HD-326, HD-328, HD-330 chờ P-F79 Phần 2 (P-F85 đã gộp vào đó 31/12); HD-327 chờ P-F67; HD-329 chờ P-F05; HD-57 chờ P-G01 và P-T25; HD-61 phần nhớ qua lần mở app và HD-67 chờ P-E49.
- **Đã sửa:** không thêm mục nào từ lượt trước.
