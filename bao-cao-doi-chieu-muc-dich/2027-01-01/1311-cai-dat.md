# Đối chiếu mục đích · Cài đặt và mặc định: ít phải chỉnh, chỉnh đúng nơi · 2027-01-01 13:11

- **Tạo lúc** 2027-01-01 13:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 12:10](../2026-12-31/1210-cai-dat.md).
- **Main** 1abae5b0aa63166cc19ab191440204667bf2ccaa · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nhóm Soạn thảo nay chạy thật (P-E57): phông, bốn cỡ chữ, chữ mẫu, tắt được chính tả. Chỗ lệch mới nặng nhất: kiểu ngoặc theo từng Truyện (P-G69) chưa cứu được người đem bản thảo ngoặc thẳng vào, vì lúc nhập không ai đặt hộ hay nói ra. 0 🔴, 1 🟠, 2 🟡, không có câu hỏi. MD-360 nên vào P-F66 và P-G35 trước khi làm xong.

**Cách kiểm.** App trên `main`, bộ lệnh mẫu, Chromium 1440x900 và 1100x900: cả năm nhóm Cài đặt, Soạn thảo, ô Ý tưởng ở Thư viện. MD-361, MD-362 thử hai lần. Đọc thêm nhánh của [#1724](https://github.com/nguyenvanhoang0/Lilikan/pull/1724) (P-F79), [#1706](https://github.com/nguyenvanhoang0/Lilikan/pull/1706) (P-F88) và [#1813](https://github.com/nguyenvanhoang0/Lilikan/pull/1813) (đợt ghép có P-G11), không chạy.

**Chưa kiểm:** cửa sổ Tauri và Windows, gồm gạch đỏ chính tả thật của WebView2 (MD-361 mới đo thuộc tính của ô). MD-360: phần gõ và dán đã thử; phần nhập tệp và Cài đặt của Truyện đọc từ phiếu, vì chưa có trên `main`.

**Hai kiểu tác giả đã đi thử:** người viết theo mạch, đang viết thì muốn chữ to hơn rồi viết tiếp; người dựng thế giới trước, ghi nhiều ý có tên tự đặt và đem 40 Chương cũ từ Word vào.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết → Ctrl+, → Soạn thảo → Cỡ chữ «Rất lớn» → «Trở lại…» → gõ tiếp | 26 px, dòng 45 px; con trỏ đúng chỗ, gõ nối được ngay; cửa sổ 1100 không tràn ngang | Không |
| Tìm «cỡ chữ», «phông», «ngoặc», «chính tả», «độ dài», «tab» | ra đúng dòng (lượt trước không ra) | Không |
| Tìm «truyện mới», «tối», «nền tối», «giãn dòng», «phiên bản» | «Không có thiết lập khớp» | Có (P-F33, P-F62 đã nhận; giãn dòng ở đợt 6) |
| Dán hai đoạn có ngoặc thẳng, gõ tiếp một câu thoại | đoạn dán `"…"`, câu vừa gõ “…” | Có (MD-360) |
| Gạch chân lỗi chính tả để «Tắt» → Thư viện › Ý tưởng › «Ghi ý» | ô nhập vẫn cho trình duyệt kiểm chính tả; chọn «Mọi bản» cũng y vậy | Có (MD-361) |
| Đặt Độ dài Chương dự kiến 3.000 → trở lại bài | không có gì đổi; phải vào lại Cài đặt, sang Giao diện, tích một ô, mới thấy «Độ dài 13 %» | Có (MD-362) |

## Mong muốn và hiện trạng

Đọc lại nguồn trước khi xem phiếu và mã; bảy mong muốn của lượt trước vẫn đúng. «LD» là Lilikan-doc `nghien-cuu/`; «03», «04», «09», «10», «16» là các tệp cùng số ở `docs/hien-hanh/`; «HS» là `Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «P10» là `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới mở app cần viết ngay mà không phải chỉnh gì, để không bị ép quyết định khi chưa biết đủ | 03 `:11`; HS `:303` | **Đạt** | Không có bước hỏi nào trước khi gõ |
| 2 | Tác giả viết lâu hoặc mắt kém cần chỉnh phông, cỡ chữ, giãn dòng, bề rộng mà bản văn giữ nguyên, để đọc và sửa đỡ mệt | 03 `:31` (ED-06, P0); LD `01:73` | **Đạt một phần** | Phông, bốn cỡ, chữ mẫu đã có. Giãn dòng, bề rộng, phóng to: Kế hoạch đợt 6 |
| 3 | Tác giả làm việc bằng bàn phím cần đổi được phím, và phím của bộ gõ luôn thắng, để không rời tay khỏi bài | 10 `:107`; P10 `:189`; LD `01:73` | **Chưa tới** | P-E85 sẵn sàng, chưa ai nhận; đổi phím ở đợt 6 |
| 4 | Tác giả cần dấu câu và chính tả theo tác phẩm, theo ngôn ngữ tài liệu, và tắt được, để app không sửa hay chê chữ mình cố ý dùng | 04 `:29`, `:31`, `:94`; 03 `:35` | **Đạt một phần** | Chính tả mặc định tắt ở bài viết. Còn MD-360, MD-361; theo Truyện và theo ngôn ngữ: P-G69, P-F79 |
| 5 | Tác giả viết nhiều Truyện cần đặt mặc định cho Truyện mới ở Cài đặt mà Truyện đang viết không đổi | 16 `:79`, `:190`; HS `:217` | **Chưa tới** | P-F62 hàng 11 |
| 6 | Tác giả cần biết một thiết lập áp cho đâu và có tác dụng gì, để không sợ đổi nhầm | HS `:217`; P10b `:5`, `:6` | **Đạt một phần** | Dòng ngoặc kép nay ghi «Áp cho mọi Truyện trên máy này». Còn MD-362 |
| 7 | Tác giả cần biết bản sao lưu đang phủ tới đâu ở nơi mình đã chọn, để dám dựa vào nó | 10 `:46`, `:50`, `:53` | **Chưa tới** | P-F88 hàng 4c, 4d, đang làm ở #1706 |

## Phát hiện

### MD-360 · 🟠 · Đem bản thảo ngoặc thẳng vào thì Chương viết tiếp vẫn lẫn hai kiểu, kể cả sau P-G69

- **Tài liệu muốn:** «Kiểu ngoặc, lời thoại, dấu nhấn … theo tác phẩm hoặc bản xuất» (04 `:31`). Chủ dự án chốt 31/12 16:06: theo từng Truyện, Truyện mới lấy mặc định của máy. Phát hiện này không đổi chốt đó, chỉ hỏi ai đặt giá trị khi Truyện sinh ra từ một tệp đã có kiểu riêng.
- **Hiện đang:** nay phím `"` ra “ ” ở mọi Truyện; dán `"Em về rồi," Hạnh nói.` rồi gõ tiếp thì một Chương có cả hai kiểu, app không nói gì. Sau P-G69 vẫn vậy nếu tác giả không tự tìm ra ⋯ › «Cài đặt của Truyện…»:
  - Truyện mới nhận kiểu của máy (ca 2), Truyện cũ theo máy (ca 2b).
  - Khi nhập tệp, P-G35 `:81` và P-F66 ca 2c4 chỉ điền sẵn **số Chương đầu**. Không phiếu nào trong P-G35, P-F66, P-G67 nhắc tới kiểu ngoặc.
- **Tác giả gặp gì:** nhập 40 Chương từ Word, toàn ngoặc thẳng. Bản xem trước hỏi «Số của Chương đầu tiên», nhập xong, viết tiếp Chương 41. Chương 41 ra ngoặc cong. Sửa thêm vài câu thoại ở Chương 3 thì Chương 3 lẫn hai kiểu. Tới lúc gửi biên tập mới thấy, và chưa có lệnh đổi hàng loạt (ngoài miền của P-G69).
- **Đề xuất nhỏ nhất:** làm như số Chương đầu. Nhập vào Truyện **mới** mà tệp dùng ngoặc kép thẳng nhiều hơn cong thì điền sẵn «Kiểu ngoặc kép: Thẳng» ở bản xem trước, sửa được, ghi cùng giao dịch nhập. Nối vào Truyện đang có thì không đổi thiết lập, chỉ một câu khi tệp khác kiểu của Truyện.
- **Phiếu hoặc bảng phải đổi:** P-F66, một ca cạnh 2c4; P-G35, một câu cạnh `:81` (đang làm trên nhánh); P-G69 ca 7b.
- **Ai quyết:** TL.

### MD-361 · 🟡 · Gạch chân chính tả để «Tắt» mà ô Ý tưởng vẫn để trình duyệt kiểm chính tả

- **Tài liệu muốn:** chính tả có «tùy chọn tắt trong khi viết nháp» (04 `:94`, 03 `:35`). Ý tưởng là chỗ viết thật: «Nội dung có thể là một dòng hoặc nhiều đoạn» (09 `:588`).
- **Hiện đang:** thiết lập chỉ tới trình soạn (`DocEditor.svelte:80`, `:109`). Hai ô nội dung ý tưởng là `textarea` không khai `spellcheck` (`VaultIdeas.svelte:641`, `CaptureDialog.svelte:163`), nên theo mặc định của trình duyệt là **có** kiểm. Đo ở «Ghi ý» với cả «Tắt» lẫn «Mọi bản»: `spellcheck` đều là `true`.
  - Đầu nhóm lại ghi «Áp dụng cho mọi vùng viết trên máy này» (`settings-writing/vi.json:96`), và phông thì có theo sang ô ý tưởng.
  - Nhánh của P-F79 thêm lựa chọn «Trừ bản tiếng Việt» nhưng cũng chưa chạm hai ô này. Theo mã, ô tóm tắt cảnh và ô ghi chú mệnh đề cũng vậy.
- **Tác giả gặp gì:** người dựng thế giới ghi ba chục ý có «Kha Lăng», «Bến Gió». Máy có từ điển thì tên bị gạch đỏ ở Ý tưởng. Mở Cài đặt thấy đã «Tắt», bật rồi tắt lại cũng không hết, nên tưởng thiết lập hỏng. Gạch nhiều hay ít tùy từ điển của máy, **chưa thấy trên Windows**.
- **Đề xuất nhỏ nhất:** đặt `spellcheck="false"` ở thẻ gốc của trang để mọi ô nhập theo mặc định là tắt; hai ô nội dung ý tưởng theo thiết lập, coi như tiếng Việt khi chọn «Trừ bản tiếng Việt».
- **Phiếu hoặc bảng phải đổi:** P-F94 hàng 1 (đã có ca về gạch chân chính tả, chưa ai nhận).
- **Ai quyết:** TL.

### MD-362 · 🟡 · Đặt «Độ dài Chương dự kiến» xong không thấy gì đổi, vì mục dùng số đó đang ẩn

- **Tài liệu muốn:** «Mỗi cài đặt nói rõ nó đang là gì và áp cho đâu» (P10b `:5`, `:6`).
- **Hiện đang:** dòng này ghi «Dùng cho mục Độ dài chương dự kiến trên thanh trạng thái.» (`settings-writing/vi.json:25`), như thể mục đó đang hiện. Mục đó tắt sẵn (`settings.ts:178`; chốt 22/12, không đổi), và chỗ bật nằm ở nhóm khác: Giao diện › Thanh trạng thái. Thử: đặt 3.000, về bài, thanh vẫn là «400 tiếng | Đoạn 1 / 1 | v1 · bản chính».
  - P-F79 hàng 4 sẽ hiện số này ở cột Kiểm tra, nhưng câu ở Cài đặt trên nhánh #1724 vẫn chỉ nói tới thanh trạng thái.
- **Tác giả gặp gì:** đặt 3.000 tiếng để biết Chương đã đủ dài chưa, về viết cả buổi không thấy số nào. Quay lại Cài đặt, số vẫn là 3.000, không câu nào nói phải bật thêm một ô ở nhóm khác.
- **Đề xuất nhỏ nhất:** khi mục đang ẩn, dưới ô có thêm «Mục này đang ẩn trên thanh trạng thái.» và nút «Hiện». Gộp P-F79 rồi thì câu tả kể thêm cột Kiểm tra.
- **Phiếu hoặc bảng phải đổi:** P-F94 hàng 1, cùng ô này. Cùng kiểu với MD-114 (mục tiêu hôm nay), P-F51 đã nhận.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-139 | Còn trên `main`. P-G11 đã làm xong phần này, đang ở đợt ghép #1813: thiết lập hiển thị theo sang kho phục hồi, nơi sao lưu riêng thì hỏi (đọc mã) |
| MD-140 | **Đã sửa** (P-E57): mặc định tắt, đổi được. Phần còn sót ở ô ý tưởng là MD-361 |
| MD-141 | **Đã sửa** phần cỡ chữ (26 px). Giãn dòng, bề rộng, phóng to còn ở Kế hoạch đợt 6 |
| MD-142 | Còn. P-E85 sẵn sàng; đổi phím ở đợt 6 |
| MD-143 | Nút lớn ở đầu Thư viện đã vào ⋯ (P-E73). Lối ở Cài đặt còn chờ P-F62 hàng 11 |
| MD-144 | **Đã sửa** (P-E57): hai dòng chữ mẫu đổi ngay theo phông và cỡ |
| MD-265 | Còn. P-G69 sẵn sàng; câu «Áp cho mọi Truyện trên máy này» đã có. Xem thêm MD-360 |
| MD-266 | Còn. P-F39 sẵn sàng |
| MD-267 | Còn trên `main`. P-F79 đã có ba lựa chọn, ở #1724 |
| MD-268 | Còn trên `main`. P-F88 hàng 4c, 4d, ở #1706 |

Đã có nơi nhận nên không ghi lại: báo lỗi ô độ dài còn sót khi đổi phông, thứ tự hai dòng ngoặc (P-F94 hàng 1); ô tìm, ↺, Esc, đủ danh sách phím (P-F33); quay về Chương thì mất Hoàn tác (P-F19).

Cập nhật ở sổ: MD-356 đến MD-359 ghi `TL nhận` theo phiếu đang có trên `main`.
