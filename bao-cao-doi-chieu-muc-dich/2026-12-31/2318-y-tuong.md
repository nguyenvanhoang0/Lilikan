# Đối chiếu mục đích · Ghi ý không cắt mạch viết, tìm lại và dùng được ý · 2026-12-31 23:18

- **Tạo lúc** 2026-12-31 23:18 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [30/12 22:17](../2026-12-30/2217-y-tuong.md).
- **Main** 94ce9acbcfc4433940f13e08175c1c81aef38dfa · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Ghi ý nay gõ được ngay, lỡ Esc không mất chữ, mở được ngoài Soạn thảo (MD-23, MD-24, MD-28 đã sửa). Chỗ lệch nặng nhất: ghi một ý lúc viết nháp rời thì nháp đó không đưa vào Truyện được nữa, và gỡ ý ra như app bảo cũng không được. 1 🔴, 2 🟠, 1 🟡, không có câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Luật dời bản thảo và tạo Chương chạy trên lõi thật (Linux) bằng một ca thử tạm, trong bản sao ngoài repo.

**Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI, kho nhiều ý, các PR chưa gộp. Câu từ chối ở MD-304 là câu của lõi thật, trên màn thì phải giả lỗi mới thấy: bộ lệnh mẫu cho dời, khác lõi.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, bắt đầu từ nháp rời (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người dựng thế giới, có cảnh trước khi viết (HS `:94`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Ở trang Truyện, ghi ý, lỡ Esc, mở lại, lưu | Ctrl+Shift+I, gõ, Esc, Ctrl+Shift+I, Ctrl+Enter | Không: chữ còn, có dòng «Đoạn ghi dở lúc trước» |
| Viết nháp rời, ghi một ý, đưa nháp vào Truyện | ⋯, «Dời vào Truyện…», chọn Truyện, «Tiếp», «Dời vào Truyện» | Có: lõi từ chối, không có lối ra (MD-304) |
| Bản thảo có ý thành Chương, mở cột Ý tưởng | thêm 3 lần bấm | Có: cột ghi «Chưa có ý gắn với Chương này» (MD-305) |
| Gắn ý vào một cảnh, sau đó viết Chương có cảnh ấy | 5 lần bấm để gắn | Có: cột Ý tưởng và cột Timeline đều không nhắc tới ý (MD-306) |
| Tìm lại ý bằng «thư ông Sáu» | gõ | Có: «Không có mục khớp» (MD-25, P-G02) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «00», «05», «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «TH» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả vừa nảy ra ý, ở bất cứ màn nào, cần ghi ngay mà không mất chữ, để không quên | LD `01:23`; 05 `:94`; 09 `:599` | **Đạt** | Đi thử; P-F11 |
| 2 | Tác giả đang viết cần ghi ý rồi gõ tiếp đúng chỗ cũ, để không đứt mạch | LD `01:31`; 16 `:224` | **Đạt** | Đi thử; P-E29 |
| 3 | Người viết theo mạch bắt đầu từ nháp rời cần đưa nháp vào Truyện sau mà ý đã gắn vẫn theo, để không phải xếp trước khi viết | 00 `:9`; LD `01:157`; 09 `:613`, `:692` | **Sai** | MD-304, MD-305 |
| 4 | Tác giả có ý rải rác cần tìm lại bằng chữ, thẻ hoặc việc đã dùng hay chưa | LD `01:24`; 09 `:590`, `:645` | **Chưa tới**: P-G02 | Đi thử lại: «lá thư» ra, «thư ông Sáu» không ra |
| 5 | Tác giả cần đọc trọn ý ngay lúc viết và ghi là đã dùng, để không dùng trùng | 05 `:12`; 09 `:668` | **Chưa tới**: P-F45 hàng 17 | Thẻ vẫn chỉ có tên và một dòng |
| 6 | Người dựng thế giới cần để dành một ý cho một cảnh rồi gặp lại nó khi viết cảnh đó | 09 `:582`, `:677` | **Đạt một phần** | Gắn được; lúc viết không thấy: MD-306 |
| 7 | Tác giả có nhiều ý tồn cần chấm ngay trên danh sách và hoàn tác được | 09 `:595`, `:649`; TH `:279` | **Chưa tới**: P-E61 | Chờ P-T25 |

## Phát hiện

### MD-304 · 🔴 · Nháp rời đã ghi một ý thì không đưa vào Truyện được nữa, gỡ ý ra cũng không được

- **Tài liệu muốn:** «Khi ý tưởng vừa xuất hiện, tác giả có thể bắt đầu một bản thảo mới, rồi đặt tên hoặc đưa vào truyện sau» (00 `:9`). «Bản thảo rời được chuyển vào truyện: liên kết theo định danh vẫn trỏ tới cùng bản thảo» (09 `:613`). Điều kiện đạt của bước 2: «Chuyển A vào truyện vẫn giữ ID và lịch sử sử dụng» (09 `:692`).
- **Hiện đang:**
  - Ghi ý trong Soạn thảo thì ô «Gắn vào bản thảo» được đánh dấu sẵn, nên chỉ một lần Ctrl+Shift+I là nháp có ý gắn vào.
  - Lõi từ chối dời mọi bản thảo còn dữ liệu của mô-đun (`crates/lilikan-core/src/foundation/n2_library/draft_move.rs:190`, `draft_moves.rs:385`). Chạy trên lõi thật: nháp không có ý thì dời được; nháp có một ý thì `conflict.state`, `m01_idea`, `in_use`, cả lệnh dời một lẫn lệnh dời nhiều.
  - Màn báo «Bản thảo còn gắn với Ý tưởng nên chưa dời được. Gỡ phần đó trước rồi thử lại.» (`app/src/lib/i18n/vi.json:240`). **Gỡ rồi vẫn bị từ chối:** lượt đã gỡ còn dòng để giữ lịch sử, và phép kiểm đếm cả dòng đó (`crates/lilikan-core/src/contracts/doc_references.rs`, hàm `module_references`). Cho ý vào Lưu trữ cũng vậy. Cả ba đã thử.
  - Bước xem trước ngay trước đó lại hứa «Giữ nguyên ID, lịch sử và liên kết» (`vi.json:231`).
  - Bộ lệnh mẫu cho dời, nên ca thử trên màn không bắt được.
- **Vì sao lọt:** P-A52 `:36` (22/12) chọn chưa chuyển dữ liệu mô-đun, «để phiếu sau», khi chưa có lối ghi ý nào trong nháp. Từ P-E29 (30/12) ý tự gắn, còn phiếu sau thì chưa ai viết.
- **Phiếu đang chờ sẽ làm rộng thêm:** «Viết từ ý này» (P-F38) luôn tạo nháp có ý gắn sẵn, nên nháp nào tạo ở Thư viện cũng kẹt. P-F08 đưa 35 nháp một lượt: một nháp có ý thì cả lượt bị từ chối.
- **Tác giả gặp gì:** viết ba tháng trong một nháp rời, dọc đường ghi mười ý. Lúc quyết định đây là Chương 1 của truyện mới thì app không cho. Làm đúng lời app, gỡ từng ý, vẫn không được. Còn lại là chép chữ sang bản thảo mới, mất lịch sử, phiên bản và mọi liên kết.
- **Đề xuất nhỏ nhất:** khi dời, Ý tưởng tự chuyển các lượt dùng của bản thảo (cả lượt đã gỡ) sang Truyện nhận, trong cùng giao dịch, và cho Truyện đó dùng chung các ý của Thư viện, như lúc gắn tay. Hoàn tác thì trả lại. Khuôn điểm nối đã có ở vòng đời Quyển (`m01_idea/placement.rs`, `IdeaVolumeLifecycle`). Mô-đun khác giữ như nay. Bộ lệnh mẫu theo lõi.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ M (`n2_library/`, `m01_idea/`, `src-tauri/src/library.rs`). Nên xong trước P-F38 và P-F08, và trước bản beta.
- **Ai quyết:** TL. Đây là phần P-A52 đã để lại, không đổi chốt nào.

### MD-305 · 🟠 · Bản thảo thành Chương thì ý đã gắn biến khỏi cột của Chương đó

- **Tài liệu muốn:** như trên, 09 `:613`, `:692`; «Soạn thảo hiển thị ý đã gắn» (09 `:677`).
- **Hiện đang:** ý gắn theo mã của bản thảo, còn cột ở Chương lọc theo mã của Chương (`app/src/lib/features/idea-capture/place.ts:43`). «Tạo Chương từ bản thảo» giữ nguyên bài viết nhưng không ai nối hai mã.
  - Lõi thật, bản thảo nằm sẵn trong Truyện: trước đó lọc theo nơi đang viết ra 1 ý; thành Chương thì ra 0, dù ý vẫn còn trong Truyện.
  - Trên màn, đi từ nháp rời có một ý tới Chương 1: cột ghi «Chưa có ý gắn với Chương này.»; đổi sang «Trong Truyện này» cũng trống, vì ý của Thư viện chưa được Truyện dùng chung.
  - Gắn lại bằng tay thì ý thành hai nơi dùng cho cùng một bài: một ở bản thảo, một ở Chương.
- **Tác giả gặp gì:** viết nháp trong Truyện, ghi sáu ý để dùng ở đoạn sau. Bấm «Tạo Chương» cho gọn, mở cột thì trống trơn, câu báo nói chưa có ý nào. Người viết theo mạch đi đúng đường này với mọi Chương.
- **Đề xuất nhỏ nhất:** lọc theo một Chương thì tính cả ý gắn vào bài chính của Chương đó, và nơi dùng ấy hiện là «Chương N»; gắn lại vào Chương thì nhận lượt đang có. Không phải đổi dữ liệu, nên Hoàn tác «Tạo Chương» (P-G44) không vướng.
- **Phiếu hoặc bảng phải đổi:** cùng phiếu với MD-304, hoặc thêm một ca vào P-G02 (`san_sang`, chưa ai nhận, đã sửa đúng hàm lọc). P-A88 `:52` để ca này ngoài miền.
- **Ai quyết:** TL.

### MD-306 · 🟠 · Ý để dành cho một cảnh thì lúc viết cảnh đó không thấy đâu

- **Tài liệu muốn:** «gắn ý hoặc bản sao vào nhiều bản thảo và đặt dành cho một cảnh» (09 `:582`). «Soạn thảo hiển thị ý đã gắn. Timeline tra ý dự định» (09 `:677`). Phần theo dõi gieo và thu hoạch là Nâng cao (09 `:597`), không bàn ở đây.
- **Hiện đang:** hộp «Gắn nơi dùng» cho chọn cảnh ngay ở mức Cơ bản. Đi thử: Chương 1 có cảnh «Hạnh tìm thấy lá thư», gắn một ý vào cảnh đó. Mở lại Chương 1: cột Ý tưởng ghi «Chưa có ý gắn với Chương này.»; cột Timeline có cảnh nhưng không có dấu gì về ý. Màn Timeline không đọc Ý tưởng ở chỗ nào. Muốn gặp lại thì phải tự nhớ ra ý trước, rồi mở nó ở trang Ý tưởng.
- **Phiếu đang chờ không phủ:** P-E29 `:41` ghi đây là Chỗ lệch, P-A88 `:52` để ngoài miền. Kế hoạch đợt 5 và 6 không có dòng nào.
- **Tác giả gặp gì:** lập dàn ý mười cảnh, rải hai mươi ý vào đó. Hai tháng sau viết tới cảnh thứ bảy, cột nói không có ý nào nên viết luôn, bỏ sót đúng chi tiết đã để dành. Công gắn thành vô ích.
- **Đề xuất nhỏ nhất:** «Gắn với bản thảo này» lấy thêm ý gắn vào các cảnh có đoạn trong Chương, dòng phụ ghi «ở cảnh «Hạnh tìm thấy lá thư»». Cảnh dự kiến thì ⋯ của cảnh có «Ý đã để dành (2)», mở danh sách lọc theo cảnh; lõi đã lọc được theo một cảnh.
- **Phiếu hoặc bảng phải đổi:** phần cột đi cùng ca của MD-305; phần ⋯ của cảnh là một hàng ở phiếu Timeline kế tiếp hoặc một dòng ở Kế hoạch đợt 6. A25, A26 chưa vẽ.
- **Ai quyết:** TL.

### MD-307 · 🟡 · Truyện chưa đặt tên thành dòng trống ở trang Ý tưởng

- **Tài liệu muốn:** không bắt đặt tên trước khi viết: «rồi đặt tên hoặc đưa vào truyện sau» (00 `:9`); thước đo «công đặt tên và gán vào truyện» (LD `01:157`).
- **Hiện đang:** ô «Phạm vi» và hộp «Gắn nơi dùng» lấy thẳng tên Truyện (`app/src/lib/features/ideas/VaultIdeas.svelte:81`, `:685`). Đi thử với Truyện mới tạo: trong danh sách chọn có một dòng trống; gắn xong thì thông báo «Ý hiện ở Ý tưởng của .». Hộp «Ghi ý» và cột cạnh bản văn đã ghi đúng «Truyện chưa đặt tên».
- **Tác giả gặp gì:** có hai truyện mới chưa nghĩ ra tên, mở ô chọn thấy hai dòng trống, không biết dòng nào là gì.
- **Đề xuất nhỏ nhất:** dùng chung chữ «Truyện chưa đặt tên» ở hai chỗ đó và ở câu báo.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F45, cạnh hàng 22.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-23, MD-24 | **Đã sửa** (P-F11, #1384): đi thử, gõ được ngay, Esc rồi mở lại còn nguyên chữ |
| MD-25 | Còn. P-G02 nay sẵn sàng, chưa ai nhận |
| MD-26, MD-27 | Đã sửa từ lượt trước (P-F12) |
| MD-28 | **Đã sửa** (P-F11, #1384): đi thử ở trang Truyện, «Nơi chứa» chọn sẵn Truyện đó |
| MD-29 | Còn. P-E61 (đã nhận P-F55), chờ P-T25; bật sẵn ở Truyện mới: P-F62 hàng 17 |
| MD-195, MD-199, MD-200 | Còn. P-F45 hàng 17, 9b, 18; sẵn sàng, chưa ai nhận |
| MD-196 | Còn. P-F38 Phần 2, sẵn sàng, chưa ai nhận |
| MD-197 | Còn. P-G02 ca 7b |
| MD-198 | Còn. Kế hoạch đợt 6 |

Đã có nơi nhận nên không ghi lại: tab Ý tưởng ở trang Truyện (P-F41), đưa ý vào Wiki (P-E46), dòng danh sách in hai lần cùng một câu (P-F45 hàng 5), nháp chưa đặt tên ở ô ghi ý (P-F45 hàng 22), thông báo sau khi ghi (P-F45 hàng 12).
