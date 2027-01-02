# Đối chiếu mục đích · Kiểm tra trong lúc viết: giúp mà không chê văn, không ngắt mạch · 2027-01-02 19:12

- **Tạo lúc** 2027-01-02 19:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 18:11](../2027-01-01/1811-kiem-tra.md).
- **Main** be3d3a2348edaccec2da8d9d7b3fe27a413550ea · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: một tiếng kêu «Cháy! Cháy! Cháy rồi!» ra hai dòng báo ở hai mục, phải bỏ qua riêng từng dòng, và đứng trên chỗ lặp vô ý. 0 🔴, 1 🟠, 3 🟡, 1 câu hỏi mới. Năm mục của lượt trước (MD-371 đến MD-375) đều đã sửa trên `main`.

**Cách kiểm.** P-F79 và P-G95 đã vào `main` từ lượt trước, nên lượt này thử cột sau khi sửa.

- Soạn thảo thật, Chromium 1440x900, bộ lệnh mẫu: năm đường đi ở bảng dưới.
- Bộ tính thật (`checks.ts`, ngưỡng tiếng Việt) trên các đoạn do người soát viết.
- Bộ thử có sẵn của cột: 49 ca tính và 38 ca giao diện (`writing-checks-places`, `writing-checks-column`) đều đạt.

**Chưa kiểm:** cửa sổ Tauri, Windows, Telex; bề rộng và chủ đề khác (việc của prompt A); cột trong chế độ Tập trung. Không có Chương truyện thật. Các đoạn thử được viết để gặp đúng từng tình huống, nên **không** cho biết các tình huống đó chiếm bao nhiêu phần trong một truyện.

**Kiểu tác giả đã đi thử:** người viết theo mạch, cảnh hành động nhiều thoại, chưa có hồ sơ; người viết chuyện hiện đại có thư tiếng Anh. Người viết xong cả truyện rồi mới sửa: chỉ xét qua tài liệu và phiếu, không đi thử trên truyện nhiều Chương.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Gõ «“Cháy! Cháy! Cháy rồi!”…», mở Kiểm tra | hai dòng, ở hai mục; bỏ qua cả hai mất 3 lần bấm | Có (MD-450) |
| «khẽ» × 3 trong một đoạn, Bỏ qua › Chỗ này, viết thêm sáu «khẽ» vào đoạn đó | «Không còn chỗ nào ngoài 1 chỗ đã bỏ qua.» | Có (MD-451) |
| Ba câu liền mở đầu «Cô», Bỏ qua, viết thêm thành chín câu | như trên | Có (MD-451) |
| Một đoạn thư tiếng Anh trong Chương tiếng Việt | «“the” × 8» | Có (MD-452) |
| Đang mở Kiểm tra, tạo Chương mới | cột vẫn mở, tính theo Chương mới | Không |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «04», «09» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Tổng hợp» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo mạch cần app im lúc soạn và gom lỗi khi mình hỏi, để không đứt mạch | Hồ sơ `:90`; 04 `:94` | **Đạt** | Cột đóng thì nút Kiểm tra không có số, trang không gạch chữ |
| 2 | Tác giả đọc lại cần thấy từ, cụm lặp gần nhau mà không bị ngợp, để sửa cho gọn | 09 `:360`; Hồ sơ `:340` | **Đạt một phần** | Xếp theo độ gần và «còn 2 nơi khác» đã có. Một tiếng kêu ra hai dòng: MD-450 |
| 3 | Tác giả cố ý lặp cần bỏ qua một lần, và được xem lại khi bản văn đã đổi | Hồ sơ `:314`; 09 `:360` | **Đạt một phần** | Câu, đoạn dài đã đúng. Từ lặp và câu liền mở đầu: MD-451; bỏ qua hai lần: MD-450 |
| 4 | Tác giả đang sửa cần thấy câu, đoạn dài và bấm tới, chữ viết tắt không làm sai, để tự quyết có tách không | 09 `:359` | **Đạt một phần** | Câu kết bằng một chữ cái bị nối với câu sau: MD-453 |
| 5 | Tác giả viết truyện xen ngôn ngữ cần kết quả vẫn đúng ở đoạn xen đó | 09 `:352`, `:429` | **Đạt một phần** | Cả bài tiếng Anh đã đúng (P-F79 ca 13); đoạn xen thì chưa: MD-452 |
| 6 | Tác giả cần thấy tên khớp hồ sơ, kể cả ở bản thảo độc lập | 09 `:361`; LD `01:164` | **Đạt** | «Hoà», «Hòa» là một; nháp ngoài Truyện đọc hồ sơ Dùng chung. Gõ nhầm tên **chưa tới**: Kế hoạch đợt 6 |
| 7 | Tác giả viết rồi mới sửa cần kiểm tra theo đợt lúc biên tập | Hồ sơ `:97` | **Thiếu** | Chỉ xem được từng Chương: Câu hỏi 1 |

Tỷ lệ thoại, suy nghĩ, thông tin (09 `:362`; Tổng hợp `:276`) vẫn **chưa tới**: MD-170, chờ chủ dự án.

## Phát hiện

