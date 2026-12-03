<!-- Sinh từ bang/R1-Doi-chieu-luu-y.dc.html bằng tools/thiet_ke_sang_van_ban.py; không sửa tay -->

Lilikan · Đối chiếu lưu ý trong repo
Rà thiết kế · đối chiếu repo lilikan @ c90435a · 21/11/2026
## 15 lệch đã sửa, 8 việc còn mở.
Nguồn lưu ý: Rà soát UI/UX và nguyên tắc thiết kế (docs/phat-trien, 21/11), Hồ sơ giao diện và ma trận điều hướng §1, §5–10, 16 · Bản đồ trang §3 sau commit c90435a, 04 · Phông chữ, 03 · ED. Màu được đo lại bằng công thức tương phản WCAG; phần cần app thật được tách riêng.
### Đã sửa trên canvas
Mức theo ảnh hưởng tới người dùng: Cao là chặn đọc, thao tác hoặc lệch đặc tả hiện hành.

| # | Lưu ý trong repo | Artboard | Lệch tìm thấy | Xử lý | Mức | Trạng thái |
|---|---|---|---|---|---|---|
| 1 | Rà soát UI/UX · vấn đề 7 · Hồ sơ giao diện §8 | Tất cả | Giao diện dùng Be Vietnam Pro, vùng viết Newsreader, cả hai tải từ mạng. Hồ sơ đề xuất Segoe UI và Source Serif 4, phông dự phòng theo hệ chữ, dùng được ngoại tuyến. | Đổi sang Segoe UI Variable / Segoe UI và Source Serif 4 trên mọi artboard và bộ sinh. Hệ thiết kế ghi phông dự phòng Nhật/Hàn/Trung theo lang và yêu cầu đóng gói Source Serif 4. | ● Cao | Đã sửa |
| 2 | Hồ sơ giao diện §8 · focus trong popup, khung nổi | Tất cả có nút | Viền focus #1D5FD0 trên ray điều hướng #233D32 chỉ đạt 2,0 : 1, trên thanh nổi vùng chọn cũng tối. | Thêm vòng trắng 2 px bên trong viền xanh, focus thấy được trên nền sáng lẫn tối. | ● Cao | Đã sửa |
| 3 | Hồ sơ giao diện §8 · biên điều khiển 3 : 1 | L1, L2, T1, M01–M08, M05c | Viền ô tìm, danh sách chọn, nhóm phân đoạn chỉ 1,8 : 1. Tay kéo khung 1,7 : 1. Lựa chọn đang bật trong nhóm phân đoạn chỉ khác nền (1,1 : 1). | Viền điều khiển #7a887d / #7a8274 / #76857b (3,1–3,8 : 1). Tay kéo dùng cùng màu. Lựa chọn đang bật có thêm viền nhấn 1,5 px. Nút có nhãn chữ giữ viền nhạt. | ● Cao | Đã sửa |
| 4 | 16 §3 P01 · 09 Thư viện (commit c90435a) | M01, Main | Thư viện cũ chia tab Truyện / Bản thảo độc lập / Gần đây / Dùng chung, không có phạm vi, không phân trang, không có bộ lọc nâng cao. | Thêm M01n: 4 nhóm và Tất cả, Theo truyện / Độc lập (giữ Truyện khi đổi nhóm), tìm, sắp xếp, kiểu xem, phân trang, chọn số mục, Bộ lọc nâng cao thu gọn có chỉ báo và Xóa lọc. Có nút xem thử nền V1 chỉ còn nhóm Truyện và Tất cả. | ● Cao | Đã bổ sung |
| 5 | 16 §3 P04 · Duyệt nhanh trong Soạn thảo · Rà soát UI/UX | M01n | Chưa có artboard nào cho Duyệt nhanh trước / sau trong Soạn thảo (M03b là Duyệt nhanh bằng thẻ của P05). | M01n: mở mục từ danh sách → Soạn thảo có ‹ vị trí / tổng ›, tên nguồn và bộ lọc. Qua được ranh giới trang, mờ ở đầu / cuối, chỉ hiện khi có danh sách nguồn. Có thay đổi thì lưu trước; lỗi lưu thì giữ nội dung và không chuyển. Về danh sách khôi phục nhóm, phạm vi, truy vấn, kiểu xem, trang và mục. | ● Cao | Đã bổ sung |
| 6 | Hồ sơ giao diện §8 · theme mặc định Theo hệ thống | L1, L3 | Lượt trước đổi mặc định sang Ngà · Altair 2.4. | Trả mặc định về Theo hệ thống. Ngà, Đồng cỏ, Giấy ấm là lựa chọn. Trang giấy vẫn là kiểu trình bày đề xuất (vẫn cuộn dọc). | ◐ Vừa | Đã sửa |
| 7 | Hồ sơ giao diện §1 “Cần khóa mốc” · §6 giấy và khoảng trắng | L1, L2, T1 | Giấy kẻ và Hai trang giấy được trình bày như tùy chọn thường. | Gắn nhãn “· thử” cho Giấy kẻ, ghi “preset thử sau V1” cho Hai trang giấy. | ◐ Vừa | Đã sửa |
| 8 | Hồ sơ giao diện §6 · số trang chỉ khi có phân trang | L1, L2, T1 | Chân trang ghi “12 / 31” trông như số trang trong khi V1 cuộn dọc. | Đổi thành “12 / 31 chương”, tùy chọn đổi tên thành Vị trí chương. | ◐ Vừa | Đã sửa |
| 9 | Hồ sơ giao diện §1 · V1 là Studio một khung | L2 | Nhiều tab, ba khung là phạm vi Bước 8–10 nhưng artboard không ghi mốc. | Thêm nhãn “Mẫu cho Bước 8–10 · nền V1 dùng một khung” ở đầu trang. | ◐ Vừa | Đã sửa |
| 10 | Rà soát UI/UX · vấn đề 1 · ghi chú quá nổi | T1, L1 | Menu Thêm có đoạn giải thích 3 câu, hộp Công cụ nâng cao có chú thích dài, gợi ý Kiểu trình bày 3 câu. | Rút mỗi chỗ còn một dòng sát hành động. Các bảng quy tắc (L3, T2, M05b) là tài liệu thiết kế nên không áp. | ◐ Vừa | Đã sửa |
| 11 | Rà soát UI/UX · vấn đề 5 · khối lồng khối | T1 | Mỗi dòng trong cột công cụ là một hộp có viền nằm trong cột có viền. | Đổi thành dòng có đường phân cách, nhóm bằng tiêu đề và khoảng cách. | ○ Thấp | Đã sửa |
| 12 | Rà soát UI/UX · vấn đề 6 · nút chữ để mở đối tượng | T1 | Thẻ Công cụ nâng cao có nút “Mở” / “Xem trước nâng cao” riêng. | Cả thẻ là một nút, có tên truy cập gồm tên, trạng thái và hành động. | ○ Thấp | Đã sửa |
| 13 | Hồ sơ giao diện §6 · vùng viết 620–740 px | T1 | Giấy 720 px trừ lề còn khoảng 574 px chữ. | Giấy 800 px, chữ khoảng 654 px. L2: khung tham chiếu hẹp hơn là đúng (≥ 320 px). | ○ Thấp | Đã sửa |
| 14 | Hồ sơ giao diện §1 · tên lệnh thống nhất | T1, L2 | Ray điều hướng ghi “Soạn thảo”, các artboard khác ghi “Trở lại vùng viết”. | Thống nhất “Trở lại vùng viết” theo quy ước điểm vào §2. | ○ Thấp | Đã sửa |
| 15 | Kỹ thuật mẫu | Main, L1, L2, T1, M01n | Một số thuộc tính trộn chữ với giá trị động (nhãn truy cập, style), có thể không hiện đúng trên canvas. | Tính sẵn toàn bộ giá trị thuộc tính trong logic. | ○ Thấp | Đã sửa |

