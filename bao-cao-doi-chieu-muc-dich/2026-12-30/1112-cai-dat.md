# Đối chiếu mục đích · Cài đặt và mặc định: ít phải chỉnh, chỉnh đúng nơi · 2026-12-30 11:12

- **Tạo lúc** 2026-12-30 11:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 587d62ec40262520e22ce11d2557b983ae873bae · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: thiết lập ghi là «trên máy này» thật ra nằm trong từng kho, nên phục hồi xong là mất hết, kể cả ổ sao lưu riêng tác giả đã chọn. 0 🔴, 4 🟠, 2 🟡, 3 câu hỏi. MD-141 và MD-144 sửa được ngay trong P-E57, phiếu đó chưa ai nhận.

**Cách kiểm.** Màn chạy thật trên `main`, Chromium 1440x900, bộ lệnh mẫu. MD-139 kiểm thêm trên lõi thật (Linux): ghi ba thiết lập, sao lưu Toàn Thư viện, phục hồi, đọc lại; ca tạm nằm ngoài repo.

**Chưa kiểm:** cửa sổ Tauri; Windows, gồm gạch chân chính tả thật của WebView2 (MD-140) và phóng chữ của Windows; nhóm Soạn thảo trong app thật, vì P-E57 chưa làm (chỉ đọc phiếu và màn mẫu).

**Kiểu tác giả đã đi thử:** người viết theo mạch, đang viết đêm, muốn nền tối và chữ to hơn; người dựng thế giới trước, có nhiều Truyện, muốn Truyện sau theo cách làm quen thuộc.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Mở app lần đầu rồi viết | không phải chỉnh gì | Không |
| Đang viết → Ctrl+, → Chủ đề → Tối → «Trở lại chỗ đang viết» | 4 bước; về đúng bài, nền đổi | Không |
| Cũng người đó muốn chữ to hơn | app chưa có; theo P-E57 cũng 4 bước cho mỗi lần thử | Có (MD-141, MD-144) |
| Muốn Truyện sau theo Viết tự do: vào Cài đặt, tìm «truyện mới», «công cụ», «mặc định» | cả ba báo «Không có thiết lập khớp» | Có (MD-143) |
| Tìm phím để sang Chương kế, hoặc đổi một phím | 11 dòng, chỉ xem | Có (MD-142) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «10», «16», «17» là các tệp cùng số ở `docs/hien-hanh/` (17 là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu); «HX» là `Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md`; «HS» là `Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «P10» là `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới mở app cần viết ngay mà không phải chỉnh gì, để không bị ép quyết định khi chưa biết đủ | 03 `:11`; HS `:303`; LD `01:26` | **Đạt** | Đi thử |
| 2 | Tác giả viết lâu hoặc mắt kém cần chỉnh phông, cỡ chữ, giãn dòng, bề rộng mà bản văn giữ nguyên, để đọc và sửa đỡ mệt | 03 `:31` (ED-06, P0); LD `01:73` | **Chưa tới** phần phông, cỡ (P-E57); **Thiếu** phần còn lại | MD-141, MD-144 |
| 3 | Tác giả làm việc bằng bàn phím cần đổi được phím, và phím của bộ gõ luôn thắng, để không rời tay khỏi bài | 10 `:107`; P10 `:189`; LD `01:73` | **Thiếu** | MD-142. Danh sách phím thiếu: HD-104, P-F33 |
| 4 | Tác giả cần đặt chính tả, từ riêng, dấu câu theo tài liệu và tắt được, để app không sửa hay chê chữ mình cố ý dùng | 03 `:35` (ED-10); 10 `:107` | **Đạt một phần** | App không tự sửa chữ. Gạch chân chính tả thì không tắt được: MD-140 |
| 5 | Tác giả viết nhiều Truyện cần đặt mặc định cho Truyện mới ở Cài đặt mà Truyện đang viết không đổi | 16 `:79`, `:190`; HS `:217`; 17 `:130` | **Đạt một phần** | Đặt được, Truyện cũ giữ nguyên (P-E04). Sai chỗ: MD-143 |
| 6 | Tác giả cần biết một thiết lập đang áp cho máy, Truyện hay Quyển, để không sợ đổi nhầm | HS `:217`; 16 `:79` | **Đạt** ở Bộ công cụ, nhóm Giao diện | Có «Theo Truyện», «Khác Truyện», «kho đang mở trên máy này» |
| 7 | Tác giả cài lại hoặc phục hồi cần cấu hình của truyện đi theo gói, còn hiển thị theo máy đang dùng, để không phải chỉnh lại | HX `:77`; 17 `:29`, `:150` | **Sai** nửa sau | Cấu hình truyện đi theo gói. Thiết lập máy mất: MD-139 |

