# Đối chiếu giao diện · Hành trình viết và Mục tiêu · 02/01/2027 06:10 (UTC+07:00) · lượt ba

- **Main** 2815c7f40a972b2bb37db0c51d18c5525f3b72c3
- **Chuẩn dùng** theo bản sao `1798614438-7b78`: A26 mục 2, 4, 6, 7; A27. Canvas gốc không đọc được nội dung ở phiên này; canvas nay ở bản `1798811808-2416`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu, chủ yếu trong tab Soạn thảo. Từ lượt hai, mã của màn đổi ở P-F78 (giữ khung khi tải, khi lỗi), P-F79 (dải chỉ đọc), P-F25 (hỏi trước khi rời), nên lượt này soi kỹ ba phần đó.
  - Phiên, Cột mốc, Sản lượng ở 1.440 px Sáng và 1.100 px Tối; Phiên ở Ngà, Đồng cỏ, Giấy ấm 1.100 px.
  - Đang tải lần đầu, đọc lỗi lần đầu, lỗi hai lần liền, lỗi khi đổi kỳ, lỗi đọc một ghi chú, lỗi tạo cột mốc, lỗi đọc mục tiêu, rỗng, chỉ đọc (tab và trang riêng), tính năng tắt (trang riêng); Tương phản cao lúc lỗi; ngày 02/01/2027; Quyển chưa đặt tên.
  - Ô Phạm vi, Kỳ; ô Tạo cột mốc, hộp Đổi tên, hộp Mục tiêu viết, hộp «Rời màn khi chưa lưu?»; menu ⋯ của tab và của Chương; Bảng lệnh.
  - Phím: mũi tên ở Kỳ, Enter, Esc, Ctrl+W, chỗ focus về. Lỗi, phiên năm cũ, phiên có ghi chú là dữ liệu thay vào lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; hộp «đang có hai mục tiêu ngày»; ngày «Chưa đo», «Đo một phần» và phiên 0 phút (mã phần này không đổi từ lượt hai); hộp «Rời màn…» ở Tương phản cao; các tình huống của màn mẫu ngoài «Bình thường».