### Đạt khi đối chiếu
Kiểm trên mã mẫu, chưa thay cho kiểm thử app.

| # | Lưu ý trong repo | Artboard | Lệch tìm thấy | Xử lý | Mức | Trạng thái |
|---|---|---|---|---|---|---|
| 1 | Rà soát UI/UX · vấn đề 2 · biểu tượng có tên | Tất cả | Kiểm tự động: mọi nút chỉ có biểu tượng đều có aria-label và chú giải. | — | ○ Thấp | Đạt |
| 2 | Rà soát UI/UX · vấn đề 1 · lỗi lưu thấy trong Tập trung | Main, M01n | Main giữ lỗi lưu khi Tập trung. M01n báo lỗi ngay đầu vùng viết, có Thử lại. | — | ○ Thấp | Đạt |
| 3 | 04 · lang theo tài liệu | Tất cả | Trang khai báo lang="vi"; khung bản dịch EN ở L2 khai báo lang="en"; đoạn Nhật/Hàn/Trung ở Hệ thiết kế có lang riêng. | — | ○ Thấp | Đạt |
| 4 | Rà soát UI/UX · lỗi Altair data-mode | Main, T1, L2 | Mẫu gắn xử lý vào từng nút, không bắt click ở thân trang hay vùng viết. | Giữ ca thử khi có editor thật. | ○ Thấp | Đạt |

