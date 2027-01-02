# Đối chiếu mục đích · Ai biết gì, ai nói dối, chỗ lộ bí mật · 2027-01-02 07:16

- **Tạo lúc** 2027-01-02 07:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; ba lượt trước là [30/12 3:14](../2026-12-30/0314-menh-de.md), [31/12 4:13](../2026-12-31/0413-menh-de.md) và [01/01 5:16](../2027-01-01/0516-menh-de.md).
- **Main** 972758871bd311b91a0dd5af95a8fd46ae3dd8cc · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5 · **Màn thật** ở PR #1878 (P-E42), commit c0b05e7056f9b7fba7f7f472aa9522dca51b052b, chưa gộp
- **Tóm tắt** Màn thật đã chạy được từ đầu tới cuối. Chỗ lệch nặng nhất: đang viết cảnh 3.1 mà hộp «Thêm lượt» chọn sẵn Chương 1, nên lời nói dối bị ghi sai chỗ. 0 🔴, 4 🟠, 1 🟡, không có câu hỏi.

**Cách kiểm.** Lần đầu thử được màn nối lệnh: chạy bản của #1878 với cầu mẫu, Chromium 1440x900, dữ liệu tự tạo. Lõi: đọc mã và đọc ca thử có sẵn (như `profile_answer_keeps_its_link_and_text`); lượt này không chạy lại được trước khi nộp, vì biên dịch bộ thử một lần hết bộ nhớ, lần sau quá lâu. Mã lõi của Mệnh đề không đổi luật từ lượt trước, chỉ thêm phần chia Chương và bản riêng.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; chỉ bàn phím; 1.100 px. P-F34, P-E51, P-G54, P-K28 chưa có mã, mới đọc chữ. #1878 đang duyệt vòng 2 nên còn có thể đổi.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, ghi dần khi viết (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS»), và người dựng thế giới khi chưa có Chương nào (HS `:94`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết cảnh 3.1, ghi «Lan nói dối Bác Ba» vào câu hỏi đã có | 14 thao tác; ghi vào Chương 1 | Có (MD-407) |
| Đang viết Chương 1, danh sách ghi Lan «?», rồi mở câu hỏi đó | Trang mở ở «Tại Chương 11», Lan «Biết» | Có (MD-407) |
| Câu hỏi có hai hung thủ, bấm «Đổi đáp án cuối» | Còn một hung thủ; bấm người thứ hai thì không có gì xảy ra | Có (MD-408) |
| Lấy đáp án từ Wiki, rồi đổi tên hồ sơ | Đáp án vẫn mang tên cũ, không có chỗ sửa | Có (MD-409) |
| Tạo nhầm câu hỏi, thông báo đã tắt, muốn bỏ đi | Không có lối nào | Có (MD-410) |
| Truyện chưa có Chương, ghi bí mật của thế giới | Hộp để chỗ bắt đầu trống mà vẫn cho lưu | Có (MD-411) |

## Mong muốn và hiện trạng

Nguồn đọc lại trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» ở `docs/hien-hanh/`; «A8» ở `docs/thiet-ke/van-ban/`. «#1878» là mã ở PR đó, tên tệp trong `app/src/lib/features/propositions/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả truyện dài, khi viết một Chương, cần hỏi «ai biết bí mật ở Chương này» để nhân vật không nói điều chưa biết | LD `01:128`, `06:54` | Danh sách **đạt** («Tính tới» đúng Chương đang viết); trang một câu hỏi thì **sai chỗ**; hồi tưởng **chưa tới** (P-K28) | MD-407 |
| 2 | Người viết theo mạch cần ghi dần khi viết, không ngắt mạch | HS `:90`, `:120`; LD `01:120` | **Đạt một phần** | MD-407; ghi lùi về trước ở P-F34 hàng 13 |
| 3 | Tác giả cần ghi lời nói dối, hiểu lầm: ai nói, ai nghe, ai tin | 02 `:146`, `:150` | **Đạt** với ba loại việc; năm loại còn lại **chưa tới** (P-F34) | Bảng ra đúng «Biết», «Tin sai» |
| 4 | Người viết trinh thám cần câu hỏi có nhiều đáp án đúng, và theo từng người nghi ai, loại ai | 09 `:997`; LD `01:77`; 02 `:147` | **Đạt một phần**: tạo được, sửa về sau thì mất; nghi, loại nhiều người **chưa tới** (P-G54) | MD-408 |
| 5 | Tác giả cần đáp án là hồ sơ thì đi theo hồ sơ, để tra từ nhân vật ra bí mật của họ | 09 `:1005`, `:1007` | **Sai** ở màn; lõi đã làm được | MD-409 |
| 6 | Tác giả cần cất mục không còn dùng và lấy lại được | 09 `:193` | Cất: **thiếu**. Lấy lại: **đạt** ở #1878 | MD-410 |
| 7 | Người dựng thế giới cần ghi điều ai biết trước khi có Chương, Timeline | HS `:94`; 09 `:1005`; A8 `:118` | **Chưa tới** (P-E51), còn một kẽ | MD-411 |

