<!-- Sinh từ bang/F6-Du-lieu-chua-thiet-ke.dc.html bằng tools/thiet_ke_sang_van_ban.py; không sửa tay -->

Lilikan · Phần chạm dữ liệu chưa thiết kế
Luồng điều hướng · dữ liệu
## Chỗ nào chạm vào dữ liệu mà chưa có thiết kế
40 thao tác làm thay đổi, ẩn, chuyển hoặc suy ra dữ liệu, chia 8 nhóm. 16 thao tác chưa có thiết kế hoặc mới có một phần. Đối chiếu với tài liệu Lilikan (repo, bản 02/12): 16 thao tác đã có quy tắc dữ liệu rõ nên bỏ qua; còn 0 thao tác thiếu thật, 0 trong đó rủi ro cao. Rủi ro cao là có thể mất hoặc hỏng dữ liệu mà người viết không hay.
Chủ đề
Không có lựa chọn khớp
### 1 · Tổng quan
0Thiếu, tài liệu chưa cóChưa có thiết kế và chưa có quy tắc dữ liệu: cần quyết định rồi vẽ.
0Thiếu, tài liệu một phầnQuy tắc chung đã có, còn một ca chưa nói.
16Bỏ qua: tài liệu đã rõQuy tắc dữ liệu đã mô tả rõ; khi ghép chỉ cần vẽ theo.
24Đã có thiết kếCó trong A0 hoặc ở bảng riêng.
### 2 · Còn thiếu thật (0)
Chưa có thiết kế, tài liệu chưa có hoặc mới nói một phần. Xếp theo rủi ro.
Không còn mục nào. Các mục cuối đã có thiết kế ở F7, F8 (02/12); cần ghép vào A0 và ghi vào tài liệu.
### 3 · Bảng đầy đủ
Mặc định ẩn các mục tài liệu đã mô tả rõ. Cột Nhóm việc trỏ về F5.
Nhóm
Không có lựa chọn khớp
Rủi ro
Không có lựa chọn khớp

| Thao tác | Dữ liệu bị chạm | Thiết kế | Đã có ở đâu, còn thiếu gì | Tài liệu | Rủi ro | Nhóm việc |
|---|---|---|---|---|---|---|

### 4 · Bỏ qua vì tài liệu đã mô tả rõ (16)
Chưa có màn vẽ, nhưng quy tắc dữ liệu đã đủ để vẽ theo khi ghép nhóm việc tương ứng ở F5.
Xóa hồ sơ Wiki đang được dùng · 17 Thiết kế lưu trữ §3 (xóa mềm giữ ID, mốc, căn cứ; gỡ liên kết qua mô-đun sở hữu) · 09 Ý tưởng §3 “tình trạng đích” · 10 DLK-07, DLK-08
Lưu trữ, khôi phục, thùng rác · 17 Thiết kế lưu trữ §3 (xóa là xóa mềm, khôi phục kiểm lại phạm vi, dọn vật lý theo điều kiện giữ) · 16 “trang phụ danh sách: hồ sơ lưu trữ” · 09 Ý tưởng “mở lại từ mục Lưu trữ”
Đổi tên hồ sơ · 09 Quan hệ giữa các hồ sơ: “Đổi tên hồ sơ giữ các liên kết đang có”, liên kết theo ID · 02 §12 tên cũ là một biến thể tên
Chuyển Chương sang Quyển khác · 17 Thiết kế lưu trữ §2.3, §5.5 (dời giữ ID và lịch sử, tính lại số Chương theo vị trí kể, hoàn tác theo nhóm) · 16 đường dẫn cập nhật theo vị trí
Đổi thứ tự Chương, cảnh · 17 Thiết kế lưu trữ §5.5 lệnh dời có xem trước, kiểm xung đột, hoàn tác · 10 §5 “dời cảnh đổi thứ tự kể và điều độc giả được biết; mốc thế giới chỉ đổi khi chốt”
Neo lệch sau khi sửa đoạn · 17 Thiết kế lưu trữ §6.1 (bản đồ thay đổi, ID đoạn, dấu vùng; mơ hồ thì tạo việc Cần gắn lại kèm mốc gốc) · 09 “Sửa văn bản đã gắn cảnh”
Đoạn có neo bị xóa · 17 Thiết kế lưu trữ §6.1 · 10 DLK-08, DLK-09 “khi neo mất, giữ việc Cần xử lý, neo và câu biên cũ”
Đổi bản chính của Chương · 17 Thiết kế lưu trữ §5.1 (đổi bản chính trong một giao dịch; neo lịch sử ghim revision; điểm Viết tiếp kiểm đích)
Đổi mức Cơ bản, Nâng cao · 17 Thiết kế lưu trữ §4.4 Đổi mức an toàn
Phục hồi từ gói · 17 Thiết kế lưu trữ §7.4 và 10 §1.2 (kiểm, xem trước, dựng ở vùng tạm, xử lý trùng ID, thử lại an toàn) · 16 Thư viện › Nhập/Phục hồi
Xuất để đăng, in · 17 Thiết kế lưu trữ §7.1 “Xuất theo chương”: chốt phạm vi và revision; Markdown ở nền, DOCX, PDF, HTML, EPUB khi phát hành, mỗi bộ chuyển công bố phần hỗ trợ · 16 Xuất văn bản, bộ tệp, Chuẩn bị chương
Lỗi lưu, chỉ đọc · 17 Thiết kế lưu trữ §5.2 (chỉ báo Đã lưu sau commit; lỗi giữ phần đang sửa để thử lại) · 16 trạng thái vận hành
Mở lại sau khi tắt đột ngột · 17 Thiết kế lưu trữ §5.2 “Mở sau gián đoạn” · 16 “Phục hồi nháp trên máy” · 10 ca nghiệm thu
Hoàn tác thao tác cấu trúc · 17 Thiết kế lưu trữ §5.5 (hoàn tác, làm lại kiểm xung đột rồi ghi trọn thao tác) · §5.3 mốc kỹ thuật 24 giờ (tham số thử)
Kho mở trên hai máy, thư mục đồng bộ · 17 Thiết kế lưu trữ §5.2 “một tiến trình giữ quyền ghi cho một kho” · 05 DL-11 thử với thư mục đồng bộ · 13, 14: nhiều máy là đề án riêng, làm sau
Cảnh thiếu giờ vào Việc cần làm · 09 TL-10 · 16: Cần xử lý ở Chi tiết Truyện, Chi tiết Quyển và trang phụ danh sách
