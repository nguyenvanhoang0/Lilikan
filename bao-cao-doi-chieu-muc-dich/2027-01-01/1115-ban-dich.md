# Đối chiếu mục đích · Dịch và đối chiếu, thuật ngữ, nhiều ngôn ngữ · 2027-01-01 11:15

- **Tạo lúc** 2027-01-01 11:15 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 10:21](../2026-12-31/1021-ban-dich.md).
- **Main** b47a0d3dbdbbadb4588c29348e71e7e0667b9b5f · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Các mục cũ đều có phiếu, ba phiếu đang làm. Chỗ lệch mới nặng nhất: người đã có sẵn bản dịch cả bộ ở tệp Word thì app chỉ nhập được thành Chương mới, không nhập được vào đúng Chương gốc. 0 🔴, 3 🟠, 1 🟡, 1 câu hỏi mới, 1 câu còn chờ. Hai mục nên vào #1726 trước khi gộp.

**Cách kiểm.** Bốn ca tạm trên lõi thật của `main` (Linux), viết trong một bản chép ngoài repo: MD-352, MD-353, MD-354 và cờ ở MD-355. Hai màn mẫu Đối chiếu bản dịch và Thuật ngữ mở trên Chromium 1440x900. Đọc thêm mã của bốn PR đang mở để không báo điều đã sửa: [#1726](https://github.com/nguyenvanhoang0/Lilikan/pull/1726) (P-G25, `5eb9b1ae`), [#1788](https://github.com/nguyenvanhoang0/Lilikan/pull/1788) (P-F76, `6ca38a45`), [#1724](https://github.com/nguyenvanhoang0/Lilikan/pull/1724) (P-F79, `0add9c41`), [#1797](https://github.com/nguyenvanhoang0/Lilikan/pull/1797) (P-G35, `1f2b3662`). Bốn nhánh đó chỉ đọc, không chạy.

**Chưa kiểm:** tạo, mở, rà bản dịch trên app, vì P-F58, P-F59, P-F60 chưa làm; gói gửi người dịch (P-E35); nhập tệp Word (P-G35, P-F66). Phần đó chỉ đọc phiếu và lõi; số lần bấm ở MD-352 đếm theo phiếu. Cửa sổ Tauri, Windows, bộ gõ, cửa sổ dưới 1440 px cũng chưa kiểm.

**Hai kiểu tác giả đã đi thử** («LD» là Lilikan-doc `nghien-cuu/`): người đã có bản dịch hoặc bản biên tập làm ở ngoài, nay nhận về (LD `01:103`); và tác giả bộ truyện dài, dịch sang phần thứ hai (LD `01:77`, `01:166`). Người viết theo mạch, chưa dịch thì không gặp phần này, đúng mong muốn.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Có 40 Chương tiếng Anh ở tệp Word, muốn đặt cạnh 40 Chương tiếng Việt | nhập được, nhưng thành Chương 41 đến 80; không đánh dấu là bản dịch được | Có (MD-352) |
| Mở bản gốc đọc lại, lỡ gõ một chữ rồi xóa | bản dịch thành «Cần rà» dù chữ y như cũ | Có (MD-353) |
| Bắt đầu dịch phần hai, mở Thuật ngữ | bảng trống, không có lối lấy từ phần một | Có (MD-354) |
| Đã rà 40 Chương, sửa tiếp bản dịch của 11 Chương | danh sách Chương sẽ vẫn ghi «Đã rà» ở cả 40 | Có (MD-355) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng. Mong muốn 5 thêm vế nhận bản về, mong muốn 2 thêm phía bản dịch, mong muốn 4 thêm vế bộ nhiều truyện. «02», «04», «09», «13», «16» là các tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dịch một Chương cần bản gốc và bản dịch cạnh nhau, đúng phiên bản, để dịch mà không lẫn bản | LD `01:130`; 09 `:1228-1229`; 04 NN-08 | **Chưa tới** | P-F58, chờ P-G25 (#1726) |
| 2 | Tác giả quay lại sau lượt rà cần biết bên nào đã đổi và đổi chỗ nào, để chỉ xem lại chỗ đó | 09 `:1255`, `:1271`; 16 `:207`; 04 KT-NN-03 | **Đạt một phần** ở lõi | Báo nhầm khi chữ không đổi: MD-353. Phía bản dịch: MD-355. Màn: P-F59 |
| 3 | Người dịch cần ghi và tra thuật ngữ ngay trong lúc dịch, vì ít ai lập bảng trước | LD `01:130`, `08:264`; 16 `:209` | **Chưa tới** | P-F60 |
| 4 | Người dịch cần giữ một cách dịch cho mỗi tên, kể cả qua nhiều truyện của một bộ, để không có hai kiểu | LD `01:40`, `01:77`; 02 `:39`; 09 `:1275` | **Đạt một phần** | Trong một Truyện: P-F76 (#1788). Qua Truyện thứ hai: MD-354 |
| 5 | Tác giả gửi Chương cho người dịch, biên tập rồi nhận bản về cần nó vào đúng Chương và đúng phiên bản | LD `01:103`; 13 `:204`; 04 `:91`; 09 `:1279-1284` | Gửi: **Chưa tới** (P-E35). Nhận: **Thiếu** | MD-352 |
| 6 | Tác giả viết nhiều ngôn ngữ cần mỗi khung dùng đúng bộ đếm và công cụ của ngôn ngữ đang mở | 09 `:1234`; 04 NN-06 | **Chưa tới** trên `main` | P-F79: #1724 đã đổi cả hai chỗ sang `language_tag` |
| 7 | Tác giả dịch cả Truyện cần biết Chương nào đã dịch, chưa dịch, cần rà | 16 `:208`; LD `01:40` | **Chưa tới** | P-G25 (#1726), P-F60 |

## Phát hiện

### MD-352 · 🟠 · Bản dịch cả bộ có sẵn ở tệp chỉ nhập được thành Chương mới, không vào được đúng Chương gốc

- **Tài liệu muốn:** «nhận lại bản biên tập, cần nhận đúng chương và phiên bản» (LD `01:103`). «Có ca thật gửi biên tập hoặc dịch và nhận lại bản khác phiên bản… nhập lại được bản biên tập trong phạm vi hỗ trợ» (13 `:204`). Đánh dấu một bản thảo có sẵn là bản dịch ở mức Cơ bản (09 `:1228`).
- **Hiện đang:** ba phần không nối nhau.
  - Nhập tệp luôn tạo Chương mới: đích chỉ có «Truyện mới», «Quyển mới», «Cuối Truyện», một Quyển (P-F66 `:40`; P-G35 `:42`). Nhập vào Truyện có sẵn thì lấy ngôn ngữ của Truyện, và hộp ẩn ô ngôn ngữ (P-G35 `:61`; P-F66 `:46`), nên bản tiếng Anh còn bị ghi là tiếng Việt.
  - «Đánh dấu là bản dịch…» chỉ nhận bản thảo rời (`m10_tr/comparison.rs:166`). Ca tạm: Chương tiếng Anh không có trong danh sách đó. Trên `main`, gọi thẳng lệnh thì lõi vẫn gắn, để Chương vừa là Chương 2 vừa là bản dịch của Chương 1; #1726 đã chặn, đúng với Bất biến 1 của P-G25. Từ đó Chương đã nhập không còn đường nào thành bản dịch.
  - P-E35 `:55` để «nhập bản dịch trả về» ngoài miền. Không phiếu nào nhận.
- **Tác giả gặp gì:** người có bản tiếng Anh của 40 Chương trong một tệp Word chuyển sang Lilikan để rà song song. Nhập tệp vào Truyện thì được Chương 41 đến 80, cộng vào độ dài Truyện. Bỏ lượt nhập, làm lại bằng tay: mỗi Chương mở menu, tạo bản dịch, chọn ngôn ngữ, rồi chép và dán, khoảng sáu lần bấm và một lần dán, bốn mươi lượt. Người dịch gửi trả 10 Chương cũng vậy.
- **Đề xuất nhỏ nhất:** hộp Nhập thêm đích «Bản dịch của Truyện này…» với ô ngôn ngữ. Bản xem trước ghép từng mục trong tệp với một Chương theo số, đổi hay bỏ được từng cặp. Chương đã có bản dịch cùng ngôn ngữ thì mặc định bỏ qua và nêu tên. Ghi bằng đường tạo bản dịch sẵn có, một lượt, bỏ được cả lượt. Trước khi có phần này, P-F66 nên nói một câu ở đích «Truyện có sẵn»: «Tệp thành Chương mới. Chưa nhập được bản dịch vào Chương đang có.»
- **Phiếu hoặc bảng phải đổi:** phiếu mới sau P-G25, P-G35, P-F66; một câu ở P-F66. #1797 vừa bắt đầu: nên để phần ghi nhận «đích» thành một kiểu mở rộng được, chưa cần làm thêm.
- **Ai quyết:** chủ dự án chốt có làm và lúc nào (câu 1 dưới đây); TL phần còn lại.

### MD-353 · 🟠 · Lỡ gõ một chữ rồi xóa ở bản gốc thì bản dịch thành «Cần rà», dù chữ y như cũ

- **Tài liệu muốn:** «**Cần rà** xét chênh lệch với mốc nguồn thực sự đã chọn» (09 `:1255`); «So sánh phiên bản nguồn dựa trên chênh lệch của nguồn» (09 `:1271`). P-M25 `:26`: báo khi bản nguồn «đã có nội dung mới sau mốc đã dịch».
- **Hiện đang:** lõi so **mã mốc**, không so nội dung (`comparison.rs:221`). Tự lưu chạy sau 1,5 giây ngừng gõ (`tham_so_mac_dinh.toml:8`), nên gõ nhầm, ngừng, rồi xóa là ra hai mốc mới. Ca tạm: «Hạnh ngồi xuống mạn đò.» thêm chữ «k», lưu, xóa «k», lưu: khóa nội dung trùng với mốc đã gắn, trạng thái vẫn là `NeedsReview`. Sau một lượt rà cũng vậy. Phía bản dịch: gõ rồi xóa thì cờ «đã sửa sau lần rà» bật.
  #1726 mang theo cách so này cho danh sách Chương (`story_status.rs:50`), trong khi nhánh «bản gốc đã có phiên bản mới» ở ngay dưới (`:52`) lại so nội dung.
- **Tác giả gặp gì:** đã rà đủ 40 Chương, mở bản gốc đọc lại cho kỳ đăng, lỡ tay vài lần. Danh sách báo «Cần rà» ở những Chương không đổi chữ nào. Bấm «Xem chỗ đã đổi» (P-F59 ca A) thì So sánh không có chỗ khác. Gặp vài lần là thôi tin dấu này, và bỏ qua cả lần báo đúng.
- **Đề xuất nhỏ nhất:** so `content_key` của mốc đang so với đầu hiện tại, ở cả khung và danh sách, cho cả hai phía. Cột này có sẵn; Tiến độ và P-A85 đã so theo cách đó. Mốc đã gắn, mốc đã rà giữ nguyên.
- **Phiếu hoặc bảng phải đổi:** P-G25 thêm một ca (đang mở ở #1726, đúng thư mục `m10_tr/`): «gõ rồi xóa, chữ như cũ: không đổi trạng thái».
- **Ai quyết:** TL.

### MD-354 · 🟠 · Dịch sang truyện thứ hai của một bộ thì bảng Thuật ngữ trống, phải gõ lại từ đầu

- **Tài liệu muốn:** bản dịch «cần ghi tên riêng và quyết định dịch», bộ nhiều quyển cần tra xuyên quyển (LD `01:77`); rủi ro của bản dịch là «lệch… thuật ngữ» (LD `01:40`). Phần tiếp, ngoại truyện là tác phẩm riêng, «cùng thế giới, tiếp nối nhân vật» (02 `:39`). «Wiki giữ một hồ sơ cho cùng một thực thể… và thuật ngữ theo ngôn ngữ» (09 `:1275`).
- **Hiện đang:** thuật ngữ thuộc từng Truyện (`m10_tr/terms.rs:511`). Ca tạm: thêm «Kiếm Tâm → Heart Sword» kèm ghi chú ở Truyện một, Truyện hai có 0 mục. Không có nhập, xuất hay chép bảng (P-E12 `:99`); #1788 cũng không.
  Hồ sơ Dùng chung, đúng chỗ để nhân vật đi qua nhiều truyện, lại không gắn được thuật ngữ (`terms.rs:297`). Nó không có trong nhóm «Chưa có tên đích» (`terms.rs:701`), và P-F76 `:81` ẩn «Tên theo ngôn ngữ» ở đó. Nên app cũng không nhắc là nhân vật chính chưa có tên tiếng Anh.
- **Tác giả gặp gì:** dịch xong phần một với 60 thuật ngữ, có ghi chú lúc nào dùng cách nào. Sang phần hai: bảng trống. Gõ lại từng mục, hoặc dịch theo trí nhớ, rồi «Windward Wharf» ở phần một thành «Windy Wharf» ở phần hai.
- **Đề xuất nhỏ nhất:** «Lấy từ Truyện khác…» ở bảng Thuật ngữ, theo đúng khuôn lịch đã nhận ở P-F96 ca 6 (MD-327): chọn Truyện, **chép** các mục Đã duyệt của cặp ngôn ngữ đang xem, giữ ghi chú; mục đã có tên gốc trùng thì bỏ qua và nêu tên; một Hoàn tác. Hai bảng về sau riêng nhau. Gắn thuật ngữ vào hồ sơ Dùng chung để sau beta, cùng câu 27 của Kế hoạch đợt 5 và 6.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S sau P-F76 (một lệnh lõi ở `m10_tr/`, một mục ở màn). Không nên thêm vào #1788 đang làm.
- **Ai quyết:** TL.

### MD-355 · 🟡 · Bản dịch sửa tiếp sau lần rà thì danh sách Chương vẫn ghi «Đã rà»

- **Tài liệu muốn:** «Khi bản dịch đã rà bị sửa, ghi rõ phần dịch nào đã thay đổi sau lượt rà» (09 `:1271`); «Xem thay đổi ở nguồn **hoặc bản dịch** kể từ lượt rà» (16 `:207`).
- **Hiện đang:** lõi biết điều này (`translation_changed`, `comparison.rs:28`), và khung sẽ ghi «bản dịch đã sửa sau lần rà» (P-B50 ca 13). Lượt đọc cả Truyện thì bỏ mất: `tr_story_status` có năm trạng thái và hai cờ, không có cờ này (P-G25 `:77`; `types.rs:336` ở #1726), nên cột của P-F60 `:29` ghi «Đã rà». «Xem chỗ đã đổi» ở P-F59 `:32` chỉ so bản gốc.
- **Tác giả gặp gì:** rà xong 40 Chương, đổi một cách dịch, sửa tới Chương 11 thì nghỉ. Tuần sau mở danh sách: cả 40 đều «Đã rà». Không biết mình đã sửa những Chương nào và dừng ở đâu, phải mở từng Chương.
- **Đề xuất nhỏ nhất:** `tr_story_status` trả thêm cờ `translation_changed`; ô ở cột ghi «Đã rà · đã sửa sau đó». Dòng trạng thái ở khung có thêm «Xem chỗ đã sửa», mở cùng màn So sánh với hai mốc của bản dịch.
- **Phiếu hoặc bảng phải đổi:** P-G25 `:77` (thêm khi #1726 còn mở, để khỏi đổi kiểu sau); P-F60 ca 1; P-F59 ca A.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Mới: có cho nhập bản dịch có sẵn vào đúng các Chương đang có không, và lúc nào?** Nay tệp nhập vào luôn thành Chương mới (MD-352). **Đề xuất:** có, sau beta và trước bản bán đầu, cùng nhịp với xuất Word. Trong beta thì hộp Nhập nói rõ là chưa làm được.
2. **Còn chờ từ 30/12 (Kế hoạch đợt 5 và 6, câu 16): bản đầu có xuất được cả Truyện theo bản dịch không?** **Đề xuất:** có, ô «Ngôn ngữ» ở hộp Xuất; Chương chưa dịch thì nêu tên và bỏ qua.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-126 🔴 | **Còn, một nửa.** Lõi xong từ 31/12. Chưa có lối bấm: P-F05 chờ P-C44, P-F58 chờ P-G25 |
| MD-127 | Đang làm: #1726, nháp, chờ #1652 |
| MD-128 | Còn. P-F59, chờ P-F58 và P-F46 |
| MD-129, MD-130, MD-258 | Còn. P-F60, chờ P-F59 và P-F76 |
| MD-131, MD-257 | Còn. P-E35, chờ P-F58 |
| MD-132 | Ở Kế hoạch đợt 6, «M10 bước 2» |
| MD-253 | Đang làm: #1724 đổi cả vùng viết lẫn cột Kiểm tra sang ngôn ngữ của tài liệu. Chưa vào `main` |
| MD-254 | Đang làm: `has_text` đã có ở #1726; cột ở P-F60 |
| MD-255 | Còn. P-F05 ca 7a, chờ P-C44 |
| MD-256 | Đang làm: P-F87 đã gộp vào P-F76 Phần 2, #1788 |

Câu 15 (thuật ngữ tự gõ có cần duyệt lại) đã chốt 31/12 16:06 và có ở #1788. Đã có nơi nhận nên không ghi lại: nhập gói khi bản dịch đổi chỗ (P-G25 ca 11, #1652); chia Chương và chuyển đoạn khi Chương có bản dịch (P-A99 ca 9, P-G45 ca 10); xuất khi khung đang ghi là bản dịch (P-G52 ca 10).
