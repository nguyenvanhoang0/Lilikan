# 🔴 MD-420 · bỏ bản viết lại, về v1: tên đã nối ở các đoạn từng viết lại mất chỗ và không tự về · đối chiếu mục đích 10:21 ngày 02/01/2027 (UTC+7)

Nguồn: `bao-cao-doi-chieu-muc-dich/2027-01-02/1021-phien-ban.md` trên nhánh `bao-cao-doi-chieu-muc-dich` (PR #1200). Chưa phiếu nào nhận (`so.md` ghi «mở»). Kiểm trên main 1bff68e5: `n4_versions/main_version.rs` (`ver_set_working`) và `n4_versions/create.rs` (`ver_create`) không có bước dò lại chỗ gắn nào, khác với lượt lưu và Khôi phục ở `n3_editor`. Mã chưa sửa.

### MD-420 · 🔴 · Bỏ bản viết lại, về v1: tên đã nối ở các đoạn từng viết lại mất chỗ và không tự về

- **Tài liệu muốn:** lúc biên tập và phục hồi, cần «nhận đúng chương và phiên bản, giữ neo vào cảnh, Wiki hoặc ghi chú» (LD `01:103`). «Định danh và liên kết vẫn theo cùng bản» (09 `:1251`). P-G36 ca 11 (`:54`): «Khôi phục mốc cũ, đổi phiên bản: như lượt lưu».
- **Hiện đang:** chỉ lưu và Khôi phục mới dò lại chỗ gắn (`n3_editor/mod.rs:452`, `:566`). «Viết bản này» (`ver_set_working`, `n4_versions/main_version.rs:108`) và «Viết bản mới từ đây…» (`ver_create`, `n4_versions/create.rs:83`) thì không. Thử ở lõi: v1 có một tên đã nối và hai cảnh; tạo v2, viết lại mất các đoạn đó, rồi về bản v1 bằng ba lối:

  | Lối về | Ngay sau khi về | Sau khi gõ thêm một chữ và lưu |
  |---|---|---|
  | «Khôi phục…» mốc của v1 | tên và cảnh về đủ | (không cần) |
  | «Viết bản này» ở v1 | tên mất chỗ; 2 việc «Cần gắn lại» | cảnh về; **tên vẫn mất** |
  | «Viết bản mới từ đây…» | như trên | cảnh về; **tên vẫn mất** |

  Tên không về vì P-G03 (Bất biến 1) chỉ gắn lại khi chính lượt lưu đó đưa chữ trở về. Ở hai lối này, chữ đã có sẵn từ lúc đổi bản nên lượt lưu sau không tính. Gõ thêm ngay trong đoạn đó cũng không về.
- **Tác giả gặp gì:** Chương 12 đã xác nhận 40 chỗ nhắc nhân vật. Viết lại ở v2 hai tuần, không ưng, bấm «Viết bản này» ở v1 để viết tiếp bản cũ. Chữ v1 còn nguyên từng dấu, nhưng ở mọi đoạn từng viết lại, chỗ nhắc đã xác nhận thành «mất chỗ», phải gắn lại từng chỗ (màn gắn lại còn chờ P-E47, P-E48). App vừa nói «v1 giữ nguyên như bây giờ».
- **Đề xuất nhỏ nhất:** `ver_set_working` và `ver_create` dò lại chỗ gắn trong cùng giao dịch, so bản **vừa rời** với bản vừa tới, như `with_restore` đang làm. Ca thử: ba lối về v1 cho cùng kết quả, cho cả tên và cảnh; đi v1 → v2 → v1 → v2 không mất thêm chỗ nào; Hoàn tác lượt tạo cũng vậy.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi mới cỡ S ở N3, N4. Nên có trước bản beta: chốt 2/1 10:07 (câu 5 của Kế hoạch) ghi còn lỗi mất dữ liệu đã ghi ở Wiki mà không Hoàn tác được thì chưa phát hành.
- **Ai quyết:** TL.