## Phát hiện

### MD-407 · 🟠 · Đang viết Chương 14 mà việc mới ghi vào chỗ của lượt cuối

- **Tài liệu muốn:** «Chọn mốc trong Soạn thảo có thể lấy từ cảnh đang mở» (09 `:1045`); tra «đúng theo vị trí trong truyện mà vẫn giữ nhịp viết» (LD `06:54`). P-E42 đã làm đúng vậy cho câu hỏi mới: «Đang viết cảnh 20.4… cảnh bắt đầu là 20.4».
- **Hiện đang:** hộp «Thêm lượt» chọn sẵn cảnh của lượt cuối, chưa có lượt thì chỗ bắt đầu (#1878 `TurnDialog.svelte:65`), không nhìn con trỏ. Đã thử, con trỏ ở cảnh 3.1: hộp Thêm mệnh đề chọn sẵn «3.1», hộp Thêm lượt của câu hỏi cũ chọn sẵn «Chương 1». Điền người nói, người nghe, đáp án rồi lưu: «Đã thêm lượt ở Chương 1».
- **Cùng gốc:** trang câu hỏi mở ở lượt cuối (`PropositionDetail.svelte:98`), trong khi danh sách tính tới Chương đang viết. Đang viết Chương 1, hàng ghi Lan «?»; bấm Mở thì cột đứng yên là «Tại Chương 11», Lan «Biết».
- **Tác giả gặp gì:** viết tới Chương 14, mở câu hỏi có lượt cuối ở Chương 9, ghi «Lan nói dối Bác Ba». Bảng ghi Bác Ba tin sai từ Chương 9. Viết lại Chương 10 thì app bảo Bác Ba đã bị lừa, dù chưa. Không có gì báo ngoài một thông báo thoáng qua.
- **Đề xuất nhỏ nhất:** hộp Thêm lượt chọn sẵn cảnh có con trỏ, cùng nguồn `startPlace` mà hộp Thêm mệnh đề đang dùng; chỗ đó đứng trước chỗ bắt đầu, hoặc mở từ nơi khác, thì mới theo lượt cuối. Trang câu hỏi mở ở cột cuối cùng không quá «Tính tới»; các cột sau vẫn hiện.
- **Phiếu hoặc bảng phải đổi:** P-F34, thêm một hàng. #1878 còn vòng sửa thì làm luôn ở đó.
- **Ai quyết:** TL.

### MD-408 · 🟠 · Hai hung thủ: chạm vào «Đổi đáp án cuối» là mất một người, và không thêm được người thứ hai

- **Tài liệu muốn:** «một hoặc nhiều đáp án cuối» (09 `:997`). Chủ dự án chốt 31/12 câu hỏi có hai hung thủ (P-G54).
- **Hiện đang:** lúc tạo đánh dấu được nhiều. Trang chi tiết chỉ có nút chọn một, gửi đúng một đáp án (#1878 `LivePropositions.svelte:492`), dù lệnh `prop_answer_final_set` nhận cả tập. Đã thử với «Dì Tư, Chú Năm»: bấm «Chú Năm» thì không có gì xảy ra; bấm «Bác Ba» thì chỉ còn «Bác Ba». Cũng không bỏ chọn hết được để về «chưa chốt».
- **Chưa phiếu nào nhận:** P-F34 hàng 1 thêm đáp án nhưng không nói đánh dấu đáp án cuối. P-G54 `:100` ghi «Không làm: Đổi cách nhập đáp án», nên ca 6 của chính phiếu đó (một thành hai) không có lối trên màn.
- **Tác giả gặp gì:** tới Chương 30 mới nghĩ ra Chú Năm tiếp tay. Thêm đáp án rồi bấm chọn thì Dì Tư thôi là hung thủ, và ai đã nghe nói đúng về Dì Tư bị chuyển thành «Tin sai». Muốn có hai hung thủ phải tạo lại câu hỏi và nhập lại mọi lượt.
- **Đề xuất nhỏ nhất:** mỗi đáp án ở trang chi tiết có ô vuông như hộp Thêm mệnh đề, bấm để thêm hoặc bỏ dấu, gửi cả tập; bỏ hết là «Tác giả chưa chọn». Bỏ nút «Đổi đáp án cuối».
- **Phiếu hoặc bảng phải đổi:** P-F34 hàng 1 (làm trước P-G54); A8 mục 1 vẽ nút chọn một nên ghi Chỗ lệch bản sao.
- **Ai quyết:** TL.

### MD-409 · 🟠 · Đáp án lấy từ Wiki không nối với hồ sơ, và không sửa chữ được

- **Tài liệu muốn:** «Đáp án có thể lấy từ hồ sơ Wiki và giữ liên kết tới hồ sơ đó» (09 `:1007`).
- **Hiện đang:** nút «Từ Wiki» chỉ chép tên (#1878 `NewPropositionDialog.svelte:273`) và màn gửi mỗi chữ (`LivePropositions.svelte:404`). Lõi và lệnh đã nhận `profile_id` (`PropNewAnswer`), kho có cột `answer_profile_id`. Đã thử: chọn Dì Tư từ Wiki, lệnh gửi `{"text":"Dì Tư"}`; đổi tên hồ sơ thành «Dì Sáu» thì đáp án vẫn «Dì Tư», còn ô Người nói ghi «Dì Sáu».
- **Sửa tay cũng không được:** lệnh `prop_answer_revise` có từ P-E41 nhưng chưa màn hay phiếu nào gọi. Bỏ đáp án thì bị từ chối khi đã có lượt nhắc tới.
- **Tác giả gặp gì:** đổi tên nhân vật giữa chừng, việc mà P-F21 làm riêng một phiếu. Bản văn đổi theo, còn mọi câu hỏi vẫn ghi tên cũ, một trang có cả hai tên. Từ hồ sơ Dì Sáu cũng không ra «Ai giết ông Bảy?», vì nơi đọc khác tìm theo ID (P-M92 `:42`), và gộp hồ sơ thì bỏ sót đáp án (P-M65). Câu hỏi đã tạo sẽ không tự có liên kết về sau, nên sửa càng muộn càng nhiều câu thiếu.
- **Đề xuất nhỏ nhất:** đáp án chọn từ Wiki gửi `profile_id`. Ở trang chi tiết, đáp án có «Sửa chữ…» gọi `prop_answer_revise`; tên hồ sơ đã khác chữ của đáp án thì hiện «Hồ sơ nay là Dì Sáu · Đổi theo». Giữ luật P-M41 ca 15: app không tự đổi chữ.
- **Phiếu hoặc bảng phải đổi:** gửi `profile_id` nên vào #1878 hoặc phiếu gộp ngay sau; phần sửa chữ vào P-F34.
- **Ai quyết:** TL.

### MD-410 · 🟠 · Tạo nhầm câu hỏi thì không cất được

- **Tài liệu muốn:** «Lưu trữ và khôi phục mọi loại mục» (09 `:193`).
- **Hiện đang:** lệnh `prop_archive` chỉ được gọi từ nút Hoàn tác ngay sau khi tạo (#1878 `LivePropositions.svelte:434`) và khi hoàn tác một lần khôi phục. Đã liệt kê mọi nút ở danh sách và trang chi tiết: không có «Lưu trữ». Trang Lưu trữ thì đã có nút Khôi phục cho mệnh đề, nên có lối ra mà không có lối vào. P-E42, P-F34, P-E51, P-G54 không phiếu nào nhắc.
- **Tác giả gặp gì:** bỏ một tuyến phụ, còn lại sáu câu hỏi của tuyến đó. Chỉ có thể đóng «Hết liên quan», và chúng vẫn nằm trong danh sách «mọi mệnh đề». Tạo lại câu cùng chữ thì bị chặn vì trùng.
- **Đề xuất nhỏ nhất:** ⋯ ở hàng và ở trang chi tiết có «Lưu trữ», kèm Hoàn tác bằng `prop_restore`. Hai lệnh đã có.
- **Phiếu hoặc bảng phải đổi:** P-F34, thêm một hàng.
- **Ai quyết:** TL.

### MD-411 · 🟡 · Chưa có Chương nào thì chỗ bắt đầu để trống mà vẫn cho lưu

- **Tài liệu muốn:** người dựng thế giới «Có thể chưa có một chương nào» (HS `:94`); «Bắt đầu ở Nền: ghi điều nhân vật đã biết từ trước truyện» (A8 `:118`).
- **Hiện đang:** Truyện mới chỉ có một bản thảo, mở tab Mệnh đề: «Cảnh bắt đầu: Chưa chọn», không có gì để chọn, nút Tạo vẫn sáng. Cầu mẫu nhận và ghi «Bắt đầu ở Ngụ ý từ mệnh đề khác». Lõi thật thì từ chối `input.invalid` (`m06_prop/commands/values.rs`, `PropPlace::parse`), nên màn mẫu che lỗi này. P-E51 `:36` thêm lựa chọn «Trước truyện», nhưng không nói chọn sẵn khi chưa có Chương.
- **Tác giả gặp gì:** ghi «Ai thật sự là vua?» cùng đáp án, bấm Tạo, và (suy từ mã, chưa thử với lõi thật) nhận «Có thông tin chưa hợp lệ. Xem lại các trường được đánh dấu.» mà không ô nào được đánh dấu.
- **Đề xuất nhỏ nhất:** P-E51 thêm một ca: chưa có Chương thì «Trước truyện» chọn sẵn, ở cả hộp tạo lẫn hộp Thêm lượt. Trước khi P-E51 gộp, nút Tạo mờ kèm «Truyện chưa có Chương nào». Cầu mẫu từ chối chỗ trống như lõi.
- **Phiếu hoặc bảng phải đổi:** P-E51.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-73 | Lõi đã sửa; #1878 cho thêm nhiều việc vào một chỗ |
| MD-75 | Ô «Tính tới» đã có ở #1878 và mặc định đúng Chương đang viết; trang chi tiết còn lệch, MD-407 |
| MD-156 | Hộp cất Chương, cất Quyển có «Ẩn luôn các lượt này» ở #1878; chờ gộp |
| MD-74, 76 đến 79, 81, 227, 231, 329 | Còn, P-F34 đã ghi đủ. Riêng 77: còn thiếu đánh dấu đáp án cuối, MD-408 |
| MD-228 | Còn, P-F34 hàng 11. #1878 đã có nút «Chọn cảnh…» ở từng cột gắn cả Chương |
| MD-80 | Còn, P-E51 Phần 2 |
| MD-82 | Còn, Kế hoạch đợt 6 |
| MD-229 | Còn, P-A99, P-G45 |
| MD-230, 330 | Còn, P-G54 ca 1 đến 13. Đường nhập hai đáp án cuối về sau: MD-408 |
| MD-287 | Còn, P-F62 hàng 3b |
| MD-331 | Còn: dấu báo ở P-F34 hàng 14, luật ở P-K28 (sau beta) |

**Đường găng:** P-F34, P-E51, P-G54 đều chờ P-E42 (#1878). Trước khi #1878 gộp, tác giả chưa dùng được phần nào của Mệnh đề trong app thật.
