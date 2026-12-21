# Báo cáo rà soát doc và app định kì

**Không gộp thư mục này và PR chứa nó.** Nhánh chỉ dùng để gom báo cáo rà soát.

Mỗi lượt đối chiếu tài liệu của hai repo (`docs/`, `AGENTS.md` của Lilikan; `nghien-cuu/` của Lilikan-doc) với app trên `main`: định hướng, kiến trúc nền, chức năng, vị trí chức năng, thao tác. Mỗi lượt có phát hiện mới hoặc phát hiện cũ đã sửa thì thêm một tệp `bao-cao-ra-soat/YYYY-MM-DD/HHMM.md` (giờ UTC+7).

Định dạng cố định mỗi lượt: tiêu đề «Lượt rà soát · ngày giờ», mốc commit hai repo, rồi các mục **Chệch hướng**, **Sai mục tiêu**, **Mâu thuẫn giữa doc**, **Doc lỗi thời**, **Đã sửa từ lượt trước**. Mỗi phát hiện một dòng: id ổn định (`RS-nn`), mức (cao/vừa/thấp), nơi trong doc, nơi trong mã, mô tả ngắn. Điều chưa chắc ghi «cần Elysia xác nhận».

Chỉ đọc: không sửa doc, mã, phiếu, CI hay công cụ; không bình luận hay duyệt PR khác.
