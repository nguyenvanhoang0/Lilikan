# Đối chiếu giao diện · Soạn thảo: vùng viết, thanh công cụ, menu · 29/12/2026 20:10 (UTC+07:00)

- **Main** 6aaadf74e250137c03f80462ace06cfa808f2515
- **Chuẩn dùng** theo bản sao (`1798520565-0dc5`): A0 (vùng viết), T2, Hệ thiết kế, L3, A1.1, A1.2. Phiên này không mở canvas gốc. T1, L2 là bảng cũ, không dùng làm chuẩn.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900 ở Sáng và Tối; thêm 760 × 900 ở Sáng. Ngà, Đồng cỏ, Giấy ấm chỉ đo màu viền và nền giấy.
  - Tình huống: Chương 2 đoạn; Chương dài 30 đoạn có hai cấp tiêu đề và dấu phân cảnh; Chương mới còn trống; bản thảo trong Truyện và ở Thư viện; kho chỉ đọc; lỗi mở (`db.busy`); đang tải.
  - Đã mở: «Kiểu đoạn», «Chèn» với lưới Ký hiệu, ⋯ của Chương và của bản thảo, thanh Tìm và hàng Thay, thanh nổi khi bôi chữ, chuột phải.
  - Bàn phím: F6 và Shift+F6, Shift+Tab từ vùng viết, mũi tên, Home, End, Esc trên thanh định dạng, menu «Chèn» và menu ⋯; Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+K, Ctrl+F, Ctrl+H.
