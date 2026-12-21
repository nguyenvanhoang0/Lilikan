# Báo cáo rà soát doc và app định kì

**Không gộp thư mục này và PR chứa nó.** Nhánh chỉ dùng để gom báo cáo rà soát.

Mỗi lượt đối chiếu tài liệu của hai repo (`docs/`, `AGENTS.md` của Lilikan; `nghien-cuu/` của Lilikan-doc) với app trên `main`, **nhìn từ phía người dùng**: chức năng hiểu sai điều người dùng cần, chức năng hay dùng mà khó thấy, chức năng thừa, chữ và tiêu đề không hợp, thao tác vòng vèo. Việc phiếu, thứ tự bước và tên nội bộ chỉ ghi khi làm người dùng thiếu hay hiểu sai chức năng. Mỗi lượt có phát hiện mới hoặc phát hiện cũ đã sửa thì thêm một tệp `bao-cao-ra-soat/YYYY-MM-DD/HHMM.md` (giờ UTC+7).

Định dạng cố định mỗi lượt: tiêu đề «Lượt rà soát · ngày giờ», mốc commit hai repo, rồi các mục **Hiểu sai chức năng**, **Khó tìm**, **Thừa**, **Chữ, tiêu đề**, **Thao tác**, **Bị bỏ sót**, **Đã sửa hoặc đổi từ lượt trước**. Mục Bị bỏ sót (từ 21/12 chiều) ghi chức năng doc, thiết kế có nêu hoặc người dùng chắc chắn cần mà có thể bị quên: mỗi dòng ghi chức năng, doc nói ở đâu, và hiện trạng (chưa có phiếu / có phiếu chưa làm / có lõi chưa nối giao diện). Mỗi phát hiện một dòng: id ổn định (`UX-nn`), mức (cao/vừa/thấp), nơi trong doc, nơi trong mã, mô tả ngắn. Điều chưa chắc ghi «cần Elysia xác nhận».

Chỉ đọc: không sửa doc, mã, phiếu, CI hay công cụ; không bình luận hay duyệt PR khác.
