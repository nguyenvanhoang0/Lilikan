# Đối chiếu giao diện · Phiên bản và so sánh · 01/01/2027 01:10 (UTC+07:00) · lượt hai

- **Main** 9e94930eb764d2a8d875164117fba91269de1b3d
- **Chuẩn dùng** theo bản sao `1798614438-7b78`: A24 mục 2, 6, 8, 9; A13 mục 8, 9; L3 mục 6. Canvas gốc không đọc được nội dung ở phiên này (công cụ đòi người dùng cho phép); canvas nay ở bản `1798709977-b9b2`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu, có hiện thanh cuộn.
  - Màn thật trong Soạn thảo: 1.440, 1.600, 1.900, 2.200 px Sáng; 1.100 px Tối và Sáng; Tương phản cao (giả lập `forced-colors`).
  - Cột, menu ⋯ của bản chính, «Các mốc»; hộp Lưu phiên bản, Đặt làm bản chính, Khôi phục; So sánh, khung bản cũ, khung một mốc; Hoàn tác; hộp «Không đủ chỗ» ở 1.100 px.
  - Kho chỉ đọc, lỗi đọc danh sách, lỗi So sánh rồi Thử lại, một phiên bản có và không có mốc, bài 48 đoạn. Phím: Enter, Tab, ← →, Esc, chỗ focus về.
  - Màn mẫu `#/p/versions-sample`: thường, lần đầu, đang tải, kho bận, 60 phiên bản, mốc không còn.
  - Tương phản của đoạn khác ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; bài 20.000 tiếng, 200 mốc; cột đang tải ở màn thật (giữ `ver_list` lại nhưng cột đã có sẵn danh sách).
