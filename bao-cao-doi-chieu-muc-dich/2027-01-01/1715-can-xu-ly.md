# Đối chiếu mục đích · Cần xử lý: nhắc đúng việc, không thành danh sách nợ · 2027-01-01 17:15

- **Tạo lúc** 2027-01-01 17:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; hai lượt trước là [30/12 14:16](../2026-12-30/1416-can-xu-ly.md) và [31/12 15:18](../2026-12-31/1518-can-xu-ly.md).
- **Main** 514df1d85acb80610dff74a8335552f5cb17af71 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: «Để sau» ba hồ sơ khi duyệt Wiki một Chương thì Cần xử lý có ba hàng giống hệt nhau, không tên hồ sơ, không số Chương, lọc theo Quyển thì không thấy. 0 🔴, 1 🟠, 2 🟡, không có câu hỏi mới. Mọi mục cũ còn lại đều có phiếu nhận.

**Cách kiểm.** Lõi thật trên Linux: bốn ca thử tạm ở bản sao ngoài repo, gọi đúng lệnh của app, không đưa lên; chạy lại chín ca sẵn có về việc đã đóng, đều đạt. Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu, sáu việc đặt sẵn theo đúng dạng lõi trả ra.

**Chưa kiểm:** cửa sổ Tauri; Windows; 1100x900 và chủ đề khác (việc của prompt A). Nút «Để sau» của Duyệt Wiki chưa có trên màn (P-E48 chưa làm), nên hôm nay chưa tác giả nào gặp MD-368, MD-369; hai mục đó thử qua lệnh của lõi. Từ lượt trước, màn Cần xử lý chỉ đổi cách báo khi đang tải và đọc lỗi (P-F78), nên không đi lại các đường đã thử 31/12. P-F67, P-F90, P-G13, P-G39, P-G55, P-E51, P-K25 chưa vào `main`, chỉ đọc phiếu.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không chia cảnh, duyệt Wiki sau mỗi Chương; người dựng thế giới trước, có dữ kiện theo Chương và đang đổi cấu trúc.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Để sau Ông Sáu, Hạnh, Bà Năm ở một Chương thuộc Quyển (lõi, rồi xem trên màn) | Ba hàng giống hệt nhau; lọc đúng Quyển đó được 0 việc, lọc «ngoài Quyển» được cả ba | Có (MD-368) |
| Viết lại Chương, không còn tên nào trong ba tên, lưu (lõi) | Ba việc vẫn mở, mở ra thì mỗi hồ sơ có 0 chỗ | Có (MD-369) |
| Cất Chương đó vào Lưu trữ (lõi) | Việc vẫn mở | Có (MD-369) |
| Bỏ qua việc của một dữ kiện, rồi cất Chương làm lý do đổi (lõi) | Việc mở lại đúng luật; lọc «Nguồn đã đổi» được 0 việc | Có (MD-370) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09», «16», «17» là tệp cùng số ở `docs/hien-hanh/` (17 là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu); «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Hướng xử lý», «Tổng hợp» là hai tệp cùng tên đề ngày 20/11.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang biên tập cấu trúc cần thấy một lượt dời ảnh hưởng tới đâu, để giữ hay hoàn tác | Hồ sơ `:121`; 09 `:890`; LD `06:46` | **Chưa tới** | P-F90 (thông báo), P-E82 (số ở tab) |
| 2 | Tác giả chỉ sửa câu chữ cần app giữ yên các chỗ gắn, để không bị báo hàng loạt | Tổng hợp `:52`–`:59`; LD `01:160` | **Đạt** | P-G36 đã gộp; bốn ca hiếm ở P-G63 |
| 3 | Tác giả đang viết cần app ghi việc vào một chỗ và để viết tiếp, để không đứt mạch | Hồ sơ `:193`; 09 `:886` | **Đạt** | Không hộp nào chặn; mục ở thanh trạng thái tắt được |
| 4 | Tác giả lúc rà cần mở từ một việc tới đúng căn cứ và đúng lệnh, rồi quay lại chỗ cũ | 16 `:125`; Hướng xử lý `:126`; 09 `:407` | **Chưa tới** | P-F67 nhận, trừ việc «Để sau» của Wiki: MD-368 |
| 5 | Tác giả cố ý làm khác cần bỏ qua một lần, và chỉ bị nhắc lại khi nguồn thật sự đổi | Hồ sơ `:256`; Hướng xử lý `:118` | **Đạt** về luật, **một phần** về cách nói | Luật: P-G37, đã thử lại. Bộ lọc nói sai: MD-370 |
| 6 | Tác giả truyện dài cần xem việc theo Quyển, và gom lại để dọn | 16 `:73`, `:125`; 17 `:477`; Hướng xử lý `:108` | **Chưa tới** | P-F67 (theo Quyển), P-F90 (nhiều việc một lượt); việc «Để sau» rơi ra ngoài: MD-368 |
| 7 | Tác giả đổi bài hay cất một mục thì việc của nó tự cập nhật theo, để khỏi phải dọn tay | 09 `:54` | **Đạt một phần** | Giờ, dữ kiện, mệnh đề: đạt. Cảnh: P-F67 ca 7c. «Để sau» của Wiki: MD-369 |

