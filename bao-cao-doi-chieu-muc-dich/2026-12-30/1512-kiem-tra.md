# Đối chiếu mục đích · Kiểm tra trong lúc viết: giúp mà không chê văn, không ngắt mạch · 2026-12-30 15:12

- **Tạo lúc** 2026-12-30 15:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 72794bdb0842a4553d5da616b6f60dd61698ffcc · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: mục Kiểm tra báo nhầm ở chính lối viết truyện tiếng Việt (thoại lắp bắp, từ ghép, tên nhân vật chưa có hồ sơ). 0 🔴, 6 🟠, 1 🟡, 1 câu hỏi. Nên sửa trước khi có người nhận P-E27, vì phiếu đó đưa bộ tính này vào Soạn thảo thật và ghi «Không làm: Luật kiểm tra mới».

**Cách kiểm.** Chạy bộ tính thật (`checks.ts`, ngưỡng tiếng Việt trong tham số) trên bảy đoạn văn tự viết để thử và Chương mẫu. Đi thử màn mẫu `#/p/writing-checks-page` trên `main`, Chromium 1440x900: xem số, bấm dòng, sửa chữ, viết tiếp. Điều đã bỏ qua: chỉ đọc bộ thử của lõi, không chạy.

**Chưa kiểm:** Soạn thảo thật, vì chưa có cột Kiểm tra (P-E27, sẵn sàng, chưa ai nhận); cửa sổ Tauri, Windows, Telex; chủ đề khác và bề rộng khác (việc của prompt A). Chưa có chương truyện thật nên không biết báo nhầm chiếm bao nhiêu phần: các đoạn thử được viết để gặp đúng từng tình huống.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không lập Wiki, nhiều thoại; người dựng thế giới trước, có Wiki, câu dài.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Viết, không mở Kiểm tra | Không gạch chữ, không hộp nào hiện | Không, trừ con số dự định đặt trên cột công cụ (Câu hỏi 1) |
| Viết theo mạch 120 tiếng, chưa có Wiki | Dòng đầu tiên là tên nhân vật «Hạnh» × 4 | Có (MD-167) |
| Viết một câu thoại lắp bắp | «3 câu liền mở đầu “Tôi”» | Có (MD-165) |
| Xem một từ lặp | Một lần bấm: tới chỗ, tô đủ 5 chữ «gió» | Không |
| Sửa chữ «gió» đầu tiên | Bốn chỗ còn lại hết tô ngay khi gõ | Có (MD-168) |
| Bỏ qua điệp ngữ «tre» có chủ ý | Hai lần bấm, không báo lại chỗ đó | Không |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «04», «09» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Tổng hợp» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo mạch cần app im lúc soạn và gom lỗi khi mình hỏi, để không đứt mạch | Hồ sơ `:90`, `:340`; 04 `:94` | **Đạt một phần** | Không gạch chữ, không hộp. Chưa tắt được từng loại: MD-169. Con số trên cột: Câu hỏi 1 |
| 2 | Tác giả đang sửa cần thấy câu, đoạn dài và bấm tới, để tự quyết có tách không | 09 `:359` | **Đạt một phần** | Bấm tới đúng. Dấu lửng làm đếm sai câu: MD-165 |
| 3 | Tác giả đọc lại cần thấy từ, cụm lặp gần nhau mà không lẫn từ riêng của truyện, để sửa cho gọn | 09 `:360`; 04 `:94`; LD `06:48` | **Đạt một phần** | Tìm và tô đúng chỗ. MD-166, MD-167, MD-168 |
| 4 | Tác giả cố ý lặp cần bỏ qua một lần và không bị nhắc lại khi bản văn không đổi | Hồ sơ `:314`; LD `01:34` | **Chưa tới** (P-E27) | Màn mẫu đúng ba phạm vi; lõi P-A78 có ca thử cho cả ba (đã đọc) |
| 5 | Tác giả sợ mất giọng riêng cần app chỉ ra chỗ, không khuyên viết lại | LD `06:56` | **Đạt một phần** | Một dòng có lời khuyên: MD-171 |
| 6 | Tác giả gán nhãn đoạn cần xem tỷ lệ thoại, suy nghĩ, thông tin và phần chưa gán | 09 `:362`, `:364`; Tổng hợp `:276` | **Thiếu** | MD-170 |
| 7 | Tác giả thấy tên trong bài cần bấm xem hồ sơ và tự xác nhận trước khi lưu liên kết | 09 `:361` | **Chưa tới** (P-E27, P-E45, P-K05, P-E48) | Chỗ đếm «ngày mai» là Mai đã có ở MD-39 |

