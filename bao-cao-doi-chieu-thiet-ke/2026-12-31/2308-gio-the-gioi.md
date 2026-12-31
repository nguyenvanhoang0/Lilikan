# Đối chiếu giao diện · Gắn thời gian, trục thế giới (mẫu) · 31/12/2026 23:08 (UTC+07:00)

- **Main** 94ce9acbcfc4433940f13e08175c1c81aef38dfa
- **Chuẩn dùng** theo bản sao: A16 mục 3, 4 cho bảng cảnh và trục; A25 mục 1, 2, 6 cho hộp, phím và tình huống. Phiên này không mở canvas gốc.
- **Vì sao soát lại** A25 đổi ngày 30/12 (A1.2 #121). Phần đổi chỉ ở Timeline trong Thư viện, không thuộc màn này. Mã `features/world-time/` chưa đổi từ lần soát 30/12 13:09.
- **Đã xem** màn mẫu `#/p/world-time` chạy bằng `pnpm run dev` trên Chromium.
  - Ảnh: 1.440 × 900 và 1.100 × 900 ở Sáng và Tối; Tương phản cao nền sáng (Chromium giả lập) ở 1.440 và 1.100 px, lần trước chưa xem.
  - Tình huống mở và đo: thường, lần đầu, đang tải, chỉ đọc, kho bận, kho bị khóa, giờ tắt, 3.000 cảnh, `?case=world_only`, `?case=no_timeline`. Thêm lượt thay tên hai cảnh mẫu bằng tên 71 ký tự.
  - Hộp: chưa có giờ, đủ đầu cuối, ô sai, cuối trước đầu, chỉ đọc. Trục: Đều, Theo tỉ lệ, tách chấm gộp, kéo nền, hiện theo lịch.
  - Phím: ← →, Home, End, Enter, Esc, Tab vòng hộp, Hoàn tác.
- **Chưa xem** Windows/WebView2; lệnh thật của lõi (chờ P-E40); lỗi đọc (màn mẫu chưa có tình huống này); gõ Telex thật; Truyện có từ ba lịch; lượt này không đo lại Ngà, Đồng cỏ, Giấy ấm.
- **Tóm tắt** Lệch đáng sửa nhất: trục không có thanh cuộn, nên ở 1.100 px hai cảnh cuối nằm ngoài khung mà không có dấu hiệu nào. Mới: 🔴 0 · 🟠 1 · 🟡 2. Tám mục cũ còn cả, chờ P-E40.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/world-time/`. «A16», «A25» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là tệp ở `docs/thiet-ke/bang/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn. Phiếu đã dựng của cả ba mục là P-E23.

### HD-404 · 🟠 · Trục không có thanh cuộn, không cho biết còn cảnh ở ngoài khung

- **Thiết kế** A25 dòng 224: «Trục cuộn hai chiều bằng thanh cuộn và bàn phím». A16 HTML dòng 1088: khung trục là vùng cuộn gốc, `overflow-x:auto`.
- **App** `WorldAxis.svelte:410` dùng `overflow: clip` và tự giữ vị trí nhìn, không vẽ gì thay thanh cuộn. P-E23 không ghi điều này ở «Chỗ lệch bản sao».
  - 1.100 px, mở màn: trục rộng 860 px thấy bảy chấm, chấm cuối là 6. Cảnh 8 và 9 nằm ngoài, đường trục vẫn chạy tới mép như đã hết.
  - 3.000 cảnh: khoảng 2.900 chấm cách nhau 120 px. Kéo gần hết bề ngang trục một lượt chỉ đi 820 px, chừng bảy cảnh.
  - Chồng 12 cảnh cùng phút: thấy năm chấm, bảy chấm trên bị cắt đúng ở khe nên trông như chỉ có năm. Chỉ chú giải khi rê chuột mới nói «Cùng lúc với 11 cảnh khác».
- **Hại** Tác giả dễ tưởng mạch truyện dừng ở cảnh 6. Truyện dài thì không biết mình đang ở đoạn nào của trục, và không tới nhanh giữa trục được. Làn của Bộ lịch và Bản đồ Chương đều có thanh cuộn gốc.
- **Cách thấy lại** Cửa sổ 1.100 px, mở màn; hoặc `?state=many`.
- **Đề xuất** Giữ cách tự vẽ, vì ở tỉ lệ thật trục dài hơn mức trình duyệt cho phép (lý do ghi ở đầu tệp). Thêm một thanh cuộn ngang tự vẽ, kéo được, chỉ hiện khi còn phần ngoài khung; chồng cao hơn khung thì ghi số cảnh còn lại phía trên. Nên vào P-E40; không cần chờ A1.2 #112, mục đó nói về thu phóng.

### HD-405 · 🟡 · Tương phản cao: chấm mất hình tròn, thanh giờ mất hẳn

- **Thiết kế** Bảng không vẽ Tương phản cao; các màn khác đã nhận sửa cùng loại (P-F42, HD-402).
- **App** Chưa có luật `forced-colors` nào trong thư mục này.
  - Chấm chỉ còn con số, vì hình tròn là màu nền không viền (`WorldAxis.svelte:442`). Chấm lớn và nhỏ giống nhau. Chấm gộp cũng chỉ là «6», trùng cách ghi của cảnh thứ 6; chỉ nhãn «6 cảnh» bên dưới phân biệt.
  - Thanh từ đầu tới cuối cảnh thành màu nền (`WorldAxis.svelte:430`). Nó che đường trục, nên cảnh 2 có giờ cuối lại trông như trục bị đứt.
  - Nút «Trước mốc 0» đang bật chỉ khác ở chữ đậm và màu viền 1 px (`MarkField.svelte:157`).
- **Đề xuất** Chấm có viền `ButtonText`, chấm gộp giữ góc vuông có viền; thanh dùng `CanvasText`, thanh lấy từ cảnh sau nét đứt như HD-191; nút đang bật dùng `Highlight` như hàng 2h của P-F42. Nên vào P-E40, cùng chỗ với HD-402.

### HD-406 · 🟡 · Tên cảnh dài bị cắt trong bảng, không có chỗ xem đủ

- **Thiết kế** A16 HTML dòng 1005: tên cảnh `.lh-scn .nm` không bị giới hạn một dòng, tên dài thì xuống dòng.
- **App** Hàng cao cố định 60 px, tên một dòng rồi «…» (`SceneTable.svelte:198`), không có `title` (`SceneTable.svelte:105`); ô Đầu và Cuối thì có. Ở 1.100 px chỗ cho tên là 199 px, tên 71 ký tự cần 447 px nên mất hơn nửa; ở 1.440 px là 320 px. Muốn đọc đủ phải mở hộp.
- **Cách thấy lại** Bộ mẫu không có tên dài: thay tên «Đêm trước khi đi» trong `workspace.json` lúc tải trang.
- **Đề xuất** Thêm `title` cho tên, như ô Đầu và Cuối. Cho xuống hai dòng thì phải tính lại chiều cao hàng ảo, không cần cho việc này. Vào P-E40.

## Đã khớp

- **Trục:** thứ tự theo giờ, số trong chấm là thứ tự kể, chấm lớn 32 px ở mốc đầu của ngày, cảnh dự kiến viền đứt; Theo tỉ lệ gộp sáu cảnh, bấm thì tách và focus vào cảnh đầu của nhóm.
- **Bảng cảnh:** bốn cột đúng tên và thứ tự; ô chưa gắn viền đứt chữ màu nhấn, ô thiếu cuối nền ấm kèm lý do.
- **Hộp:** mở từ chấm hay ô đều vào đúng ô nhập đầu; câu báo ô sai nằm dưới ô. Thay đổi chung ở `modal.ts` (P-F11) không làm lệch focus của hộp này.
- **Phím:** ← → Home End, Enter, Esc về đúng nút đã mở; Tab trong hộp đi vòng đủ 15 chặng; chỉ đọc thì focus vào «Đóng».
- **Tình huống:** lần đầu, chỉ đọc, kho bận, kho bị khóa, chỉ thời gian thế giới. Không cuộn ngang trang ở tình huống nào, kể cả tên cảnh dài.
- **Nợ hình P-E23** (#1060): đã xem lại trục, chấm gộp, danh sách, hộp ở hai cách ghi, dải báo ở Sáng và Tối. Lệch ở HD-188, HD-191 và ba mục mới, còn lại khớp.

## Đã có phiếu hoặc đã chốt, không ghi

- Danh sách bỏ của P-E23, thu phóng (A1.2 #112), đang tải chỉ có chữ, dải báo chỉ đọc: như báo cáo 30/12 13:09.
- Kho bận hoặc bị khóa mà hộp ghi «Kho đang mở chỉ đọc»: do màn mẫu gộp ba tình huống làm một; P-E40 thay bằng lỗi thật của lõi.
- Tương phản cao mất dấu × của hộp, nút tới giới hạn: P-F42 hàng 2d, 2f.

## Mục cũ của màn này

Mã của màn chưa đổi nên tám mục đều còn, đã mở lại từng mục. TL nhận cả vào P-E40, phiếu chưa ai làm.

| Mã | Đo lại lần này |
|---|---|
| HD-188 | Còn: hiện theo Lịch bến, chấm 1 và 6 chỉ có giờ, cả 1.440 và 1.100 px |
| HD-189 | Còn: giờ tắt, Timeline tắt đều không có nút nào tới Công cụ và kiểm tra |
| HD-190 | Còn: 100 nút, khung 100 px, nội dung 396 px, 101 lần Tab |
| HD-191 | Còn: chữ đứng cùng màu; thanh chỉ khác độ mờ 45 % |
| HD-192 | Còn: «Gặp ông lái đò» không ghi theo lịch nào |
| HD-193 | Còn: lưu xong ô Cuối nền thường, chữ báo ở cột Thời lượng |
| HD-194 | Còn: viền vẫn là `--color-line` |
| HD-195 | Còn: Hoàn tác lưu giờ và xóa giờ đều về `body` |