- **Chưa xem** Windows/WebView2 và phông Segoe UI; Tương phản cao; Telex, VNI; hình của lỗi lưu (đặt lỗi `io.disk_full` nhưng chưa dựng ra được màn lỗi); hộp «Thay tất cả»; xuất Markdown; nút «Thêm» khi thanh hẹp dưới 760 px. Tab, bố cục, cột công cụ và thanh trạng thái thuộc màn khác.
- **Tóm tắt** Lệch đáng sửa nhất: bấm vào phần giấy trống dưới bài thì vùng viết mất con trỏ và chữ gõ sau đó không vào đâu. 🔴 0 · 🟠 9 · 🟡 4.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`; T2, L3, A1.1, A1.2 là bản chữ. Mục nào cũng đã thấy ở hai lần mở màn khác nhau.

### HD-34 · 🟠 · Bấm chỗ trống trên trang giấy thì mất con trỏ, chữ gõ không vào bài

- **Thiết kế** `.fpaper` cao hết khung (`min-height:100%`, HTML dòng 3805): cả tờ giấy là chỗ viết. Hệ thiết kế: «Mở là viết ngay.» Bảng không ghi riêng cú bấm vào chỗ trống.
- **App** Vùng viết chỉ cao bằng chữ. Chương mới: 32 px trong khung cuộn 606 px. Bấm bên dưới hoặc hai bên chữ: focus sang khung cuộn (`DocFrame.svelte`, `data-frame-body`, `tabindex="-1"`). Gõ «Hạnh» ở Chương mới sau cú bấm đó: bài vẫn trống, không có dấu hiệu gì.
- **Cách thấy lại** Tạo Chương mới, bấm vào giữa trang giấy, gõ. Thử lại ở 1100 px, Tối, Chương có chữ: cũng vậy.
- **Đề xuất** Bấm vào chỗ trống dưới bài thì con trỏ về cuối bài; bấm hai bên chữ thì về dòng ngang đó. Khung chỉ đọc giữ như nay.
- **Phiếu đã dựng** P-B10, P-B95. Chưa thấy phiếu mở nào nhận.

### HD-35 · 🟠 · Khung viền 2 px bao quanh chữ suốt lúc viết

- **Thiết kế** Dấu «đang sửa» nằm ở khung, không ở khối chữ: viền quanh cả tờ giấy (HTML dòng 578), hoặc chấm màu nhấn khi Liền khung (HTML dòng 583–584, A1.2 #98).
- **App** `DocEditor.svelte:86` vẽ viền khi `.ProseMirror:focus-visible`. Vùng viết luôn khớp điều kiện này, kể cả khi bấm chuột, nên viền hiện cả buổi viết. Chương ngắn: một hộp ôm sát chữ, cách tên bài 6 px. Chương dài: hai vạch dọc chạy suốt màn. Có ở cả năm chủ đề đã đo.
- **Cách thấy lại** Mở một Chương bất kỳ.
- **Đề xuất** Bỏ viền ở vùng viết; con trỏ và dấu ở khung đã đủ báo chỗ gõ. Nếu cần giữ cho Tương phản cao thì chỉ vẽ trong `forced-colors`.
- **Phiếu đã dựng** P-B04. P-E98 chỉ bỏ bóng.

### HD-36 · 🟠 · Viết ở cuối Chương dài: dòng đang gõ dính mép dưới

- **Thiết kế** A1.2 #54 (dòng 64): cuối mỗi vùng cuộn chính có khoảng trắng khoảng 1/3 màn hình. Riêng tờ giấy ở A0 chỉ vẽ đệm dưới 24 px, nên hai chỗ này cần chốt lại với nhau.
- **App** Khung cuộn đệm dưới 16 px (`DocFrame.svelte:301`). Gõ ở cuối Chương 30 đoạn: đáy con trỏ ở 808 px, mép khung ở 813 px. Cuộn hết cỡ thì dòng cuối cũng chỉ lên tới 789 px. Tác giả viết tiếp truyện dài luôn nhìn xuống đáy màn.
- **Cách thấy lại** Chương dài hơn một màn, Ctrl+End, gõ vài dòng.
- **Đề xuất** Thêm khoảng trống khoảng 1/3 chiều cao khung sau đoạn cuối, làm cùng HD-34 để chỗ đó cũng bấm được. P-E85 thêm hàng «Chương sau» ở cuối bài, P-E81 ca 10 chỉ lo lúc mở lại app; nên chốt chung chỗ đặt.
- **Phiếu đã dựng** P-B95.

### HD-37 · 🟠 · Một khung thì không có trang giấy

- **Thiết kế** A1.2 #67 (dòng 77): một mình thì khung rộng bằng trang và ở giữa. HTML dòng 4414 và 468: tờ giấy 822 px (chữ 680 px), viền 1 px, đứng giữa nền bàn; đệm trong 40 px trên, 64 px phải, 76 px trái.
- **App** `layout.ts:235`: một khung chiếm cả vùng, không lề. Ở 1440 px, mặt trắng rộng 1.159 px, viền 0, không thấy nền bàn; tên bài cách thanh định dạng 24 px. Ở 1100 px vùng khung rộng 819 px, gần bằng tờ giấy, nên chỉ thiếu viền. Cột chữ 685 px ở giữa thì đúng L3 §7.
- **Cách thấy lại** Mở một Chương ở 1440 px, đo `.frame.flat`.
- **Đề xuất** TL chọn: dựng tờ giấy như A0, hoặc ghi vào thiết kế rằng một khung thì tràn. P-E98 đang viết «trang giấy và các khung tách nhau bằng viền 1 px», mà một khung hiện chưa có viền để tách.
- **Phiếu đã dựng** P-B63, P-B95; hai bảng Chỗ lệch chưa ghi điểm này. Quyết định TL 23/12 chỉ nói vùng hẹp dưới 560 px.

### HD-38 · 🟠 · Kho chỉ đọc: câu báo sai chỗ, nút mờ không nói vì sao

- **Thiết kế** A1.1 §6 (dòng 169): dải «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.» T2 §4 (dòng 62): lệnh mờ phải nêu lý do.
- **App** `DocPane.svelte:592` ghi «Tài liệu này đang mở chỉ để đọc ở khung này.», chữ nhỏ ở góc trái, ngoài cột chữ. Câu này chỉ hiện khi kho chỉ đọc, nhưng đọc như thể khung khác sửa được. Tám nút trên thanh định dạng đều mờ, chú giải vẫn là «Đậm (Ctrl+B)» (`FormatBar.svelte:147`), không có lý do.
- **Cách thấy lại** `?vault=read-only` trước `#/studio/…`; rê vào nút Đậm.
- **Đề xuất** Dùng `loi.vault.read_only` như P-E74, P-E82, P-E91. Chú giải nút mờ thêm lý do: kho chỉ đọc, hoặc quyền sửa đang ở khung khác.
- **Phiếu đã dựng** P-B10, P-B75, P-B95. Ba phiếu kể trên không chạm Soạn thảo.

