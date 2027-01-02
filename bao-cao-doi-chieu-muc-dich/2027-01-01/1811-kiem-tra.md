# Đối chiếu mục đích · Kiểm tra trong lúc viết: giúp mà không chê văn, không ngắt mạch · 2027-01-01 18:11

- **Tạo lúc** 2027-01-01 18:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; hai lượt trước là [30/12 15:12](../2026-12-30/1512-kiem-tra.md) và [31/12 16:10](../2026-12-31/1610-kiem-tra.md).
- **Main** 697db7486435f1e70b776cf6273c5384ba14c65e · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: danh sách từ lặp xếp theo số lần, nên các chữ lặp sát nhau thật bị đẩy vào «Xem thêm», còn «gật đầu · đầu hẻm · lắc đầu · đầu gối» đứng ở năm dòng đầu. 0 🔴, 3 🟠, 2 🟡, 1 câu hỏi. Mọi mục dưới đây vẫn còn sau khi P-F79 gộp.

**Cách kiểm.** Mã của cột trên `main` chưa đổi từ lượt trước, còn P-F79 (#1724, đã duyệt Đạt) đang chờ ở đợt ghép #1840. Vì vậy thử trên cả hai: `main`, và nhánh ghép ở `6760b076`. Đi trong Soạn thảo thật, Chromium 1440x900, bộ lệnh mẫu; chạy thêm bộ tính thật (`checks.ts`, ngưỡng tiếng Việt). 24 ca của `checks.test.js` trên `main` đều đạt.

**Chưa kiểm:** cửa sổ Tauri, Windows, Telex; chủ đề và bề rộng khác (việc của prompt A). Không có Chương truyện thật: máy soát không mở được Wikisource. Bài dài nhất đã thử là một cảnh hiện đại 689 tiếng do người soát viết cho lượt này, và Chương mẫu 540 tiếng của repo. Số dòng báo dưới đây chỉ đúng cho hai bài đó.

**Kiểu tác giả đã đi thử:** người viết theo mạch, chuyện hiện đại, chưa có hồ sơ nào, đọc lại một cảnh vừa xong; người viết truyện ngắn ngoài Truyện, dùng chung nhân vật ở Wiki Dùng chung.

| Đường đi | `main` | Nhánh ghép có P-F79 | Chỗ phải dừng lại nghĩ |
|---|---|---|---|
| Cảnh 689 tiếng, mở Kiểm tra | 22 dòng từ lặp, thấy 5 | 21 dòng, thấy 3 cụm từ và 5 từ | Có (MD-371) |
| «bỗng» lặp ở ba nơi trong Chương; sửa hết nơi đầu | dòng «“bỗng” × 3» vẫn đó, nay là nơi thứ hai | như vậy, kèm chữ «Đã sửa hết» | Có (MD-372) |
| «bỗng» lặp ở hai nơi; Bỏ qua › Chỗ này | dòng «“bỗng” × 3» vẫn đó | như vậy | Có (MD-372) |
| Hồ sơ «Hòa», «Thúy»; bài có chỗ gõ «Hoà», «Thuý» | đếm 1 trên 3, và 1 trên 2 | như vậy | Có (MD-373) |
| Bỏ qua đoạn 210 tiếng, rồi viết tiếp thành 810 | «Không có câu quá 40 hay đoạn quá 200 tiếng.» | «Không còn chỗ nào ngoài 1 chỗ đã bỏ qua.» | Có (MD-374) |
| Nháp ngoài Truyện, nhân vật Quyên | «“quyên” × 3», không có mục Từ khóa Wiki | như vậy | Có (MD-375) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «04», «09» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Tổng hợp» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo mạch cần app im lúc soạn và gom lỗi khi mình hỏi, để không đứt mạch | Hồ sơ `:90`; 04 `:94` | **Đạt** | Cột đóng thì không báo gì; tắt được từng loại |
| 2 | Tác giả đọc lại cần thấy từ, cụm lặp **gần nhau** trước, không bị ngợp, để sửa cho gọn | 09 `:360`; Hồ sơ `:340` | **Đạt một phần** | Tìm ra đủ, nhưng thứ tự sai: MD-371; không nói còn nơi khác: MD-372 |
| 3 | Tác giả cố ý lặp cần bỏ qua một lần, và được xem lại khi bản văn đã đổi | Hồ sơ `:314` | **Đạt một phần** | Nửa đầu đạt. Nửa sau: MD-374 |
| 4 | Tác giả đang sửa cần thấy câu, đoạn dài và bấm tới, để tự quyết có tách không | 09 `:359` | **Đạt**, trừ chỗ đã bỏ qua | Thơ xuống dòng đã đúng ở nhánh ghép; MD-374 |
| 5 | Tác giả viết tiếng Việt cần rà tên riêng mà không lệ thuộc cách gõ dấu, để không sót chỗ nào | LD `01:164`, `06:48`; 09 `:361` | **Đạt một phần** | MD-373. Gõ nhầm tên **chưa tới**: Kế hoạch đợt 6 |
| 6 | Tác giả viết bản thảo độc lập cần thấy tên của mục dùng chung phù hợp | 09 `:361` | **Thiếu** | MD-375 |
| 7 | Tác giả sợ mất giọng riêng cần app chỉ ra chỗ, không khuyên viết lại | LD `06:56` | **Đạt** | Mọi dòng chỉ nêu số và chỗ |

Tỷ lệ thoại, suy nghĩ, thông tin (09 `:362`; Tổng hợp `:276`) vẫn **chưa tới**: MD-170, chờ chủ dự án.

## Phát hiện

### MD-371 · 🟠 · Từ lặp sát nhau nhất bị giấu, từ lặp thưa và từ ghép khác nhau đứng đầu

- **Tài liệu muốn:** «Phát hiện từ hoặc cụm lặp gần nhau» (09 `:360`); tránh «quá nhiều cảnh báo» làm tác giả «tắt hết» (Hồ sơ `:340`).
- **Hiện đang:** xếp theo số lần, bằng nhau thì theo thứ tự trong bài (`checks.ts:226`; P-B98 `:57`), và chỉ hiện năm dòng. P-F79 thêm từ hai tiếng, tách nhóm cụm từ, nhưng giữ cách xếp này. Cảnh 689 tiếng, nhánh ghép:

  | Năm từ đang hiện | Nếu xếp theo độ gần |
  |---|---|
  | «ba» × 4 trong 44 tiếng: ba lô, ba năm | «nắm» × 3 trong 5 tiếng |
  | «cửa» × 4 trong 91 tiếng | «nhìn» × 3 trong 6 tiếng |
  | «đầu» × 4 trong 93 tiếng: gật đầu, đầu hẻm, lắc đầu, đầu gối | «ảnh» × 3 trong 8 tiếng |
  | «lô» × 3 trong 49 tiếng: a lô, ba lô | «ghi» × 3 trong 13 tiếng |
  | «người» × 3 trong 90 tiếng | «cái sẹo» × 3 trong 15 tiếng |

  Ba dòng bên trái («ba», «đầu», «lô») là các từ khác nhau có chung một tiếng. Năm dòng bên phải đều lặp thật, và nay đều nằm trong «Xem thêm 13».
- **Tác giả gặp gì:** đọc lại cảnh vừa viết, mở Kiểm tra, xem năm dòng đầu, không có gì đáng sửa. Gặp vài lần thì thôi mở, trong khi «nhìn cô, nhìn đồng hồ, rồi nhìn cô lần nữa» ở ngay dưới.
- **Đề xuất nhỏ nhất:** trong nhóm «Từ lặp gần nhau», xếp theo khoảng cách trung bình giữa hai lần (số tiếng chia cho số lần trừ một), nhỏ trước. Không đổi luật tìm, không đổi ngưỡng. Ở Chương mẫu, năm dòng đầu vẫn là năm từ cũ, chỉ đổi thứ tự.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F94 (đã có hàng 18 về cột này; Phạm vi sửa cần thêm `features/writing-checks/`), hoặc phiếu dọn kế. A0 `:4039` cũng xếp theo số lần.
- **Ai quyết:** TL.

### MD-372 · 🟠 · Một từ lặp ở nhiều nơi chỉ hiện một nơi; sửa hay bỏ qua xong, dòng y hệt vẫn còn

- **Tài liệu muốn:** phát hiện từ lặp «trong tài liệu» (09 `:360`); đã đánh dấu chủ ý thì «không cảnh báo lặp lại vô ích» (Hồ sơ `:314`).
- **Hiện đang:** mỗi từ một dòng, chỉ lấy nơi dày nhất (`checks.ts:206`; P-B98 `:57`), không nói còn nơi khác. Chương có «bỗng» ba lần ở đoạn 1, đoạn 3 và đoạn 5:
  1. Mở cột: số ở mục là 1, dòng «“bỗng” × 3 · đoạn 1».
  2. Sửa hết ba chữ ở đoạn 1: dòng vẫn ghi «“bỗng” × 3», chỉ đổi thành đoạn 3. Ở nhánh ghép, dòng đó kèm chữ «Đã sửa hết» tám giây, trong khi sáu chữ nữa còn nguyên.
  3. Ở bài có hai nơi, bấm Bỏ qua › «Chỗ này»: thông báo nói đã bỏ qua, mà dòng «“bỗng” × 3» vẫn đứng đó.
- **Tác giả gặp gì:** tưởng nút không chạy, bấm Bỏ qua lần nữa và chọn phạm vi rộng hơn, thế là mất luôn các chỗ chưa xem. Hoặc đọc «Đã sửa hết» rồi đóng cột, mang Chương đi đăng.
- **Đề xuất nhỏ nhất:** dòng phụ ghi «đoạn 1 · còn 2 nơi khác trong Chương»; sửa xong một nơi mà còn nơi khác thì ghi «Xong chỗ này · còn 2 nơi», không ghi «Đã sửa hết». Vẫn một từ một dòng.
- **Phiếu hoặc bảng phải đổi:** như MD-371. Chữ «Đã sửa hết» là của P-F79 ca 2; P-F79 đã duyệt nên không cần giữ lại.
- **Ai quyết:** TL.

### MD-373 · 🟠 · «Hoà» và «Hòa» vẫn là hai tên ở cột Kiểm tra, dù Tìm kiếm và thanh Tìm đã coi là một

- **Tài liệu muốn:** thử «tìm tên riêng tiếng Việt» với đủ cách gõ dấu (LD `01:164`); hiện tên khớp hồ sơ (09 `:361`).
- **Hiện đang:** khóa so chỉ đổi NFC và chữ thường (`tokens.ts:39`). P-G16 đã làm phép quy hai cách đặt dấu cho Tìm kiếm và cho thanh Tìm của Soạn thảo (`find-match.ts:4`); P-G66 ca 6 nhận ba nơi ở lõi. Không phiếu nào nhắc cột Kiểm tra. Bài thử có hồ sơ «Hòa», «Thúy»:

  | Trong bài | Cột ghi |
  |---|---|
  | Hoà, Hoà, Hòa | «Hòa · 1 chỗ khớp tên» |
  | Thuý, Thúy | «Thúy · 1 chỗ khớp tên» |
  | «hoà âm … hòa âm … hoà âm» | chỉ «âm» × 3, không thấy «hoà» lặp (thử trên `main`) |

- **Tác giả gặp gì:** nửa đầu truyện chép từ máy cũ, nửa sau gõ bằng bộ gõ mới. Cột nói Hòa có một chỗ, thanh Tìm cạnh đó ra ba. Dòng «gõ nhầm tên» của đợt 6 còn có thể báo mọi chữ «Hoà» là gõ nhầm, vì khác đúng một dấu.
- **Đề xuất nhỏ nhất:** dùng lại `text/tone-placement.ts` khi tạo khóa so; chỗ tô vẫn theo chữ gốc.
- **Phiếu hoặc bảng phải đổi:** như MD-371; thêm một câu ở dòng «Tên gõ nhầm» của Kế hoạch đợt 6: khác cách đặt dấu thì không phải gõ nhầm.
- **Ai quyết:** TL.

### MD-374 · 🟡 · Câu, đoạn đã bỏ qua thì bỏ luôn mãi, dù sau đó dài gấp bốn

- **Tài liệu muốn:** không nhắc lại «ở cùng phiên bản nguồn; khi nguồn đổi thì đánh giá lại» (Hồ sơ `:314`).
- **Hiện đang:** đoạn nhớ theo ID, câu nhớ theo đoạn và năm tiếng đầu, không nhớ độ dài lúc bỏ qua (`checks.ts:95`, `:271`). Đây là cách hiểu của người làm P-B98, hợp đồng chỉ nói «bỏ qua tại chỗ». Đã thử: câu 45 tiếng bỏ qua rồi viết tiếp thành 185, đoạn 210 thành 810; cả hai đều không báo lại.
- **Tác giả gặp gì:** bỏ qua một đoạn hơi dài ở bản nháp. Hai tuần sau viết thêm vào đó thành 810 tiếng không ngắt. «Đoạn dài nhất» ghi 810, ngay dưới là «Không còn chỗ nào ngoài 1 chỗ đã bỏ qua».
- **Đề xuất nhỏ nhất:** báo lại khi chỗ đó dài thêm quá một ngưỡng nữa (câu thêm 40 tiếng, đoạn thêm 200 tiếng) so với lúc bỏ qua. Sửa vài chữ thì vẫn im.
- **Phiếu hoặc bảng phải đổi:** như MD-371. Số tiếng lúc bỏ qua đã nằm trong tiêu đề của dòng đã lưu («Đoạn 210 tiếng»), nhưng nên có chỗ riêng thay vì đọc ngược từ chữ.
- **Ai quyết:** TL.

### MD-375 · 🟡 · Bản thảo ngoài Truyện không thấy tên nào của Wiki Dùng chung

- **Tài liệu muốn:** «Với bản thảo độc lập, tra trong mục dùng chung phù hợp» (09 `:361`).
- **Hiện đang:** bài không thuộc Truyện thì cột không đọc tên nào và ẩn mục Từ khóa Wiki (`LiveWritingChecks.svelte:65`, `WritingChecks.svelte:60`). Tên đứng đầu câu thì bị báo lặp: «Quyên đẩy cửa… Quyên thắp đèn… Quyên ngồi xuống…» ra «“quyên” × 3». Cũng trong khung đó, gõ «@» thì tìm được hồ sơ Dùng chung (P-F15 ca 10b, đã xong).
- **Tác giả gặp gì:** người viết mười truyện ngắn chung một dàn nhân vật, để ngoài Truyện. Cột không cho biết truyện này nhắc ai, lại báo tên nhân vật là từ lặp.
- **Đề xuất nhỏ nhất:** bài ngoài Truyện thì đọc hồ sơ của Thư viện, như «@». Nút Gắn vẫn không có, đúng P-E47 ca 4.
- **Phiếu hoặc bảng phải đổi:** như MD-371.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Ngưỡng từ lặp có giữ 3 lần trong 100 tiếng không?** Số này chốt ngày 24/12, trước khi có bài để đếm. Cảnh hiện đại 689 tiếng ra 21 dòng, Chương mẫu 540 tiếng ra 6. Đặc tả dặn các ngưỡng «cần kiểm định chứ không tự đặt theo cảm tính» (Hồ sơ `:328`).

   | Ngưỡng | Cảnh 689 tiếng | Chương mẫu 540 tiếng |
   |---|---|---|
   | 3 lần trong 100 tiếng (nay) | 21 dòng | 6 dòng |
   | 3 lần trong 60 tiếng | 17 | 6 |
   | 3 lần trong 40 tiếng | 13 | 3 |
   | 4 lần trong 100 tiếng | 8 | 4 |

   *Đề xuất:* giữ số nay và sửa thứ tự trước (MD-371). Trước bản beta, mở Kiểm tra trên ba Chương truyện thật của chủ dự án rồi mới quyết số, vì hai bài trên quá ngắn và không phải truyện thật.

Câu còn chờ từ trước: thành phần văn bản có vào bản đầu không (MD-170, Kế hoạch đợt 5 và 6, mục 4 câu 6).

## Mục cũ của việc này

| Mã | Nay | Căn cứ |
|---|---|---|
| MD-279 | còn trên `main`; **hết** ở nhánh ghép | Đoạn có «nàng, gã, lão» ba lần mỗi chữ: không dòng nào |
| MD-280 | còn trên `main`; **hết** ở nhánh ghép | Lời ru ba lần: một dòng cho cả câu |
| MD-281 | còn | Kế hoạch đợt 6, dòng «Tên gõ nhầm» |
| MD-282 | còn trên `main`; **hết** ở nhánh ghép | «Không còn chỗ nào ngoài 1 chỗ đã bỏ qua»; một góc còn lại ở P-F94 hàng 18 |
| MD-283 | còn trên `main`; **hết** ở nhánh ghép | Tám câu thơ xuống dòng: tám câu, dài nhất 7 tiếng |
| MD-253 | còn trên `main`; P-F79 ca 13 nhận | Chưa thử lại bản tiếng Anh ở nhánh ghép |
| MD-169 | phần ngưỡng riêng còn | Kế hoạch đợt 6 |
| MD-170 | còn | Chờ chủ dự án |

Các mục trên chỉ ghi `đã sửa` ở sổ sau khi #1840 vào `main`.

Cập nhật ở sổ, theo phiếu đã có trên `main`: MD-302 ghi P-G80, P-E91; MD-308 ghi P-G82; MD-319 ghi P-G83, P-E38; MD-331 ghi P-K28, P-F34; MD-366 ghi P-F65; MD-367 ghi P-F65, P-F24, P-F30, P-K22; MD-368, MD-369 ghi P-E48; MD-370 ghi P-F67. MD-365 vẫn `mở`: P-G80 ca 9 còn «giữ khóa cũ».
