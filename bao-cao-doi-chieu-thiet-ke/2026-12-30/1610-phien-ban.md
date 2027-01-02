# Đối chiếu giao diện · Phiên bản và so sánh · 30/12/2026 16:10 (UTC+07:00)

- **Main** 7b86565b227b6c1a2a24416523809ef872a112b0
- **Chuẩn dùng** theo bản sao: A24 mục 2, 6, 8, 9; A13 mục 8, 9; L3 mục 4; A3 F12 và phần Ba tầng. Canvas gốc không đọc được ở phiên này: công cụ đòi người dùng cho phép. Canvas nay ở bản `1798614438-7b78`, mới hơn bản sao (`1798520565-0dc5`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Màn mẫu `#/p/versions-sample`, `#/p/version-compare-sample`: 1.440 × 900 Sáng, 1.100 × 900 Tối. Tình huống thường, lần đầu, đang tải, chỉ đọc, kho bận, 60 phiên bản, mốc không còn.
  - Màn thật trong Soạn thảo (P-E25): 1.440 và 1.900 px Sáng, 1.100 px Tối; đo thêm khung So sánh ở 1.600, 1.700, 1.800, 2.200 px. Kho chỉ đọc (`?vault=read-only`), lỗi so sánh, lỗi tạo.
  - Hộp Lưu phiên bản, Đặt làm bản chính, Khôi phục; So sánh, khung Phụ, «Các mốc», Hoàn tác. Phím: Tab, ← →, Enter, Esc, chỗ focus về.
  - Tương phản đo ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
- **Chưa xem** Windows/WebView2; lõi thật; lỗi đọc danh sách (đã thử gây lỗi nhưng cột vẫn dùng danh sách có sẵn); gõ Telex thật; Tương phản cao; Doc 20.000 tiếng, 200 mốc.
- **Tóm tắt** Lệch đáng sửa nhất: ở cửa sổ 1.600 đến 1.900 px, So sánh chen vào khung Phụ nên mỗi bản chỉ còn 90 đến 150 px chữ. 🔴 0 · 🟠 5 · 🟡 5.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/versions/` nếu không ghi khác. «A24», «A13», «L3», «A3» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html`. Phiếu đã dựng: P-B82 (màn mẫu), P-E25 (nối màn thật). Phiếu tiếp theo của cột này là P-F46, đang `cho`.

### HD-215 · 🟠 · So sánh ở khung Phụ quá hẹp để đọc

- **Thiết kế** HTML dòng 279, 391: hai bản chia đôi cả vùng viết, lề trong 32 px. P-E25: «khung hẹp thì mở ở tab mới».
- **App** Bề rộng dòng chữ của mỗi bản, cột Phiên bản đang mở:

  | Cửa sổ | Mở ở | Chữ mỗi bản |
  |---|---|---|
  | 1.100 | tab mới | khoảng 160 px (tính từ khung 236 px) |
  | 1.440 | tab mới | 332 px |
  | 1.600 | khung Phụ | 90 px |
  | 1.700 | khung Phụ | 110 px |
  | 1.800 | khung Phụ | 130 px |
  | 1.900 | khung Phụ | 150 px |
  | 2.200 | khung Phụ | 210 px |

  Ở 1.900 px mỗi dòng chừng ba tiếng, thanh So sánh xuống hai hàng. Khung Chính rộng khoảng 770 px bên cạnh lại hiện đúng bản v2 đang so.
- **Vì sao** `planFrame` chỉ hỏi vùng khung có đủ cho hai cột không (`studio-tabs/tabs.ts:579`), không tính So sánh cần hai cột trong một khung.
- **Hại** Cửa sổ rộng hơn lại đọc khó hơn 1.440 px.
- **Cách thấy lại** Cửa sổ 1.600 × 900, một Chương có v1 và v2 khác nhau, cột Phiên bản › v1 › So sánh.
- **Đề xuất** Mỗi bản còn dưới khoảng 320 px chữ thì mở tab mới, như ở 1.440 px. Ở 1.100 px đã là tab mới mà vẫn hẹp: thu cột công cụ khi mở So sánh thì đủ chỗ. P-F46 ca 7 ghi 1.920 px «như nay, ở khung phụ»: TL xem lại ca đó với số đo trên.

### HD-216 · 🟠 · Vừa mở So sánh, ← → không chạy

- **Thiết kế** A24 dòng 198: ← → cho dải so sánh; dòng 227: «So sánh › ← → giữa các chỗ».
- **App** Mở So sánh bằng Enter ở 1.440 và 1.900 px rồi bấm →: vẫn «1 / 2». Bấm Tab một lần vào nút «Chỗ kế tiếp →» thì → mới chạy. Ở màn mẫu thì chạy ngay.
- **Vì sao** Trang tự nhận focus khi dựng (`VersionCompare.svelte`, `onMount`), nhưng Soạn thảo đưa focus về thân khung ngay sau đó (`studio-tabs/StudioTabs.svelte:200`). Thân khung nằm ngoài vùng nghe phím.
- **Đề xuất** Nghe phím ở thân khung, hoặc để khung có mốc nhận focus ở phần So sánh. Thêm ca thử trên `versions-live.spec.js`: mở xong bấm → ngay.

### HD-217 · 🟠 · Khung bản cũ ghi vai trò «Tài liệu», bên trong lại ghi «Khung Phụ»

- **Thiết kế** L3 dòng 50: phiên bản cũ mở ở khung **Phụ**; Tài liệu là Wiki, Timeline, ý tưởng, tư liệu. HTML dòng 428: một dòng đầu «Khung Phụ · v… · Chỉ đọc · Đóng khung Phụ».
- **App** Mọi khung mở từ cột Phiên bản nhận vai `doc` (`app/src/app/StudioPage.svelte:884`), nên có hai dòng đầu: «Tài liệu · Chương 1 · … · v1 · Chỉ đọc ×», rồi «Khung Phụ · v1 · Chỉ đọc · Khôi phục… · Đóng khung Phụ». So sánh cũng ghi «Tài liệu» và ghi «v1 ↔ v2» hai lần. Ở 1.440 px khung nằm một mình trong tab mà vẫn gọi là «Khung Phụ».
- **Hại** Hai tên cho một khung, hai nút đóng cạnh nhau; chữ của bài bắt đầu thấp hơn chừng 50 px.
- **Đề xuất** Dùng vai Phụ, gộp thành một dòng đầu: tên bản, «Chỉ đọc», lệnh, một nút đóng.

### HD-218 · 🟠 · «Chưa có mốc để so sánh» nằm trên «Các mốc (3)»

- **Thiết kế** A24 dòng 180: câu này là của tình huống Chưa có mốc.
- **App** Câu hiện khi chỉ có một phiên bản, không xét mốc (`VersionsPanel.svelte`, `versions.length < 2`). Viết ba lượt rồi rời Chương: cột ghi «Chưa có mốc để so sánh…», ngay dưới là «Các mốc (3)». Kho chỉ đọc vẫn khuyên «Lưu một phiên bản» trong khi nút Tạo đang mờ.
- **Đề xuất** Có mốc thì đổi câu, ví dụ «Mới có một phiên bản. Mở «Các mốc» để đọc lại bản trước.» Kho chỉ đọc thì bỏ vế khuyên lưu. P-B82 đã chọn hiện câu này khi có một phiên bản, nhưng lúc đó cột chưa có «Các mốc».

### HD-219 · 🟠 · Hàng phiên bản chỉ có giờ tạo; chưa phiếu nào nhận phần còn lại

- **Thiết kế** A13 dòng 125, 126: «12 mốc · 5.12 hôm qua», «1.262 tiếng · Sẵn sàng đăng». HTML dòng 531: dòng phụ của bản đang viết có giờ sửa «Bản đang thao tác · 14:35».
- **App** Mỗi hàng chỉ có «Tạo 30/12/2026, 09:06» (`labels.ts`, `createdText`). Bản đang viết sửa cả buổi vẫn ghi giờ tạo. v1 và v2 tạo cùng lúc thì hai dòng giống hệt.
- **Hại** Không biết bản nào viết gần đây, bản nào dài hơn, nếu chưa mở từng bản.
- **Đã có phiếu, không kể ở đây** ngày đăng (P-F46), đã gửi ai (P-F48), đổi tên (P-F46, P-G19).
- **Đề xuất** Thêm «sửa lần cuối …» trước: `ver_list` đã trả `saved_utc_ms` của mốc cuối. Số tiếng cần lõi trả thêm, vì `DocVersionInfo` chưa có. TL ghi vào P-F46 hoặc mở phiếu riêng.

### HD-220 · 🟡 · Đóng So sánh hay khung Phụ thì mất focus

- **Thiết kế** A24 dòng 200: «đóng khung Phụ về hàng phiên bản»; dòng 257: «Đóng về hàng».
- **App** Bấm Enter ở «Đóng so sánh» hoặc «Đóng khung Phụ»: focus về `body`, ở cả 1.440 và 1.900 px. Màn mẫu thì về đúng nút của hàng.
- **Đề xuất** P-F46 ca 6 đã nhận khi mở ở tab mới; ca 7 ghi «như nay» nên chưa sửa khi mở ở khung Phụ. Mở rộng ca 7: focus cũng về hàng.

### HD-221 · 🟡 · Ở bề rộng mặc định, ba nút của một hàng xếp thành ba dòng

- **Thiết kế** HTML dòng 285, 294, 295: cột 330 px, nút cao 28 px chữ 12 px, xếp nhiều nút trên một dòng.
- **App** Cột mặc định có 247 px cho mỗi hàng; ba nút rộng 142, 88, 167 px nên mỗi nút một dòng. Hàng v1 cao 240 px, v2 cao 212 px: thấy chưa tới ba phiên bản trong 676 px. Kéo cột rộng thêm 20 px thì còn hai dòng, hàng thấp đi 62 px. 60 phiên bản thì tới v1 phải bấm Tab 176 lần (màn mẫu).
- **Đề xuất** Dùng nút nhỏ, hoặc bớt lề nút, để «Mở ở khung Phụ» và «So sánh» chung một dòng. Nút 32 px đã được P-B82 ghi là chỗ lệch; việc xuống ba dòng thì chưa.

### HD-222 · 🟡 · Hộp Đặt làm bản chính, hộp Khôi phục mở với focus ở nút ×

- **Thiết kế** A3 dòng 27: nút chính ghi kèm phím Enter.
- **App** Vừa mở hộp mà bấm Enter là đóng hộp, không đặt. Hộp Lưu phiên bản thì đúng: focus ở ô tên, Enter là lưu.
- **Đề xuất** Đặt focus ở nút chính của hộp Đặt làm bản chính; ở hộp Khôi phục đặt tại «Hủy» nếu muốn chắc tay. Cùng loại với HD-204, HD-211: nên sửa một lần ở `Dialog`.

### HD-223 · 🟡 · Mốc không có số, tên trong khung bỏ mất giờ

- **Thiết kế** A13 dòng 144: mốc theo phiên gọi là v3.2, v5.12.
- **App** «Các mốc» chỉ liệt kê ngày giờ tới phút; ba lượt viết trong một phút thành ba dòng giống hệt. Mở một mốc thì dòng đầu trong khung ghi «Khung Phụ · v1», giống hệt khi mở cả v1 (`RevisionFrame.svelte`, `sideOf`); giờ của mốc chỉ còn ở tên tab và đầu khung ngoài.
- **Đề xuất** Ghi «v1.3 · 09:08», và dùng đúng tên đó ở mọi chỗ. Nếu TL không muốn hiện số mốc thì ít nhất dòng đầu trong khung phải có giờ.

### HD-224 · 🟡 · Đầu tài liệu không có nhãn phiên bản; chưa phiếu nào nhận

- **Thiết kế** A24 dòng 244: «Đầu tài liệu: nhãn phiên bản đang mở»; A13 dòng 117 đến 119: bản đang viết và bản chính.
- **App** Chỉ thanh trạng thái có «v2 · Viết lại cảnh cầu». Đầu trang và đầu khung Chính chỉ có tên Chương. Tắt mục đó, hoặc thanh hẹp gấp nó vào ⋯, thì không còn chỗ nào trên trang cho biết đang viết bản nào.
- **Đề xuất** TL chọn: thêm nhãn khi Doc có từ hai phiên bản, bấm mở cột; hoặc giữ thanh trạng thái và sửa thiết kế. Bản đồ phiên bản (A13 mục 2) cũng chưa có phiếu: P-B82, P-E25 đều để ngoài.

## Đã khớp

- **Cột:** bản mới trên đầu, xếp theo số; dấu «Bản chính», «Bản chính (tự động)», «Đang viết»; bản đang viết có viền nhấn 5,37 : 1 trở lên; nút của chính nó mờ. Bản có nhãn trùng số không lặp.
- **Tạo phiên bản:** Esc trả focus về nút; tạo xong chỗ viết sang bản mới, ở màn thật con trỏ về vùng viết.
- **So sánh:** bản số nhỏ bên trái; năm kiểu khác có cả dấu lẫn chữ; một đoạn vừa dời vừa sửa là một chỗ hai nhãn; hai khung cuộn theo từng chỗ; nút mờ ở hai đầu; «Hai bản giống nhau». ← → chạy đúng ở màn mẫu.
- **Đặt làm bản chính:** ba hàng Đổi, Giữ, Dò lại ở màn mẫu, hai hàng ở màn thật như P-E25; Hoàn tác trả đúng về tự động, câu báo đúng.
- **Tình huống:** mốc không còn báo tại hàng và nhận focus; chỉ đọc và kho bận thì lệnh ghi mờ, xem và so sánh vẫn được; lỗi so sánh, lỗi tạo có Thử lại khi mã cho phép (đã thử `vault.locked`).
- **Tương phản:** chữ từ 5,02 : 1, viền nút từ 3,63 : 1, vạch của đoạn khác từ 5,37 : 1, năm chủ đề. Không cuộn ngang trang ở 1.100 px.
- **Nợ hình P-B82, P-E25:** đã xem cột, ba hộp, trang So sánh, khung một mốc, «Các mốc», các tình huống. Lệch ở HD-215 đến HD-224, còn lại khớp. Ngà, Đồng cỏ, Giấy ấm mới đo tương phản; dòng «Bạn đang viết v2» chưa mở lại ở lượt này.

## Đã có phiếu hoặc đã chốt, không ghi

- Đóng So sánh ở 1.440 px để lại «Tab mới» trống; đoạn sửa dài không tô chữ khác; So sánh từ một mốc; viết bản mới từ bản cũ; đổi tên: P-F46.
- «★ Bản chính: <tab>», thanh trạng thái không nói bản chính là bản nào, lối về tự động: P-F47.
- Hộp Lưu không có Ghi chú; thẻ dấu nằm dưới tên; nút 32 px; nền chữ chỉ đọc; bản số nhỏ bên trái: bảng «Chỗ lệch bản sao» của P-B82.
- Nhánh, điểm gộp: tài liệu 15 để ở bước 11.

## Mục cũ của màn này

Không có, đây là lần soát đầu. Sổ đã chép câu trả lời của TL 30/12 15:38: HD-206 đến HD-214 vào P-F68; cột Gọn của HD-209 để đợt 6.