## Phát hiện

### MD-139 · 🟠 · Phục hồi xong thì mọi thiết lập trên máy mất, kể cả ổ sao lưu riêng, và app không nói

- **Tài liệu muốn:** «tùy chọn hiển thị của máy đó» được dùng khi cài lại (HX `:77`). Hiển thị và điều khiển vận hành là «Theo máy» (17 `:29`). Tác giả đã chọn nơi lưu riêng thì «giữ nguyên» (P-E75, Bất biến 2).
- **Hiện đang:** thiết lập máy nằm trong tệp dữ liệu của từng kho (`configuration/local.rs:128`). Phục hồi dựng kho mới từ gói, mà gói không có bảng này (`danh_muc_ma.toml:259` «theo máy, không vào gói»), và không bước nào chép từ kho cũ sang.
  - Ca tạm trên lõi: trước có `ui.theme = dark`, `ed.font_size = large`, `backup.destination = E:\Sao luu`; phục hồi xong còn 0 dòng.
  - P-G11 (phục hồi khi bản làm việc hỏng) kể thứ phải giữ là «mã kho, tên, thư mục kho và chỗ trong sổ» (`:30`), không có thiết lập. Hộp phục hồi cũng không nói.
  - Nay Thư viện còn nhắc «Chưa có bản sao lưu.». Sau P-E75, nơi lưu rỗng nghĩa là «theo thư mục kho» (`:48`), nên lời nhắc đó hết và chỗ mất càng khó thấy.
- **Tác giả gặp gì:** đã chọn sao lưu sang ổ E vì sợ hỏng ổ. Ổ C lỗi, phục hồi từ ổ E, viết tiếp. Sau P-E75, từ đó bản sao lưu nằm trong thư mục kho mới, ổ E không có gì thêm. Câu «cùng ổ, chưa chống được hỏng ổ» có ở Cài đặt, nhưng người này tin mình đã đặt xong từ trước nên không mở. Người mắt kém thì thấy chữ nhỏ lại đúng lúc vừa hoảng vì mất kho.
- **Đề xuất nhỏ nhất:** phục hồi trên máy đã có kho thì chép thiết lập hiển thị của kho mở gần nhất sang kho mới. Riêng nơi lưu thì hỏi một dòng ở màn «Đã phục hồi»: «Trước đây bạn sao lưu vào E:\Sao luu. Dùng tiếp / Chọn nơi khác…». Kho cũ hỏng không đọc được thì lấy từ bản chép ở vùng dữ liệu ứng dụng, như chủ đề đang làm với `localStorage`.
- **Phiếu hoặc bảng phải đổi:** P-G11 thêm một ca và một bất biến; phiếu nhỏ cho «Phục hồi toàn Thư viện…» (P-E71 đã xong phần màn).
- **Ai quyết:** TL.

### MD-140 · 🟠 · Gạch chân chính tả luôn bật: không có chỗ tắt, không thêm được tên riêng

- **Tài liệu muốn:** «Chính tả … theo từng tài liệu với danh sách từ riêng và tùy chọn tắt» (03 `:35`). P10b `:41` bỏ qua tên Wiki.
- **Hiện đang:** vùng viết đặt cứng `spellcheck: "true"` (`create-editor.ts:131`); đo ở app thật cũng là `true`. Danh mục không có khóa nào để tắt. P-B98 `:74` để chính tả ngoài miền, không phiếu nào khác nhận. P-F03 `:99` thay menu chuột phải nên không còn gợi ý chính tả, «gạch chân vẫn hiện»: chủ dự án đã đồng ý 29/12 23:05. Bỏ menu gốc cũng là bỏ lối thêm từ vào từ điển.
- **Tác giả gặp gì:** máy có từ điển của WebView2 mà thiếu tiếng Việt, hoặc truyện đầy tên tự đặt như «Kha Lăng», «Bến Gió»: trang viết có thể đầy gạch đỏ dưới chữ viết đúng. Bấm vào không có gì, vào Cài đặt tìm cũng không có. Mức gạch nhiều hay ít tùy máy, **chưa thấy trên Windows**.
- **Đề xuất nhỏ nhất:** một công tắc «Gạch chân lỗi chính tả» ở Cài đặt › Soạn thảo, đổi ngay thuộc tính của vùng viết đang mở. Danh sách từ riêng để sau. Mặc định bật hay tắt: Câu hỏi 1.
- **Phiếu hoặc bảng phải đổi:** thêm một khóa máy ở danh mục và một dòng vào P-E57, hoặc phiếu cỡ XS sau nó. P-F03 thêm việc cho Người kiểm: xem gạch chân trên Windows tiếng Việt và tiếng Anh.
- **Ai quyết:** TL; mặc định thì chủ dự án.