### HD-39 · 🟠 · Định dạng còn thiếu chưa có phiếu: gạch chân, danh sách, trích dẫn, liên kết, menu «Thêm»

- **Thiết kế** T2 §2 và HTML dòng 3865–3873, 3909: Kiểu đoạn có 7 mục; «Thêm» có Gạch chân, Gạch ngang, Xóa định dạng, hai loại danh sách, Liên kết; ghim được 4 lệnh. ED-02 xếp phần lớn nhóm này vào P0.
- **App** Kiểu đoạn 3 mục, không có «Thêm». Ctrl+U không làm gì. P-B75 cố ý không vẽ nút chưa lưu được, đúng phiếu; nhưng phần mở rộng lược đồ mới chỉ là issue #383, còn mở, chưa thành phiếu.
- **Cách thấy lại** Mở «Kiểu đoạn»; bôi chữ rồi bấm Ctrl+U.
- **Đề xuất** TL mở phiếu từ #383, hoặc ghi rõ nhóm này ngoài bản đầu.
- **Phiếu đã dựng** P-B75, P-B25.

### HD-40 · 🟠 · Bôi chữ và chuột phải không có lệnh định dạng, chưa có phiếu

- **Thiết kế** T2 §3 (dòng 54–56) và HTML dòng 3975–3985: thanh nổi có Đậm, Nghiêng, Ngoặc, rồi Ghi chú, Wiki, Cảnh. Menu chuột phải gọi cùng lệnh.
- **App** Thanh nổi chỉ có «Tạo cảnh từ vùng chọn…». Chuột phải trong bài không mở menu của app: trang không chặn sự kiện, nên trên Windows sẽ ra menu mặc định của WebView2 (chưa thử trên Windows).
- **Cách thấy lại** Bôi vài chữ; bấm chuột phải lên chữ.
- **Đề xuất** Một phiếu nhỏ: Đậm, Nghiêng, Ngoặc vào thanh nổi sẵn có; menu chuột phải có Cắt, Chép, Dán và các lệnh đó.
- **Phiếu đã dựng** P-B71, P-B48 ghi «Các lệnh khác của thanh nổi để phiếu của chúng»; P-B75 ghi ở Không làm. Chưa thấy phiếu đó.

### HD-41 · 🟠 · Menu ⋯ của tài liệu thiếu lệnh quản lý, và gọi bản thảo là Chương

- **Thiết kế** HTML dòng 1934–1935 và 4431–4447: «Lệnh của tài liệu» có Đổi tên F2, Tìm và thay, Ngôn ngữ, Phiên bản…, Tiến độ Chương…, Lịch sử mở và sửa, nhóm Mang ra ngoài, Chuyển sang Quyển khác…, Lưu trữ.
- **App** `StudioPage.svelte:656`: Chương có 3 mục, đều là mang ra ngoài. Muốn chuyển Quyển phải về trang Truyện. Tên nút là «Thao tác Chương» (`studio.menu.label`) kể cả khi đang mở bản thảo.
- **Cách thấy lại** Bấm ⋯ ở một Chương, rồi ở một bản thảo.
- **Đề xuất** Đổi tên nút thành «Lệnh của tài liệu». Thêm trước những lệnh app đã có: Đổi tên, Tìm và thay, Chuyển sang Quyển khác… P-E33 để «lưu trữ từ Soạn thảo» ở Ngoài miền; Phiên bản… nên gắn vào P-E25, Tiến độ Chương… mở trang Tiến độ.
- **Phiếu đã dựng** P-B51, P-B60, P-E17. P-B63 ghi «menu tài liệu của A0 thuộc phiếu khác». P-E29, P-E87 chỉ thêm Ghi ý nhanh và Tập trung.

