# Tổng hợp báo cáo

**Không gộp thư mục này và PR chứa nó.** Nhánh chỉ dùng để gom bản tổng hợp các báo cáo.

Mỗi lượt (7h, 13h, 19h giờ UTC+7) dựng lại **đủ** bản tổng hợp từ hai PR báo cáo, không chỉ phần mới:

- PR #409 «Báo cáo định kì»: mọi lượt, mục 🟠 và 🟡.
- PR #521 «Báo cáo rà soát doc và app định kì»: lượt mới nhất, mục 🟠.

Mục 409 bị bỏ khi mọi phiếu nêu trong mục đã xong trên `main`, hoặc chữ được trích trong mục không còn ở doc và mã (coi là đã sửa; danh sách nằm cuối mỗi tệp để kiểm). Mục báo lại nhiều lượt chỉ giữ lượt mới nhất. Các mục được nhóm theo cụm vấn đề cùng mô-đun hoặc cùng loại, cụm nặng nhất (🟠 tính 2, 🟡 tính 1) đứng trước.

Mỗi lượt thêm một tệp `tong-hop-bao-cao/YYYY-MM-DD/HHMM.md`, định dạng cố định: tiêu đề «Tổng hợp báo cáo · ngày giờ»; nguồn và mốc commit; một dòng số mục, số cụm, cụm nặng nhất; bảng các cụm; từng cụm, mỗi mục một dòng (mức, phiếu hoặc id, vấn đề, liên kết về báo cáo gốc để đọc đề xuất); mục đã bỏ; đổi so với lượt trước.

Chỉ đọc #409 và #521: không sửa mã, doc, phiếu hay PR khác.
