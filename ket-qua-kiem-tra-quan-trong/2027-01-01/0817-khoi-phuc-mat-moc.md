# 🔴 MD-342 · Hộp Khôi phục hứa giữ chữ đang có, lượt dọn lại bỏ sau một ngày · đối chiếu mục đích 8:17 ngày 01/01/2027 (UTC+7)

Nguồn: `bao-cao-doi-chieu-muc-dich/2027-01-01/0817-phien-ban.md` trên nhánh `bao-cao-doi-chieu-muc-dich` (PR #1200). Chưa phiếu nào nhận (`so.md` ghi «mở»); báo cáo đề nghị sửa ở P-G70 hoặc một phiếu lõi cỡ S gộp trước P-G70. Trên main 2d5e3243, `n4_versions/retention/storage.rs`, hàm `read_revisions`: mốc `session_end` không được bảo vệ, chỉ mốc có tham chiếu hoặc kiểu lưu khác `auto`, `session_end`, nên mã chưa sửa. App chưa gọi lượt dọn, nên hôm nay chưa ai mất chữ; P-G70 gộp là bắt đầu mất.

### MD-342 · 🔴 · Hộp Khôi phục hứa giữ chữ đang có, lượt dọn lại bỏ sau một ngày

- **Tài liệu muốn:** «Quay lại bản trước biên tập» là một trong ba bài thử phải đạt (LD `01:103`). «Khôi phục một mốc tạo thay đổi mới», lịch sử sửa giữ được (10 `:87`). P-E95 Bất biến 4 (`:32`): «bản ngay trước lúc khôi phục còn nguyên».
- **Hiện đang:** hộp ghi «Chữ đang có được giữ thành một mốc trong «Các mốc».» (`app/src/lib/features/versions/vi.json:73`). Mốc đó là mốc cuối phiên thường. Lượt dọn bảo vệ bản **khôi phục ra** nhưng không bảo vệ bản **bị thay** (`n4_versions/retention/storage.rs:21`), và quá 24 giờ thì mỗi ngày chỉ giữ phiên sau cùng (`retention.rs:267`; 17 `:272`). Ca tạm trên lõi: viết lại xong, khôi phục mốc hôm trước, viết tiếp một giờ. Dọn sau 1 giờ: còn. Dọn sau 25 giờ: **đã bị xóa**. Không viết tiếp trong ngày đó thì còn tới 40 ngày, tới 200 ngày cũng mất.
- **Chưa xảy ra hôm nay:** app chưa gọi lượt dọn. P-G70 (`san_sang`) nối lượt dọn, và Bất biến 1 của phiếu ghi «Chỉ bỏ thứ luật giữ của P-E95 cho bỏ», nên gộp đúng phiếu vẫn mất.
- **Tác giả gặp gì:** chiều thứ hai viết lại xong Chương 12 mà không ưng, khôi phục bản cũ rồi sửa tiếp tới tối. Thứ tư nghĩ lại, thấy cảnh mở đầu của bản viết lại hay hơn. Hộp đã nói chữ được giữ trong «Các mốc», mở ra thì không còn. Cả buổi viết mất hẳn: nút Hoàn tác đã hết từ lâu, trong kho không còn bản nào.
- **Đề xuất nhỏ nhất:** lúc khôi phục, lõi ghim luôn bản bị thay (`doc_pins`, như đang ghim nguồn), giữ tới khi tác giả tự bỏ. Khôi phục là việc hiếm nên kho không to thêm đáng kể. Ca thử: khôi phục, viết tiếp, dọn sau 25 giờ và 200 ngày, mốc đó còn. Hàng mốc nên ghi «trước khi khôi phục» để dễ nhận ra.
- **Phiếu hoặc bảng phải đổi:** P-G70 thêm một ca và sửa Bất biến 1, hoặc một phiếu lõi cỡ S **gộp trước P-G70**. 17 `:272` thêm một câu.
- **Ai quyết:** TL.

