# Đối chiếu mục đích · Tự hiểu app: màn trống, trợ giúp, tên gọi, chỗ tìm chức năng · 2026-12-31 17:11

- **Tạo lúc** 2026-12-31 17:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 16:10](../2026-12-30/1610-hoc-cach-dung.md).
- **Main** b6b044612d9dcb398339df8b83a66ba2401ddb02 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: trang «Thư viện chức năng» của PR #1588 nói có «mọi chức năng», nhưng gõ «tìm và thay» hay «nền tối» thì đáp «Không có chức năng nào khớp», dù app có cả hai. 0 🔴, 3 🟠, 2 🟡, không có câu hỏi mới. **Ba mục 🟠 đều nằm ở PR #1588 (P-F70), đang được duyệt; sửa trước khi gộp là rẻ nhất.**

**Cách kiểm.** Chạy hai bản cạnh nhau, Chromium 1440x900, bộ lệnh mẫu: `main` ở trên, và nhánh của PR #1588 ở `5496e79de` (chưa gộp, chưa lấy `main` mới nhất). Xem cả PR vì sáu trong bảy mục của lượt trước được sửa ở đó. Gõ 37 từ mà tác giả hay dùng vào «Thư viện chức năng» và vào Bảng lệnh.

**Chưa kiểm:** app trên Windows; người mới thật có hiểu các tên hay không; Trợ giúp lúc kho bị khóa ở PR #1588 (PR có ca thử, lượt này không chạy lại). Ảnh chụp không cho thấy chú giải của trình duyệt.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước, đi tìm công cụ trước khi có Chương.

| Đường đi | Bản | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|---|
| Kho rỗng → viết câu đầu | `main` | 1 lần bấm «Tạo nháp» | Không |
| Kho rỗng → Bộ công cụ, tìm thứ để ghi «ai biết bí mật gì» | `main` | 10 dòng, không dòng nào nói tới việc này | Có (MD-287) |
| Bảng lệnh → «sao lưu», «cài đặt», «trợ giúp», «lưu trữ» | #1588 | Ra đúng lệnh | Không |
| Trợ giúp → Thư viện chức năng → «tìm và thay» | #1588 | «Không có chức năng nào khớp.» | Có (MD-284) |
| Thư viện chức năng → Phiên bản → «Mở» | #1588 | Về Chương đang viết, cột Phiên bản vẫn đóng | Có (MD-285) |
| Máy mới, viết thử một nháp → làm theo «Đổi sang máy khác» | #1588 | Nút mà hướng dẫn bảo bấm không còn | Có (MD-286) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «04», «13», «15», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới, kho còn rỗng, cần bắt đầu ngay bằng nháp, ý hay hồ sơ thế giới để không phải học trước | Hồ sơ `:9`, `:209`; LD `06:45` | **Đạt** | «Tạo nháp» là nút chính; Wiki, Ý tưởng, Timeline ở ngay dưới. Lối «Nhập»: **Chưa tới**, P-F66 |
| 2 | Tác giả biết việc cần làm mà không biết tên cần tra ra chức năng để khỏi mò từng menu | 16 `:192`; LD `06:56` (chi phí học Scrivener) | **Đạt một phần** | `main`: chưa có. #1588: MD-284, MD-285 |
| 3 | Tác giả gặp trục trặc hay đổi máy cần hướng dẫn làm theo được, đọc ngoại tuyến | 13 `:224`; 16 `:191` | **Đạt một phần** | `main`: vẫn bốn câu. #1588: đủ sáu mục, một mục dẫn sai (MD-286) |
| 4 | Tác giả đọc tên công cụ cần biết nó trả lời câu hỏi nào của mình | 04 `:91`; LD `01:128` | **Đạt một phần** | MD-287 |
| 5 | Tác giả gặp nút chỉ có hình cần thấy tên khi rê chuột hoặc khi tới bằng bàn phím | 15 `:171` | **Đạt một phần** | Rê chuột: có. Bàn phím: MD-288 |
| 6 | Tác giả tắt bớt công cụ cần biết dữ liệu còn đó và chỗ bật lại | Hồ sơ `:186`, `:318` | **Chưa tới** | P-F62 hàng 7, 12; Trợ giúp ở #1588 đã có câu «Tắt một công cụ không xóa dữ liệu đã ghi» |

## Phát hiện

### MD-284 · 🟠 · «Thư viện chức năng» nói có mọi chức năng nhưng bỏ sót, và trả lời như thể app không làm được (PR #1588)