### MD-141 · 🟠 · Chữ lớn nhất chỉ 21 px, không chỉnh được giãn dòng, bề rộng, và không phóng to được app

- **Tài liệu muốn:** «Chỉnh phông, cỡ chữ, giãn dòng và chiều rộng vùng viết» là P0 (03 `:31`). Cỡ chữ 14–26 px (P10 `:129`). Tác giả có nhu cầu «tăng cỡ chữ» (LD `01:73`).
- **Hiện đang:** P-E57 có ba nấc 16,5, 18,5 và 21 px (`:46`, TL chọn, ghi «chủ dự án đổi được»), để giãn dòng và bề rộng ngoài miền (`:56`). Không phiếu nào khác nhận, Kế hoạch đợt 5 và 6 cũng không có. Chữ giao diện 12 đến 14 px (`tokens.css:27-31`) và không có chỗ chỉnh. `tauri.conf.json` không bật phóng to bằng phím, nên theo mặc định của Tauri thì Ctrl và + không chạy.
- **Tác giả gặp gì:** người lớn tuổi, đọc Word ở 150 %, chọn «Lớn» thì chữ to hơn nay khoảng 13 % và hết nấc. Lối còn lại là phóng to cả Windows, làm mọi chương trình khác to theo.
- **Đề xuất nhỏ nhất:** P-E57 thêm nấc «Rất lớn» 26 px, vẫn trong khoảng đã chốt; cột chữ và chiều cao dòng đã đi theo cỡ nên không thêm thiết kế. Giãn dòng (Vừa, Thoáng) và bề rộng ghi một dòng vào Kế hoạch đợt 6. Phóng to cả giao diện: TL xét bật sẵn có của WebView2.
- **Phiếu hoặc bảng phải đổi:** P-E57 và giá trị của `ed.font_size` trong danh mục; Kế hoạch đợt 5 và 6.
- **Ai quyết:** TL.

### MD-142 · 🟠 · Không đổi được phím, mà phiếu khác đã dựa vào việc tác giả tự gán

- **Tài liệu muốn:** phím tắt là thiết lập của máy (10 `:107`). Nhóm Phím tắt có «đổi phím, cảnh báo phím dễ trùng» (P10 `:189`; P10b `:44` ghi V1).
- **Hiện đang:** app thật chỉ liệt kê 11 phím, ghi «Xem phím theo lệnh». Hộp Gán phím đã dựng ở màn mẫu (P-B77), kho có bảng `local_keybindings`, nhưng không lệnh nào đọc hay ghi bảng đó. P-E03 ghi phiếu đổi phím là «dự kiến», P-F33 `:56` để ngoài miền, Kế hoạch đợt 5 và 6 không nhắc. Trong khi đó P-E85 `:45` viết: «Không gán phím mặc định mới: lệnh có ở Bảng lệnh, tác giả tự gán.»
- **Tác giả gặp gì:** (sau P-E85) đọc rà 40 Chương liền, lần nào sang Chương kế cũng phải cuộn xuống cuối bài hoặc mở Bảng lệnh rồi gõ tên lệnh. Phiếu bảo tự gán, vào Phím tắt thì không có nút nào.
- **Đề xuất nhỏ nhất:** P-E85 đặt sẵn phím cho Chương trước, Chương kế; ghi «đổi phím» vào bảng đợt 6 để không rơi mất. Câu hỏi 3.
- **Phiếu hoặc bảng phải đổi:** P-E85, danh sách phím ở P-F33, Kế hoạch đợt 5 và 6.
- **Ai quyết:** TL chọn phím; chủ dự án quyết đợt làm đổi phím.

### MD-143 · 🟡 · Mặc định cho Truyện mới không có ở Cài đặt, mà chiếm một nút lớn ở Thư viện

