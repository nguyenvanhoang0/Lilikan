# 🔴 Phục hồi kho không đưa nhật ký viết trở lại, app không báo · lượt duyệt 9:30 ngày 31/12/2026 (UTC+7)

Nguồn: mục 1 của `bao-cao-dinh-ky/2026-12-31/0930.md` trên nhánh `bao-cao-dinh-ky` (PR #409). Chưa có phiếu nhận. Kiểm lại trên main c49a9a5c: thư mục `n1_vault/rebuild/` không có chỗ nào đọc nhật ký, trong khi `backup/` có chép tệp nhật ký vào bản sao lưu và `RestoreDialog.svelte` vẫn hiện dòng «Nhật ký cá nhân» theo `journal_included`. P-C31 ca 9 trên main cũng ghi «app chưa có đường phục hồi nào đưa nhật ký trở lại».

### 🔴 · Phục hồi kho trên máy mới không đưa nhật ký trở lại

- **Tài liệu muốn:** `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` dòng 575: «Phục hồi kho trên máy mới nhận lại nhật ký».
- **Hiện đang:** sao lưu có chép `journal.sqlite3`, hộp Phục hồi ghi «Nhật ký cá nhân: Có kèm», nhưng phần phục hồi không đọc tệp đó. «Lựa chọn sẵn có» mà P-G60 ca 9 nhắc tới cũng không tồn tại: hộp chỉ ghi có kèm hay không.
- **Tác giả gặp gì:** đổi sang máy mới, phục hồi từ bản sao lưu thì phiên viết, mục tiêu, cột mốc, ghi chú phiên không về, mà app không báo. Tệp còn nằm trong gói cũ cho tới khi gói đó bị dọn, sau đó mất hẳn.
- **Đề xuất:** viết một phiếu lõi, xong trước P-C30. Phục hồi thì chép nhật ký của gói vào kho mới, kiểm mã băm, đổi mã kho trong `journal_info` khi kho nhận mã mới; nhật ký hỏng thì vẫn phục hồi truyện và nói rõ. Thêm ca «sao lưu, phục hồi trên vùng dữ liệu trống, Hành trình viết còn đủ phiên, mục tiêu, cột mốc». Chưa kịp làm thì hộp ghi «Nhật ký chưa phục hồi được, còn trong bản sao lưu». P-G60 ca 9 đổi thành «kho phục hồi có nhật ký của bản đó, kho đang viết không đổi».
- **Ảnh hưởng:** phiếu phục hồi nhật ký (chưa viết, đợt 5); P-C30 (`cho`, đợt 5); P-G43 (`san_sang`, đợt 3); P-G11 (`san_sang`, đợt 5); P-G60, P-G58, P-G21 (`cho`, đợt 5); P-A17, P-B26 (đã xong, đợt 2).