### HD-42 · 🟠 · F6 bỏ qua thanh điều hướng, cột công cụ và thanh trạng thái

- **Thiết kế** T2 §7 (dòng 88), L3 §7: điều hướng → tab → thanh định dạng → vùng viết → cột công cụ → thanh trạng thái.
- **App** F6 chỉ quay vòng ba chỗ: tab, thanh định dạng, vùng viết. `StudioTabs.svelte:186` ghi phần còn lại thuộc phiếu của chúng; cột công cụ và thanh trạng thái nay đã nối (P-B48, P-E26) mà chưa vào vòng.
- **Cách thấy lại** Từ vùng viết bấm F6 tám lần. Shift+F6 cũng vậy.
- **Đề xuất** Thêm ba vùng vào vòng F6. Cài đặt đang ghi phím này là «Đi qua các vùng».
- **Phiếu đã dựng** P-B63, P-B48, P-E26.

### HD-43 · 🟡 · Mở Tìm từ chữ đang bôi: thanh nổi vẫn nằm trên bài

- **Thiết kế** T2 §3 (dòng 54): thanh nổi không che dòng đang có con trỏ.
- **App** Bôi chữ rồi Ctrl+F: ô tìm nhận đúng chữ, nhưng «Tạo cảnh từ vùng chọn…» còn nguyên và che dòng phía trên. Enter sang kết quả 2: thanh vẫn ở chỗ cũ. Ở dòng đầu bài, nó che nửa trên chính chữ vừa tìm. `SceneLayer.svelte:98` không xét focus đã rời vùng viết.
- **Cách thấy lại** Chương dài, bôi «ó chướng», Ctrl+F, Enter.
- **Đề xuất** Ẩn thanh nổi khi thanh Tìm mở hoặc focus không còn ở vùng viết hay ở chính thanh đó.
- **Phiếu đã dựng** P-B71, P-B48, P-B74.

### HD-44 · 🟡 · Tiêu đề trong bài và đầu giấy lệch số đo

- **Thiết kế** HTML dòng 3943–3944: Tiêu đề 1, 2 đậm 600, cách trên 10 và 0 px, cách dưới 8 px. HTML dòng 83, 4356: dòng nhỏ 11 px, tên bài đậm 500, cách dưới 18 px.
- **App** Tiêu đề 1, 2 đậm 500, cách trên 32 px, cách dưới 16 px (`DocEditor.svelte:100`). Dòng nhỏ 10,5 px, tên bài đậm 400, cách dưới 16 px (`PaperHead.svelte`). Cỡ tiêu đề 27,75 và 21,6 px là sát thiết kế.
- **Cách thấy lại** Đo `.ProseMirror > h2`, `.kicker`, `.paper h2`.
- **Đề xuất** Tăng độ đậm hai cấp tiêu đề. Khoảng cách trên 32 px dễ đọc hơn 0–10 px của A0: nên sửa thiết kế.
- **Phiếu đã dựng** P-B04, P-B95.

### HD-45 · 🟡 · Viền «Kiểu đoạn» và ô Tìm nhạt hơn viền điều khiển

- **Thiết kế** `.tb.bd2` (HTML dòng 316) và `.inp` (HTML dòng 94) dùng `--ctl`; L3 §8: viền điều khiển 3 : 1.
- **App** Cả hai dùng `--color-line`, trong suốt 16% (`FormatBar.svelte:379`, `FindBar.svelte:367`); token đúng là `--color-control-line`.
- **Cách thấy lại** Đo `border-top-color` của `[data-slot=style]` và `.find-bar input` ở Sáng, Tối.
- **Đề xuất** Đổi hai chỗ này sang `--color-control-line`. P-E55 đang làm đúng việc đó cho `Button`, `MenuButton`, `Dropdown` nhưng không gồm hai tệp này.
- **Phiếu đã dựng** P-B75, P-B74.