- **Tóm tắt** Lệch đáng sửa nhất: tạo v2 rồi viết, thanh trạng thái vẫn ghi «bản chính là v1» trong khi bản chính đã là v2. 🔴 0 · 🟠 2 · 🟡 3. Chín mục cũ HD-215 đến HD-223 đã sửa ở P-F69.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/` nếu không ghi khác. «HTML» là `docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html`. Phiếu đã dựng: P-B82, P-E25, P-F69. Phiếu tiếp theo của màn là P-F46, PR nháp #1678.

### HD-411 · 🟠 · Thanh trạng thái ghi sai bản chính sau khi viết vào phiên bản mới

- **Thiết kế** A13 dòng 122: thanh trạng thái có ô Phiên bản và bản chính («VI v5.12+ · đang viết», «chính v3»); dòng 146: chưa chọn tay thì bản chính là bản có lần ghi nội dung gần nhất. P-F69 Phần 2 ca 4: bản đang viết đúng là bản chính thì ghi «v2 · bản chính».
- **App** Bản chính tự động, tạo v2, viết thêm. Lưu xong, cột ghi v2 «Bản chính (tự động) · Đang viết», thanh vẫn ghi «v2 · bản chính là v1». Chờ gần 10 giây và viết thêm một lượt vẫn vậy. Đóng cột trước khi viết cũng vậy, lúc đó không còn chỗ nào trên màn ghi đúng.
- **Vì sao** `app/src/app/StudioStatus.svelte:122` chỉ đọc lại `ver_list` khi tác giả trở lại cửa sổ, sau một lượt ghi phiên bản, hoặc khi đổi bản đang mở. Lượt lưu chữ đầu tiên vào v2 mới làm bản chính đổi (lõi: `n4_versions/mod.rs`, `advance_revision`) thì không nằm trong số đó. Hoàn tác một lượt đặt bản chính hoặc mở lại app thì thanh đúng.
- **Hại** Tác giả tin bản xuất, bản đăng lấy v1, trong khi app lấy v2. Đây đúng là điều P-F69 Phần 2 định chữa, và là cách dùng mặc định. Để 🟠 vì cột vẫn đúng và thanh tự đúng khi trở lại cửa sổ.
- **Cách thấy lại** Chương mới, gõ vài chữ, cột Phiên bản › Tạo phiên bản… › Lưu, gõ thêm, chờ «Đã lưu».
- **Đề xuất** Cho lượt đọc này theo cả `savedAt`, như mục Cần xử lý ngay bên dưới đang làm; hoặc lấy danh sách cột đang giữ. Thêm ca vào `versions-live.spec.js`. Nên vào P-F46.

### HD-412 · 🟠 · Khung bản cũ đặt một thẻ trong khung, mất gần bốn phần mười bề ngang

- **Thiết kế** HTML dòng 391, 392, 522: bản cũ trải kín khung Phụ, nền chìm, chỉ một vạch ngăn bên trái, lề chữ 32 px.
- **App** Trong khung còn một thẻ có viền 1 px, bo góc 8 px, nền khác; lề cộng dồn 64 px bên trái.

  | Cửa sổ | Khung Phụ | Chữ bản cũ | Chữ khung Chính |
  |---|---|---|---|
  | 1.440 | 360 px | 218 px | 510 px |
  | 1.600 | 432 px | 298 px | 598 px |
  | 1.900 | 552 px | 418 px | 685 px |

  Theo thiết kế, ở 1.440 px sẽ còn khoảng 280 px chữ. P-F69 đã thu lề cho So sánh, chưa cho khung bản cũ.
- **Hại** Ở 1.440 px mỗi dòng chừng năm tiếng, bản cũ dài gấp đôi bản bên cạnh nên khó dò song song.
- **Cách thấy lại** 1.440 × 900, hàng v1 › «Mở ở khung Phụ».
- **Đề xuất** Khi `bare` thì `versions/VersionPane.svelte` bỏ viền, bo góc và lề riêng, để lề của khung làm việc đó. Nợ hình P-F69 ghi «đầu khung bản cũ» chưa đối chiếu: nay đã xem, đầu khung khớp, thân khung lệch ở mục này.

### HD-413 · 🟡 · Khung bản cũ và So sánh có hai thanh cuộn dọc

- **Thiết kế** HTML dòng 520 đến 522: một dải So sánh, dưới là bản văn; không có vùng cuộn lồng nhau.
- **App** Thân khung cao 693 px nhưng nội dung 717 px, nên luôn có thanh cuộn thứ hai chỉ chạy được 24 px, kể cả khi bài ngắn. Vừa mở So sánh thì khung đã tự cuộn 21 px, dải So sánh nằm sát đầu khung.
- **Vì sao** `studio-tabs/DocFrame.svelte:368` thêm 24 px đầu bài, còn `versions/VersionCompare.svelte` (`.compare.framed`) cao đúng 100 %.
- **Cách thấy lại** Mở So sánh hoặc khung bản cũ, nhìn mép phải của khung.
- **Đề xuất** Khung mốc và So sánh bỏ `.body::before`, hoặc trừ phần đó khỏi chiều cao. #1678 đang bọc lại khung này (`RevisionFrame.svelte`, `.revision` cao 100 %) nên nhiều khả năng vẫn còn lệch (mới đọc bản vá, chưa chạy): sửa cùng lúc.

### HD-414 · 🟡 · Nhãn tab cắt mất số phiên bản

- **Thiết kế** L3 dòng 80: nhãn tab dài thì cắt giữa. P-F69 ca 10: cùng một tên ở danh sách, tên tab và đầu khung.
- **App** Tab So sánh ghi «Chương chưa đặt tê… 1 ↔ v2», mất chữ «v» của v1. Tab của mốc ghi «Chương chưa đặt tên … 18:07», mất hẳn «v1». Đầu khung thì đủ.
- **Vì sao** `studio-tabs/labels.ts:7` (`splitLabel`) luôn giữ đúng 6 ký tự cuối. Đầu khung đã dùng `splitSnapshot`, tab thì chưa.
- **Hại** Hai mốc cùng giờ của hai phiên bản sẽ có nhãn giống nhau (suy từ cách cắt, chưa dựng được hai tab đó).
- **Cách thấy lại** 1.100 hoặc 1.440 px, một Chương tên từ khoảng 20 ký tự, bấm So sánh.
- **Đề xuất** Tab có `snapshot` thì cắt bằng `splitSnapshot` như đầu khung.

### HD-415 · 🟡 · Tương phản cao: đoạn nào cũng có vạch như đoạn khác

- **Thiết kế** HTML dòng 284 (`.paper .add`): chỉ chữ khác mới được tô.
- **App** Mọi đoạn đều có vạch đen bên trái, kể cả đoạn không đổi; đoạn khác chỉ còn nhãn «Sửa», đoạn đang xem có thêm viền. Đọc nhanh bằng vạch thì cả bài như đã sửa.
- **Vì sao** `versions/VersionPane.svelte`, `.block` để viền trái trong suốt; Tương phản cao đổi viền trong suốt thành màu chữ.
- **Cách thấy lại** Giả lập `forced-colors: active`, mở So sánh có ít nhất một đoạn không đổi.
- **Đề xuất** Khi `forced-colors`, đoạn không đổi bỏ viền và bù lề. Nên vào P-F42 cùng các mục Tương phản cao khác.

## Đã khớp

- **So sánh:** 1.100 đến 2.200 px đều mở ở tab riêng, mỗi bản 374 đến 924 px cho một đoạn; cột công cụ thu lại rồi trở về khi đóng. ← → chạy ngay sau khi mở bằng Enter; Thử lại từ lỗi thì focus cũng về trang So sánh. Nút mờ ở hai đầu. Gạch chân mới thêm hiện đúng, nhãn «Đổi định dạng».
- **Cột:** hàng cao 134 đến 162 px; ba phiên bản đứng trọn trong 676 px. Hai câu lúc có một phiên bản đúng cho cả ba trường hợp: chưa có mốc, có mốc, kho chỉ đọc chưa có mốc.
- **Hộp:** Đặt làm bản chính mở với focus ở nút chính, Khôi phục ở «Hủy», Lưu phiên bản ở ô tên. Esc ở hộp Lưu phiên bản và ở menu ⋯ trả focus về nút đã mở.
- **Đóng:** So sánh, khung bản cũ, khung một mốc đều trả focus về đúng nút của hàng.
- **Kho chỉ đọc:** nút ghi mờ, vẫn mở và so sánh được. Lỗi đọc danh sách, lỗi So sánh có Thử lại.
- **Tương phản:** chữ trong đoạn khác từ 8,82 : 1, vạch từ 5,37 : 1, năm chủ đề. Không cuộn ngang trang.
- **Nợ hình P-F69:** đã xem hàng gọn, ⋯, «Sửa lần cuối», đầu khung bản cũ, So sánh ở tab riêng, thanh trạng thái. Lệch ở HD-411 đến HD-414, còn lại khớp. Chưa xem hộp đóng tab và hộp chuyển khung Chính.

## Đã có phiếu hoặc đã chốt, không ghi

- 1.100 px: «Mở ở khung Phụ» còn hỏi «Không đủ chỗ»: P-F46 ca 6; hộp đó mở với focus ở ×: P-F42 hàng 6b.
- Đoạn dài đổi một chữ không tô chữ khác, tên «Lưu phiên bản» gây nhầm bản nào được đặt tên, đổi bản chính kéo theo chỗ viết: P-F46 ca 8, 11, 12.
- Câu chỉ đọc lặp ở trang và cột: P-F79. Viết xong tạo tiếp phiên bản mà bản trước không có mốc: P-F44.
- So sánh có hai nút đóng: P-F69 đã hỏi TL (câu 2), chưa có trả lời trong phiếu.

## Mục cũ của màn này

- **Đã sửa ở P-F69, đã mở lại xem:** HD-215, 216, 217, 218, 219, 220, 221, 222. Số tiếng của từng phiên bản (HD-219) TL để ngoài.
- **Đã sửa, còn một chỗ:** HD-223, mốc nay gọi bằng giờ và cùng tên ở danh sách, đầu khung; nhãn tab còn cắt mất, ghi tiếp ở HD-414.
- **Theo chốt của TL:** HD-224, nhãn ở thanh trạng thái nay có «bản chính là …»; chỗ ghi sai là HD-411.
- **Sổ:** HD-404 đến HD-406 TL đã nhận vào P-E40, HD-407 đến HD-410 vào P-E44 (theo phiếu trên `main`).
