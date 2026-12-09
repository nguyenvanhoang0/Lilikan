# Lilikan · Kiểm kê phần chưa thiết kế 08/12

- **Tạo lúc** 2026-12-08 17:17 (UTC+07:00)
- **Ảnh hưởng đến** Canvas thiết kế (artifact `8564df09…`, bản 1796724664-ec11): A0 và các bảng nguồn ghi ở từng hàng; F2, F3, F5, F6 (số liệu cũ sẽ lệch với bảng này ở các mục ghi “đổi từ 01/12”); [Danh sách việc chưa làm 23/11](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md) cho phần tài liệu.
- **Bản sửa của** Không có. Gom lại từ F2, F3, F6, F8 (canvas 01–02/12), A1.2 mục 4, toast trong A0 và [danh mục chức năng 09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md).

Bảng này trả lời một câu: **còn những màn, luồng, cửa sổ và thao tác dữ liệu nào chưa vẽ**, tính đến canvas ngày 08/12. Mỗi mục xếp vào một trong ba mức:

| Mức | Nghĩa | Việc cần làm |
|---|---|---|
| **Chưa có** | Chưa vẽ ở bảng nào trên canvas, hoặc bảng nguồn đã gỡ khỏi canvas | Thiết kế mới |
| **Toast** | A0 có nút hoặc mục menu, bấm vào chỉ ra một dòng mô tả hộp hay trang | Vẽ hộp, trang đó |
| **Bảng riêng** | Đã vẽ ở bảng riêng, A0 chưa có đường tới | Ghép vào A0 |

Cột **F5** là nhóm việc ở bảng F5, để làm theo lô.

## 1. Tóm tắt

| Nhóm | Chưa có | Toast | Bảng riêng | Ghi chú |
|---|---|---|---|---|
| Trang và luồng (§3) | 13 | 4 | 9 | Gồm 5 trang có bảng nguồn đã gỡ khỏi canvas |
| Cửa sổ và hộp (§4) | 2 | 13 | 14 | Phần lớn là hộp chọn đích, xem trước, xác nhận |
| Ô CRUD (§5) | 20 | 6 | 27 | Trên 24 đối tượng × 5 thao tác; thêm 24 ô mới có một phần |
| Ca dữ liệu chưa có màn (§6) | 16 | — | 2 | Quy tắc dữ liệu đã đủ ở tài liệu, chưa có màn vẽ |
| Chức năng 09 chưa có thiết kế (§7) | 22 | — | — | Phần lớn thuộc M1, M8, M9, M10 và TL-09 |

Các nhóm có trùng nhau: một hộp ở §4 thường là ô CRUD ở §5. Đếm theo hàng của từng bảng, không cộng dồn.

## 2. Bảng nguồn đã gỡ khỏi canvas

A0, F2 và A1.2 còn trỏ tới các bảng M0x làm nguồn thiết kế, nhưng canvas hiện chỉ có 44 bảng và không còn bảng M nào. Năm bảng sau không được ghép vào chỗ khác, nên các mục dựa vào chúng tính là **Chưa có**:

| Bảng cũ | Nội dung | Còn trỏ tới ở |
|---|---|---|
| M03 · Ý tưởng | Trang Ý tưởng, ghi ý nhanh, ý tưởng cạnh bản văn | A0 (khay “Chưa thiết kế, chưa ghép”), F2 l5, w13 |
| M03b · Duyệt nhanh | Đưa ý tưởng thành hồ sơ Wiki | F2 l6, A1.2 mục 4 hàng 2 |
| M06 · Tìm kiếm | Trang Tìm kiếm toàn kho | A0 trang Tìm kiếm (“Ghép ở bước sau · nguồn M06”), F2 k4 |
| M07 · Ngôn ngữ, đối chiếu | Đối chiếu bản dịch | F2 w15, A1.2 mục 4 hàng 23 |
| M08 · Hành trình viết | Phiên viết, mục tiêu, sản lượng | F2 w14, A1.2 mục 4 hàng 23 |

