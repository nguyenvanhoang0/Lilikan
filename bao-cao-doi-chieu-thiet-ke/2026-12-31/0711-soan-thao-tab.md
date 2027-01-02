# Đối chiếu giao diện · Soạn thảo: tab và khung · 31/12/2026 07:11 (UTC+07:00)

- **Main** bf1455159a932d686d02505a3af42b1df65dd9e3
- **Chuẩn dùng** theo bản sao: L3, A0 (dải tab, khung, tab toàn không gian), A24 mục 3, A1.2 #98, #99, #116, #119. Phiên này không mở canvas gốc. L2 là bảng cũ, thua A0.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900 ở Sáng và Tối; thêm 840, 1024, 1600 px và 1600 × 560 ở Sáng. Ngà, Đồng cỏ, Giấy ấm chỉ đo màu viền. Tương phản cao giả lập bằng `forced-colors` ở 1440 px.
  - Tình huống: một tới bốn Chương, 13 và 14 tab, hai Truyện, ô trống, đóng bản chính, kho chỉ đọc, khung bên lỗi mở (`db.busy`) và đang tải.
  - Đã mở: menu ＋, Bố cục, ⋯ và chuột phải của tab, ⋯ khung Phụ, danh sách tab thừa, hộp «Đóng tab…», «Không đủ chỗ…»; tab Hành trình viết, Thuật ngữ bản dịch; hồ sơ Wiki ở khung bên.
  - Bàn phím: Ctrl+T, Ctrl+W, Ctrl+1, `Ctrl+\`, Ctrl+P, Ctrl+Enter, Ctrl+Shift+E, Ctrl+Shift+M, F6; mũi tên ở khe và tab con; Enter, Esc ở ô đổi tên, menu, hộp, tab màn.
- **Chưa xem** Windows/WebView2 và chủ đề Tương phản thật của Windows; Telex, VNI; thu phóng 125–200 %; hộp «Chuyển bản thảo chính…» (đã khớp ở lượt 29/12); khung mốc và So sánh (thuộc màn Phiên bản).
- **Tóm tắt** Lệch đáng sửa nhất: tab Hành trình viết, Thuật ngữ vẫn mang cột công cụ của Chương. 🔴 0 · 🟠 2 · 🟡 5. Mười mục cũ: chín đã sửa, một chờ P-F19.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`; L3 là bản chữ. Tệp mã không ghi thư mục thì ở `app/src/lib/features/studio-tabs/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-316 · 🟠 · Tab Hành trình viết, Thuật ngữ vẫn mang cột công cụ của Chương

- **Thiết kế** A0: «Tab toàn không gian · thanh định dạng và cột công cụ tạm ẩn» (HTML dòng 4312); cả khối chứa cột công cụ chỉ dựng khi không ở tab đó (`notFull`, dòng 2113).
- **App** Thanh định dạng và nút Bố cục đã ẩn đúng, còn cột công cụ thì không (`app/src/app/StudioPage.svelte:2091`, không xét loại tab). Ray chiếm 64 px. Ở tab Thuật ngữ bấm «Phiên bản» thì mở bảng của Chương ở tab khác, có cả «Tạo phiên bản…», «Đặt làm bản chính…»; bấm «Timeline» thì ra cảnh của Chương đó. Bảng mở chiếm thêm 280 px của danh sách.
- **Cách thấy lại** Mở một Chương, ＋ › Hành trình viết. Đã thấy ở 1440 px Sáng và 1100 px Tối.
- **Đề xuất** Ẩn cột công cụ khi tab đang mở là một màn; về tab viết thì cột như trước. P-F63 chỉ bỏ nhóm tài liệu ở ⋯, chưa phiếu nào nhận cột.
- **Phiếu đã dựng** P-E99, P-F14.

### HD-317 · 🟠 · Tab có Chương của Truyện khác không ghi tên Truyện

- **Thiết kế** L3 §6 (dòng 77): «Tab của Truyện khác ghi tên Truyện trên nhãn».
- **App** Đang viết ở Truyện mới, mở «Cầu Bến Gió» của «Mùa gió chướng» sang tab mới: nhãn và chú giải chỉ là «Cầu Bến Gió · Ctrl+2», đầu khung là «Chương 1 · Cầu Bến Gió». Tên Truyện chỉ có ở dòng nhỏ trên trang giấy. `tabName` (`StudioTabs.svelte:171`) chỉ thêm tên Truyện cho hai tab màn cùng loại.
- **Cách thấy lại** Mở Chương ở Truyện A, ra Thư viện mở Chương ở Truyện B, Ctrl+P chọn Chương của A rồi Ctrl+Enter. Đã thấy ở 1440 px Sáng và 1100 px Tối (qua «Mở ở tab mới»).
- **Đề xuất** Tab có tài liệu ngoài Truyện của bản chính thì nhãn là «Cầu Bến Gió · Mùa gió chướng», chú giải và danh sách tab thừa cũng vậy. Tab tác giả đã đặt tên thì chỉ thêm ở chú giải.
- **Phiếu đã dựng** P-B63, P-B95, P-E84.

### HD-318 · 🟡 · Danh sách tab thừa xếp theo chữ cái, không theo thứ tự tab

- **Thiết kế** L3 §6 (dòng 80): tab cuối gộp vào nút ⌄ có tìm nhanh; tab có thứ tự (Ctrl+1…9, dòng 78). Bảng không nói riêng thứ tự trong danh sách.
- **App** 14 tab ở 1100 px, danh sách ra «Tab mới 10, 11, 12, 2, 3, … 9». `Picker` luôn xếp theo tên (`app/src/lib/ui/overlay/Picker.svelte:86`). Nút còn ghi «Chưa chọn» cạnh «11 tab khác», như một ô chưa điền (`TabStrip.svelte:305`).
- **Cách thấy lại** Ctrl+T mười ba lần, bấm «11 tab khác». Đã thấy ở 840, 1100, 1440 px.
- **Đề xuất** `Picker` nhận cờ giữ nguyên thứ tự và cờ bỏ chữ «Chưa chọn»; dải tab bật cả hai.
- **Phiếu đã dựng** P-B63, P-F10 (hàng 7 đánh số để phân biệt, chưa nói thứ tự).

### HD-319 · 🟡 · Menu Bố cục lúc thiếu chỗ: tiêu đề in hoa dài, lần mở đầu lệch sang phải

- **Thiết kế** A0: tiêu đề ngắn «Bố cục · Ctrl+\», câu trạng thái là một dòng riêng cỡ 12 px màu nhạt (`.lynote`, HTML dòng 1399, 1933); menu canh mép phải theo nút (`.pop.r`).
- **App** Cả câu nằm trong tiêu đề in hoa, giãn chữ 1,2 px: «BỐ CỤC · CTRL+\ · ĐANG HIỆN 1 KHUNG VÌ CỬA SỔ CHƯA ĐỦ RỘNG» rộng khoảng 480 px, menu to hơn gấp đôi (479 thay vì 213 px). Lần mở đầu sau khi đổi bố cục, mép phải menu vượt nút 109 đến 111 px và che cột công cụ; mở lần hai thì đúng chỗ. Nguyên nhân (đọc mã, khớp số đo): `Floating.svelte:87` đo bề rộng khi lớp nổi còn ở `left` của lần trước nên bị ép hẹp.
- **Cách thấy lại** Cửa sổ 1100 px, chọn «Ba cột», mở lại menu Bố cục. Thấy ở 1024, 1100, 1440 px.
- **Đề xuất** Đưa câu «Đang hiện 1 khung vì cửa sổ chưa đủ rộng» ra dòng phụ như A0. Ở `Floating`, đặt lại `left` về 0 trước khi đo; P-F81 đang sửa tệp này nên có thể nhận.
- **Phiếu đã dựng** P-F10, P-B07.

### HD-320 · 🟡 · Đóng bản chính xong, con trỏ đứng ở «Chọn Chương…», không ở «Viết tiếp»

- **Thiết kế** Màn «Chưa có tài liệu đang mở»: nút mở bài là nút chính, đứng đầu (HTML dòng 2231). L3 §5 (dòng 70): Viết tiếp mở lại đúng bản.
- **App** Ctrl+W, «Lưu và đóng tab»: focus vào «Chọn Chương…», nên Enter mở hộp Mở nhanh. «Viết tiếp · B2» đứng trước nhưng hiện sau, vì điểm Viết tiếp còn đang đọc lúc đặt focus (`app/src/app/StudioPage.svelte:447`). Kho chỉ đọc thì focus đúng «Viết tiếp». Hai nút cùng một kiểu. Tab mới là Hai cột thì cả hai ô trống đều có đủ hai nút giống nhau.
- **Cách thấy lại** Một tab, Ctrl+W, «Lưu và đóng tab», Enter. Đã thấy ở 1440 và 1100 px.
- **Đề xuất** Đọc xong điểm Viết tiếp mới đặt focus, hoặc dời focus khi nút vừa hiện mà tác giả chưa bấm gì; «Viết tiếp» là nút chính, chỉ ở ô đầu.
- **Phiếu đã dựng** P-F10.

### HD-321 · 🟡 · Kho chỉ đọc vẫn ghi «✎ Quyền sửa» và «Lưu và đóng tab»

- **Thiết kế** L3 §3 (dòng 37): mục Quyền sửa nói khung nào đang giữ quyền. Kho chỉ đọc thì không khung nào giữ.
- **App** Hai khung đều ghi «Chỉ đọc» mà thanh trạng thái ghi «✎ Quyền sửa: B2 · B2» (`app/src/lib/features/resume/status.ts:84`, chỉ xét số khung). Ctrl+W hiện «Lilikan lưu trước khi đóng.» và nút «Lưu và đóng tab», dù không có gì để lưu.
- **Cách thấy lại** `?vault=read-only`, mở một Chương, Hai cột, mở Chương bên; rồi Ctrl+W. Đã thấy ở Sáng và Tối.
- **Đề xuất** Kho chỉ đọc thì ẩn mục Quyền sửa; hộp đóng tab bỏ câu lưu, nút là «Đóng tab».
- **Phiếu đã dựng** P-B63, P-E26.

### HD-322 · 🟡 · Tương phản cao: tab con nào cũng gạch chân, chấm quyền sửa biến mất

- **Thiết kế** L3 §8 (dòng 106): chế độ này dùng màu hệ thống cho mọi điều khiển. L3 §6 (dòng 76): tab giữ quyền sửa có chấm.
- **App** Hai tab con cùng viền dưới 2 px, cùng độ đậm, không biết đang xem tab nào (`FrameArea.svelte:415`, viền trong suốt bị hệ thống tô màu). Chấm ở tab và ở đầu khung Liền khung ra trắng trên trắng (`TabStrip.svelte:438`, `DocFrame.svelte:202`). Chữ «✎ Đang sửa» ở đầu khung vẫn còn.
- **Cách thấy lại** Bật `forced-colors: active`, ba khung, chọn «Hai cột»; rồi Liền khung.
- **Đề xuất** Thêm vào P-F42: hàng 2f chỉ kể thành phần tab dùng chung, chưa kể tab con và chấm của Soạn thảo.
- **Phiếu đã dựng** P-B63.

## Đã khớp

- Dải tab 44 px, tab 36 px, ★, chấm, ×; tên dài cắt giữa, chú giải đủ tên và phím; tab đang mở luôn còn trên dải.
- Đổi tên: nhấp đúp, chuột phải; Enter chốt, Esc giữ tên cũ, xóa hết chữ thì về tên tài liệu.
- Năm bố cục: 662 : 442 px ở Hai cột 1440 px; Ba cột 608 : 320 : 320 px ở 1600 px; thấp 560 px thì xếp chồng về hai khung. Thu còn 1100 và 840 px: ba tab con, không mất khung.
- Liền khung: cách 1 px, không lề, không viền, chấm 8 px ở khung đang sửa.
- Tab màn: không tiêu đề lớn, không nút quay lại, ẩn Bố cục và thanh định dạng, biểu tượng riêng; Esc về nhãn tab, không đóng tab.
- Hồ sơ Wiki ở khung bên: vai trò «Tài liệu», «Chỉ đọc», focus và con trỏ ở lại bài.
- F6 đi đủ: thanh điều hướng, tab, thanh định dạng, từng khung, cột công cụ, thanh trạng thái.
- Khung bên lỗi mở có «Thử lại»; đang tải có «Đang tải…» (P-E79). Kho chỉ đọc: nút mờ có lý do.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-F10: ô trống và đầu trang khi không còn bản chính khớp chữ, lệch focus (HD-320); khe, viền ô trống, nút mở đạt 3,42 : 1 trở lên ở năm chủ đề; menu thiếu chỗ lệch (HD-319).
- P-E84: nút «Chọn Chương khác…» cùng kiểu với nút «Mở …», ở Sáng, Tối và Tương phản cao.
- P-E99: hai tab màn ở Sáng 1440, Tối 1100 và Tương phản cao; lệch HD-316. Chưa xem câu «đang tắt».
- P-F15: hồ sơ ở khung bên, Sáng và Tối 1440 px, khớp; ở 1100 px thì hỏi «Không đủ chỗ…».

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** lề 32 px, đầu trang riêng, hai nút ⋯ (P-F63); bóng ở khung (P-E98); khung viền quanh chữ và một khung không có tờ giấy (P-F01); dải chỉ đọc nền hồng (P-F42); hộp mở với focus ở × (HD-230); Tìm kiếm, Cài đặt ở ＋ (P-F19); Timeline, Mệnh đề ở ＋ (P-E49, P-E42); nhớ tab (P-E68); ⇥, Tách cửa sổ đã ẩn (P-F10); menu ＋ không biểu tượng (P-B63).

## Mục cũ của màn này

- **Đã sửa 30/12 (P-F10), đã thử lại:** HD-47 (nút và menu nói đang hiện mấy khung, vì sao), HD-48 (có «Viết tiếp», «Chọn Chương…»), HD-49 (khung bên ở lại đầu bài, cuộn 0 sau khi kéo khe và đổi ba bố cục), HD-50 (Liền khung còn sau khi mở lại, có ở Cài đặt), HD-52 (đã ẩn hai lệnh, nút mờ có lý do), HD-53, HD-54, HD-55, HD-56.
- **Còn:** HD-51, chờ P-F19.