### MD-450 · 🟠 · Một tiếng kêu ra hai dòng báo, phải bỏ qua hai lần, và đứng trên chỗ lặp vô ý

- **Tài liệu muốn:** «Cho bỏ qua trường hợp chủ ý» (09 `:360`); tránh «quá nhiều cảnh báo» làm tác giả «tắt hết» (Hồ sơ `:340`).
- **Hiện đang:** «xa xa» là một lần vì chỉ cách nhau dấu cách hay gạch nối (`repeats.ts:41`); có dấu phẩy, dấu chấm than thì thành ba lần. Cùng chỗ đó còn được đếm ở «câu liền nhau mở đầu giống nhau» (`checks.ts:483`), không biết mục kia đã báo hay tác giả đã bỏ qua:

  | Trong bài | Cột báo |
  |---|---|
  | «Cháy! Cháy! Cháy rồi!» | «“cháy” × 3» và «3 câu liền mở đầu “Cháy”» |
  | «Cộc. Cộc. Cộc.» | «“cộc” × 3» và «3 câu liền mở đầu “Cộc”» |
  | «Không. Không. Không.» | «3 câu liền mở đầu “Không”» |
  | «Cô chạy, chạy, chạy mãi.» | «“chạy” × 3» |
  | «Ầu ơ, gió đưa cây cải về trời» ba lần | một cụm từ, và «3 câu liền mở đầu “Ầu”» |

  Từ khi xếp theo độ gần (P-G95 ca 1, theo đề xuất của chính sổ này ở MD-371), các chỗ này luôn đứng đầu. Ở một cảnh cháy nhà 174 tiếng viết để thử, năm dòng đầu là «cháy», «chạy», «bước» (một bước, hai bước, ba bước), «áo», «khói»; «khẽ cúi, khẽ gọi, khẽ dần» ở dòng thứ sáu, trong «Xem thêm».
- **Tác giả gặp gì:** viết cảnh gấp, mở Kiểm tra, mỗi tiếng kêu là hai dòng. Bỏ qua «cháy» xong vẫn thấy «Cháy» ở mục dưới, tưởng nút không chạy.
- **Đề xuất nhỏ nhất:** hai việc, không đổi ngưỡng:
  1. Cùng một tiếng đứng liền nhau, chỉ cách bằng dấu câu, thì tính là một lần, như «xa xa».
  2. Không báo «câu liền mở đầu» khi các tiếng mở đầu đó đã nằm trong một từ hay cụm đang báo hoặc đã bỏ qua, hoặc khi các câu chỉ gồm đúng tiếng đó.

  Chỉ bỏ dòng «cháy» khỏi cảnh trên thì «khẽ» lên dòng thứ năm, thấy ngay.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-C53 (đã có hàng 8 đến 11 về cột này).
- **Ai quyết:** TL.

### MD-451 · 🟡 · Từ lặp bỏ qua ở «Chỗ này» thì cả đoạn im mãi, dù viết thêm bao nhiêu

- **Tài liệu muốn:** không nhắc lại «ở cùng phiên bản nguồn; khi nguồn đổi thì đánh giá lại» (Hồ sơ `:314`).
- **Hiện đang:** «Chỗ này» nhớ từ và ID đoạn, không nhớ số lần (`repeats.ts:243`; P-B98 `:62`). «Câu liền mở đầu» cũng vậy, mã ghi rõ «Lượt bỏ qua của loại này không ghi số» (`checks.ts:539`). P-G95 ca 4 đã sửa đúng việc này cho câu dài, đoạn dài, hai loại này thì chưa. Đã thử trong app: «khẽ» từ 3 lên 9 lần trong cùng đoạn, và 3 lên 9 câu liền mở đầu «Cô»; cả hai đều im.
- **Tác giả gặp gì:** bỏ qua ba chữ «khẽ» ở bản nháp. Lần sửa sau viết dài đoạn đó, thêm sáu chữ nữa; cột nói không còn chỗ nào ngoài chỗ đã bỏ qua.
- **Đề xuất nhỏ nhất:** nhớ số lần lúc bỏ qua, như đuôi `|n=` của P-G95; báo lại khi có thêm đủ một lượt ngưỡng nữa (thêm 3 lần, hoặc 3 câu). Lượt cũ không có số thì giữ như nay. Phạm vi «Chương này», «Cả Truyện» không đổi.
- **Phiếu hoặc bảng phải đổi:** như MD-450.
- **Ai quyết:** TL.

### MD-452 · 🟡 · Một đoạn tiếng Anh trong Chương tiếng Việt thì «the» bị báo là từ lặp