M01, M01n, M02, M04, M05, M05b, M05c đã thay bằng A0, A9 và không thiếu gì. Bản sao làm việc ngày 02/12 còn đủ 12 bảng M (ngoài canvas); có thể đưa năm bảng trên về trang “Đã ghép vào A0” làm nguồn tham khảo, hoặc vẽ lại theo mô-đun mới.

> **Cập nhật 09/12/2026:** năm bảng trên đã được đưa lại vào trang “Đã ghép vào A0” của canvas, từ bản sao ngày 02/12 (trước khi chia lại mô-đun), làm nguồn tham khảo. Nội dung chưa sửa theo mô-đun mới, nên các mục ở dưới vẫn giữ mức đã ghi.

## 3. Trang và luồng

| Mục | Mô-đun | Mức | Hiện có | Cần vẽ | F5 |
|---|---|---|---|---|---|
| Trang Tìm kiếm toàn kho | N5 | Chưa có | Trang giữ chỗ; Trang-thai §3 có mẫu kết quả nhóm theo nguồn | Phạm vi, kết quả nhóm, mở đúng nơi, giữ truy vấn | N10 |
| Trang Ý tưởng, ghi ý nhanh | M1 | Chưa có | Nhóm Ý tưởng trong Thư viện (danh sách, đổi tên); toast “Ghi ý nhanh” | Trang riêng: tag, vòng đời, đích dùng, ưu tiên (IDEA-03…09); ô ghi nhanh cạnh con trỏ | N10 |
| Duyệt nhanh Ý tưởng | M1 + M2 | Chưa có | — | Hàng đợi duyệt, đưa thành hồ sơ hoặc bổ sung hồ sơ (WIKI-05) | N10 |
| Ý tưởng cạnh bản văn | M1 | Chưa có | Thẻ “Chưa thiết kế” trong Công cụ nâng cao | Khung phụ | N13 |
| Hành trình viết | M8 | Chưa có | Thẻ “Chưa thiết kế”; F9 mục 3 chốt tùy chọn nhật ký; Trang-thai §6 mẫu “chưa đo” | Phiên, cột mốc, mục tiêu, tổng hợp theo kỳ (HTV-01…04, LIB-09) | N13 |
| Đối chiếu bản dịch | M10 | Chưa có | Thẻ “Chưa thiết kế”; A13 có bản dịch là nhánh phiên bản | Hai bản cạnh nhau, lần rà, phần nguồn đổi, gói ngữ cảnh (NDO-03, 05, 07) | N13 |
| Tiện ích AI | — | Chưa có | Thẻ “Chưa thiết kế” | Để sau theo lộ trình | N13 |
| Trang Tiến độ và đăng kỳ | M9 | Toast | Khối Tiến độ ở trang Truyện, Quyển (đổi từ 01/12); “Ghi lần đăng…” là toast | Trang theo Chương, đích, ngôn ngữ; kho Chương sẵn sàng (TD-01…03) | N10 |
| Trang Cần xử lý | N6 | Toast | Khối Cần xử lý ở trang Truyện (đổi từ 01/12); xem đủ là toast | Danh sách có lọc theo nguồn, đối tượng, tình trạng; số trên thanh trạng thái | N10 |
| Nhóm Lưu trữ trong Thư viện | N1 | Toast | Lưu trữ được; toast trỏ “Thư viện › Lưu trữ” | Danh sách đã lưu trữ, khôi phục, xóa vĩnh viễn (mẫu F7) | N1 |
| Trang Nhập và phục hồi | N1 | Toast | Toast “bước 1: chọn bộ tệp”; F8 mục 6 có hộp nhập .docx, .md | Phục hồi từ gói: kiểm, xem trước, dựng ở vùng tạm, trùng ID (17 §7.4) | N2 |
| Xuất để đăng, in | N1 | Chưa có | Xuất Markdown tài liệu, xuất gói | Xuất cả Truyện, Quyển ra Word, EPUB, PDF | N2 |
| Trang Wiki đầy đủ | M2 | Bảng riêng | Nhóm Wiki trong Thư viện, hồ sơ A9 | Ghép A15 (soạn), A9 (sửa tại chỗ), sơ đồ quan hệ | N4 |
| Quan hệ, gia phả, nơi chốn | M3 | Bảng riêng | A18 đủ màn; hồ sơ A0 chỉ có danh sách | Ghép theo 3 lối vào đã chốt (tab hồ sơ, ＋ tab, trang Wiki) | N4 |
| Lịch hư cấu, sự kiện lặp | M5 | Bảng riêng | A16 | Ghép vào Timeline › Lịch, Bộ công cụ | N6 |
| Thời gian đặc biệt | M5 | Bảng riêng | A17 | Ghép cùng Lịch | N6 |
| Nhánh, vòng lặp, tầng thực tại, du hành (TL-09) | M4 | Chưa có | A17 có trùng sinh là dòng thời gian mới | Điểm đi, đến; lượt lặp; tầng thực tại | N6 |
| Duyệt Wiki sau Chương | M2 | Bảng riêng | A7 | Chỗ gọi: khi đổi nhãn Chương sang Xong, nút ở cột công cụ | N4 |
| Gợi ý Wiki từ bản văn | M2 | Bảng riêng | A6 mô phỏng | Khung Gợi ý, ứng viên trong Duyệt Wiki | N4 |
| Phiên bản, so sánh, luồng mở | N4 | Bảng riêng | A13 | Nối cột Phiên bản dạng bản đồ, nhãn bản chính, mốc ghim chỉ đọc | N11 |
| Trang Công cụ và kiểm tra | N6 | Bảng riêng | A10 | Ghép; đọc bộ công cụ của Truyện để ẩn lối vào khi mô-đun tắt | N3 |
| Bảng mệnh đề đầy đủ | M6 | Bảng riêng | A8; tab Mệnh đề ở A0 là bản rút gọn | Ghép A8 | N5 |
| Hướng dẫn lần đầu | N6 | Chưa có | Kho trống có lời dẫn ngắn (Trang-thai §1) | Lượt dẫn khi mở app lần đầu | N13 |
| Bản đồ | M3 | Chưa có | F8 mục 7 dữ liệu giáp ranh; ảnh ở Thư viện › Ảnh | Trình bản đồ suy từ giáp ranh | N13 |
| Bố cục Hai trang giấy | N3 | Chưa có | Toast “bố cục thử, chưa thiết kế” | Bố cục hoặc bỏ lựa chọn | N7 |
| Trợ giúp ngoại tuyến, giấy phép | N6 | Chưa có | Toast | Cửa sổ trợ giúp, danh sách giấy phép | N9 |

