# Đối chiếu giao diện · Trang Truyện · 29/12/2026 18:10 (UTC+07:00)

- **Main** 096de4cd4e7b252d4530a3a4b4d86b7401749f51
- **Chuẩn dùng** theo bản sao: B2, A21 §2, A0 (trang Truyện), A1.1 §6, A1.2 #31, #32. Canvas gốc nay ở phiên bản `1798520565-0dc5`, mới hơn bản sao (`1798123671-83e7`). Phiên này chỉ xem được số phiên bản, không đọc được nội dung vì cần người dùng xác nhận.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu do phiên tự đặt (2 Quyển gồm 6 và 25 Chương, 3 Chương ngoài Quyển, 3 bản thảo):
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900 ở Sáng, 1440 × 900 ở Tối. Bốn chủ đề còn lại chỉ chụp, không soi.
  - Tình huống: đủ dữ liệu, Truyện trống, chưa có Quyển, 520 Chương, đang tải, lỗi đọc Truyện, lỗi đọc nhãn, lỗi đọc bản thảo, lỗi tạo Chương, không tìm thấy, chỉ đọc.
  - Đã mở: kiểu Cột và Lưới, ⋯ và nhãn của Chương ngoài Quyển, hộp Gom (hai bước, đã gom thử), hộp Ảnh bìa, bước 1 của hộp Tạo Chương từ bản thảo, sửa tên Truyện và Quyển, «Quyển mới».
  - Bàn phím: 32 lần Tab đầu; mũi tên ở bộ chọn kiểu xem và menu; Enter, Esc, F2.
- **Chưa xem** Windows/WebView2; Tương phản cao; Tối ở 1100 px; bìa có ảnh thật; bước 2 của hộp Tạo Chương; hộp Dời; công cụ Timeline tắt (dữ liệu mẫu luôn báo `tl.lin` bật).
- **Tóm tắt** Lệch đáng sửa nhất: trang Truyện không có «Viết tiếp», nút chính lại là «Chương mới». 🔴 0 · 🟠 9 · 🟡 2.

## Sai lệch

Số dòng của app theo `app/src/lib/features/library/StoryPage.svelte` nếu không ghi tệp khác. «Đặc tả màn» là `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md`.

### HD-13 · 🟠 · Không có «Viết tiếp», nút chính là «Chương mới»

- **Thiết kế** B2 (HTML dòng 163) và A21 §2 (bản chữ dòng 77): nút chính là «Viết tiếp · Chương 12»; «+ Chương», «+ Bản thảo» là nút phụ. A0 (HTML dòng 5452): Truyện chưa có Chương thì nút ghi «Viết Chương 1». Đặc tả màn dòng 67 cũng nêu nút này.
- **App** Dòng 409–427: «Chương mới» là nút chính, không có «Viết tiếp». Muốn viết tiếp thì phải tự tìm Chương trong danh sách. Mở một Chương rồi quay lại trang cũng không có nút.
- **Cách thấy lại** Mở trang Truyện mẫu, đọc hàng nút dưới tên.
- **Đề xuất** Mở phiếu nhỏ: điểm Viết tiếp thuộc Truyện này thì dùng nó; không thì mở Chương sửa gần nhất. «Chương mới» thành nút phụ.
- **Phiếu đã dựng** P-B03, P-B10. P-E26 chỉ gắn thẻ ở Thư viện, P-E74 chỉ sửa Thư viện; không phiếu nào nhận trang Truyện.

### HD-14 · 🟠 · Không có hàng tab: từ trang Truyện không tới được Wiki, Ý tưởng

- **Thiết kế** B2 (HTML dòng 167): hàng tab «Quyển và Chương», «Wiki», «Timeline», «Ý tưởng», mỗi tab có số. A1.2 #32 và Đặc tả màn dòng 69 cũng nêu hàng tab.
- **App** 0 tab. Mọi khối xếp dọc: 34 Chương thì trang cao 2.252 px. Cần xử lý, Tiến độ, Hành trình viết, Timeline là bốn liên kết gạch chân, đứng chung hàng với nút tạo (dòng 409–416). Không có lối nào tới Wiki hay Ý tưởng của Truyện. Menu nhãn Chương lại ghi «Đăng và tiến độ ở tab Tiến độ» (`features/structure/vi.json:59`), trong khi trang không có tab đó.
- **Cách thấy lại** Trang Truyện mẫu; bấm nhãn «Dự kiến» của một Chương ngoài Quyển để thấy câu trên.
- **Đề xuất** Mở phiếu hàng tab cho trang Truyện, dùng lại dải tab của Thư viện (P-B62). Bước nhỏ nhất: thêm liên kết Wiki và Ý tưởng lọc theo Truyện, tách các liên kết khỏi hàng nút tạo.
- **Phiếu đã dựng** P-B20 ghi «chốt ở phiếu thêm tab», P-B79 ghi «Phiếu khác»; chưa tìm thấy phiếu đó. P-E32 làm Wiki ở trang Quyển, chỉ thêm lối vào ở trang Quyển.