### HD-46 · 🟡 · «← Thư viện» to hơn tên Chương

- **Thiết kế** `.crumb` 13 px (HTML dòng 79); phân cấp chữ của Hệ thiết kế: mục 15 px, thân 14 px.
- **App** Liên kết quay lại 16 px, gạch chân, màu nhấn; tên Chương ngay cạnh 15 px. `StudioPage.svelte:1561` không đặt cỡ chữ: cùng nguyên nhân với HD-11, HD-31.
- **Cách thấy lại** Đo `.back` và `#studio-title`.
- **Đề xuất** Đặt `--font-size-body` hoặc nhỏ hơn cho đầu trang Soạn thảo.
- **Phiếu đã dựng** P-B10, P-B59.

## Đã khớp

- Đoạn thường: 18,5/32 px, thụt 1,4em, cách 8 px. Dấu phân cảnh cách 14 px, `✦✦✦` giãn, ở giữa.
- Tên bài 35 px, dòng «Truyện › Quyển · Chương», chân giấy «Lilikan · Chương 1» và «1 / 1 chương».
- Thanh định dạng: thứ tự nút, vạch ngăn, «Tìm» ở cuối, một hàng ở 760, 1100, 1440 px. Hoàn tác, Làm lại mờ khi không còn bước.
- Phím trên thanh: một điểm Tab, mũi tên, Home, End, Esc về vùng viết. Trong «Chèn»: mũi tên đi đúng ô, Esc về nút.
- Menu ⋯: nhóm «Mang ra ngoài», «Bản thảo» và dòng phụ; Esc về nút.
- Thanh Tìm: ô đếm «1 / 30 kết quả trong Cầu Bến Gió», ‹ ›, ⋯, «Thay…»; Ctrl+H mở sẵn hàng thay; Esc về vùng viết. Kho chỉ đọc vẫn mở được bằng Ctrl+F.
- Chương mới: vào là có con trỏ, gõ được ngay. Lỗi mở: «Thử lại» xong focus vào vùng viết.
- Tối ở 1440 và 1100 px: nhìn trên ảnh chữ rõ, không cuộn ngang.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-E17: thụt đầu dòng, dấu phân cảnh, menu ⋯ khớp. Chưa xem thẻ việc nền, Picker.
- P-B75 (sổ cũ): thanh và hai menu khớp phiếu; viền «Kiểu đoạn» lệch (HD-45). Chưa xem ⋯ khi chỗ chứa hẹp.
- P-B74 (sổ cũ): thanh và màu chỗ tô khớp ở Sáng, Tối; viền ô lệch (HD-45). Chưa xem hộp «Thay tất cả?».
- P-B95: dòng nhỏ, tên bài, chân khung, lỗi mở đã xem; lệch HD-37, HD-44. Hai khung để lượt «tab và khung».

**Không ghi là lệch vì đã chốt, đã có phiếu, hoặc phiếu đã ghi:** nút 40 px, 10 ký hiệu, bỏ gõ tắt, ⋯ thay «Thêm» khi hẹp (P-B75); mọi nút mờ kể cả «Tìm» khi không có khung sửa (TL 28/12, #834); giữ đầu trang trên dải tab, tên bài không sửa trên giấy (P-B95); thanh Tìm nằm trong khung, bỏ «Chỉ khớp cả từ» (P-B74, P-B95); phông, cỡ chữ (P-E57); Tập trung (P-E87); bỏ bóng (P-E98); Chương trước, sau (P-E85); ghi ý nhanh (P-E29); Wiki, Ctrl+K (P-E47); Kiểm tra (P-E27); Phiên bản (P-E25); «Đang tải…» (P-E79, P-E80); lưu lỗi (P-E93); nhãn nút quay lại khi mở lại app (P-E81).

## Mục cũ của màn này

Không có: đây là lượt soát đầu của màn này.