- **Tóm tắt** Lệch đáng sửa nhất: gõ dở tên cột mốc rồi bấm sang mục Phiên hay đóng tab thì chữ mất, không câu hỏi nào. 🔴 0 · 🟠 2 · 🟡 1 mục mới; năm mục cũ chưa phiếu nào nhận.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/journey/` nếu không ghi khác.

### HD-536 · 🟠 · Gõ dở tên cột mốc rồi đổi mục hay đóng tab: chữ mất, không hỏi

- **Thiết kế** A26 (Đặc tả, hàng Cột mốc): «Tạo cột mốc… mở form ngay dưới hàng mục», có Hủy và Lưu; không nói gì về việc rời form bằng cách bấm mục khác. Luật gần nhất là P-F25 ca 1: còn chữ chưa lưu thì hỏi một lần. Thiết kế nên ghi thêm một câu.
- **App** Cùng một ô đang có «Xong Quyển 1»:
  - Bấm «Thư viện» ở thanh điều hướng: có hộp «Rời màn khi chưa lưu?».
  - Bấm mục **Phiên** ngay phía trên ô: sang Phiên luôn; quay lại Cột mốc thì ô đã đóng, chữ mất.
  - Bấm × của tab Hành trình viết, hoặc Ctrl+W: tab đóng luôn; mở lại là mục Phiên, chữ mất.
  - Đổi Phạm vi, hay sang tab Chương rồi quay lại: chữ còn.
- **Vì sao** `MilestoneList.svelte:61` đăng ký với cổng chung, nhưng cổng chỉ hỏi khi đổi màn, đổi kho, đóng cửa sổ. Đổi mục thì `JourneyPage.svelte:274` gỡ cả danh sách cùng ô đang gõ.
- **Cách thấy lại** Hành trình viết › Cột mốc › «Tạo cột mốc…», gõ vài chữ, bấm «Phiên», rồi bấm lại «Cột mốc».
- **Đề xuất** Đổi mục: giữ ô và chữ, như khi đổi Phạm vi, không cần hỏi. Đóng tab: hỏi bằng hộp chung. Nên vào P-F95, cạnh ca 4; ở đó nên kiểm luôn × và Ctrl+W của mọi tab không phải Chương (tôi mới thử Hành trình viết).
- **Phiếu đã dựng** P-F25, P-E99, P-B72.

### HD-537 · 🟠 · Một ghi chú đọc lỗi làm mất cả danh sách phiên đang xem

- **Thiết kế** HTML A26 dòng 671: khối «Chưa đọc được dữ liệu» thay danh sách khi **chưa đọc được** danh sách. Không có hình nào bỏ danh sách đã đọc xong.
- **App** 40 phiên, phiên thứ 31 có ghi chú. Cuộn xuống tới đó mà lệnh đọc ghi chú lỗi `db.busy`: cả danh sách biến mất, còn «Không đọc được nhật ký viết.» và «Thử lại». Cột mốc, Sản lượng cũng bị thay bằng đúng câu đó, nút «Mục tiêu viết…» mờ. Bấm «Thử lại» thì danh sách về từ đầu, mất chỗ đang cuộn.
- **Vì sao** `Journal.svelte:191`: lỗi của một hàng đặt `failed` cho cả trang. P-F49 ca 13 chỉ kể lượt đọc danh sách phiên.
- **Cách thấy lại** Cho `jourNoteList` lần 1 lỗi `db.busy`, có một phiên `note_count` lớn hơn 0, mở tab.
- **Đề xuất** Hàng đó ghi «Không đọc được ghi chú» kèm «Thử lại» nhỏ, hoặc tự đọc lại khi hàng hiện lần sau; không bỏ danh sách. Thêm vào ca 13 của P-F49.
- **Phiếu đã dựng** P-B49.

### HD-538 · 🟡 · Mỗi lần mở tab, ô Kỳ nhảy ngang khi tên Truyện hiện ra

- **Thiết kế** HTML A26, hàng `.ltool`: ô Phạm vi có sẵn tên Truyện, khung đứng yên lúc tải.
- **App** Lúc tải, ô Phạm vi ghi «Truyện này» (rộng 166 px); đọc xong đổi thành tên Truyện. Ô Kỳ nhảy từ x = 370 sang 399 px với «Mùa gió chướng», sang 926 px với Truyện tên dài 100 ký tự. Gặp mỗi lần mở, vì lần đọc đầu chưa có gì để nhớ. P-F78 ca 8 chỉ đo chiều cao nên không thấy.
- **Vì sao** `labels.ts:126`, chữ tạm của P-F78.
- **Cách thấy lại** Giữ lệnh `jourSessionList` lần 1, đo `.period`, thả lệnh, đo lại.
- **Đề xuất** Dùng tên Truyện mà Soạn thảo đã biết (chú giải của tab đã có tên này khi mở hai Truyện). Không lấy được thì cho ô Phạm vi một bề rộng cố định, làm cùng ca 17 của P-F49.
- **Phiếu đã dựng** P-F78.

## Đã khớp

- **Đang tải (P-F78):** nút, hàng mục, ô lọc đứng sẵn và mờ, vùng chờ có `aria-busy`; cao không đổi. Trang riêng có đủ tiêu đề và nút về.
- **Đọc lỗi (P-F78):** hàng mục, ô lọc còn nguyên; đổi mục, đổi kỳ trong lúc lỗi được. Lỗi lần hai thì focus về «Thử lại», đọc được thì về mục đang chọn; đổi kỳ bằng mũi tên mà lỗi thì focus ở lại ô Kỳ.
- **Hộp «Rời màn khi chưa lưu?» (P-F25):** nằm gọn trên hộp Mục tiêu viết ở 1.100 px Tối; focus ở «Ở lại», bấm thì về đúng ô số với chữ còn nguyên.
- **Chỉ đọc (P-F79):** trong tab còn một dải, trang riêng còn một dải.
- **Cột mốc:** tạo xong focus về «Tạo cột mốc…», Esc ở hộp Đổi tên về đúng ⋯ của hàng.
- **Nợ hình đã xem:** P-F78 phần Hành trình viết lúc tải và lúc lỗi, 1.100 và 1.440 px, Sáng, Tối, Tương phản cao (chỉ lúc lỗi): khớp, trừ HD-538. P-F25: hộp trên hộp ở 1.100 px Tối, và trên ô nhập ở 1.440 px Sáng: khớp.

## Đã có phiếu, không ghi

- Lỗi tạo cột mốc: ô đóng, chữ mất, câu lỗi dán sát mép trái tab, phía trên nút Mục tiêu (P-F95 ca 1, P-F49 ca 14).
- Hai lần Lùi liền sau khi chọn «Ở lại» (P-F95 ca 3). Tương phản cao gạch chân mọi mục (P-F42 hàng 2f). Tiêu đề cửa sổ của trang riêng chỉ là «Lilikan» (P-F33 hàng 11).

## Mục cũ của màn này

- **Đã sửa, đã xem lại:** HD-232 (P-F78), HD-422 (P-F79).
- **Đã sửa một phần:** HD-226: hàng mục, bộ lọc, tiêu đề nay còn (P-F78); Cột mốc, Sản lượng vẫn không dùng được khi phiên đọc lỗi, chờ P-F49 ca 13. HD-231: đổi kỳ lỗi nay giữ focus; lưu cột mốc lỗi vẫn về `body`. HD-230 như lượt trước: hộp Đổi tên chưa bôi sẵn.
- **Còn, đã mở lại xem, chưa phiếu nào nhận:**
  - HD-417: gõ 1000 vẫn thành 8001000. P-F95 đang sửa đúng hộp này, có thể làm cùng.
  - HD-418: ⋯ của Chương nay có thêm Tập trung nhưng chưa có «Mục tiêu viết…»; Bảng lệnh vẫn không ra gì với «muc tieu», «cot moc», «san luong».
  - HD-419: sang Cột mốc thì câu lỗi mất, nút vẫn mờ, không chú giải; kho chỉ đọc cũng vậy.
  - HD-421: hàng mục vẫn ở y = 148 px, nút riêng một hàng ở 104 px.
  - HD-423: tên phiên, cột mốc vẫn 16 px; câu lỗi của P-F78 cũng 16 px. Lúc tắt, nút hết ở 290 px, ô Phạm vi bắt đầu ở 291 px.
- **Còn, chờ P-F49, đã mở lại xem:** HD-227, HD-233, HD-416 (danh sách vẫn có dòng trống), HD-420 («30/12/2026 · 19:10–19:40» vẫn cao 36 px; nút Kỳ «27/12/2026–02/01»).
- **Còn, không mở lại vì mã không đổi:** HD-225, HD-228. HD-229 chờ P-T25.
- **Sổ:** TL đã ghi HD-529, HD-531 vào P-F91; HD-530, HD-532 đến HD-535 vào P-C50; HD-465 vào P-F88 (đã xong, chờ lượt của màn Soạn thảo xem lại).