- **Tài liệu muốn:** Cài đặt giữ «Mặc định nghiệp vụ cho Truyện mới» (16 `:190`, `:79`; HS `:217`). Đã chốt chỗ là Cài đặt › Soạn thảo (A1.2 #88).
- **Hiện đang:** nút «Bộ công cụ cho Truyện mới» đứng cạnh «Tạo nháp», «Truyện mới» ở đầu Thư viện (`LibraryPage.svelte:394`). P-E04 `:113` ghi là đặt tạm, «chờ nhóm Soạn thảo trong Cài đặt». Nhưng P-E57, phiếu mở nhóm đó, lại để Bộ công cụ «thuộc phiếu khác» (`:50`), và P-F33 cũng không nhắc: không ai dời. Tìm «truyện mới», «công cụ», «mặc định» trong Cài đặt đều không ra. Khi P-E57 xong, cột trái còn ghi «Chữ, vai trò, mặc định Truyện mới» (`settings-general/vi.json:47`) trong khi nhóm chỉ có phông, cỡ và độ dài Chương.
- **Tác giả gặp gì:** thứ một năm chỉnh một lần nằm ngay cạnh nút bấm mỗi ngày. Người vào Cài đặt tìm theo dòng mô tả thì không thấy.
- **Đề xuất nhỏ nhất:** P-E57 thêm khối «Mặc định cho Truyện mới» với một nút «Mở danh sách công cụ…» tới `#/p/toolset?scope=new-story`, như A22 `:131`; bỏ nút ở Thư viện, hoặc đưa vào ⋯. Sửa dòng mô tả của nhóm cho đúng thứ đang có.
- **Phiếu hoặc bảng phải đổi:** P-E57.
- **Ai quyết:** TL.

### MD-144 · 🟡 · Chọn phông, cỡ chữ mà không thấy chữ mẫu

- **Tài liệu muốn:** nhóm Soạn thảo mở đầu bằng khối «Xem trước» (P10 `:188`); bảng P10 vẽ sẵn một đoạn «Cầu Bến Gió» (`docs/thiet-ke/van-ban/P10-Cai-dat.md`).
- **Hiện đang:** A22 bỏ khối này, P-E57 theo A22. Mở Cài đặt thì trang viết bị gỡ (P-E57, Nghiệm thu), nên muốn biết chữ ra sao phải quay lại bài. P-F19 đưa Cài đặt thành tab, vẫn không nhìn được hai bên cùng lúc.
- **Tác giả gặp gì:** thử ba phông, ba cỡ là chín lần đi về, mỗi lần 4 bước.
- **Đề xuất nhỏ nhất:** hai dòng chữ mẫu có dấu ngay dưới ô chọn, dùng đúng biến chữ của vùng viết mà P-E57 đang thêm.
- **Phiếu hoặc bảng phải đổi:** P-E57; ghi Chỗ lệch với A22.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Gạch chân chính tả mặc định bật hay tắt?** Nay luôn bật; ngày 29/12 bạn đồng ý mất gợi ý ở menu chuột phải. *Đề xuất:* có công tắc, mặc định tắt. Khi nào có danh sách tên riêng của truyện thì xét bật lại.
2. **«Độ dài chương dự kiến» có cho mỗi Truyện một số không?** Đã chốt một số cho cả máy (A26, P10b). Người viết cùng lúc truyện đăng kỳ 2.000 tiếng và tiểu thuyết 5.000 tiếng một Chương thì một trong hai luôn hiện sai phần trăm. Mục này cũng hiện «Độ dài 0 %» ở bản thảo rời chưa phải Chương. *Đề xuất:* giữ số của máy làm mặc định, Truyện đặt riêng được, bản thảo rời thì ẩn; làm sau bản đầu.
3. **Đổi phím tắt có trong bản đầu không?** *Đề xuất:* không, để đợt 6. Bản đầu chỉ cần đủ phím đặt sẵn cho việc làm mỗi ngày, gồm Chương trước và Chương kế.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: tìm trong Cài đặt, đủ danh sách phím, ↺, Esc (HD-102 đến HD-110, P-F33); phông, cỡ chữ, độ dài Chương chưa chỉnh được (P-E57); tắt ghi nhật ký (MD-113, P-F50); Bộ danh sách, Cài đặt của Truyện, tô vai trò (HD-123, Kế hoạch mục 4 câu 6); ngôn ngữ mặc định của Truyện (P-C40); chế độ Tập trung (MD-08, P-E87).

Cập nhật ở sổ: MD-133 đến MD-138 ghi `TL nhận` theo phiếu và Kế hoạch đang có trên `main`, vì TL chưa bình luận ở PR này về lượt 10:16.