- **Tài liệu muốn:** trang này có «mọi chức năng» (16 `:192`). P-F70 ca 11: «danh mục mọi chức năng đang có».
- **Hiện đang:** đầu trang ghi «Mọi chức năng đang có», danh sách có 19 dòng (`feature-library.ts:30`–`:120` trên nhánh PR).
  - Gõ «tìm và thay», «thay», «nền tối», «tối»: «Không có chức năng nào khớp.» App có cả hai: Ctrl+H, và Cài đặt › Giao diện › Chủ đề «Tối». Bảng lệnh của chính PR này thì tìm ra «Tìm và thay». «Hai khung», «chia đôi» cũng không ra, dù dòng Soạn thảo có nói tới việc xem nhiều bài cạnh nhau.
  - Bộ thử chỉ đòi mỗi **màn đã đăng ký** có mặt (`feature-library.test.js:53`). Chức năng không phải là màn thì không ai nhắc. Chế độ Tập trung (P-E87, #1435) gộp vào là lại sót tiếp.
- **Tác giả gặp gì:** đổi tên nhân vật ở Chương 30, vào đúng trang được giới thiệu là đủ mọi chức năng, gõ «tìm và thay». App đáp là không có. Tác giả sửa tay từng chỗ, hoặc chép sang Word để thay.
- **Đề xuất nhỏ nhất:**
  1. Thêm các dòng còn thiếu, ít nhất: Tìm và thay, Mở nhanh, Hai khung, Giao diện (chủ đề). Mỗi dòng có thêm vài từ tác giả hay gõ, chỉ dùng để tìm.
  2. Không khớp thì ghi «Không thấy trong danh mục. Thử từ khác, hoặc tìm trong Bảng lệnh.»
  3. P-E87 và các phiếu thêm chức năng không có màn riêng thì thêm một dòng vào danh mục.
- **Phiếu hoặc bảng phải đổi:** P-F70 ca 11, sửa ngay ở #1588; P-E87 nếu gộp sau.
- **Ai quyết:** TL.

### MD-285 · 🟠 · Nút «Mở» của Phiên bản, Kiểm tra, Bảng lệnh không mở thứ đó (PR #1588)

- **Tài liệu muốn:** nơi mở «bấm được» (P-F70 ca 11); trang cho biết lối mở của từng chức năng (16 `:192`, chốt 30/12 21:05).
- **Hiện đang:** ba dòng này chỉ đưa về nơi đang viết (`FeatureLibraryView.svelte:85`, `:104`). Đã thử:
  - vừa viết ở «Cầu Bến Gió», bấm «Mở» ở Phiên bản: ra Chương đó, cột bên vẫn đóng. Kiểm tra và Bảng lệnh cũng vậy;
  - chưa viết gì trong phiên: bấm «Mở» thì ra Thư viện, không có câu nào giải thích.
- **Tác giả gặp gì:** muốn lấy lại đoạn cũ, bấm «Mở Phiên bản», thấy lại đúng trang đang viết và không có gì khác. Tác giả tưởng nút hỏng, hoặc tưởng Chương này chưa có phiên bản nào.
- **Đề xuất nhỏ nhất:** mở nơi đang viết **kèm** cột Phiên bản, cột Kiểm tra hoặc Bảng lệnh; P-F70 ca 1c đã có lệnh mở cột từ Bảng lệnh để dùng lại. Chưa có bài nào đang viết thì nút mờ, kèm «Mở một Chương trước».
- **Phiếu hoặc bảng phải đổi:** P-F70 ca 11, ở #1588.
- **Ai quyết:** TL.

### MD-286 · 🟠 · Hướng dẫn «Đổi sang máy khác» chỉ tới một nút chỉ có khi Thư viện còn trống (PR #1588)

- **Tài liệu muốn:** «Duy trì hướng dẫn cài, chuyển dữ liệu, sao lưu, khôi phục» (13 `:224`). P-G43 `:81` ghi lối «Đổi sang máy khác» ở Trợ giúp dẫn về mục Kho ở Cài đặt.
- **Hiện đang:** câu hướng dẫn bảo ở máy mới bấm «Đã có truyện ở máy khác?» ở Thư viện (`settings-general/vi.json:130` trên nhánh PR). Nút đó chỉ hiện khi chưa có Truyện và bản thảo nào (`LibraryPage.svelte:357`–`:365`); P-E78 `:70` sẽ siết thêm: có một hồ sơ hay một ý là mất. Đã thử: kho rỗng, bấm «Tạo nháp», về Thư viện thì nút không còn. `main` đã có «Mở kho khác…» và «Phục hồi toàn Thư viện…» ở Cài đặt › Dữ liệu, dùng được mọi lúc, nhưng câu này không nhắc.
- **Tác giả gặp gì:** cài Lilikan ở máy mới, gõ thử vài câu cho quen, rồi mới chép truyện từ máy cũ sang. Mở Trợ giúp làm theo thì không thấy nút. Đang lo cho bộ truyện 60 Chương mà hướng dẫn lại không khớp với màn.
- **Đề xuất nhỏ nhất:** đổi nửa sau thành: «Ở máy mới, cài Lilikan, mở Cài đặt › Dữ liệu › Kho và sao lưu, bấm Phục hồi toàn Thư viện… rồi chọn thư mục vừa chép.» Nút «Mở Kho và sao lưu» ngay dưới đã dẫn đúng tới đó. Khi sửa cần chạy lại từng bước, gồm cả câu báo sau khi phục hồi xong.
- **Phiếu hoặc bảng phải đổi:** P-F70 ca 6, ở #1588.
- **Ai quyết:** TL.

### MD-287 · 🟡 · Bộ công cụ giải thích «Mệnh đề» bằng «mệnh đề», «Dữ kiện theo mốc» bằng «mốc kể»

- **Tài liệu muốn:** nghiên cứu ghi câu hỏi thật của tác giả là «Ai biết bí mật ở chương 35?», «Vật phẩm đã đổi người giữ từ lúc nào?» (LD `01:128`). Tên nút cần thử với người dùng vì chữ lạ làm họ chậm lại (04 `:91`).
- **Hiện đang:** «Mệnh đề · Theo dõi mệnh đề và lượt xuất hiện.» và «Dữ kiện theo mốc · Xem trạng thái tại một mốc kể.» (`toolset/vi.json:11`, `:12`). Hai công cụ này đang tắt sẵn, nên dòng mô tả là chỗ duy nhất để quyết có bật không. P-F62 thêm phần «gồm những gì», nhưng tên các phần vẫn là «Mệnh đề, lượt, đáp án» (`toolset/vi.json:47`).
- **Tác giả gặp gì:** viết trinh thám, cần theo dõi ai đã biết hung thủ. Đọc hết mười dòng không thấy việc của mình nên không bật, rồi tự ghi ra bảng tính.
- **Đề xuất nhỏ nhất:** giữ tên, chỉ đổi hai câu: «Ai biết, ai tin sai, ai nói dối về một điều, và độc giả biết từ Chương nào.»; «Nhân vật ở đâu, bị thương gì, đang giữ món gì ở từng Chương.»
- **Phiếu hoặc bảng phải đổi:** P-F62, hai chuỗi.
- **Ai quyết:** TL.

### MD-288 · 🟡 · Trong Soạn thảo, tới nút chỉ có hình bằng bàn phím thì không thấy tên

- **Tài liệu muốn:** nút biểu tượng «có tên truy cập và chú giải khi rê chuột hoặc nhận focus» (15 `:171`).
- **Hiện đang:** các nút không chữ của Soạn thảo (quay lại, Tab mới, Bố cục, ⋯, Hoàn tác, Làm lại, Đậm, Nghiêng, hai nút cuối thanh trạng thái) chỉ dùng `title` (`FormatBar.svelte:237`, `StudioPage.svelte:2117`). HD-83 đã ghi `title` không hiện khi đi bằng Tab. P-F22 sửa riêng thanh điều hướng bằng nhãn nổi. P-B06 `:89` hẹn chuyển phần còn lại cho một phiếu dọn dẹp, tới nay chưa phiếu nào nhận.
- **Tác giả gặp gì:** người dùng bàn phím để đỡ đau cổ tay bấm Tab qua hàng nút, chỉ thấy viền sáng quanh một hình, phải bấm thử mới biết nút làm gì.
- **Đề xuất nhỏ nhất:** dùng lại nhãn nổi của P-F22 cho thanh định dạng và hàng tab.
- **Phiếu hoặc bảng phải đổi:** thêm một hàng vào P-F88 (dọn sau các đợt 31/12).
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay | Ghi chú |
|---|---|---|
| MD-172 | còn trên `main` | #1588 cho mở Trợ giúp khi chưa có kho; chưa chạy lại ở lượt này |
| MD-173 | còn | P-F05 ca 7b, phiếu đang chờ |
| MD-174 | còn trên `main` | #1588: tám từ đã gõ đều ra đúng lệnh |
| MD-175 | còn trên `main` | #1588 có trang; xem MD-284, MD-285 |
| MD-176 | còn trên `main` | #1588 có sáu mục; xem MD-286 |
| MD-177 | còn trên `main` | #1588 đã đổi các câu |
| MD-178 | còn trên `main` | #1588 đã thêm câu |

**Đã xem mà không ghi:** «lịch» ở Thư viện chức năng ra «Phiên bản» vì khớp chữ «lịch sử»; bộ thử của PR cố ý giữ vậy, và màn Lịch chưa có. Trang Truyện chưa có lối tới Wiki, Ý tưởng: P-F41. Công cụ đang tắt chỉ báo «Tính năng này đang tắt ở đây»: P-F62 hàng 12.

Cập nhật ở sổ: MD-279, 280, 282, 283 ghi `TL nhận: P-F79`, MD-281 ghi `TL nhận: Kế hoạch đợt 6`, theo phiếu và kế hoạch đã gộp. MD-265, MD-270 thêm P-G69. Câu hỏi 31/12 1116, 1210, 1318 và câu Duyệt thuật ngữ 30/12 0914 ghi theo chốt 31/12 16:06.