## Phát hiện

### MD-368 · 🟠 · Việc «Để sau» của Duyệt Wiki không nói hồ sơ nào, Chương nào, và không lọc ra được theo Quyển

- **Tài liệu muốn:** Cần xử lý «mở các việc theo Truyện/Quyển… mở đúng căn cứ và lệnh của mô-đun sở hữu» (16 `:125`); liên kết «đi thẳng tới vấn đề và căn cứ» (Hướng xử lý `:126`).
- **Hiện đang:** P-K05 tạo một việc cho mỗi hồ sơ để sau. Đích là Chương, còn hồ sơ nằm trong phần kèm (`n2_library/review.rs:633`). P-G37 làm phần «Chương nào, Quyển nào, bản ghi nào» trước khi P-K05 gộp, nên danh sách loại việc mà Wiki trả lời thiếu loại này (`m02_wiki/mod.rs:168`). Để sau ba hồ sơ:

  | Chỗ xem | Thấy |
  |---|---|
  | Ba hàng trên màn, Chương chưa đặt tên | «Có gợi ý Wiki từ bản văn · Mùa gió chướng» cả ba: đó là tên Truyện (`live-row.ts:67`) |
  | Chương đã có tên | «Có gợi ý Wiki từ bản văn · Bến sớm», vẫn không có hồ sơ |
  | Lọc theo Quyển chứa Chương đó, ở lõi | 0 việc |
  | Lọc «ngoài Quyển», ở lõi | 3 việc |

  Các phiếu sắp làm không vá chỗ này:
  - P-F67 ca 3 để việc của Chương mở «như nay», tức là mở bài, không mở cột Duyệt Wiki.
  - P-F67 ca 6 nhóm theo Quyển, ca 16 lọc theo Chương, P-F79 ca 5 đếm «3 việc của Chương này». Nếu cả ba dùng trường Chương, Quyển mà lõi trả thì việc này nằm sai nhóm hoặc không được đếm.
  - P-E48 có nút «Để sau» nhưng không nhắc tới Cần xử lý ở phần này.
- **Tác giả gặp gì:** duyệt Wiki mười Chương của Quyển 2, mỗi Chương để sau một hai tên chưa chắc. Cuối tuần mở Cần xử lý, nhóm theo Quyển 2 thì không có gì; các việc đó nằm ở «Ngoài Quyển», trông như nhau. Bấm vào thì tới đầu bài 5.000 tiếng, không biết mình định xem lại ai. Phải tự mở cột Duyệt Wiki, tìm phần để sau.
- **Đề xuất nhỏ nhất:** Wiki trả thêm Chương và tên hồ sơ hiện hành cho loại việc này, như các loại khác đã có. Hàng ghi «Ông Sáu · Chương 12 · để lại lúc duyệt Wiki». Nút chính mở Chương kèm cột Duyệt Wiki, tới đúng hồ sơ đó.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-E48, vì phiếu đó làm nút «Để sau» và đã được sửa `m02_wiki/`; cần thêm `features/review-queue/` vào Phạm vi sửa. Câu và lối mở dùng chung bảng nơi đến của P-F67.
- **Ai quyết:** TL.

### MD-369 · 🟡 · Cất Chương hay viết lại bài không còn tên đó, việc «Để sau» vẫn đòi xem

- **Tài liệu muốn:** khi «Doc đã lưu», «đích bị lưu trữ», «mỗi mô-đun tự cập nhật dữ liệu của mình và đưa việc không tự quyết được vào Cần xử lý» (09 `:54`).
- **Hiện đang:** việc chỉ được tính lại khi tác giả ghi một lượt duyệt, hoặc khi chính hồ sơ bị cất, gộp, xóa. Đã thử ở lõi:
  - lưu bài không còn ba tên: ba việc vẫn mở, mỗi hồ sơ còn 0 chỗ. Ghi thêm một lượt duyệt trống ở Chương đó thì cả ba mới đóng;
  - cất Chương: việc vẫn mở, đích ghi «Trong Lưu trữ». Câu đọc các dấu không xét Chương còn dùng hay không (`candidates/marks.rs:132`).
  - P-F67 Bất biến 4 và ca 7c đã nhận đúng luật này cho **cảnh**, chưa cho Wiki. P-K05 Bất biến 7 giữ dấu ở cột duyệt dù bài đã sửa; đề xuất dưới đây không đụng tới điều đó.
