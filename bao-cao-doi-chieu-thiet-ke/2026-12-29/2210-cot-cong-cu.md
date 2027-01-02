# Đối chiếu giao diện · Ray và cột công cụ, cột Timeline · 29/12/2026 22:10 (UTC+07:00)

- **Main** 90b10a2203f62ee29086245e67ef8e43449fa4a2
- **Chuẩn dùng** theo bản sao (`1798520565-0dc5`): A0 (ray, cột, bảng Timeline), T4, A25 mục 2, 8, 9, L3, A1.2. Phiên này không mở canvas gốc. T3 chỉ để tra vì A0 đã ghép; số đo và thứ tự ray ở T4 §1 đã cũ (P-B64).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900, Sáng và Tối (không đủ mọi tổ hợp cho từng tình huống); cột 240, 280, 420 px.
  - Tình huống: đủ cảnh, chưa có cảnh, đang tải, lỗi `db.busy`, kho chỉ đọc, bản thảo độc lập, Chương 24 đoạn có ba cảnh, Chương kề, tab trống.
  - Đã mở: bảng Timeline, menu ⋯ của bảng, cửa sổ lớn, «Sắp xếp và ẩn», thanh nổi, hộp «Cảnh mới từ vùng chọn». Ray đủ năm công cụ và bảng Ghi chú ở màn mẫu `#/p/tool-rail` (chỉ Sáng).
  - Bàn phím: Tab, Enter, Esc, ↑↓ trên ray; Ctrl+Shift+L; End, Home trên tay kéo.
- **Chưa xem** Windows/WebView2; Ngà, Đồng cỏ, Giấy ấm, Tương phản cao; Telex, VNI; kéo tay kéo bằng chuột; Timeline tắt; «Cần gắn lại»; cảnh nhiều phần; Chương ở Lưu trữ; cột bên trái (app thật chưa đổi được vị trí thanh điều hướng). Bảng Kiểm tra, Ý tưởng, Phiên bản có lượt soát riêng.
- **Tóm tắt** Lệch đáng sửa nhất: ray của app thật chỉ có Timeline, và chưa phiếu nào nhận bảng Ghi chú, bảng Tài liệu. 🔴 0 · 🟠 7 · 🟡 4.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`; T4, A25, L3, A1.2 là bản chữ. Tệp mã không ghi thư mục thì ở `app/src/lib/features/scene-forms/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-57 · 🟠 · Ray thật chỉ có Timeline; Ghi chú và Tài liệu chưa phiếu nào nhận

- **Thiết kế** A1.2 #95 (dòng 105) và HTML dòng 3988: Tài liệu, Ghi chú, Timeline, Kiểm tra, Ý tưởng, Phiên bản.
- **App** Ray có hai nút: Timeline và Sắp xếp. Kiểm tra (P-E27), Ý tưởng (P-E29), Phiên bản (P-E25) đã có phiếu. Hai bảng còn lại thì không: bảng Ghi chú chỉ chạy ở màn mẫu (`tool-rail/register.sample.ts`), bảng Tài liệu chưa dựng. Lệnh `ed_note_add` có trong danh mục nhưng tìm trong lõi và adapter không thấy.
- **Cách thấy lại** Mở một Chương ở 1440 px, nhìn mép phải; so với `#/p/tool-rail`.
- **Đề xuất** Hai phiếu: ghi chú gắn đoạn (lõi rồi nối bảng), và bảng Tài liệu.
- **Phiếu đã dựng** P-B64 (để ngoài miền), P-B48.

### HD-58 · 🟠 · Trên ray, mũi tên và Esc không làm gì

- **Thiết kế** T4 §4 (dòng 43): ↑ ↓ đi giữa các bảng, Enter mở, Esc trả focus về vùng viết.
- **App** Enter mở được. ↑, ↓ và Esc đều để focus ở nguyên nút; muốn về bài phải bấm chuột hoặc Tab ngược. `ToolRail.svelte` chỉ nghe Ctrl+Shift+L. P-F03 hàng 3 chỉ thêm F6. Đã thử ở app thật và ở màn mẫu năm nút.
- **Cách thấy lại** Focus nút Timeline trên ray, bấm ↓ rồi Esc.
- **Đề xuất** Làm đúng T4 §4; có thể gộp vào P-F03.
- **Phiếu đã dựng** P-B64.