## Phát hiện

### MD-165 · 🟠 · Dấu lửng giữa câu bị coi là hết câu: báo sai câu thoại lắp bắp, bỏ sót câu dài

- **Tài liệu muốn:** hiện «các câu/đoạn dài để tác giả bấm xem», và phải thử chữ viết tắt «trước khi dùng kết quả để cảnh báo» (09 `:359`).
- **Hiện đang:** `…`, `...` có khoảng trắng theo sau luôn là hết câu (`sentences.ts:9`; P-B98 `:59`). Chữ viết tắt chỉ có TS, ThS, Dr, Mr, Mrs, v.v. (`:11`). Đã thử:

| Đoạn văn | App báo |
|---|---|
| «“Tôi… tôi… tôi không biết,” cô nói.» | «3 câu liền mở đầu “Tôi”» |
| Một câu 54 tiếng, giữa câu có «mê man… rồi về cây cầu gãy» | Hai câu, dài nhất 30 tiếng, không báo câu dài |
| «Cô H. bước vào. Bà T. ngẩng lên. Ở TP. Hồ Chí Minh, ông Nguyễn V. A. đang đợi PGS. Minh.» | 9 câu; đọc ra là 3 |

- **Tác giả gặp gì:** truyện nhiều thoại ngập ngừng thì mỗi lần nhân vật lắp bắp là một dòng báo. Câu dài thật thì không thấy, «Câu trung bình» thấp hơn thực tế.
- **Đề xuất nhỏ nhất:** sau dấu lửng hay dấu chấm mà chữ kế tiếp viết thường thì chưa hết câu; thêm TP., PGS., GS. và một chữ hoa đứng một mình («H.»). Một ca thử cũ phải đổi số («Khoan… đã?!», `checks.test.js:237`).
- **Phiếu hoặc bảng phải đổi:** thêm một dòng hợp đồng và ba ca trên vào P-E27.
- **Ai quyết:** TL.

### MD-166 · 🟠 · «Từ lặp» đếm từng tiếng, nên các từ ghép khác nhau bị coi là một từ

- **Tài liệu muốn:** «phát hiện từ hoặc cụm lặp gần nhau» (09 `:360`); 03 `:45` nhắc phải kiểm cách tách từ.
- **Hiện đang:** khóa so là một tiếng (`repeats.ts:47`–`:59`), dòng báo chỉ ghi tiếng đó. Đã thử một đoạn 93 tiếng, viết để gặp tình huống này:
  - «thành phố… trở thành… thành thật… tường thành» ra «“thành” × 4»;
  - «tình hình… vô tình… si tình» ra «“tình” × 3».
- **Tác giả gặp gì:** thấy «thành × 4», bấm vào thì là bốn từ khác nhau, không có gì để sửa. Bỏ qua «thành» cho cả Truyện thì lần lặp thật về sau cũng mất. Gặp vài lần là thôi mở mục này.
- **Đề xuất nhỏ nhất:** dòng phụ ghi tiếng đó kèm chữ bên cạnh ở từng chỗ («thành phố · trở thành · thành thật»), để biết ngay là lặp thật hay không mà khỏi bấm. Bước sau, nếu cần: một danh sách ngắn các từ ghép thường gặp, cùng kiểu với danh sách hư từ. Không cần bộ tách từ.
- **Phiếu hoặc bảng phải đổi:** thêm vào P-E27; A0 thêm chữ ở dòng phụ.
- **Ai quyết:** TL.

### MD-167 · 🟠 · Chưa lập Wiki thì tên nhân vật đứng đầu danh sách từ lặp

