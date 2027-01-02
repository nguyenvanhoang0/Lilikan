# Đối chiếu giao diện · Bảng lệnh và Mở nhanh · 02/01/2027 11:12 (UTC+07:00) · lượt ba

- **Main** 1bff68e5f81830feb4925fb167ada3c0322855b3
- **Chuẩn dùng** theo bản sao: A24 mục 1, 6 đến 10; A21 «Lệnh dữ liệu mở đúng hộp»; A27 và A28 mục 5; L3 mục 7. Canvas gốc nay ở bản `1798853037-479c`; phiên này không đọc được nội dung canvas.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu. Từ lượt hai, mã của màn chỉ thêm lệnh «Mục tiêu viết…» (P-F51), nên lượt này soi kỹ lệnh đó và các chức năng mới gộp quanh nó.
  - Soạn thảo thật: cả 55 lệnh khi gõ «>»; khoảng 75 từ tìm; chạy «Mục tiêu viết…» từ vùng viết, từ tab Hành trình viết, từ Tập trung, khi đang viết hai Truyện; năm lệnh bố cục ở 1.100, 1.440, 1.920 px; chín lệnh mở màn.
  - Mở nhanh: 14 Chương; Truyện đặt số Chương đầu là 41; hai Truyện; đọc Chương lỗi rồi «Thử lại». Kho chỉ đọc. Bản dịch bật.
  - Menu để so: ⋯ tài liệu, Chèn, Định dạng khác, Tab mới, Bố cục.
  - Cỡ 1.440, 1.100 px ở Sáng và Tối; 840 px Sáng; Tương phản cao giả lập. Phím: mũi tên, Enter, Tab, Esc, F11.
  - Màn mẫu `#/p/command-palette`: cả chín tình huống.
- **Chưa xem** Windows/WebView2; kho thật; Telex, VNI; Ngà, Đồng cỏ, Giấy ấm (khung không đổi từ lượt hai); Truyện đang ở Lưu trữ (giao diện chưa có lệnh cất Truyện); hồ sơ mang tag.
- **Tóm tắt** Lệch đáng sửa nhất: đang viết Truyện này, chọn «Mục tiêu viết…» thì mục tiêu có thể ghi vào Truyện khác. 🔴 1 · 🟠 1 · 🟡 2.

## Sai lệch