### HD-59 · 🟠 · Cột Timeline thiếu hình của Chương: khối theo độ dài, màu loại cảnh, đoạn chưa gắn

- **Thiết kế** T4 §3 (dòng 31, 32), A1.2 #33, HTML dòng 4068–4075 và 2195: khối cao theo số đoạn (11 px mỗi đoạn, từ 40 tới 150 px), vạch màu và biểu tượng theo loại cảnh, có chú giải màu; «Chưa gắn cảnh · ¶ …» kèm «+ Tạo cảnh từ các đoạn này»; dấu + giữa hai khối.
- **App** Danh sách phẳng. Cảnh 1 đoạn và cảnh 2 đoạn cùng cao 52 px; cảnh 15 đoạn cao 88 px chỉ vì tên dài ba dòng. Không màu, không biểu tượng. Chương 24 đoạn có ba cảnh: không chỗ nào nói đoạn 1, 19 và 21–24 chưa thuộc cảnh nào.
- **Cách thấy lại** Chương 24 đoạn, tạo cảnh ở đoạn 2–3, 4–18, 20, mở cột.
- **Đề xuất** TL chọn chuẩn trước: A25 mục 2 vẽ cột này đơn giản, và P-B71 dựng theo đó; nhưng bảng «Ghép vào A0» của A25 (dòng 257) chỉ thêm lệnh, không bỏ khối. Nếu giữ bản đơn giản thì nên sửa thiết kế A0. Nếu theo A0, «Chưa gắn cảnh» có ích nhất. P-T25 đang đổi kiểu danh sách, nên chờ xem có gồm cột này không.
- **Phiếu đã dựng** P-B71, P-B48; «Chỗ lệch bản sao» không nêu các điểm này.

### HD-60 · 🟠 · Cảnh trong cột không sửa, không xóa được

- **Thiết kế** A25 dòng 257 ghi rõ cột Timeline có ⋯ cảnh: Sửa cảnh…, Gắn thời gian…, Xóa cảnh…; dòng 269: chuột phải và Shift+F10 mở cùng menu.
- **App** Cảnh không có ⋯, chuột phải không ra menu (`ScenePanel.svelte`). Bấm «Cảnh dự kiến» thì tạo ngay «Cảnh dự kiến 1»; thông báo Hoàn tác tắt rồi thì ở cột không còn cách đặt tên hay bỏ. Cảnh nào tạo từ vùng chọn cũng ra «Hành động» khi chưa có cảnh loại khác, mà cột không đổi loại được.
- **Cách thấy lại** Bấm «Cảnh dự kiến», chuột phải lên dòng vừa thêm.
- **Đề xuất** Dùng lại menu và hộp «Sửa cảnh…», «Xóa cảnh…» của tab Timeline (P-B70, P-E19). «Gắn thời gian…» chờ phiếu về giờ.
- **Phiếu đã dựng** P-B71, P-B48.

### HD-61 · 🟠 · Cột quên mọi thứ khi rời Chương

- **Thiết kế** T4 §1 (dòng 11): bảng đang mở được nhớ theo tab. HTML dòng 2212: thứ tự ray «Lưu trên máy này». Dòng 4596, 4597: Cài đặt có «Độ rộng cột công cụ» và «Cột công cụ khi mở tài liệu» (mặc định Mở, dòng 2849).
- **App** Sang Thư viện rồi quay lại: cột đóng, bề rộng từ 420 về 280 px. Ẩn Timeline rồi tải lại: nút hiện lại. Tất cả là biến của `ToolRail.svelte:44–48`. Trang Cài đặt không có hai dòng trên, danh mục mã chưa có khóa.
- **Cách thấy lại** Mở cột, End trên tay kéo, sang Thư viện, mở lại Chương.
- **Đề xuất** Giữ trong phiên trước; lưu theo máy cùng P-E68 (phiếu này chưa nhắc tới cột). P-B64 ghi thứ tự ray «còn mở» nhưng chưa phiếu nào nhận.
- **Phiếu đã dựng** P-B64.

### HD-62 · 🟠 · Cửa sổ 1.100 px: mở cột thì vùng viết hẹp dưới mức