### HD-15 · 🟠 · Không có menu ⋯ của Truyện

- **Thiết kế** A21 §2 (bản chữ dòng 78–85): Đổi tên, Đổi ảnh bìa, Thể loại và nhãn, Bộ công cụ, Sao lưu ra gói, Xuất Markdown, Phục hồi, Lưu trữ Truyện. B2 (HTML dòng 163) có nút ⋯ cạnh «+ Bản thảo».
- **App** Menu trên trang chỉ có ở từng Chương ngoài Quyển (nhãn và ⋯). Đổi tên, đổi bìa làm được tại chỗ. Xuất Markdown phải vào Cài đặt rồi chọn lại Truyện.
- **Cách thấy lại** Trang Truyện mẫu, đếm nút có `aria-haspopup="menu"`.
- **Đề xuất** Thêm ⋯ với mục đã chạy thật: Đổi tên, Đổi ảnh bìa, Xuất Markdown với Truyện chọn sẵn. Mục khác thêm khi có phiếu: Bộ công cụ (P-E04), gói Truyện (P-E69, nay chỉ đặt nút ở Cài đặt). «Lưu trữ Truyện» chưa có lệnh ở lõi (P-A82 ghi vậy).
- **Phiếu đã dựng** P-B79 ghi «Phiếu khác»; chưa tìm thấy phiếu đó.

### HD-16 · 🟠 · Không nhập được mô tả; «Chưa chọn» và «Chưa có số chữ» không bao giờ đổi

- **Thiết kế** B2 (HTML dòng 161) và A0 (HTML dòng 5408): mô tả bấm vào là sửa, trống thì hiện «Thêm mô tả». B2 (HTML dòng 159): thể loại là thẻ, có «+ Thể loại».
- **App** Dòng 406–408: có mô tả thì hiện chữ thường, bấm không sửa được; trống thì không hiện gì. Lõi đã nhận `description` (`n2_library/update.rs:50`) nhưng adapter chỉ gửi tên và bìa (`library-adapter.ts:379–386`). Lõi luôn trả thể loại và số chữ trống (`n2_library/story.rs:204–205`), nên kho thật luôn ghi «Thể loại · Chưa chọn» mà không có chỗ chọn, và «Chưa có số chữ» kể cả khi đã viết.
- **Cách thấy lại** Đặt `description`, `genre`, `word_count` của Truyện mẫu là `null` rồi tải lại trang.
- **Đề xuất** Cho sửa mô tả tại chỗ bằng lệnh sẵn có. Ẩn dòng thể loại và phần số chữ khi lõi chưa có nguồn.
- **Phiếu đã dựng** P-B03, P-B57 (mô tả, thể loại ở «Không làm»). Chưa tìm thấy phiếu nào nhận tiếp.

### HD-17 · 🟠 · Quyển dài hiện hết Chương, không có «Hiện thêm»

- **Thiết kế** A1.2 #32, `docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md` dòng 129, A0 (HTML dòng 5402, 5415): quá 10 Chương thì hiện 10 và nút «Hiện thêm N chương».
- **App** Dòng 624: vẽ đủ mọi Chương. Quyển 25 Chương hiện cả 25. Truyện 520 Chương thì trang cao 20.506 px, khối Bản thảo ở y 20.329. Gập Quyển được, nhưng tải lại app là mở hết.
- **Cách thấy lại** Truyện mẫu có Quyển trên 10 Chương, kiểu Cột.
- **Đề xuất** Hiện 10 Chương đầu và nút «Hiện thêm», như danh sách bản thảo ở cùng trang đã làm.
- **Phiếu đã dựng** P-B03, P-B20. P-E15 chỉ chuyển hai lệnh của Quyển lên trên danh sách.