Mọi mục đã thấy ít nhất hai lần trên màn. «A21», «A24»… kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`.

### HD-548 · 🔴 · «Mục tiêu viết…» đặt, sửa, bỏ mục tiêu của Truyện khác

- **Thiết kế** A27 dòng 135, 138: Bảng lệnh và ⋯ tài liệu mở mục tiêu «cho cả Truyện», tức Truyện đang viết.
- **App** Tab Hành trình viết của «Mùa gió chướng» đang mở ở phía sau, tác giả viết một Truyện khác rồi gọi «Mục tiêu viết…». App mở đúng tab của Truyện đang viết, nhưng hộp hiện trên tab đó lại thuộc «Mùa gió chướng»:

  | Thử | Yêu cầu gửi đi |
  |---|---|
  | Bảng lệnh, Enter, Lưu | `jourGoalCreate` với Truyện «Mùa gió chướng» |
  | ⋯ tài liệu › Mục tiêu viết…, Lưu | như trên |
  | Cả hai Truyện đã có tab Hành trình viết | như trên |
  | «Mùa gió chướng» có sẵn 1.500 tiếng: hộp hiện 1.500; gõ 300, Lưu | `jourGoalTargetSet` đổi mục tiêu của «Mùa gió chướng» |
  | Cũng vậy, bấm «Bỏ mục tiêu» | `jourGoalArchive` bỏ mục tiêu của «Mùa gió chướng» |
  | Đối chứng: nút «Mục tiêu viết…» ngay trong tab | đúng Truyện đang viết |

- **Hại** Hộp chỉ ghi «Hành trình viết › Mục tiêu», «Tính cho cả Truyện», không có tên Truyện, nên không có gì để nhận ra. Lưu xong, tab của Truyện đang viết vẫn trống. Có «Hoàn tác» ở thông báo nếu kịp thấy.
- **Nguyên nhân** Yêu cầu mở hộp là một cờ chung, không kèm Truyện (`features/journey/goal-request.svelte.ts:3`). Tab bị che vẫn chạy, nên `DailyGoal.svelte:128` của tab mở trước nhận cờ trước. Nơi gọi: `app/src/app/StudioPage.svelte:1619`.
- **Cách thấy lại** Mở Chương «Cầu Bến Gió», Ctrl+Shift+P, «hành trình», Enter. Về Thư viện, tạo Truyện mới, Chương mới, gõ vài chữ. Ctrl+Shift+P, «mục tiêu», Enter, Lưu. Xem `lilikanSample.calls`, hoặc sang tab «Hành trình viết · Mùa gió chướng»: mục tiêu nằm ở đó.
- **Đề xuất** Cờ mang mã Truyện, chỉ `DailyGoal` của đúng Truyện mới nhận. Hộp ghi tên Truyện ở dòng đầu; nên thêm vào A27. Bộ thử P-F51 mới có ca một Truyện: thêm ca hai Truyện cho cả hai lối mở.
- **Phiếu đã dựng** P-F51 (đã đóng). Chưa phiếu nào nhận; P-G93 sửa cùng thư mục, nhưng lỗi này nên làm trước phần danh sách của phiếu đó.

### HD-549 · 🟠 · «phục hồi», «chuyển kho», «xuất gói» không ra gì

- **Thiết kế** A21 dòng 190, 192, 194: Phục hồi toàn Thư viện, Sao lưu một Truyện ra gói (khi Truyện đang mở) và Chuyển kho đều có lối vào ở Bảng lệnh. A24 dòng 188: một chỗ tìm mọi lệnh.
- **App** Cài đặt › Dữ liệu đã có «Phục hồi toàn Thư viện…», «Mở kho khác…», «Xuất gói Truyện…». Trong Soạn thảo gõ «phục hồi», «khôi phục», «chuyển kho», «xuất gói» đều ra «Không có kết quả khớp. Thử sửa chữ tìm.»; có dấu hay không dấu như nhau. «gói» chỉ ra «Mở Nhập gói». Chỉ «sao lưu» tới được trang đó.
- **Hại** Người cần lấy lại kho gõ đúng tên việc mà app đáp là không có.
- **Cách thấy lại** Trong Soạn thảo: Ctrl+Shift+P, «phục hồi»; rồi «xuất gói».
- **Đề xuất** Thêm vào P-F94 cạnh hàng 10, 14: «Mở Kho và sao lưu» nhận thêm các từ «phục hồi», «khôi phục», «chuyển kho», «mở kho khác»; thêm «Xuất gói Truyện…» mở đúng khối (`?focus=package` như dòng ở Cài đặt). Danh mục lệnh A24 mục 6 nên chép thêm ba việc này. HD-102 (P-F33) là cùng loại nhưng ở ô tìm của Cài đặt.
- **Phiếu đã dựng** P-F70, P-A90.

### HD-550 · 🟡 · Lệnh bố cục: cửa sổ hẹp thì không nói gì, hai tên khác menu

- **Thiết kế** L3 dòng 87 đến 90: cửa sổ hẹp thì bố cục thu về ít khung hơn. A24 dòng 153 gọi «Một lớn hai chồng», «Hai trên một dưới».
- **App**
  - Ở 1.100 px, menu Bố cục ghi «Cần cửa sổ rộng hơn» dưới bốn bố cục. Bảng lệnh không ghi. Chọn «Hai cột» thì trang vẫn một khung, chỉ hình nhỏ ở nút Bố cục đổi; không câu báo. Ở 1.440 px, «Ba cột» ra hai khung, cũng không nói.
  - Menu gọi «Một lớn, hai nhỏ xếp chồng», «Hai trên, một dưới». Gõ đúng chữ đó ở Bảng lệnh thì không ra. «Liền khung» của menu cũng không có ở Bảng lệnh.
- **Cách thấy lại** Cửa sổ 1.100 px: Ctrl+Shift+P, «>hai cột», Enter. Gõ «>hai trên, một dưới».
- **Đề xuất** Dòng lệnh hiện cùng câu «Cần cửa sổ rộng hơn» như menu, vẫn chọn được. Dùng một tên cho menu và Bảng lệnh (khóa `studio_tabs.layout.*`), và **nên sửa thiết kế** A24, L3 theo tên đó. Có thể vào P-F94.
- **Phiếu đã dựng** P-B96, P-F10.

### HD-551 · 🟡 · Menu nguồn: «Mục tiêu viết…» ghi «Các màn», và menu «Thêm» đã đổi tên

- **Thiết kế** A24 dòng 202: «Kết quả ghi nguồn menu và phím đã có.» A27 dòng 138: «⋯ tài liệu › Mục tiêu viết…».
- **App** Lệnh nằm trong ⋯ tài liệu, nhưng Bảng lệnh ghi «Các màn» (`command-palette/commands.ts:177`). Từ 1/1 20:44, menu «Thêm» của thanh định dạng đổi tên thành «Định dạng khác», trong khi P-F94 hàng 13 còn dặn ghi nguồn «Thêm › Định dạng».
- **Cách thấy lại** Ctrl+Shift+P, «mục tiêu»; so với menu ⋯ và thanh định dạng.
- **Đề xuất** «Mục tiêu viết…» ghi «⋯ tài liệu». Sửa P-F94 hàng 13: nguồn «Định dạng khác». Làm cùng lúc với HD-276 ở P-F05.
- **Phiếu đã dựng** P-F51, P-F94.

## Đã khớp

- **Khung** rộng 620 px, bo 14 px, cách đỉnh cửa sổ 108 px (72 px dưới thanh tiêu đề), nền mờ 18 %, dòng cao 40 px, chữ 14 px và 12 px, ở mọi cỡ và chủ đề đã xem. Không cuộn ngang. Tương phản cao có viền 2 px ở dòng đang chọn.
- **«Mục tiêu viết…» với một Truyện** gõ «mục tiêu», «muc tieu» đều ra; mở tab Hành trình viết và hộp, con trỏ ở ô số, số có sẵn được bôi nên gõ là thay. Gọi từ Tập trung thì thoát Tập trung trước. Kho chỉ đọc thì mờ kèm «Kho chỉ đọc», Enter không chạy.
- **Thuật ngữ bản dịch** (A28 dòng 123): Truyện bật bản dịch thì «thuật ngữ», «bản dịch» mở đúng tab; Truyện tắt thì không có lệnh.
- **Số Chương đầu khác 1 (P-G69)** Mở nhanh ghi «Chương 42 · Cầu Bến Gió» như trang Truyện.
- **Kho bận** hiện «Kho đang bận. Thử lại sau giây lát.», phần đọc được vẫn dùng được; Tab tới «Thử lại», Enter thì danh sách đủ lại và con trỏ về ô tìm. Lượt hai chưa xem chỗ này.
- **Tab không phải bài viết** lệnh định dạng mờ kèm «Khung chỉ xem».
- **Esc** trả con trỏ về vùng viết ở mọi cỡ, chủ đề đã thử.
- **Nợ hình đã xem** P-B96: lệnh mờ «Khung chỉ xem», khối lỗi kèm «Thử lại», chủ đề Tối, 840 px: khớp. P-F51, phần ở Bảng lệnh: lệch ở HD-548, HD-551. Còn Windows/WebView2.

## Không ghi là lệch

- «mục lục» (P-E85), «chia chương» (P-F84), «tiến độ», «lần đăng», «cần xử lý» (P-F94 hàng 10) chưa ra: đã có phiếu.
- «Cài đặt của Truyện…» (P-G69) không có ở Bảng lệnh: thiết kế chưa kể lệnh này. TL có thể gộp vào HD-549 nếu muốn.
- Chương dự kiến chưa có bài viết không có trong Mở nhanh: chưa có gì để mở.

## Mục cũ của màn này

- **Còn, chờ P-F94 (chưa làm):** HD-440 (bốn lệnh định dạng), HD-443 («hiển thị trang», «kiểm tra»), HD-444 («Tạo hồ sơ Wiki» vẫn sáng khi chỉ đọc), HD-427. HD-442: gõ «#», «#bến» vẫn không ra và nguồn tag trong mã vẫn rỗng (`StudioPalette.svelte`); lượt này không dựng lại hồ sơ có tag.
- **Còn, chờ P-F97:** HD-441 («Mở Wiki», «Mở Ý tưởng», «Mở Timeline» vẫn tới trang riêng không hàng tab).
- **Còn, chờ P-F05:** HD-274 vế menu (⋯ chưa có «Phiên bản…»), HD-276.
- **HD-418** (màn Hành trình viết) đã sửa ở P-F51: ⋯ của Chương và Bảng lệnh đều có «Mục tiêu viết…»; lỗi kèm theo là HD-548. **HD-417** cũng đã sửa: gõ 1500 thay hẳn số có sẵn.
- **Bỏ** không có.