## 4. Cửa sổ và hộp

Hộp **Toast** là chỗ A0 có nút nhưng chưa có hộp; dòng toast mô tả hộp cần có.

| Hộp | Mức | Gọi từ | Nội dung cần có | F5 |
|---|---|---|---|---|
| Dời bản thảo, Chương vào Truyện, Quyển | Bảng riêng | Menu tài liệu, bảng chi tiết, cột công cụ (2 toast “Mở hộp Dời”) | Trang-thai §5 có hộp Dời, Sao chép, Liên kết trích dẫn; còn xem trước đánh số | N2 |
| Chuyển Chương sang Quyển khác | Toast | Menu Chương, menu Quyển | Chọn Quyển đích, xem trước đánh số lại | N2 |
| Tạo Chương từ bản thảo | Toast | Bảng chi tiết, trang Truyện | Chọn ngoài Quyển hoặc một Quyển, xem số Chương | N2 |
| Đổi ảnh bìa Truyện, Quyển | Bảng riêng | Trang Truyện, Quyển | Mẫu F26 ở A3 | N2 |
| Tải ảnh lên kho | Chưa có | Thư viện › Ảnh | Quy tắc nhập đã chốt (A1.2 #84) | N2 |
| Nhập dự án, tệp | Bảng riêng | Thư viện › ⋯, kho trống | F8 mục 6 (.docx, .md, tách Chương) | N2 |
| Phục hồi Truyện, toàn kho từ gói | Toast | Cài đặt › Dữ liệu, menu Truyện | Chọn gói, xem trước, trùng ID | N2 |
| Xuất gói Truyện, gói Quyển | Toast | Menu Truyện, Quyển | Phạm vi, nơi lưu, kết quả | N2 |
| Chuyển kho sang thư mục khác | Bảng riêng | Cài đặt › Kho | F7 mục 4 | N2 |
| Ghi lần đăng | Toast | Khối Tiến độ | Chương, đích, ngày, mốc bản đã đăng | N10 |
| Thêm mệnh đề | Bảng riêng | Ô Mệnh đề, tab Mệnh đề | A8 mục 4 | N5 |
| Tạo phiên bản | Bảng riêng | Cột Phiên bản | A13 mục 7: tên, ngôn ngữ | N11 |
| Công cụ và kiểm tra của Quyển | Toast | 4 chỗ (Công cụ nâng cao, Gắn cảnh Dàn ý, bật mô-đun…) | Trang A10 ở phạm vi Quyển | N3 |
| Bảng lệnh (Ctrl+Shift+P) | Bảng riêng | Phím tắt đã có trong danh mục | A11 | N8 |
| Cửa sổ lớn, bộ duyệt hồ sơ | Bảng riêng | Menu ⋯ của từng bảng, “Xem tất cả” ở Tài liệu › Wiki | A11 | N8 |
| Tạo hồ sơ Wiki | Bảng riêng | Chưa có nút ở A0 | A15, cảnh báo trùng tên | N4 |
| Chọn biểu tượng hồ sơ | Bảng riêng | Hồ sơ | Bảng chọn F24 (A4) | N4 |
| Gộp hồ sơ trùng | Bảng riêng | Hồ sơ, Cần xử lý | F7 | N14 |
| Thêm, sửa quan hệ; xóa loại quan hệ | Bảng riêng | Hồ sơ › Quan hệ | A18, F8 mục 3 | N4 |
| Bỏ một lịch đang dùng | Bảng riêng | Timeline › Lịch | F8 mục 4 | N6 |
| Xóa Quyển, lưu trữ cả Quyển | Bảng riêng | Menu Quyển | F7 mục 1–2 | N1 |
| Xác nhận xóa có hoàn tác (dùng chung) | Toast | Mọi “Lưu trữ” trong A0 | Mẫu “Xóa và hoàn tác”, “Xóa vĩnh viễn” ở A3 | N1 |
| Sửa thẻ Wiki, loại cảnh mặc định | Toast | Cài đặt › Sửa danh sách… | Danh sách, đổi tên giữ ID, gộp trùng (F8 mục 5) | N9 |
| Thêm cảnh dự kiến | Toast | Cột Timeline, trang Timeline | Tên, loại cảnh; F15 ở A3 là chi tiết cảnh | N6 |
| Tạo cảnh từ vùng chọn | Toast | Thanh nổi | Như trên, gắn đoạn | N6 |
| Mục tiêu viết của Chương | Toast | Thanh trạng thái | Đặt mục tiêu riêng cho Chương | N13 |
| Xuất nhật ký cá nhân | Toast | Cài đặt › Dữ liệu | Phạm vi, CSV hoặc JSON | N13 |
| Lịch sử hoạt động (chế độ đọc) | Toast | Cài đặt › Dữ liệu | Danh sách phiên, mở lại đúng chỗ | N13 |
| Tô đoạn theo vai trò | Toast | Kiểm tra › Thành phần văn bản | Lớp tô trên bản văn theo A14 | N9 |
| Trạng thái khó: đầy ổ, kho mở trên hai máy | Chưa có | Thanh trạng thái | Trang-thai mới có kho trống, lỗi lưu, chỉ đọc; F7 có mất thư mục kho | N13 |

## 5. Ô CRUD còn thiếu

Lấy từ ma trận F3 (cập nhật 02/12 theo F7, F8), bỏ các đối tượng đã đủ. “Một phần” là có lối nhưng thiếu một nửa thao tác; “Bảng riêng” là đã vẽ, chờ ghép.

| Đối tượng | Tạo | Xem | Sửa | Xóa, lưu trữ | Khôi phục |
|---|---|---|---|---|---|
| Truyện | có | có | **Một phần**: Tên, mô tả sửa tại chỗ; ảnh bìa là toast | **Một phần**: Lưu trữ ở bảng chi tiết, chỉ có toast; không có xóa hẳn | **Chưa có**: Toast trỏ tới Thư viện › Lưu trữ, chỗ đó chưa có |
| Quyển | có | có | **Một phần**: Tên, mô tả sửa được; ảnh bìa Quyển là toast | **Bảng riêng**: F7 mục 1–2: xóa Quyển (Chương về cấp Truyện, giữ vị trí kể), lưu trữ cả Quyển | **Bảng riêng**: F7 mục 2: khôi phục từ Lưu trữ về đúng chỗ, hỏi lại nếu hai Quyển bên cạnh đã đổi |
| Chương | có | có | **Một phần**: Đổi tên (F2), viết, nhãn trạng thái; Dời, Chuyển sang Quyển khác là toast | **Một phần**: Lưu trữ: toast “hoàn tác bằng Ctrl+Z” | **Bảng riêng**: F8 mục 2: Chương vào Lưu trữ cùng cảnh, bản thảo; Hoàn tác hoặc khôi phục từ Lưu trữ |
| Bản thảo nháp | có | có | có | **Một phần**: Lưu trữ: toast | **Chưa có** |
| Phiên bản | **Toast**: Tạo phiên bản… ra toast; hộp ở A13 mục 7 | có | **Một phần**: Đặt làm bản chính; đổi tên bản chưa có | **Bảng riêng**: Lưu trữ nhánh ở A13 | **Chưa có** |
| Ghi chú | có | có | **Một phần**: Chỉ Xong / Mở lại; không sửa được chữ | **Chưa có**: Không xóa được ghi chú | — |
| Tab | có | có | **Một phần**: Đổi bố cục; không đặt tên tab | có | — |
| Hồ sơ Wiki | **Bảng riêng**: Không có nút tạo; luồng ở A15, A11, M04 | có | **Một phần**: Chỉ ghi trạng thái theo mốc (tab Wiki × Timeline); sửa trường ở A9, A15 | **Một phần**: Lưu trữ ở bảng chi tiết, toast; A15 có Xóa | **Chưa có** |
| Trường trong hồ sơ | **Bảng riêng**: A9 “Thêm trường”, A15 chọn mục theo nhãn | có | **Bảng riêng**: A9 “Sửa giá trị tại chỗ” | **Bảng riêng**: A9 “Xóa trường”, A15 “Bỏ mục khỏi trang” | — |
| Thẻ Wiki | có | có | **Một phần**: Đổi màu, ẩn hiện; đổi tên giữ ID và gộp thẻ trùng ở F8 mục 5 | có | **Một phần**: Chỉ Ctrl+Z |
| Liên kết Wiki trong bản văn | có | có | **Bảng riêng**: Đổi đích liên kết ở A15 | **Bảng riêng**: A15 “Bỏ gán, giữ chữ” | — |
| Mệnh đề | **Toast**: Thêm mệnh đề ra toast; hộp ở A8 mục 4 | **Một phần**: Tab Mệnh đề bản rút gọn | **Bảng riêng**: Thêm lượt, đáp án ở A8 | **Bảng riêng**: Xóa lượt, đáp án ở A8 | — |
| Quan hệ | **Bảng riêng**: A18 “Thêm quan hệ” | **Một phần**: Danh sách trong hồ sơ | **Bảng riêng**: A18 sửa tính chất của loại | **Bảng riêng**: F8 mục 3: gỡ quan hệ hiện cả hai chiều trước khi gỡ; xóa loại quan hệ chuyển hoặc gỡ các cặp | — |
| Timeline | **Chưa có**: Không có Tạo Timeline ở đâu | có | **Một phần**: Đổi tên ở bảng chi tiết | **Một phần**: Lưu trữ: toast | **Chưa có** |
| Cảnh | có | có | **Bảng riêng**: Đổi tên, loại, dời Chương: A11, M05 | **Bảng riêng**: A11 “Xóa cảnh…” | **Chưa có** |
| Arc | **Chưa có**: Chưa có tạo Arc | có | **Chưa có** | **Chưa có** | — |
| Trạng thái theo mốc | có | có | **Chưa có**: Không sửa bản ghi đã có | **Chưa có**: Không gỡ bản ghi | — |
| Lịch hư cấu | **Bảng riêng**: A16 tạo lịch | **Bảng riêng**: A16 | **Bảng riêng**: A16 sửa nhịp, nhuận, neo | **Bảng riêng**: A16 “Bỏ lịch này”; kiểm ảnh hưởng, ẩn liên kết, lưu trữ ở F8 mục 4 | — |
| Ý tưởng | **Bảng riêng**: Ghi nhanh ở M03; A0 không có nút tạo | **Một phần**: Nhóm Ý tưởng ở Thư viện | **Một phần**: Đổi tên ở bảng chi tiết | **Một phần**: Lưu trữ: toast; M03 có Lưu trữ | **Chưa có** |
| Ảnh | **Chưa có**: Không có tải ảnh lên kho; quy tắc nhập (bỏ GPS, EXIF; PNG, JPG, WebP, GIF; SVG chuyển ảnh thường) đã chốt ở A1.2 #84 | có | **Một phần**: Đổi tên ở bảng chi tiết | **Một phần**: Lưu trữ: toast | **Chưa có** |
| Nhãn trạng thái Chương | **Chưa có**: Chỉ chọn trong bộ có sẵn | có | **Một phần**: Bật tắt nhãn; đổi tên theo F8 mục 5; đổi màu chưa có | **Một phần**: Tắt khỏi bộ | — |
| Bộ công cụ của tôi | **Bảng riêng**: A10 “Lưu thành bộ của tôi” | **Bảng riêng**: A10 | **Chưa có** | **Chưa có** | — |
| Vai trò văn bản | **Bảng riêng**: A14 “Thêm vai trò” | **Bảng riêng**: A14 | **Bảng riêng**: A14 | **Chưa có** | — |
| Thẻ Wiki, loại cảnh mặc định | **Toast**: Cài đặt › Sửa danh sách… ra toast | **Toast**: như trên | **Toast**: như trên | **Toast**: như trên | — |

Đối tượng chưa có lối **tạo** ở bất kỳ đâu: Timeline (ngoài Truyện), Arc, nhãn trạng thái Chương mới, ảnh tải lên. Đối tượng chưa **xóa** được: ghi chú, bản ghi theo mốc, Arc, vai trò văn bản.

## 6. Ca dữ liệu chưa có màn

F6 ghi 16 thao tác “tài liệu đã rõ, chưa có màn”: quy tắc dữ liệu đủ để vẽ, nhưng chưa có màn nào. Cộng hai ca F6 ghi “mô tả một phần” còn thiếu màn:

| Ca | Quy tắc ở | F5 |
|---|---|---|
| Xóa hồ sơ Wiki đang được dùng | 17 §3, 10 DLK-07 | N14 |
| Lưu trữ, khôi phục (dùng chung mọi loại) | 17 §3 | N1 |
| Đổi tên hồ sơ (tên cũ thành bí danh) | 09 Wiki, 02 §12 | N14 |
| Chuyển Chương sang Quyển khác | 17 §2.3, §5.5 | N2 |
| Đổi thứ tự Chương, cảnh có xem trước | 17 §5.5 | N2 |
| Neo lệch sau khi sửa đoạn | 17 §6.1 | N14 |
| Đoạn có neo bị xóa | 17 §6.1, 10 DLK-08 | N14 |
| Đổi bản chính của Chương | 17 §5.1 | N11 |
| Đổi mức Cơ bản, Nâng cao an toàn | 17 §4.4 | N3 |
| Phục hồi từ gói | 17 §7.4 | N2 |
| Xuất để đăng, in | 17 §7.1 | N2 |
| Lỗi lưu, chỉ đọc (ngoài chế độ Tập trung) | 17 §5.2 | N13 |
| Mở lại sau khi tắt đột ngột | 17 §5.2 | N14 |
| Hoàn tác thao tác cấu trúc | 17 §5.5 | N14 |
| Kho mở trên hai máy, thư mục đồng bộ | 17 §5.2 | N13 |
| Cảnh thiếu giờ vào Việc cần làm | 09 TL-10 | N6 |
| Xóa Chương, cảnh: lượt mệnh đề, bản ghi theo mốc (F8 mục 2 có thiết kế, chưa ghép) | 17 §3, §6.1 | N14 |
| Nhập .docx, tách Chương (F8 mục 6 có thiết kế, chưa ghép) | 17 §7.4 | N2 |

Bốn ca đã có thiết kế ở F7, F8 nhưng chưa ghép: xóa Quyển, gộp hồ sơ, chuyển kho, bỏ lịch (đã tính ở §4).

## 7. Chức năng trong 09 chưa có thiết kế

Đối chiếu danh mục chức năng 09 với canvas. Chỉ liệt kê chức năng chưa có màn ở bảng nào.

| Mô-đun | Chức năng |
|---|---|
| N5 Tìm kiếm | Tìm toàn kho, lọc, mở đúng nơi (bảng M06 đã gỡ) |
| M1 Ý tưởng | IDEA-03 tìm, lọc; IDEA-04 tag riêng; IDEA-05 sao chép ý chung, gắn nhiều đích; IDEA-06 vòng đời, trạng thái theo đích; IDEA-07 dùng lại hoặc tạo biến thể; IDEA-09 ưu tiên, hàng đợi duyệt, xử lý nhiều ý |
| M2 Wiki | WIKI-05 duyệt ý tưởng thành hồ sơ (cần M1) |
| M4 Timeline | TL-09 nhánh, lượt lặp, tầng thực tại, điểm đi, đến khi du hành; tạo Timeline ngoài Truyện; tạo, sửa, xóa Arc |
| M8 Hành trình viết | HTV-01 danh sách phiên; HTV-03 cột mốc cá nhân; HTV-04 tổng hợp tiến độ; LIB-09 sản lượng, tốc độ, thói quen |
| M9 Tiến độ và đăng kỳ | TD-01 ghi lần đăng; TD-02 kho Chương sẵn sàng; TD-03 nhiều đích, edition, lịch đăng, gỡ và đăng lại |
| M10 Đối chiếu bản dịch | NDO-03 đánh dấu bản dịch, liên kết bản nguồn (A13 chỉ có bản dịch là nhánh); NDO-05 đối chiếu theo cảnh, đoạn, lần rà; NDO-07 chuẩn bị Chương kèm ngữ cảnh, phạm vi tiết lộ |
| N6 Khung | KHUNG-08 đầy ổ, xung đột hai máy |

## 8. Ngoài phạm vi bảng này

- **Màn đã có nhưng chật** ở F4 (Soạn thảo 46 điều khiển nền, menu Thêm 25 mục…): đã vẽ, cần gọn lại, nhóm N7. F4 đo trước 02/12, cần đo lại.
- **Tài liệu chưa đồng bộ** với thiết kế: xem Danh sách việc 23/11 (D-01…D-21) và mục Còn mở của [Rà soát thiết kế theo mô-đun 02/12](Lilikan-Ra-soat-thiet-ke-theo-mo-dun-2026-12-02.md).
- **F2, F3, F5, F6** là bảng chụp 01–02/12. Hai chỗ đã đổi từ đó: trang Truyện, Quyển nay có khối Tiến độ và Cần xử lý (F2 ghi Chưa thiết kế, Lối vào cụt). Khi sửa F2, F3, F5, F6, lấy bảng này làm số mới.