- **Thiết kế** L3 §7 và A1.2 #116 (dòng 126): khung chính từ 560 px, tính sau khi trừ cột công cụ. T4 §1 (dòng 14): vùng viết hẹp thì bảng thành lớp phủ, Esc đóng và trả focus về ray.
- **App** Vùng viết còn 539 px khi cột 280 và 399 px khi cột 420; cột chữ 491 và 351 px, thanh định dạng mất nút. Không có lớp phủ, Esc không đóng.
- **Cách thấy lại** Cửa sổ 1100 px, mở Timeline, End trên tay kéo.
- **Đề xuất** Vùng viết sắp dưới 560 px thì mở bảng thành lớp phủ. Ngưỡng 1.100 px của T4 đã cũ, TL chốt số. P-B64 để việc này cho phiếu nối vào Soạn thảo thật; P-B48 nối rồi nhưng không làm.
- **Phiếu đã dựng** P-B64, P-B48.

### HD-63 · 🟠 · Xem cột của Chương khác mà không nói, không có lối về

- **Thiết kế** HTML dòng 2186, 4081: «Đang xem cột Chương N · khung viết vẫn ở Chương M.» kèm nút «Về chương đang viết». Đầu cột có tên Chương và «thứ tự kể · n cảnh · n đoạn».
- **App** Bấm ‹ thì đầu cột đổi từ «Chương 2» sang «Chương 1», ngoài ra không có dấu nào. Không có tên Chương, số cảnh, nút về; đi xa mấy Chương thì phải bấm › từng ấy lần (`ScenePanel.svelte:112–120`). Tác giả dễ thêm nhầm cảnh dự kiến khi đang nhìn Chương khác.
- **Cách thấy lại** Truyện hai Chương, mở Chương 2, bấm ‹ trong cột.
- **Đề xuất** Thêm dòng báo và nút về khi Chương của cột khác Chương đang viết; thêm tên Chương ở đầu cột.
- **Phiếu đã dựng** P-B71, P-B48.

### HD-64 · 🟡 · Cột lỗi đọc: «Thử lại» xong mất focus

- **Thiết kế** Bảng không ghi riêng ca này. TL đã nhận cùng lỗi ở HD-33 (P-E91) và HD-55 (P-F10).
- **App** Enter ở «Thử lại», cảnh hiện ra nhưng focus về `body` (`ChapterScenes.svelte:238`).
- **Cách thấy lại** Đặt lỗi `db.busy` cho hai lượt `tlChapterScenesGet`, mở cột, Enter ở «Thử lại» tới khi đọc được.
- **Đề xuất** Focus về đầu bảng. Hai phiếu trên không chạm cột này.
- **Phiếu đã dựng** P-B48.

### HD-65 · 🟡 · Lề của cột tính hai lần nên đầu cột vỡ hàng

- **Thiết kế** HTML dòng 364: nội dung cách mép 16 px. Bàn giao P-B71: «từ 280 px là một hàng».
- **App** `.body` của cột đệm 16 px (`ToolRail.svelte:363`), `.panel` đệm thêm 12 px (`ScenePanel.svelte:208`). Ở 280 px nội dung còn 223 px thay vì 247 px, thụt 12 px so với chữ «Timeline», và nút «Cảnh dự kiến» rơi xuống hàng hai ngay ở bề rộng mặc định.
- **Cách thấy lại** Mở cột ở bề rộng mặc định.
- **Đề xuất** Bỏ đệm của `.panel` khi nằm trong cột.
- **Phiếu đã dựng** P-B71, P-B64.

### HD-66 · 🟡 · Bấm lại cảnh đang tô thì không bỏ tô

- **Thiết kế** HTML dòng 4073: bấm lần hai là bỏ tô. Dòng 2193: thanh «Đang tô ¶ 2–3 trên trang · Hiên nhà» kèm nút.
- **App** Bấm lần hai vẫn tô (`ScenePanel.svelte:165`), dù nút có `aria-pressed`. Cách duy nhất là «Bỏ tô», nằm dưới cả danh sách nên Chương nhiều cảnh phải cuộn; không ghi đang tô cảnh nào.
- **Cách thấy lại** Bấm một cảnh hai lần.
- **Đề xuất** Bấm lại thì bỏ tô.
- **Phiếu đã dựng** P-B71.