- **Tài liệu muốn:** «Kiểm tra cơ bản» phải thử với «đoạn xen ngôn ngữ» (09 `:429`); thử «đoạn xen ngôn ngữ» (09 `:352`).
- **Hiện đang:** danh sách hư từ chọn theo ngôn ngữ của cả bài (`checks.ts:600`). Lá thư tiếng Anh 37 từ ra «“the” × 8». Khai ngôn ngữ cho từng đoạn là phần «mở rộng» (09 `:1226`); không thấy phiếu hay đợt nào nhận.
- **Tác giả gặp gì:** chuyện hiện đại có thư, lời hát, tin nhắn tiếng Anh. Mỗi đoạn như vậy thêm dòng báo vô nghĩa. Bỏ qua ở «Cả Truyện» thì được, nhưng phải làm với từng từ.
- **Đề xuất nhỏ nhất:** đoạn không có chữ nào mang dấu tiếng Việt và có nhiều hư từ tiếng Anh thì dùng danh sách hư từ tiếng Anh cho riêng đoạn đó. Không cần ô khai báo. Câu tiếng Anh nằm giữa đoạn tiếng Việt thì để sau.
- **Phiếu hoặc bảng phải đổi:** như MD-450.
- **Ai quyết:** TL.

### MD-453 · 🟡 · Câu kết bằng một chữ cái («phương án B.») bị nối với câu sau

- **Tài liệu muốn:** kiểm thử chữ viết tắt «trước khi dùng kết quả để cảnh báo» (09 `:359`).
- **Hiện đang:** một chữ hoa đứng trước dấu chấm luôn là tên viết tắt (`sentences.ts:12`, theo đề xuất ở MD-165). Cùng hai câu, chỉ đổi một chữ:

  | Câu đầu kết bằng | Cột ghi |
  |---|---|
  | «…chọn phương án B. Hải kéo bản đồ…» | 1 câu, báo «Câu 42 tiếng» |
  | «…chọn phương án hai. Hải kéo bản đồ…» | 2 câu, dài nhất 27, không báo |

  «vitamin C. Mai chia…», «tầng B. Cửa mở.» cũng bị nối.
- **Tác giả gặp gì:** truyện có «khu C», «tầng B», «kế hoạch A» thấy câu dài không có thật; số câu và «Câu trung bình» sai theo.
- **Đề xuất nhỏ nhất:** chỉ coi là tên viết tắt khi tiếng ngay trước viết hoa («Nguyễn V.») hoặc là chữ gọi người («cô H.», «ông T.»). Chữ kế tiếp viết thường thì vẫn chưa hết câu như nay.
- **Phiếu hoặc bảng phải đổi:** như MD-450.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Có cho kiểm tra cả Truyện một lượt không, và lúc nào?** Hồ sơ `:97` ghi người viết rồi sửa cần «kiểm tra theo đợt». Nay cột chỉ xem một Chương đang mở; P-E27 `:57` để «kiểm tra cả Truyện» ngoài miền, và không thấy phiếu hay đợt nào nhận. Viết xong 60 Chương thì phải mở đủ 60 Chương mới biết Chương nào có câu quá dài hay nhiều chỗ lặp.

   *Đề xuất:* có, sau bản beta. Một danh sách Chương kèm số chỗ cần xem, bấm vào thì mở Chương đó với cột Kiểm tra. Chỉ chạy khi tác giả bấm, không đưa vào Cần xử lý, không chấm điểm.

Hai câu còn chờ từ trước:

- Ngưỡng từ lặp (01/01 18:11): Người kiểm sẽ thử trên ba Chương truyện thật rồi chốt số (P-C30 `:60`).
- Thành phần văn bản có vào bản đầu không (MD-170, Kế hoạch đợt 5 và 6, mục 4 câu 6).

## Mục cũ của việc này

| Mã | Nay | Căn cứ |
|---|---|---|
| MD-371 | đã sửa: P-G95 | Xếp theo đoạn sát nhất; hệ quả ở MD-450 |
| MD-372 | đã sửa: P-G95 | Ca 2b, 2c: «còn 2 nơi khác», «Xong chỗ này · còn 2 nơi» |
| MD-373 | đã sửa: P-G95 | Ca 3: «Hòa · 3 chỗ khớp tên» |
| MD-374 | đã sửa: P-G95 | Ca 4, 4b; phần từ lặp và câu liền ở MD-451 |
| MD-375 | đã sửa: P-G95 | Ca 5: nháp ngoài Truyện thấy «Quyên» |
| MD-279 | đã sửa: P-F79 | «nàng», «gã» ba lần: không dòng nào |
| MD-280 | đã sửa: P-F79 | Lời ru ba lần: một cụm từ; dòng «câu liền mở đầu» còn lại ở MD-450 |
| MD-282 | đã sửa: P-F79, P-G95 ca 1b | «Không còn chỗ nào ngoài 1 chỗ đã bỏ qua» |
| MD-283 | đã sửa: P-F79 | Thơ xuống dòng: mỗi dòng một câu |
| MD-281 | còn | Kế hoạch đợt 6, dòng «Tên gõ nhầm» |
| MD-169 | phần ngưỡng riêng còn | Kế hoạch đợt 6 |
| MD-170 | còn | Chờ chủ dự án |

Cập nhật ở sổ, theo phiếu và Kế hoạch trên `main`: MD-447 ghi P-F65, P-F34; MD-448 ghi P-F34; MD-449 ghi P-E91, Kế hoạch đợt 6. Bốn câu hỏi 02/01 (11:17, 13:12, 14:14, 16:25) đã chốt lúc 17:16, là câu 65 đến 68 của Kế hoạch.