### HD-18 · 🟠 · «Chương ngoài Quyển» đứng trước «Quyển»

- **Thiết kế** A0 (HTML dòng 5425–5428), A1.2 #32: Quyển, rồi Chương ngoài Quyển, rồi Bản thảo.
- **App** Dòng 437 rồi 452: Chương ngoài Quyển lên đầu. Có 3 Chương ngoài Quyển thì mục Quyển bắt đầu ở y 688 trong cửa sổ cao 900 px. Truyện trống cũng mở đầu bằng «Chưa có Chương ngoài Quyển.»
- **Cách thấy lại** Trang Truyện mẫu.
- **Đề xuất** Đổi chỗ hai khối khi Truyện có Quyển. Truyện chưa chia Quyển thì để danh sách Chương lên đầu như nay.
- **Phiếu đã dựng** P-B03, P-E02. Không thấy chỗ chốt thứ tự này.

### HD-19 · 🟠 · Kho chỉ đọc: không có dải báo

- **Thiết kế** A21 §2 (bản chữ dòng 86) và A1.1 §6: dải «Kho đang mở chỉ đọc…» ở đầu trang.
- **App** Nút ghi mờ đúng, nhưng lý do duy nhất là câu nhỏ cạnh «+ Bản thảo»: «Kho đang mở chỉ để đọc nên chưa tạo được bản thảo.» «Chương mới», «Quyển mới», «Gom vào Quyển…» mờ mà không nói vì sao. Câu đó còn đẩy «+ Bản thảo» xuống hàng thứ hai.
- **Cách thấy lại** `?vault=read-only` trước `#/story/…`, 1440 × 900.
- **Đề xuất** Đặt `ViewStateNotice` ở đầu trang, bỏ câu cạnh nút. Làm cùng P-E74, vì phiếu đó sửa đúng việc này ở Thư viện và cùng đụng `NewDraftButton`.
- **Phiếu đã dựng** P-B59, P-E11.

### HD-20 · 🟠 · Truyện trống: ba câu «chưa có», không chỉ bước tiếp

- **Thiết kế** A0 (HTML dòng 5422–5424): một khối «Truyện mới, chưa có Chương. Thêm Chương để viết ngay theo một mạch; cần chia phần thì thêm Quyển…» kèm «+ Chương 1» và «+ Quyển». A1.1 §6: một câu, một lời giải thích, một nút.
- **App** Ba khối trống liền nhau: «Chưa có Chương ngoài Quyển.», «Truyện chưa có Quyển nào.», «Chưa có bản thảo nào.» Không có câu giải thích khi nào cần Quyển. Câu đầu nhỏ hơn hai câu sau.
- **Cách thấy lại** Tạo Truyện mới, chưa thêm gì.
- **Đề xuất** Truyện chưa có Chương và Quyển thì gộp hai khối đầu thành khối của A0.
- **Phiếu đã dựng** P-B03, P-E02.

### HD-21 · 🟠 · Đang tải: chỉ có dòng «Đang tải…»

- **Thiết kế** A1.1 §6: 3–5 hàng chờ, giữ tiêu đề và thanh công cụ, có `aria-busy`.
- **App** Dòng 367–368: chỉ có «← Thư viện» và «Đang tải…», không có `aria-busy`. Tải xong thì cả trang hiện ra một lượt.
- **Cách thấy lại** `lilikanSample.faults = [{ command: "libStoryGet", hold: true }]` trước khi trang chạy.
- **Đề xuất** Dùng chung cách vẽ chờ mà P-E73 làm cho Kệ (HD-08).
- **Phiếu đã dựng** P-B03.

### HD-22 · 🟡 · Đầu trang: bìa to hơn, số liệu dồn một dòng

- **Thiết kế** B2 (HTML dòng 99, 108, 160): bìa 184 × 276 px, cách phần chữ 30 px; số liệu là các cột, số 21 px đậm 600 trên nhãn 12 px, có «Hồ sơ Wiki», «Mốc Timeline», «Sửa lần cuối».
- **App** Bìa 216 × 324 px (`CoverField.svelte:130`), cách 24 px. Số liệu là dòng «Tổng · 2 Quyển · 34 Chương · 81.234 chữ», 16 px; không có lần sửa cuối dù `Story` có `updated_utc_ms`. Phần chữ chỉ cao 178 px nên bên phải bìa trống 146 px.
- **Cách thấy lại** Đo `header.head .cover` và `header.head dl`.
- **Đề xuất** Bìa về 184 px; thêm «Sửa lần cuối». Số Wiki và Timeline chờ hàng tab (HD-14). Ô bìa dùng chung với trang Quyển nên kiểm cả hai trang.
- **Phiếu đã dựng** P-B03, P-B58.