- **Tài liệu muốn:** tác giả chưa muốn quản lý Wiki thì «thiếu Wiki không sinh cảnh báo giả» (Hồ sơ `:266`); từ riêng của truyện phải bỏ ra được (04 `:94`).
- **Hiện đang:** chỉ tên có trong Wiki mới được loại (P-E27 `:35`). Đoạn 120 tiếng không có hồ sơ: dòng đầu là «“Hạnh” × 4». Trên màn mẫu, viết thêm nhân vật «Lan» ba lần thì số báo tăng ngay.
- **Tác giả gặp gì:** người viết theo mạch, đúng nhóm không lập hồ sơ, thấy từng nhân vật bị báo là lặp. Phải bỏ qua «Cả Truyện» cho từng tên, và lại từ đầu với mỗi nhân vật mới.
- **Đề xuất nhỏ nhất:** tiếng có viết hoa ở giữa câu trong Chương thì coi là tên và không báo lặp ở những chỗ viết hoa. P-G04 đã dùng đúng luật này để gợi ý hồ sơ mới. Chữ «Rồi», «Nhưng» đầu câu không bị ảnh hưởng.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-E27.
- **Ai quyết:** TL.

### MD-168 · 🟠 · Sửa chỗ lặp đầu tiên là các chỗ còn lại hết tô

- **Tài liệu muốn:** người sửa trong lúc viết cần «chỉnh từng phần liên tục» (Hồ sơ `:98`). A0 `:4234` mở thanh tìm với từ đó, có đi tới chỗ kế và thay.
- **Hiện đang:** P-B98 `:67` đổi thành tô màu và «gõ tiếp thì bỏ tô»; mọi thay đổi xóa hết phần tô (`live-text.ts:102`). Đã thử: bấm «gió × 5» thì tô 5 chữ; sửa chữ đầu thì còn 0, và không tự tô lại.
- **Tác giả gặp gì:** muốn đổi hai trong năm chữ «gió» thì phải nhìn cả năm để chọn chữ nào giữ. Sửa xong một chữ là mất dấu, phải quay lại cột bấm lại đúng dòng, mỗi chữ một lượt.
- **Đề xuất nhỏ nhất:** chỉ bỏ tô ở chữ vừa sửa, các chữ khác giữ tô và dời theo bản văn. Hết tô khi bấm dòng khác, bấm lại dòng đó hoặc Esc. Focus ở lại dòng như chủ dự án đã chốt.
- **Phiếu hoặc bảng phải đổi:** đổi một câu hợp đồng, ghi vào P-E27.
- **Ai quyết:** TL.

### MD-169 · 🟠 · Không tắt được từng loại báo, không đổi được ngưỡng; chưa phiếu nào nhận

- **Tài liệu muốn:** «tùy chọn tắt trong khi viết nháp» (04 `:94`); «có thể ẩn gợi ý trong lúc viết» và ngưỡng riêng ở phần mở rộng (09 `:359`). A0 `:4539`–`:4545` đã vẽ ở Cài đặt › Soạn thảo: bốn công tắc và bốn ngưỡng theo ngôn ngữ.
- **Hiện đang:** P-B98 để phần chỉnh ngưỡng ở «Không làm» (`:105`). P-E57 chỉ hiện khối Chữ và ô độ dài (`:50`). P-E27, P-F33 và Kế hoạch đợt 5 và 6 không nhắc.
  - Cách duy nhất là ẩn cả mục «Độ dài câu và đoạn», khi đó mất luôn các số trung bình. P-E27 `:38` nói mục ẩn là «thiết lập máy», nhưng danh mục chưa có khóa nào cho việc này và lõi từ chối khóa lạ (`configuration/local.rs:199`).
- **Tác giả gặp gì:** người viết câu dài có chủ ý, mỗi Chương vài chục câu quá 40 tiếng. Câu chỉ bỏ qua được «Chỗ này», nên phải bấm từng câu ở từng Chương.
- **Đề xuất nhỏ nhất:** bản đầu có bốn công tắc như A0, lưu theo máy, cùng một khóa cho thứ tự và mục ẩn. Ngưỡng để đợt 6. Các số mặc định giữ như chủ dự án đã chốt.
- **Phiếu hoặc bảng phải đổi:** công tắc và khóa máy vào P-E57 hoặc P-E27; ngưỡng thêm một dòng ở N6 bước 3 của Kế hoạch đợt 6.
- **Ai quyết:** TL.

