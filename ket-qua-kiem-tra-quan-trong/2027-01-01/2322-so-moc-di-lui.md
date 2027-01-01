# 🔴 MD-386 · Thay kho hỏng làm số mốc đi lùi, nên lần phục hồi sau lấy lại đúng bản đã bỏ · đối chiếu mục đích 23:22 ngày 01/01/2027 (UTC+7)

Nguồn: `bao-cao-doi-chieu-muc-dich/2027-01-01/2322-giu-ban-thao.md` trên nhánh `bao-cao-doi-chieu-muc-dich` (PR #1200). Chưa phiếu nào nhận (`so.md` ghi «mở»); báo cáo đề nghị thêm ca 6b vào P-G72 và sửa trong PR #1734 trước khi gộp. Trên main eda8587e, `n1_vault/rebuild/payload.rs` gọi `initialize_restored_workspace(manifest.snapshot_commit_seq, …)`, tức kho mới đếm tiếp từ mốc của gói được chọn, nên mã chưa sửa. Phần so «gói nào mới hơn» chỉ có ở nhánh #1734, chưa vào main.

### MD-386 · 🔴 · Thay kho hỏng làm số mốc đi lùi, nên lần phục hồi sau lấy lại đúng bản đã bỏ (nên sửa trong #1734)

- **Tài liệu muốn:** bộ tệp dùng để dựng lại dự án tới mốc đã ghi bền (10 `:29`, `:50`). P-G72 Bất biến 1: không gói nào có chữ mới hơn mà app không lấy hoặc không nói.
- **Hiện đang:** lượt thay kho hỏng giữ nguyên mã kho, nhưng kho mới đếm tiếp từ mốc của gói được chọn (`rebuild/payload.rs:55`). Các gói chụp trước lúc hỏng còn nằm trong cùng thư mục với số lớn hơn. PR #1734 lại coi số mốc lớn hơn là mới hơn (`backup/later.rs:72`, `:151`; `rebuild/restore.rs:394`; `RestoreDialog.svelte:106-110`).
  - Trên `main`: gói cả kho lần lượt ở mốc 7, 23; thay kho hỏng bằng gói mốc 7, viết tiếp, sao lưu: gói mới là mốc 10.
  - Trên nhánh #1734, hai Truyện A, B: gói cả kho mốc 12, sửa hỏng cả hai, gói ở mốc 44. Kho hỏng, chọn gói 12 để về lúc trước khi sửa. Viết tiếp A, gói cả kho mốc 15, viết buổi cuối, gói Truyện A mốc 17. Sang máy mới phục hồi gói gần nhất (mốc 15).
  - App báo «2 Truyện được sao lưu sau đó», thật ra chỉ có một. Lấy phần viết sau: A và B đều thành **bản hỏng đã bỏ**, kết quả ghi đã lấy, không có mục nào lỗi. Không lấy: A thiếu buổi cuối. Ô chọn lại bỏ sẵn, vì hộp coi gói mốc 44 mới là bản mới nhất.
- **Tác giả gặp gì:** ổ sắp hỏng thường hỏng hai lần. Tuần trước kho hỏng, tác giả nhân tiện quay về bản trước khi lỡ thay nhầm tên cả truyện. Tuần này ổ chết hẳn, mua máy mới, phục hồi, đánh dấu «Lấy cả phần viết sau bản này». Cả truyện trở lại bản thay nhầm tên, một tuần viết không thấy đâu, mà app nói đã lấy đủ. Chữ vẫn còn trong gói mốc 17.
- **Mức độ gặp:** hẹp. Cần một lượt thay kho hỏng bằng bản không phải mới nhất (hoặc không lấy phần viết sau), rồi một lần hỏng nữa. Dựng kho bản sao (P-G43) không dính vì mã kho mới. Phần ghép gói chưa vào `main`.
- **Đề xuất nhỏ nhất:** lúc thay kho hỏng, số mốc của kho mới bắt đầu từ số lớn nhất từng thấy của kho đó cộng một: trong mọi gói cùng mã kho ở các nơi sao lưu, và trong bản cũ nếu còn đọc được. Khi đó gói cũ luôn nhỏ hơn gói cả kho chụp sau, không phải sửa chỗ so nào. Nơi sao lưu cũ đang rút và bản cũ không đọc được thì vẫn còn hở: lúc dò gặp số thế hệ tăng mà số mốc giảm thì theo số thế hệ của chính phạm vi đó.
- **Phiếu hoặc bảng phải đổi:** P-G72 thêm ca 6b: «thay kho hỏng bằng bản cũ hơn, viết tiếp, rồi phục hồi ở máy khác: đủ buổi cuối, không lấy gói chụp trước lúc thay». Sửa ở #1734 trước khi gộp.
- **Ai quyết:** TL.

