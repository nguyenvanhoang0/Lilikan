# Đối chiếu mục đích · Mở lại đúng chỗ, viết liền mạch, nhiều tab và khung · 2027-01-01 22:16

- **Tạo lúc** 2027-01-01 22:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [31/12 20:16](../2026-12-31/2016-viet-hang-ngay.md).
- **Main** 921d3f59dd40b56c218fc347525b814ac2971efd · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: khung mở bên cạnh không đi theo bản thảo như đã chốt (A1.2 #64). Mở Chương của Truyện khác thì Chương của Truyện cũ vẫn nằm bên; đóng khung bên ở một Chương thì Chương kia cũng mất khung. 0 🔴, 1 🟠, 0 🟡, không có câu hỏi cho chủ dự án.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900 và 1100x900, bộ lệnh mẫu, một Truyện 8 Chương mỗi Chương 40 đoạn, ba hồ sơ nhân vật. Mở lại app là xin đóng cửa sổ, rời trang rồi nạp lại từ địa chỉ trống. Chạy sáu tệp thử của giao diện cho Tập trung, nhớ bố cục, nơi đang viết, hồ sơ ở khung bên, cài đặt vùng viết và mở lại app: đạt cả 155 ca; không ca nào thử việc ở MD-384.

**Chưa kiểm:** app đóng gói trên Windows, Telex và VNI thật (kể cả F11, Esc khi đang ghép chữ trên WebView2), tốc độ gõ trên kho lớn. Các PR đang mở không chạy. Lần này chưa thử nghỉ viết nhiều ngày rồi quay lại.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, không lập dàn ý (Hồ sơ `:90`, `:97`), và người vừa viết vừa sửa với tài liệu bên cạnh (Hồ sơ `:98`). Người dựng thế giới trước (Hồ sơ `:94`) chỉ xem việc đọc hồ sơ cạnh bản văn.

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Mở lại app → gõ tiếp | 0 | Không; đúng Chương 8, đúng cuối câu |
| F11 → viết → Ctrl+Shift+I ghi ý → Ctrl+Enter → viết tiếp | 3 tổ hợp phím | Không; vẫn ở Tập trung, con trỏ ở nguyên chỗ |
| F11 → Mở nhanh Chương 3 → Esc | Ctrl+P, «3», Enter, Esc | Không; sang Chương 3 vẫn Tập trung |
| Chương 2 ở khung bên, đọc đoạn 13 → Thư viện → về; đóng app → mở lại | 1 lần bấm; 0 lần bấm | Không; cả hai lần khung bên về đúng đoạn 13 |
| Chương 8 cùng hồ sơ Hạnh, Ông Sáu → sang Chương 2, đóng hai khung → về Chương 8 | Ba thao tác cho mỗi hồ sơ để mở lại | Có: Chương 8 chỉ còn một mình (MD-384) |
| Chương 8 cùng Chương 7 → «+ Tạo Truyện» → «Chương mới» | 1 lần bấm để dọn khung cũ | Có: Chương 7 của Truyện cũ vẫn nằm bên (MD-384) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «09», «10», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần vào đúng Chương, đúng con trỏ để gõ ngay | 16 `:53`, `:88`; LD `06:9` | **Đạt một phần** | Đóng app lúc đang ở bài đang viết: đạt. Đóng lúc đang xem bài khác: MD-381 |
| 2 | Tác giả truyện dài, giữa lúc viết, cần tra một chi tiết cũ rồi về đúng nơi đang viết để không mất mạch | LD `06:9`, `06:11`; 16 `:91` | **Đạt một phần** | Qua Tìm kiếm: đạt. Qua Mở nhanh: MD-295, chờ P-F39 |
| 3 | Tác giả dùng khung bên cần khung đó giữ chỗ đang đọc và có lối quay lại riêng | 09 `:370`; 16 `:92` | **Đạt** phần chỗ đọc của Chương; quay lại trong khung **chưa tới** | P-E68 đã gộp; P-E49. Hồ sơ mở lại app thì về đầu trang: TL đã chốt giữ như vậy ở P-E68 |
| 4 | Tác giả mở lại một bản thảo cần có lại đúng các khung phụ và bố cục đã đi cùng bản thảo đó | 09 `:294`; 16 `:94`; 10 `:106`; Tổng hợp quyết định `:278` (#64) | **Thiếu** | Mở lại app: đạt (P-E68). Đổi bản thảo: MD-384 |
| 5 | Tác giả viết theo mạch cần chế độ tập trung; vào ra giữ con trỏ, vùng cuộn, vẫn thấy trạng thái lưu và lối thoát | 03 `:31`; Hồ sơ `:97` | **Đạt** | P-E87 đã gộp |
| 6 | Tác giả viết liền nhiều Chương cần sang Chương kế và đi giữa các cảnh ngay trong Soạn thảo | 03 `:31`; 09 `:350` | **Chưa tới** | P-E85, cả hai Phần |
| 7 | Tác giả viết lâu cần chỉnh phông, cỡ chữ, giãn dòng, bề rộng mà bản văn giữ nguyên | 03 `:31`; 09 `:350` | **Đạt một phần** | Phông, cỡ chữ: có. Giãn dòng, bề rộng: Kế hoạch đợt 6 (MD-141) |

## Phát hiện

### MD-384 · 🟠 · Khung bên không đi theo bản thảo: sang bài khác thì khung cũ ở lại, về bài cũ thì khung đã đóng không có lại

- **Tài liệu muốn:**
  - «Khi có nhiều khung, mở lại bản thảo khôi phục bố cục và các khung phụ hợp lệ đi cùng Doc đó trên máy» (Tổng hợp quyết định `:278`, A1.2 #64, chốt 24/11). 09 `:294`, 16 `:94` và 10 `:106` viết cùng ý.
  - Bảng A0 đã làm sẵn cách này, kèm câu «Mở lại cùng 2 khung phụ đã mở với bản thảo này lần trước» (`A0-Trang-tong.dc.html:2836-2841`).
- **Hiện đang:** mở bài khác thì app chỉ thay bài ở khung Chính, mọi khung bên giữ nguyên (`app/src/lib/features/studio-tabs/tabs.ts:505`, `placeDoc`). Bố cục lưu một bản cho cả kho, không theo bài (`saved-layout.ts`).
  - Thử 1: Chương 8 cùng hồ sơ Hạnh và Ông Sáu → Mở nhanh Chương 2 → đóng hai khung → Mở nhanh Chương 8. Chương 8 chỉ còn một mình.
  - Thử 2: Chương 8 cùng Chương 7 ở khung bên → Thư viện → «+ Tạo Truyện» → «Chương mới». Chương 1 của Truyện mới nằm cạnh Chương 7 của Truyện cũ. Đầu khung chỉ ghi «Chương 7 · Chương thử 7»; tên Truyện nằm ở đầu trang giấy, cuộn xuống là khuất.
- **Tác giả gặp gì:** đang viết Chương 80 với hồ sơ Hạnh và Ông Sáu bên cạnh, tác giả sang sửa một lỗi ở Chương 12 và đóng hai khung cho rộng. Về Chương 80 thì phải gọi lại từng hồ sơ. Người viết hai Truyện song song thì gặp chiều ngược lại: mở Truyện B, tài liệu của Truyện A vẫn chiếm một phần ba màn.
- **Vì sao chưa có phiếu nhận:** P-E68 dẫn đúng câu 09 `:294` ở đầu phiếu nhưng chỉ làm phần mở lại app, và để «bố cục theo từng Truyện» ngoài miền (`:81`). Hai báo cáo trước của việc này (29/12, 31/12) ghi «Chưa tới: P-E68», nên nay phiếu đó đóng thì phần này không còn ai giữ. P-E49, P-F39 cũng không nhận.
- **Đề xuất nhỏ nhất:** làm như A0.
  - Rời một bài ở khung Chính thì nhớ các khung bên và bố cục của bài đó; mở lại bài thì mở lại đúng chúng, kèm một câu báo.
  - Bài chưa từng mở, **cùng Truyện**: giữ khung đang có, để người viết sang Chương mới không mất hồ sơ đang đọc. Khác Truyện: mở một khung.
  - Khung đang giữ quyền sửa hay còn chữ chưa lưu thì không bị thay trước khi lưu xong.
- **Tài liệu trái nhau cần TL chọn:** với bài chưa có gì để nhớ, tài liệu hợp nhất 30/11 (`:38`) bảo mở một khung, còn A0 giữ khung đang có. Đề xuất trên theo A0 trong cùng Truyện.
- **Phiếu hoặc bảng phải đổi:** một phiếu mới, làm sau P-F39 vì cùng sửa `studio-tabs/` và `App.svelte`. Tệp bố cục của P-E68 cần thêm một phần «theo bài». Có thể để sau bản beta.
- **Ai quyết:** TL. Chủ dự án đã chốt #64, chỉ thiếu phiếu.

## Câu hỏi cho chủ dự án

Không có câu mới. Câu 60 (mở lại app vào Chương 80 hay Chương 12) vẫn chờ; lượt này gặp thêm một dạng của nó: viết Chương 8 ở tab 1, sang tab 2 đọc Chương 7 rồi đóng app, thì mở lại vào tab 2. Khung đó chỉ đọc nên gõ không ra chữ, cũng không vào nhầm Chương.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-08 | **Đã sửa** (P-E87, #1435). Một mức Tập trung, đúng chốt 29/12 |
| MD-09 | Còn. Chương trước, Chương sau, «Chương mới» ở cuối bài: P-E85, chưa có người nhận |
| MD-187 | Còn. P-F72 đã gộp vào P-E85 Phần 2 |
| MD-188 | **Đã sửa** (P-E68, #1587): khung bên về đúng đoạn 13, cả khi qua Thư viện và khi mở lại app |
| MD-189 | Còn trên `main`: Ctrl+T rồi Mở nhanh Chương 2 thì Chương 8 bị thay, tab mới vẫn trống. P-F39 ca 11 |
| MD-295 | Còn trên `main`, thử lại ra đúng như lượt trước. P-F39 ca 11b |
| MD-296 | Còn trên `main`. Nay ở P-E85 Phần 2, ca 8b |
| MD-297 | Còn trên `main`: thay khung bằng chuột rồi gõ «QQ3» thì chữ mất. P-F88 hàng 23 (#1706) |
| MD-381 | TL đã nhận: P-F39 ca 11d, và câu 60 chờ chủ dự án |
| Câu hỏi 31/12 | Đã trả lời 31/12 22:03: P-F39 ca 11c, chưa có người nhận |

Cập nhật khác ở sổ, theo phiếu và bình luận của TL: MD-365 (#1834), MD-380 (#1714), MD-382 (P-F94 hàng 34), MD-383 (P-G77 ca 9d).
