# 🔴 MD-385 · Thay kho hỏng xong, chữ mới hơn bản sao lưu còn nguyên trên máy mà không lấy ra được · đối chiếu mục đích 23:22 ngày 01/01/2027 (UTC+7)

Nguồn: `bao-cao-doi-chieu-muc-dich/2027-01-01/2322-giu-ban-thao.md` trên nhánh `bao-cao-doi-chieu-muc-dich` (PR #1200). Chưa phiếu nào nhận (`so.md` ghi «mở»); báo cáo đề nghị một phiếu mới cỡ S hoặc M ở `src-tauri/src/vault/restore.rs`, làm sau #1734, trước P-C30, dùng chung hàm xuất Markdown với P-G73 ca 7c. Trên main eda8587e, `vault/restore.rs` và `vault/replaced.rs` không có bước xuất chữ nào trước khi cất bản cũ, còn `vi.json:1080` vẫn hứa chữ mới hơn «nằm ở bản cũ, được cất nguyên trên máy», nên mã chưa sửa.

### MD-385 · 🔴 · Thay kho hỏng xong, chữ mới hơn bản sao lưu còn nguyên trên máy mà không lấy ra được

- **Tài liệu muốn:** «Chặn mất bản thảo khi cập nhật, … lỗi ghi, khôi phục», giữ «khả năng đọc/xuất» (LD `07:17`). Sau sự cố phải rõ việc nào «cần người dùng xử lý» (10 `:20`).
- **Hiện đang:** hộp phục hồi ghi chữ viết sau giờ chụp «nằm ở bản cũ, được cất nguyên trên máy» (`vi.json:1080`), và «Các Chương khác có thể vẫn đọc được ở bản cũ đã cất» (`:1076`). Xong thì có nút «Mở thư mục» (`:1081`, `:1085`).
  - Thử qua lệnh thật: ba Chương. Sao lưu, rồi sửa Chương 1, 2 và viết Chương 3. Làm hỏng một trang dữ liệu của Chương 1. Kho vẫn mở; Chương 2 và 3 đọc được, chỉ Chương 1 lỗi. Phép kiểm trả «hỏng» nên app mời phục hồi cả kho.
  - Phục hồi xong: Chương 2 về bản trước khi sửa, Chương 3 không còn. Thư mục «bản cũ» chỉ có `workspace.sqlite3`, `journal.sqlite3`, `index.sqlite3`.
  - Thử mọi lối trong app với thư mục đó: «Mở kho khác…» coi là thư mục lạ, không có bản sao lưu; «Nhập gói…» thấy 0 gói; danh sách kho không có nó. Đọc thẳng bằng SQLite thì nội dung mới nhất của Chương 2, 3 vẫn còn.
  - Nút «Mở thư mục» chỉ có ở hộp này (`App.svelte:2543`). Đóng hộp là không còn lối tìm lại.
- **Phiếu đang chờ không phủ:** P-G11 để «ghép chữ mới hơn từ bản cũ» ngoài miền (`:75`). Báo cáo định kỳ 1/1 18:30 mục 2 đã thấy chỗ hở này nhưng chỉ đề nghị sửa P-G73. TL đã thêm P-G73 ca 7c: trước khi quay về bản cũ thì xuất các bài sửa sau ra Markdown, với đúng lý do này. P-G72 lấy thêm gói Truyện mới hơn nên bớt được nhiều, nhưng không có chữ viết sau gói cuối, và gói cuối có thể cũ nhiều tuần khi ổ sao lưu đang rút. P-G92 cho cứu riêng một Chương, nhưng xếp sau bản beta và không lo kho hỏng cả phần.
- **Tác giả gặp gì:** USB sao lưu để quên ở nhà ba tuần. Ổ máy lỗi, Chương 12 không mở được; 40 Chương kia vẫn đọc bình thường. App mời phục hồi, nói chữ mới nằm ở bản cũ nên tác giả yên tâm bấm. Xong thì mất ba tuần chữ ở mọi Chương. Mở thư mục ra chỉ thấy ba tệp không đọc được.
- **Đề xuất nhỏ nhất:** làm một hàm chung cho lượt này và P-G73 ca 7c. Trước khi cất bản cũ, mở nó chỉ đọc; bài nào có mốc mới hơn bản sẽ phục hồi và đọc được thì ghi ra Markdown, đặt cạnh bản cất. Hộp nêu «Có 2 Chương, 0 bản thảo viết sau bản sao lưu. Đã xuất ra thư mục để bạn lấy lại», nút mở đúng thư mục đó; bài không đọc được thì nêu tên. Không đọc được gì thì nói thẳng là không lấy lại được trong Lilikan. Cài đặt › Dữ liệu giữ một dòng có nút mở thư mục ấy. Không ghép vào kho.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S hoặc M (N1, `src-tauri/src/vault/restore.rs`), làm sau #1734; nên có trước P-C30. P-G73 ca 7c dùng lại hàm đó. Sửa ba câu `vi.json:1076`, `:1077`, `:1080`.
- **Ai quyết:** TL.

