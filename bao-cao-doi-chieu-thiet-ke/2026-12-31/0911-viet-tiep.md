# Đối chiếu giao diện · Viết tiếp và thanh trạng thái · 31/12/2026 09:11 (UTC+07:00)

- **Main** c49a9a5c210d63b3b12a1fef75d14b928e3af7ec
- **Chuẩn dùng** theo bản sao (`1798614438-7b78`): A24 mục 5, 6, 9 (mục 5 vừa đổi theo A1.2 #121); A0 thanh trạng thái; A1.1 mục 3; B4 «Màn 4c»; A1.2 #54, #96, #119. Phiên này không mở được canvas gốc.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ và chủ đề: thẻ ở 1440 Sáng và 1100 Tối; thanh ở 1440, 1100 và vài ca 840 px, chủ yếu Sáng; hộp nối lại kho và tab Hành trình viết ở cả 1440 Sáng và 1100 Tối.
  - Thẻ: có điểm, đang đọc, đọc lỗi rồi «Thử lại», kho rỗng, kho lỗi.
  - Dải báo: hai ca «đang ở Lưu trữ» và «đoạn không còn», có gõ thêm và lưu.
  - Thanh: đang sửa, đang lưu, đã lưu, đang thử lại, đã thôi thử, sao lưu lỗi, sao lưu tạm dừng, tạm dừng cùng lúc lưu lỗi, hai khung tên dài, tab trống, tab Hành trình viết, kho chỉ đọc. Đã mở menu chọn mục, ⋯, hộp ba lối, hộp dựng lại, hộp kết quả nối lại.
  - Bàn phím: F6, Tab từ vùng viết, Enter trên thẻ, Enter và Esc ở các hộp trên.
- **Cách dựng tình huống** lưu lỗi, sao lưu lỗi, hai ca dải báo dùng móc lỗi của bộ lệnh mẫu; sao lưu tạm dừng dùng `?backup-missing=workspace`. Không phải lõi thật.
- **Chưa xem** Windows/WebView2; Ngà, Đồng cỏ, Giấy ấm, Tương phản cao; Telex, VNI; năm ca còn lại của dải báo (mã dải không đổi từ lượt trước); thẻ của bản thảo và kho chỉ đọc; thẻ khi điểm mất (câu mới của P-E70); mục Cần xử lý, Mục tiêu hôm nay khi có số; tab Thuật ngữ bản dịch.
- **Tóm tắt** Lệch đáng sửa nhất trong ba mục mới: ở tab Hành trình viết, thanh vẫn ghi số tiếng, đoạn, phiên bản của Chương ở tab khác. 🔴 0 · 🟠 1 · 🟡 2. Tám mục cũ còn nguyên, một mục đã sửa một phần; phần lớn chờ P-F20.

## Sai lệch

Đường dẫn HTML ở `docs/thiet-ke/bang/`, bản chữ ở `docs/thiet-ke/van-ban/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-331 · 🟠 · Ở tab Hành trình viết, thanh vẫn là của Chương ở tab khác

- **Thiết kế** A0 dòng 4478: tab toàn không gian thì sau trạng thái lưu chỉ có một mục tên màn («Timeline · <Truyện> · <n> Chương»); số tiếng, đoạn, phiên bản, quyền sửa, bản chính nằm ở nhánh còn lại nên không hiện. Dòng 4207 kể Timeline, Wiki × Timeline, Mệnh đề, Tìm kiếm, Cài đặt; Hành trình viết thành tab sau đó (A1.2 #119), app xếp nó ở nhóm «Toàn không gian».
- **App** Tab Hành trình viết đang mở, thanh ghi «★ Bản chính: Bến đợi · 3 tiếng · Đoạn 1 / 1 · v1 · bản chính». Không có tên màn. Bấm «3 tiếng» thì cột Kiểm tra của Chương mở ra; ở 1100 px cột đè lên Hành trình viết, che nút «Mục tiêu viết…». `StudioStatus` nhận khung đang sửa, không xét tab đang mở là màn (`app/src/app/StudioPage.svelte:2140`, `:2141`).
- **Cách thấy lại** Mở một Chương, «Tab mới» › Hành trình viết, nhìn thanh, bấm «3 tiếng».
- **Đề xuất** Thêm một ca vào P-F83: tab đang mở là một màn thì thanh chỉ còn trạng thái lưu, tên màn và phần sao lưu. Phiếu đó đã ẩn cột công cụ ở tab này (HD-316) và đã sửa `status.ts`. Nếu chỉ ẩn cột thì «3 tiếng» và «v1» trên thanh thành nút bấm không ra gì.
- **Phiếu đã dựng** P-E26, P-E99, P-E27, P-E25.

### HD-332 · 🟡 · «Độ dài 15 %» không nói bao nhiêu trên bao nhiêu, bấm không mở Kiểm tra

- **Thiết kế** A0 dòng 4490: chú giải «<số tiếng> / <số dự kiến> tiếng · độ dài chương dự kiến», bấm mở cột Kiểm tra.
- **App** Mục là chữ, không phải nút; chú giải chỉ ghi «Độ dài chương dự kiến» (`StudioStatus.svelte`, `actions` có bốn mục: `words`, `review_queue`, `last_backup`, `version`). Đứng cạnh «303 tiếng» là nút, trông giống hệt nhau. Tác giả thấy 15 % mà không biết đích là bao nhiêu nếu không vào nơi khác.
- **Cách thấy lại** Bật «Độ dài chương dự kiến» ở menu trên thanh, rê chuột rồi bấm vào mục.
- **Đề xuất** Thêm vào P-F79 (ca 4 đưa «Dự kiến 2.000 tiếng» vào cột Kiểm tra): mục này mở cột đó, chú giải có hai số.
- **Phiếu đã dựng** P-E26, P-E27.

### HD-333 · 🟡 · Hộp «Không thấy thư mục kho»: focus ở nút ×, nút chính rớt xuống dòng hai

- **Thiết kế** B4 «Màn 4c» (bản chữ dòng 137): «Chỉ chỗ mới…» là nút chính và nhận focus đầu. HTML dòng 380: «Để sau, vẫn viết» và «Chỉ chỗ mới…» cùng một hàng, «Dựng lại bộ tệp…» là dòng liên kết bên dưới. Hộp ở Soạn thảo không có mẫu riêng (nợ hình P-E90), phiếu chốt nó có đúng các lối của màn 4c.
- **App** Mở từ «Sao lưu tạm dừng» thì focus ở nút «Đóng» (×), bấm Enter là hộp đóng, không làm gì. Màn 4c lúc mở app thì đúng: focus ở «Chỉ chỗ mới…». Hộp rộng 480 px, ba nút cần 536 px kể cả khe, nên hàng đầu là hai nút phụ (140 và 253 px), nút chính một mình ở hàng hai (`app/src/lib/features/settings/VaultFolderRecovery.svelte`, `Dialog` cỡ `medium`).
- **Cách thấy lại** Mở `/?backup-missing=workspace`, «Để sau, vẫn viết», mở một Chương, bấm «Sao lưu tạm dừng…» ở thanh.
- **Đề xuất** Focus ở nút chính; «Dựng lại bộ tệp…» thành dòng liên kết như 4c để hai nút còn lại vừa một hàng. P-F42 hàng 6b chỉ sửa hộp đổi tên, nên ca này chưa phiếu nào nhận; nên vào P-F42.
- **Phiếu đã dựng** P-E90.

## Đã khớp

- **Sao lưu tạm dừng (P-E90):** đúng câu, đứng cuối thanh, ở 1440, 1100 và 840 px không đè mục khác; lưu lỗi cùng lúc thì cả hai vẫn đọc được. Nối lại xong mục mất ngay, đóng hộp kết quả thì focus về vùng viết. Esc ở hộp ba lối và hộp dựng lại trả focus về mục trên thanh.
- **Lưu lỗi (P-E93):** «Chưa lưu được từ 02:06. Lilikan đang thử lại.» và câu đã thôi thử kèm nguyên nhân đúng chữ phiếu; «Thử lại» luôn thấy, câu dài cắt bằng «…» ở 1100 px. Dòng nguyên nhân có ở đầu khung.
- **Sao lưu lỗi (P-E94):** hiện dù «Lần sao lưu» tắt; Enter mở Cài đặt › Dữ liệu; Thư viện có dòng «Sao lưu lỗi · Toàn Thư viện» (hình của dòng này là HD-301).
- **Số tiếng, Phiên bản** nay là nút, mở đúng cột Kiểm tra và Phiên bản như A0.
- **Thẻ:** nhãn, chỗ đang viết, một nút chính; nay có giờ sửa. Enter mở đúng Chương, con trỏ ở vùng viết. Kho rỗng, đang đọc, kho lỗi thì không chen thẻ.
- **Thanh:** cao 34 px, thứ tự mục đúng A0; menu mười mục, ✓ đúng, kho chỉ đọc thì mờ; F6 tới thanh.
- **Nợ hình đã xem** (Chromium, chưa thay lượt duyệt trên Windows): P-E90: mục «Sao lưu tạm dừng» khớp A0, hộp ba lối lệch HD-333. P-E93: hai câu lỗi, dòng nguyên nhân ở Sáng khớp phiếu. P-E94: «Sao lưu lỗi» đứng riêng ở cuối thanh, khớp trừ hình chấm (HD-73). P-E26, P-B76: như lượt trước. Chưa xem: màn Cài đặt của P-E90, hộp đóng của P-E93, hai câu mới trên thẻ của P-E70, bốn chủ đề kia, Tương phản cao.

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** câu lỗi lưu dài hơn A1.1 (P-E93); «Sao lưu lỗi» không kèm lý do (P-E94); thẻ cao 90 px và chỗ đứng của thẻ (HD-300, P-E73); «★ Bản chính» đổi tên (P-F69); mục Quyền sửa khi kho chỉ đọc (HD-321, P-F83); A24 mục 5 nay là danh sách và trang đọc trong Truyện (P-E82, P-E91 chờ P-T25).

## Mục cũ của màn này

- **Còn, chờ P-F20:** HD-68 (gõ thêm một đoạn, đã lưu, dải vẫn còn ở cả hai ca), HD-69 (dải «đang ở Lưu trữ» có 0 nút), HD-70 («Đêm nước rút trên bến phà cũ» ghi hai lần, 460 px; ở 1100 px bốn mục vào ⋯), HD-73 (mọi chấm tròn đặc 8 px, chữ 400), HD-75 («Thử lại» xong focus về `body`).
- **Còn, chờ phiếu khác hoặc chủ dự án:** HD-74 (thanh từ x 192 tới 1408, hở 32 px hai bên; P-F01 hoặc P-F63), HD-76 (Cài đặt › Giao diện chưa có cỡ, chỗ đứng của thanh).
- **Sửa một phần:** HD-72: Số tiếng, Phiên bản đã mở cột (P-E27, P-E25). Còn «Đoạn 1 / 1», A0 dòng 4484 mở Mục lục: P-F72 đang làm Mục lục của Chương nhưng chưa nhắc nối từ thanh. Dòng bấm không ra gì trong ⋯ chờ P-F20.
- **Còn, chờ chủ dự án: HD-71.** Thêm hai điều để chọn: Cài đặt › Dữ liệu nay có hàng chân riêng («Mọi thay đổi đã lưu», «Chờ sao lưu»), không phải thanh chung; Thư viện, Tìm kiếm vẫn không có. Khi thư mục kho mất, tác giả đã bấm «Để sau, vẫn viết» rồi ở Thư viện thì không thấy chữ nào nói sao lưu đang tạm dừng.