- **Tác giả gặp gì:** để sau «Bà Năm» ở Chương 8, rồi bỏ hẳn nhân vật đó khỏi bài, hoặc cất cả Chương. Cần xử lý vẫn báo còn việc. Mở ra không còn chỗ nào để quyết.
- **Đề xuất nhỏ nhất:** Chương vào Lưu trữ thì việc của nó tự đóng, lấy lại thì mở lại, như P-F67 ca 7c. Lưu bài mà hồ sơ không còn chỗ nào chưa quyết thì việc tự đóng, tên trở lại thì mở lại; dấu ở cột duyệt giữ nguyên. Nếu dò tên ở mỗi lượt lưu là quá nặng thì dò lúc mở Cần xử lý.
- **Phiếu hoặc bảng phải đổi:** cùng ca với MD-368 ở P-E48. Lượt cất Chương dùng điểm nối có sẵn trong `src-tauri/src/module_hooks.rs`, nơi Wiki chưa đăng ký.
- **Ai quyết:** TL.

### MD-370 · 🟡 · Lựa chọn «Nguồn đã đổi» luôn trống, kể cả khi một việc vừa mở lại vì nguồn đổi

- **Tài liệu muốn:** «Khi nguồn hoặc quy tắc thực sự đổi, đưa phần bị ảnh hưởng về Cần rà lại» (Hồ sơ `:256`).
- **Hiện đang:** ô Tình trạng có bốn lựa chọn, gồm «Nguồn đã đổi» (`queue.ts:7`). Không chỗ nào trong lõi đưa việc vào tình trạng đó; lõi chỉ cho về lại đó khi Hoàn tác (`review_commands.rs:433`). Việc có lý do mới được mở lại thẳng vào «Đang mở». Đã thử: bỏ qua việc của một dữ kiện, rồi cất Chương làm lý do đổi; việc về «Đang mở», «Nguồn đã đổi» có 0 việc, và hàng mở lại không còn dấu gì là từng được bỏ qua.
  - P-F67 ca 14 sẽ báo «Đã bỏ qua… Chỉ báo lại khi nguồn đổi», tức là dùng đúng chữ của lựa chọn đang trống.
- **Tác giả gặp gì:** đọc câu đó, tuần sau chọn «Nguồn đã đổi» để xem việc nào cần cân nhắc lại. Danh sách trống, nên tin là chưa gì đổi. Việc đã đổi thì lẫn trong «Đang mở», trông như app quên lựa chọn của mình.
- **Đề xuất nhỏ nhất:** bỏ «Nguồn đã đổi» khỏi ô Tình trạng cho tới khi có phần nào thật sự dùng. Hàng được mở lại ghi thêm «đã bỏ qua trước đây, nay lý do khác» nếu lõi giữ được dấu đó; không thì để sau.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F67 (`san_sang`, chưa ai nhận); P-F90 ca 6 bỏ vế «Nguồn đã đổi». Không đổi bảng dữ liệu.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay | Ghi chú |
|---|---|---|
| MD-157 | đã sửa | P-G36; bốn ca hiếm ở P-G63, `san_sang` |
| MD-158, MD-160 | còn, có phiếu | P-F67, `san_sang`, chưa ai nhận; màn vẫn chỉ có Bỏ qua, Đánh dấu xong |
| MD-159, MD-162 | lõi xong, màn còn | P-F67. Loại `wiki_candidate` có sau nên chưa được phủ: MD-368 |
| MD-161 | đã sửa ở lõi | Chạy lại chín ca của P-G37, đều đạt; câu giải thích ở P-F67 ca 7 |
| MD-163 | còn | Kế hoạch đợt 6, sau P-G01 và P-F67 |
| MD-164 | còn | Chữ ở P-E44, ô lý do ở Kế hoạch đợt 6 |
| MD-276 | còn, có phiếu | P-F90 (`cho`, sau P-F67 và P-E91), P-E82 ca 14b |
| MD-277 | còn, có phiếu | P-F90 |
| MD-278 | còn, có phiếu | P-F67 Phần 2 ca 7d; lượt xét lại khi bật công cụ ở `main` vẫn chưa gồm chỗ gắn của cảnh |

**Đã xem mà không ghi:**

- Nhập gói thiếu hai hồ sơ Dùng chung thì cũng ra hai hàng giống nhau, không nút nào. TL đã trả lời ở Bàn giao của P-E10 là cần thì tách phiếu lưu tên. Gói hiện nay luôn kèm mục Dùng chung (P-A37), nên chỉ gặp với gói cũ.
- P-K25 mở việc cho từng chỗ lệch sau khi gộp hồ sơ: phiếu đã có nút «Xem», Hoàn tác và luật tự đóng, đủ với mong muốn 4 và 7.
