# Đối chiếu giao diện · Soạn thảo: tab và khung · 29/12/2026 21:10 (UTC+07:00)

- **Main** 5df7e26d718d27a58c8a558aa7f767b62777e21e
- **Chuẩn dùng** theo bản sao (`1798520565-0dc5`): L3, A0 (dải tab, khung), A24 mục 3, A1.2. Phiên này không mở canvas gốc. L2 là bảng cũ, chỉ dùng cho khe kéo như P-B63 đã ghi.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900 ở Sáng và Tối; thêm 1280 và 1600 px ở Tối, 1024 × 768 ở màn mẫu. Ngà, Đồng cỏ, Giấy ấm chỉ đo màu viền.
  - Tình huống: một tới ba Chương; Chương ngắn và dài hơn khung; ô trống; đóng hết bản chính; kho chỉ đọc; khung bên lỗi mở (`db.busy`) và đang tải.
  - Đã mở: menu ＋, Bố cục (năm bố cục, Liền khung), ⋯ và chuột phải của tab, ⋯ của khung Phụ, danh sách tab thừa (12 tab), ba hộp «Đóng tab…», «Chuyển bản thảo chính…», «Không đủ chỗ…».
  - Bàn phím: Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+1, `Ctrl+\`, Ctrl+Shift+E, Ctrl+Shift+M, Shift+F10; mũi tên và Home trên khe; mũi tên ở tab con và menu; Enter, Esc ở ô đổi tên, menu, hộp. Kéo khe bằng chuột, nhấp đúp.
- **Chưa xem** Windows/WebView2; Tương phản cao; Telex, VNI; thu phóng 125–200 %; tab toàn không gian trong app thật (chưa có tab nào).
- **Tóm tắt** Lệch đáng sửa nhất: ở cửa sổ 1.100 px chọn bố cục nào cũng không thấy gì đổi, và app không nói vì sao. 🔴 0 · 🟠 6 · 🟡 4.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`; L3, A24, A1.2, T2 là bản chữ. Tệp mã không ghi thư mục thì ở `app/src/lib/features/studio-tabs/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-47 · 🟠 · Chọn bố cục ở cửa sổ hẹp: màn không đổi, không nói vì sao

- **Thiết kế** L3 §7 (dòng 87–90): thiếu chỗ thì khung thừa thành tab con. A1.2 #116 (dòng 126): không đủ chỗ thì hỏi, có «Mở ở tab mới». A0 có dòng trạng thái của tab ngay trong menu Bố cục (HTML dòng 1933, 4312).
- **App** 1100 px, một Chương: vùng khung 819 px, dưới mức 928 px. Chọn cả bốn bố cục nhiều khung đều vẫn một khung; nút đổi biểu tượng và tên thành «Ba cột», menu đánh dấu mục đó. Ô trống không hiện nên cũng mất lối mở Chương bên cạnh. Ở 1440 px (1.159 px) và 1280 px, «Ba cột» cũng chỉ ra hai cột. Không có câu báo nào (`TabStrip.svelte:71`, `layout.ts:158`).
- **Cách thấy lại** Cửa sổ 1100 px, mở một Chương, chọn «Hai cột».
- **Đề xuất** Giữ luật của P-B63 (nhớ bố cục đã chọn, rộng lại thì hiện). Thêm lý do: mục không đủ chỗ ghi «Cần cửa sổ rộng hơn», và một dòng ở đầu menu như A0. P-E84 chỉ hỏi khi mở một Chương ở khung phụ, không chạm menu này.
- **Phiếu đã dựng** P-B63, P-B99.

### HD-48 · 🟠 · Đóng bản chính xong chỉ còn ô trống không có nút nào

- **Thiết kế** Màn «Chưa có tài liệu đang mở»: tiêu đề, câu «Mở một chương từ Thư viện hoặc tạo nháp…» và nút (HTML dòng 2231). L3 §5 (dòng 70): Viết tiếp mở lại đúng bản và vị trí.
- **App** Hộp hỏi hứa «Viết tiếp vẫn mở lại đúng bản», nhưng màn sau đó không có «Viết tiếp». Ô trống ghi «mở một tài liệu vào đây» mà không có nút, vì danh sách gợi ý rỗng khi không có bản chính (`app/src/app/StudioPage.svelte:466`). Đầu trang vẫn ghi «Đang viết»; «Trở lại vùng viết» mờ. Chỉ ai nhớ Ctrl+P mới có lối (dòng đầu là «Viết tiếp»).
- **Cách thấy lại** Một tab, Ctrl+W, «Lưu và đóng tab». Đã thử ở 1440 px Sáng và 1100 px Tối.
- **Đề xuất** Không còn bản chính thì ô trống có nút «Viết tiếp · <tên Chương>» và nút mở danh sách Chương; đầu trang không ghi «Đang viết». P-E84 thêm nút chọn Chương ở ô trống nhưng chưa có ca không còn bản chính.
- **Phiếu đã dựng** P-B63, P-B95.

### HD-49 · 🟠 · Đổi bố cục hay kéo khe thì khung bên tự cuộn, mất tên bài

- **Thiết kế** L3 §5 (dòng 68): đổi bố cục chỉ sắp lại khung. P-B95 Bất biến 7: vị trí cuộn giữ nguyên khi đổi bố cục.
- **App** Khung bên đang ở đầu bài (cuộn 0). Lần đầu bề rộng khung đổi, nó nhảy xuống 77 px: dòng nhỏ và tên bài biến mất, dù không ai cuộn. Ở 1600 px có lúc là 119 px. Lệnh cuộn đến từ `restore()` ở `app/src/lib/features/tool-rail/reading-place.ts:35`, nối vào khung ở `app/src/app/DocPane.svelte:183`. Có thể do chỗ đọc được ghi trước khi đầu bài hiện ra (suy từ mã, chưa kiểm).
- **Cách thấy lại** Hai cột, hai Chương dài hơn khung, mở Chương bên rồi bấm một mũi tên trên khe. Đổi sang «Hai trên, một dưới» cũng vậy.
- **Đề xuất** Khung đang ở đầu bài thì giữ ở đầu bài; đầu bài hiện xong mới ghi chỗ đọc.
- **Phiếu đã dựng** P-B64 (`reading-place.ts`), P-B95.

### HD-50 · 🟠 · Liền khung mất khi mở lại app, không có trong Cài đặt

- **Thiết kế** A1.2 #98 (dòng 108): chọn được ở menu Bố cục **và** ở Cài đặt › Giao diện, «Khoảng cách giữa các khung».
- **App** Bật Liền khung rồi tải lại: về Có khe. Trang Cài đặt không có mục này. Khóa `ui.frame_gap` đã có trong danh mục mã nhưng ngoài màn mẫu không chỗ nào đọc hay ghi.
- **Cách thấy lại** Menu Bố cục › Liền khung, tải lại trang, mở Hai cột.
- **Đề xuất** Lưu bằng `ui.frame_gap` và thêm dòng ở Cài đặt. P-E68 nhớ tab, khung nhưng không nêu lựa chọn này; P-E03 để ngoài vì lúc đó chưa có khóa hoặc chưa có tác dụng.
- **Phiếu đã dựng** P-B63, P-B77, P-E03.

### HD-51 · 🟠 · Menu ＋ không có Tìm kiếm và Cài đặt, chưa phiếu nào nhận

- **Thiết kế** A1.2 #99 (dòng 109): hai trang này mở được thành tab, nhóm «Trang ứng dụng» ở ＋.
- **App** Menu ＋ của app thật chỉ có «Tab soạn thảo mới». Muốn tìm hay đổi cài đặt phải rời Soạn thảo. Màn mẫu có đủ nhóm; `SearchPage`, `SettingsPage` đã có kiểu `embedded` (P-B77) nhưng chưa nơi nào bật trong app thật.
- **Cách thấy lại** Bấm ＋ ở một Chương.
- **Đề xuất** Mở phiếu nối #99. Timeline, Mệnh đề, Hành trình viết ở ＋ đã có P-E49, P-E42, P-E99 nên không tính vào mục này.
- **Phiếu đã dựng** P-B63, P-B77; P-B95 ghi «chưa vào tab».

### HD-52 · 🟠 · Hai lệnh luôn mờ ở khung Phụ, không nêu lý do, chưa phiếu nào nhận

- **Thiết kế** L3 §4 «Nhận mở nhanh (⇥)»; A24 mục 3 «Tách cửa sổ», «Ghép về tab» (dòng 161, 224); L3 §5 kéo khung sang tab khác (dòng 69). T2 (dòng 23, 62): lệnh mờ phải nêu lý do.
- **App** ⇥ hiện ở mọi khung Phụ chỉ đọc và «Tách cửa sổ» ở ⋯, cả hai luôn mờ (`DocFrame.svelte:63`, nút ⇥ cùng tệp). Chú giải của ⇥ chỉ là «Đặt làm khung nhận mở nhanh». Kéo khung sang tab khác chưa có. P-B63 để ba việc này ngoài miền, từ đó chưa có phiếu nhận. Kho chỉ đọc: «Sửa ở đây», «Đặt làm chính» mờ cũng không nêu lý do; P-F03 hàng 2 chỉ nhận nút định dạng.
- **Cách thấy lại** Hai cột, rê vào ⇥; mở ⋯ của khung Phụ.
- **Đề xuất** Ẩn ⇥ và «Tách cửa sổ» tới khi làm, hoặc mở phiếu. Thêm lý do kho chỉ đọc cho hai nút kia vào P-F03.
- **Phiếu đã dựng** P-B63.

### HD-53 · 🟡 · Tab mới nào cũng tên «Tab mới»

- **Thiết kế** A0 đánh số «Tab mới 3», «Tab mới 4» (HTML dòng 4304).
- **App** Mở 12 tab: danh sách «6 tab khác» có sáu dòng «Tab mới» giống hệt nhau, ô lọc không giúp được (`StudioTabs.svelte:141`).
- **Cách thấy lại** Ctrl+T nhiều lần tới khi có nút tab thừa.
- **Đề xuất** Thêm số cho tab trống chưa đặt tên.
- **Phiếu đã dựng** P-B63.

### HD-54 · 🟡 · Khe kéo, viền ô trống và nút «Mở Chương…» quá nhạt

- **Thiết kế** L3 §8b (dòng 124): khe là viên 5 × 44 px, màu đạt 3 : 1; §8 (dòng 96): viền điều khiển 3 : 1. Ô trống viền gạch 1,5 px màu `--ctl` (HTML dòng 602).
- **App** Cả ba dùng `--color-line`. Tương phản với nền: Sáng 1,35, Ngà 1,28, Đồng cỏ 1,32, Giấy ấm 1,33, Tối 1,61. Viền ô trống 1 px. Cỡ khe 5 × 44 px đúng.
- **Cách thấy lại** Hai cột, đo `.grip span`, `.cell.empty`, `.openers button` (`FrameArea.svelte`, phần style).
- **Đề xuất** Đổi sang `--color-control-line`: đo được 3,42 trở lên ở năm chủ đề. P-E55 để nút tự vẽ ở ngoài miền; có thể gộp vào P-F03 hàng 5.
- **Phiếu đã dựng** P-B63.

### HD-55 · 🟡 · Khung bên lỗi mở: «Thử lại» xong mất focus

- **Thiết kế** Bảng không ghi riêng ca này. TL đã nhận cùng lỗi ở trang Quyển, trang Truyện (HD-33, P-E91 hàng 6).
- **App** Enter ở «Thử lại» trong khung bên: bài hiện ra nhưng focus về `body`. Cùng loại với HD-33; khung chính thì đúng.
- **Cách thấy lại** Đặt lỗi `db.busy` cho lượt `edDocOpen` của khung bên, bấm «Thử lại».
- **Đề xuất** Focus vào thân khung vừa mở lại, như khi mở từ ô trống. P-E91 sửa `LoadError` mà khung này cũng dùng; thêm một ca cho khung bên là đủ kiểm.
- **Phiếu đã dựng** P-B95.

### HD-56 · 🟡 · Chú giải ở dải tab không ghi phím

- **Thiết kế** Tab: «… · Ctrl+1» (HTML dòng 4298). Nút Bố cục: «Bố cục của tab (Ctrl+\)» (HTML dòng 1933).
- **App** «Cầu Bến Gió · có bản chính · giữ quyền sửa» và «Bố cục của tab: Hai cột», không có phím (`TabStrip.svelte`, hàm `describe`). Phím bố cục chỉ thấy khi đã mở menu; phím tới tab thì không chỗ nào trên dải ghi.
- **Cách thấy lại** Rê vào tab và nút Bố cục.
- **Đề xuất** Thêm phím vào chú giải, chỉ cho tab 1 đến 9; tên cho trình đọc màn hình giữ như nay.
- **Phiếu đã dựng** P-B63.

## Đã khớp

- Dải tab cao 44 px, tab 36 px; ★, chấm quyền sửa, ×; tên dài cắt giữa, chú giải đủ tên; tab đang mở luôn còn trên dải khi 12 tab.
- Đổi tên: nhấp đúp, chuột phải, Shift+F10, ⋯; Enter chốt.
- Năm bố cục ở 1440 px đúng thứ tự ô; Hai cột 60 : 40 (666 : 445 px). Khe dừng ở 560 và 320 px, mũi tên đổi 5 %, Home và nhấp đúp về đầu.
- Liền khung: cách nhau 1 px, không lề, không viền, không bóng, chấm 8 px ở khung đang sửa. Có khe: viền nhấn 2 px quanh khung đang sửa.
- Đầu khung 42 px: vai trò, tên, trạng thái, thao tác đúng thứ tự; hẹp thì xuống hai hàng như A0.
- «Sửa ở đây», «Đặt làm chính», ⇆ đúng vai trò và quyền; mỗi lúc một khung sửa được; địa chỉ và đầu trang theo bản chính.
- Thu cửa sổ còn 1100 px khi có hai Chương: khung phụ thành tab con, mũi tên chuyển được.
- Hai hộp «Đóng tab đang giữ bản thảo chính?» và «Chuyển bản thảo chính sang tab này?» đúng chữ A0; Esc ở hộp đóng tab trả con trỏ về bài.
- Kho chỉ đọc: mở được khung bên, mọi khung «Chỉ đọc», Ctrl+Shift+E không làm gì.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-B63 (sổ cũ): dải tab, đầu khung, tab con, năm bố cục, Có khe và Liền khung khớp; khe kéo lệch màu (HD-54). Chưa xem 840 px.
- P-B95: hai khung, khung Phụ đang sửa, ô trống, lỗi mở ở khung bên, Tối đã xem; lệch HD-48, HD-49, HD-54, HD-55. Chưa xem 840 px.
- P-B99: hộp «Không đủ chỗ» ở Sáng, Tối đúng A1.2 #116: ba nút, nút chính «Mở ở tab mới», lý do nút Thay mờ nằm trong thân hộp, Esc về khung viết. Chưa xem bốn chủ đề còn lại và Tương phản cao.

**Không ghi là lệch vì đã chốt, đã có phiếu, hoặc phiếu đã ghi:** khe 16 px, menu ＋ và Bố cục không biểu tượng, đóng khung Chính không hỏi, đóng tab cuối còn một tab trống, ⋯ là lệnh của tab (P-B63); đầu khung ẩn khi chỉ có một khung, đầu trang nằm trên dải tab (P-B95); bóng ở khung (P-E98); một khung không có tờ giấy (HD-37, P-F02); F6 (HD-42, P-F03); câu báo chỉ đọc (HD-38, P-F03); ô trống chỉ mời Chương liền kề (P-E84); «Đang tải…» (P-E79, P-E80); nhớ tab khi mở lại app (P-E68); Wiki, Timeline ở khung phụ (P-E49).

## Mục cũ của màn này

Không có: đây là lượt soát đầu của màn này. TL đã trả lời HD-34 đến HD-46 của lượt 20:10, đã chép vào sổ.