### HD-67 · 🟡 · Cột không có lối sang Timeline đầy đủ

- **Thiết kế** HTML dòng 2215, 4413: cuối bảng có «Mở Timeline toàn không gian». A1.2 #29 (dòng 40) cũng nêu ray Cảnh là một lối mở.
- **App** Bảng và menu ⋯ (chỉ có «Mở cửa sổ lớn») đều không có lối này. P-E49 mở Timeline ở khung Phụ bằng Bảng lệnh, không nhắc nút ở cột.
- **Cách thấy lại** Mở cột, xem cuối bảng và ⋯.
- **Đề xuất** Thêm nút vào P-E49, dùng chung cách mở của phiếu đó.
- **Phiếu đã dựng** P-B71, P-B48.

## Đã khớp

- Ray 64 px, nút 52 × 50 px, nền sẫm hơn bảng, vạch ngăn trước nút cố định, nút đang mở nền nhấn; chú giải «Timeline · bấm để đóng (Ctrl+Shift+L)».
- Cột mặc định 280 px, giới hạn 240 và 420 px bằng End, Home; viền 1 px; Ctrl+Shift+L thu, giãn mà con trỏ ở yên trong bài.
- Thứ tự năm công cụ ở màn mẫu đúng A1.2 #95.
- «Sắp xếp và ẩn»: ↑ ↓, ô hiện, «Đặt lại thứ tự»; ẩn bảng đang mở thì bảng đóng, focus về nút.
- Bấm cảnh thì tô đủ đoạn và cuộn tới; «Bỏ tô» trả focus về cảnh. Cảnh dự kiến viền đứt.
- Thanh nổi, hộp tạo cảnh: tên lấy sẵn, Neo và Timeline đúng; Esc giữ vùng chọn; có Hoàn tác.
- Câu trống, câu bản thảo độc lập, dải kho chỉ đọc đúng phiếu; kho chỉ đọc vẫn xem cảnh, nút ghi mờ.
- Cửa sổ lớn 640 px; Esc về nút ⋯.

**Nợ hình nay đã xem** (Chromium, Sáng và Tối; chưa thay cho lượt duyệt trên Windows):

- P-B64 (sổ cũ): ray, cột, đầu bảng, lớp «Sắp xếp và ẩn», cửa sổ lớn khớp; bảng Ghi chú mới xem ở Sáng. Lệch HD-58, HD-61, HD-62. Chưa xem 840 px, cột bên trái.
- P-B71 (sổ cũ): thanh nổi, hộp tạo cảnh, đoạn được tô khớp; cột lệch HD-59, HD-60, HD-63, HD-65, HD-66. Hộp «Timeline mới» và danh sách ở Thư viện chưa xem ở lượt này.
- P-B48: một khung đã xem ở 240, 280, 420 px; lệch thêm HD-57, HD-64. Dòng nhóm cảnh dự kiến mới xem ở Chương ngoài Quyển («Chưa phân bổ»). Chưa xem hai khung, «Cần gắn lại», hộp lúc đang lưu và lúc lỗi.

**Không ghi là lệch vì đã chốt, đã có phiếu, hoặc phiếu đã ghi:** hộp tạo cảnh mở ra focus ở nút × (P-F11 hàng 9; đã thấy gõ một dấu cách là hộp đóng, mất lượt tạo, nên thêm ca này khi làm); chữ tên bảng 15 px, nhãn ray 12 px, không huy hiệu, cửa sổ lớn 640 px (P-B64); tên loại cảnh, hộp không có ô loại cảnh, giờ của cảnh (P-B71); thanh nổi chưa có định dạng (HD-40, P-F03); câu chỉ đọc ở vùng viết (HD-38, P-F03); F6 (HD-42, P-F03); «Đang tải…» (P-E79); danh sách Chương lỗi ở bản thảo (P-E70 hàng 5); mặt trắng không có tờ giấy (HD-37, P-F01).

## Mục cũ của màn này

Không có: đây là lượt soát đầu của màn này. TL đã trả lời HD-47 đến HD-56 của lượt 21:10 và đổi mã phiếu theo #1250, đã chép vào sổ.