### Còn mở
Cần quyết định: chọn giữa hai cách hoặc duyệt cập nhật tài liệu. Cần thử trên app: canvas không mô phỏng đủ.

| # | Lưu ý trong repo | Artboard | Lệch tìm thấy | Xử lý | Mức | Trạng thái |
|---|---|---|---|---|---|---|
| 1 | 16 §3 P01 · 09 Thư viện | P01 | Trang Thư viện có mục Ảnh (bìa, bản đồ / sơ đồ, minh họa, ảnh tham khảo) nhưng đặc tả chỉ có Truyện, Wiki, Timeline, Ý tưởng và Tất cả. | Bổ sung vào 16 và 09: Ảnh là mục thứ năm, có phạm vi Theo truyện / Độc lập, lưu trong dự án, có mô tả thay thế, gắn được với Wiki hoặc Chương, xem bằng trình xem ảnh. Ghi mốc giao (sau nền V1). | ● Cao | Cần quyết định |
| 2 | Rà soát UI/UX · Duyệt nhanh ↔ 16 §3 Thư viện | M01n | Rà soát ghi “khôi phục … trang và mục mở ban đầu”, 16 ghi “khôi phục cả trang và mục đang duyệt”. Hai cách cho kết quả khác sau khi duyệt sang trang khác. | M01n theo 16: về trang có mục đang duyệt và chọn mục đó. Cần chốt một câu trong cả hai tài liệu. | ◐ Vừa | Cần quyết định |
| 3 | Thư viện trong vỏ chạy thử | Main | Main (vỏ chạy thử ở trang Tổng quan) vẫn dùng cấu trúc Thư viện cũ và mặc định Giấy ấm. | Đề xuất cập nhật Main theo M01n ở lượt sau, hoặc ghi Main là bản trước c90435a. | ◐ Vừa | Cần quyết định |
| 4 | T2 · phím tắt | T1, T2, L3 | Ctrl+Space trùng bật/tắt IME, Alt+Shift trùng đổi bàn phím, Ctrl+Alt trùng AltGr, Alt+I trùng phím truy cập menu. | Đã bỏ khỏi mẫu. Cần chọn phím thay thế cùng ca thử Telex/VNI. | ◐ Vừa | Cần quyết định |
| 5 | Tài liệu hiện hành chưa có | L1–L3, T1–T2, M05c | Chủ đề Ngà / Đồng cỏ, Kiểu trình bày, tab soạn thảo, ghim lệnh, lớp màu Timeline, loại cảnh chưa có trong hồ sơ. | Đã liệt kê ở L3 §11 và T2 §9. Cập nhật tài liệu khi duyệt phương án, theo AGENTS.md (docs/phat-trien/ có ba dòng đầu). | ◐ Vừa | Cần quyết định |
| 6 | Rà soát UI/UX · lỗi lịch sử Story Manager | L2, T1, M01n | Hộp thoại có aria-modal nhưng mẫu chưa bẫy focus và chưa trả focus về nút gọi. | Thử trên app: mở nháp từ hộp thoại bằng phím, đóng lớp nổi, nền tùy biến. | ● Cao | Cần thử trên app |
| 7 | Hồ sơ giao diện §10 · DPI, nhãn dài, tương phản Windows | Tất cả | Canvas chỉ hiển thị 1440 × 900 ở 100 %. Chế độ Tương phản ở L1 chỉ mô phỏng. | Thử 100 / 125 / 150 / 200 %, giao diện English, tên Chương dài, Contrast themes của Windows. | ● Cao | Cần thử trên app |
| 8 | 03 ED-01, ED-10 · IME | T1, M01n, L2 | Không mô phỏng được bộ gõ đang tổ hợp khi định dạng, chuyển quyền sửa hay chuyển mục. | Ca KT03: Telex/VNI, IME Nhật–Hàn–Trung, lỗi ghi lúc đổi khung. | ● Cao | Cần thử trên app |