### MD-170 · 🟠 · Thành phần văn bản đã chốt ở mức Cơ bản mà không phiếu, không đợt nào nhận

- **Tài liệu muốn:** «Tỷ lệ và độ phủ từ nhãn đã gán thuộc Kiểm tra Cơ bản» (Tổng hợp `:276`, A1.2 #63); «bản đầu có thể cho tác giả gán nhãn theo đoạn» (09 `:362`).
- **Hiện đang:** A14 và A0 đã vẽ, kho có sẵn hai bảng (`0003_n3_soan_thao.sql:5`, `:13`). P-B98 không vẽ mục này (`:125`), P-B78 `:89` để ra ngoài vì A14 «còn chờ chốt mô hình». Kế hoạch mục 4 câu 6 chỉ hỏi về màu theo vai trò, không nói tới tỷ lệ.
- **Tác giả gặp gì:** nghe người đọc thử nói «Chương này toàn thoại», muốn xem thoại chiếm bao nhiêu để so với Chương trước. App không có chỗ xem, cũng không nói là sẽ có.
- **Đề xuất nhỏ nhất:** thêm một dòng vào bảng đợt 6: gán nhãn theo đoạn, tỷ lệ và độ phủ ở Kiểm tra. Gộp vào câu 6 của Kế hoạch để chủ dự án quyết một lần.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6, mục 3 và mục 4 câu 6.
- **Ai quyết:** TL xếp đợt; chủ dự án nếu muốn có ở bản đầu.

### MD-171 · 🟡 · Dòng đoạn dài khuyên «cân nhắc tách đôi»

- **Tài liệu muốn:** có tác giả «lo gợi ý chỉnh câu làm mất giọng riêng» (LD `06:56`); mục này chỉ cần hiện độ dài «để tác giả bấm xem» (09 `:359`).
- **Hiện đang:** mọi dòng khác chỉ nêu số và chỗ; riêng đoạn dài có lời khuyên (`vi.json:23`, theo A0 `:4041`).
- **Tác giả gặp gì:** đoạn độc thoại 214 tiếng viết liền một hơi có chủ ý, app bảo nên tách.
- **Đề xuất nhỏ nhất:** «đoạn 9 · dài hơn 200 tiếng».
- **Phiếu hoặc bảng phải đổi:** một chuỗi ở P-E27 và một chỗ ở A0.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Số chỗ báo có hiện trên nút Kiểm tra ở cột công cụ khi mục này đang đóng không?** Tài liệu trái nhau. T4 `:12` và P-B98 `:65` có con số đó. Chốt 24/12 23:42 ghi «chỉ hiện trong mục Kiểm tra» (`docs/thiet-ke/README.md:33`), và người viết theo mạch cần «giảm cảnh báo khi soạn; tổng hợp lỗi khi yêu cầu» (Hồ sơ `:90`). Trên màn mẫu, sửa một chữ và viết thêm một đoạn ngắn thì số đi từ 10 lên 15, tức là tăng dần ngay cạnh trang đang viết. P-E27 chưa nói theo bên nào. *Đề xuất:* không hiện số trên nút; mở mục ra mới thấy số ở từng phần. Số trên nút chỉ dành cho ghi chú của chính tác giả.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: đếm «ngày mai» là Mai (MD-39, P-E27); gạch chân chính tả (MD-140, P-E57, mặc định tắt); bấm «Số tiếng» mở cột (HD-72, P-E27); tên chưa có hồ sơ được gợi ý (MD-42, P-G04); mức kiểm tra trong Bộ công cụ (MD-138, Kế hoạch đợt 6).

Cập nhật ở sổ: MD-157 đến MD-164 ghi `TL nhận` theo bình luận của TL ở PR #1200 (30/12, 14:39). Tám câu hỏi ghi câu trả lời theo chín câu chủ dự án chốt 30/12 14:09 (PR #1422).