### HD-23 · 🟡 · Đơn vị «chữ» trong khi thiết kế và màn khác ghi «tiếng»

- **Thiết kế** A0 (HTML dòng 5450): «tiếng».
- **App** `app/src/lib/i18n/vi.json:133` ghi «{count} chữ». Hành trình viết, Lưu trữ và thanh trạng thái Soạn thảo ghi «tiếng».
- **Cách thấy lại** Trang Truyện mẫu, dòng «Tổng». Kho thật chưa thấy vì lõi chưa trả số (HD-16).
- **Đề xuất** Đổi thành «tiếng» trước khi lõi có số thật; dòng dưới nó («Chưa có số chữ») đổi theo.
- **Phiếu đã dựng** P-B03.

## Đã khớp

- Gom vào Quyển: nút ở đầu khối, hộp rộng 560 px, hai bước, «+ Quyển mới…», «25 Chương khác đổi số» khi gom vào Quyển 1, thông báo có Hoàn tác, hết Chương thì focus về tiêu đề khối, Esc trả focus về nút.
- Nhãn Chương ngoài Quyển: sáu nhãn; hai nhãn đăng mờ; Enter mở, mũi tên chọn, Esc về nhãn; đổi xong focus ở lại nhãn, có Hoàn tác.
- Đổi tên: bấm tên hoặc F2, Esc trả focus về đúng chỗ, chữ nhắc đúng B2.
- «Quyển mới»: ô tên mở và có focus ngay, thông báo có Hoàn tác.
- Hộp Tạo Chương từ bản thảo: tên hộp, dòng bước, câu giải thích đúng A21 §3; Esc trả focus về nút.
- Kiểu Lưới: cột từ 150 px, cách 18 px, bìa 2:3 có ba dòng chữ. Kiểu Cột: bìa nhỏ 46 × 69 px.
- Lỗi: đọc Truyện, đọc bản thảo và đọc nhãn đều có «Thử lại»; lỗi nhãn và bản thảo không che phần còn lại; lỗi tạo Chương hiện ngay dưới nút, giữ focus.
- 1100 px không cuộn ngang; Sáng và Tối nhìn trên ảnh đều rõ chữ.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-E11: nút Gom cùng hàng tiêu đề, hộp Gom, nút nhãn, dòng lỗi đọc nhãn khớp. Chưa xem dòng phụ ghi giờ lưu.
- P-E02: khối Chương ngoài Quyển, nút «Quyển mới», ô tên Quyển mới ở kiểu Cột khớp; thứ tự khối lệch (HD-18). Chưa xem ô tên ở kiểu Lưới, hộp Dời khi lỗi.
- P-B58: ô «Thêm ảnh bìa…» có mặt, cỡ bìa lệch (HD-22). Chưa xem khung xem ảnh.
- P-B60: mới xem bước 1.
- P-B20, dòng 11–14 và 16 của sổ nợ hình: vẫn lệch như sổ, chờ P-E15 (PR #1167 đang mở).

**Không ghi là lệch vì đã chốt, đã có phiếu, hoặc phiếu đã ghi Chỗ lệch:** cỡ chữ và chỗ hai lệnh của Quyển, mũi tên gập (P-E15); tiêu đề 40 px (P-T22); «Cột / Lưới» thay «Bìa / Danh sách» của B2, không có thanh tiến độ Quyển, bìa một màu (P-B20); Chương trong Quyển chỉ là danh sách tên, Lưu trữ Chương và bản thảo (P-E33); chip Bộ công cụ (P-E04); kho bị khóa (P-E74); dải khung luôn ghi «Thư viện» (P-B23, câu hỏi 1 ở Bàn giao còn mở); bề rộng 1.180 px (TL chốt ở HD-12).

## Mục cũ của màn này

Không có: đây là lượt soát đầu của trang Truyện.
