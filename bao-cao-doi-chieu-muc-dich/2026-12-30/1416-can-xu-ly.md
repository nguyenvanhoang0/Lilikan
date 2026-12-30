# Đối chiếu mục đích · Cần xử lý: nhắc đúng việc, không thành danh sách nợ · 2026-12-30 14:16

- **Tạo lúc** 2026-12-30 14:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 9627829862cce954ffe84f049d043e4c50685d50 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: sửa một chữ trong cảnh là cảnh mất chỗ gắn và sinh một việc; Hoàn tác không trả lại, app cũng chưa có chỗ gắn lại. 1 🔴, 6 🟠, 1 🟡, 1 câu hỏi.

**Cách kiểm.** Lõi thật (Linux), gọi đúng các lệnh của app qua bộ thử của `src-tauri`, trong một bản sao tạm ngoài repo. Màn Cần xử lý chạy trên `main`, Chromium 1440x900, với tám việc đặt sẵn theo dạng lõi ghi.

**Chưa kiểm:** cửa sổ Tauri; Windows; 1100x900 và các chủ đề khác (việc của prompt A). Ctrl+Z thử bằng cách lưu lại đúng chữ cũ với đúng ID đoạn, chưa bấm trong app. Việc của Dữ kiện, Mệnh đề, Xóa hồ sơ chỉ xem cách hiện, vì màn của chúng chưa nối hoặc chưa có lệnh.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không chia cảnh; người dựng dàn ý, có chia cảnh, gắn giờ và ghi dữ kiện theo Chương.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Viết không chia cảnh, không gắn giờ | Không có việc nào; thanh trạng thái không hiện mục này | Không |
| Biên tập câu chữ ở sáu cảnh, mỗi cảnh một từ | Sáu việc «Cần gắn lại đoạn cho cảnh» | Có (MD-157) |
| Mở việc đó để gắn lại | Chỉ có Bỏ qua và Đánh dấu xong | Có (MD-158) |
| Dời Chương, xem ba dữ kiện của Hạnh bị ảnh hưởng | Ba hàng giống hệt nhau, không có nút mở | Có (MD-159, MD-160) |
| Gắn giờ cho một cảnh trong 60 cảnh | 58 việc «Cảnh còn thiếu giờ» | Có (Câu hỏi 1) |
| Đánh dấu xong 29 việc, rồi dời một Chương khác | Cả 29 việc mở lại | Có (MD-161) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09», «16», «17» là tệp cùng số ở `docs/hien-hanh/` (17 là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu); «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Hướng xử lý», «Tổng hợp» là hai tệp cùng tên đề ngày 20/11.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả sửa hay dời một cảnh cần biết đúng những chỗ bị ảnh hưởng và vì sao, để sửa cho khớp | LD `06:46`, `01:160`; 09 `:886` | **Đạt một phần** | Lõi tìm đúng chỗ và biết lý do. Màn không nói: MD-159, MD-162 |
| 2 | Tác giả chỉ sửa câu chữ cần app giữ yên các chỗ gắn, để không bị báo hàng loạt | Tổng hợp `:52`–`:59`; LD `01:160` | **Sai** | MD-157 |
| 3 | Tác giả đang viết cần app ghi việc vào một chỗ và để viết tiếp, để không đứt mạch | Hồ sơ `:193`, `:197`; 09 `:886` | **Đạt** | Không hộp nào chặn; mục ở thanh trạng thái tắt được |
| 4 | Tác giả lúc rà cần mở từ một việc tới đúng căn cứ và đúng lệnh sửa, để làm xong rồi quay lại | 16 `:125`; Hướng xử lý `:126`; 09 `:407` | **Đạt một phần** | Mở được bản thảo, Chương, Quyển. Còn lại: MD-158, MD-160 |
| 5 | Tác giả cố ý làm khác cần bỏ qua một lần, có ghi lý do, để không bị nhắc lại | Hồ sơ `:256`; LD `01:34`, `:160` | **Đạt một phần** | «Bỏ qua» giữ được qua lượt dời Chương. MD-161, MD-164 |
| 6 | Tác giả truyện dài, hay quay lại sau lúc nghỉ, cần lọc việc theo Quyển và thấy các câu hỏi còn mở, để biết làm gì trước | 16 `:73`, `:125`; LD `01:69`; Hồ sơ `:120` | **Thiếu** | MD-162, MD-163 |
| 7 | Tác giả xử lý xong ở nguồn thì việc tự rời danh sách, không nhân đôi, để khỏi phải dọn | 09 `:861` | **Đạt một phần** | Giờ và dữ kiện tự đóng (đã đọc ca thử). Chỗ gắn của cảnh thì không: MD-157 |

## Phát hiện

### MD-157 · 🔴 · Sửa một chữ trong cảnh là cảnh mất chỗ gắn; Hoàn tác cũng không trả lại

- **Tài liệu muốn:** «Không tự động gỡ neo chỉ vì đoạn chứa cảnh vừa được sửa» và «Việc sửa câu chữ bình thường không được tạo hàng loạt cảnh báo neo hỏng» (Tổng hợp `:56`, `:59`, đã chốt). 17 `:311`: dò bằng bản đồ chỉnh sửa và ID đoạn trước, rồi «so dấu vùng hoặc hai biên câu».
- **Hiện đang:** lõi giữ nguyên văn cả cảnh làm dấu (`n3_editor/anchor.rs:355`) và tìm lại đúng nguyên văn đó khi lưu. Trong cảnh khác một chữ là không thấy nữa (`anchor/scan/edit.rs:102`). P-A47 `:45` (ca 4) ghi đúng cách này; P-A79 `:85` để «chữ bên trong neo bị sửa» ở ngoài miền. Chưa phiếu nào nhận.
- **Đã thử trên lõi,** với cảnh một đoạn và cảnh ba đoạn, kết quả như nhau:

| Thao tác, rồi lưu | Chỗ gắn của cảnh |
|---|---|
| Sửa đoạn ngoài cảnh; viết thêm sau chữ cuối của cảnh | Còn |
| Đổi «chưa sáng» thành «chưa rạng»; sửa một chữ cái | **Mất**, một việc mới |
| Chèn một đoạn thoại vào giữa cảnh ba đoạn | **Mất**, một việc mới |
| Đưa chữ về đúng như cũ, lưu lại | Vẫn mất, việc vẫn mở |
| Sáu cảnh, mỗi cảnh sửa một từ | Mất cả sáu, sáu việc |

- **Tác giả gặp gì:** chia Chương 12 thành sáu cảnh rồi đọc lại, chỉnh mỗi cảnh một từ. App tự lưu sau 1,5 giây ngừng gõ. Cả sáu cảnh thành «Cần gắn lại», thanh trạng thái báo sáu việc. Bấm Ctrl+Z cũng không cứu được. Người chăm biên tập nhất bị nặng nhất, nên sẽ thôi chia cảnh. Khi P-F26 xong, các cảnh này còn bị dồn xuống cuối Chương (P-F26 `:41`).
- **Đề xuất nhỏ nhất:** cảnh giữ chỗ theo hai đầu, không theo nguyên văn. Hai đoạn ở hai đầu còn thì cảnh còn, dù chữ bên trong đổi. Chỉ báo «Cần gắn lại» khi mất đoạn đầu hoặc đoạn cuối. Đoạn trở lại thì cảnh trở lại và việc tự đóng, dùng cơ chế P-G03 đã làm cho tên (`scan.rs:62`; Timeline chưa bật).
- **Phiếu hoặc bảng phải đổi:** phiếu lõi mới cỡ M, đổi kỳ vọng ca 4 của P-A47; nên xong trước P-F26. Liên kết tên giữ luật riêng của P-G03. Cảnh đã mất chỗ trong kho đang dùng cần một lượt dò lại.
- **Ai quyết:** TL. Luật đã chốt từ 20/11.

### MD-158 · 🟠 · Việc «Cần gắn lại» không gắn lại được; bấm «Đánh dấu xong» thì việc mất mà cảnh vẫn hỏng

- **Tài liệu muốn:** «mở đúng căn cứ và lệnh của mô-đun sở hữu» (16 `:125`). A26 `:149` vẽ hộp chọn đoạn, xong thì «Lưu lần gắn».
- **Hiện đang:** hàng chỉ có Bỏ qua và Đánh dấu xong. Cột Timeline ghi «Cần gắn lại» nhưng không bấm được (`ScenePanel.svelte:172`). Lõi có sẵn hàm gắn lại và bỏ gắn (`m04_tl/parts/issues.rs:65`, `:76`) mà chưa có lệnh nào gọi. P-E10 để «Gắn lại đoạn» ở «Không làm»; P-F14, P-F26, P-F27 không nhận.
  - Đã thử trên lõi: đánh dấu xong thì danh sách trống, cảnh vẫn ở trạng thái cần gắn lại.
- **Tác giả gặp gì:** viết lại hẳn đoạn mở của cảnh «Bến sớm». Muốn cảnh trỏ vào đoạn mới thì chỉ còn cách cất cảnh cũ và tạo cảnh khác, mất tóm tắt, Arc và giờ đã ghi. Bấm «Đánh dấu xong» thì tưởng đã ổn.
- **Đề xuất nhỏ nhất:** một lệnh gắn lại và nối hộp chọn đoạn P-B81 đã dựng (`RelinkDialog.svelte`), mở được từ hàng việc và từ cảnh ở cột Timeline. Gắn xong thì việc tự đóng. Cùng hộp này dùng được cho MD-58 nếu chủ dự án đồng ý câu đó.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S, sau MD-157. MD-157 làm việc này hiếm đi, không thay được nó.
- **Ai quyết:** TL.

### MD-159 · 🟠 · Hàng không nói bản ghi nào bị ảnh hưởng và vì sao: nhiều việc của một hồ sơ giống hệt nhau

- **Tài liệu muốn:** app nối các thứ «để tác giả hiểu vì sao một thay đổi ảnh hưởng các chương cụ thể» (LD `06:46`). P-M69 `:35`: việc «nêu bản ghi nào và vì sao».
- **Hiện đang:** lõi gửi kèm thuộc tính và lý do (mất Chương, khoảng trống, mâu thuẫn). Màn chỉ đọc phần kèm của hai loại việc khác (`live-row.ts:36`). Đi thử với ba dữ kiện: ba hàng cùng ghi «Dời mốc ảnh hưởng đến dữ kiện · Hạnh». Cảnh thiếu giờ cũng không nói thiếu giờ đầu hay giờ cuối. Cảnh không có tên thì hiện tên Truyện.
- **Tác giả gặp gì:** dời Chương 5, thấy ba dòng giống nhau về Hạnh. Phải mở hồ sơ, dò từng thuộc tính để đoán dòng nào là nơi ở, dòng nào là nghề. Không biết đóng dòng nào sau khi sửa xong một chỗ.
- **Đề xuất nhỏ nhất:** dòng phụ nêu bản ghi và lý do bằng câu thường, ví dụ «Hạnh · Nơi ở: khoảng này nay kết thúc trước khi bắt đầu», «Bến sớm · thiếu giờ cuối».
- **Phiếu hoặc bảng phải đổi:** thêm vào P-E44 (dữ kiện) và P-E40 (giờ); mã thuộc tính cần đổi ra tên, có thể cần lõi trả thêm một trường.
- **Ai quyết:** TL.

### MD-160 · 🟠 · Việc về hồ sơ và cảnh không có nút mở, và chưa phiếu nào nhận

- **Tài liệu muốn:** «Mỗi hàng Cần xử lý có một nút làm tiếp» (A26 `:374`); «liên kết đi thẳng tới vấn đề và căn cứ» (Hướng xử lý `:126`).
- **Hiện đang:** chỉ mở được bản thảo, Chương, Quyển (`live-row.ts:13`). Đi thử tám việc: không hàng nào có nút, bấm vào hàng cũng không có gì. P-E10 hẹn «màn Wiki, Timeline thật có sau thì thêm một dòng»; trang Wiki và Timeline nay đã có trong app mà dòng đó chưa thêm. P-E40 nhận cảnh thiếu giờ, P-E42 nhận mệnh đề; dữ kiện, chỗ trỏ tới hồ sơ đã xóa và cảnh mất chỗ gắn thì chưa ai nhận.
- **Tác giả gặp gì:** thấy «Có chỗ trỏ tới hồ sơ đã xóa · Ông Sáu», phải nhớ tên, ra Thư viện, vào Wiki, tìm Ông Sáu, rồi quay lại qua trang Truyện để đóng việc.
- **Đề xuất nhỏ nhất:** thêm hai đích vào bảng nơi đến: hồ sơ thì mở trang hồ sơ, cảnh thì mở Timeline ở đúng cảnh.
- **Phiếu hoặc bảng phải đổi:** phiếu cỡ XS, hoặc thêm một ca vào P-E44 (hồ sơ) và P-F26 (cảnh).
- **Ai quyết:** TL.

### MD-161 · 🟠 · «Đánh dấu xong» rồi việc vẫn quay lại; «Bỏ qua» thì không, mà app không nói khác nhau chỗ nào

- **Tài liệu muốn:** kết quả chỉ về lại khi «nguồn hoặc quy tắc thực sự đổi»; «một thay đổi ở khu vực khác vẫn cho phép dùng kết quả có căn cứ còn khớp» (Hồ sơ `:256`; Hướng xử lý `:118`).
- **Hiện đang:** mỗi lượt dời Chương, lõi mở lại việc đã xong nếu nguyên nhân còn đó (`review.rs:503` cho giờ, `:441` cho mệnh đề). P-A84 `:45` đã giữ dấu «xong» nhưng chỉ ở lượt xét lại sau khi nhập gói hay bật công cụ.
  - Đã thử trên lõi: 58 việc thiếu giờ, 29 việc «Đánh dấu xong», 29 việc «Bỏ qua». Dời một Chương không chứa cảnh nào trong số đó: 29 việc «xong» mở lại hết, 29 việc «Bỏ qua» đứng yên.
  - Việc mở lại giữ ngày cũ, nên nằm lẫn ở các trang sau thay vì lên đầu.
- **Tác giả gặp gì:** cả buổi đánh dấu xong từng cảnh không cần giờ, hôm sau đổi chỗ hai Chương thì tất cả hiện lại. Đúng cảm giác nợ không bao giờ hết. Hai lệnh nằm cạnh nhau trong ⋯, không có gì cho biết phải chọn «Bỏ qua».
- **Đề xuất nhỏ nhất:** tác giả đã đánh dấu xong mà lý do như cũ thì không mở lại, như luật của «Bỏ qua»; P-M69 bất biến 4 sửa theo cho dữ kiện. Lý do đổi thì mới mở, và ngày là ngày mở lại.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S ở N2; sửa một câu ở P-M69 `:45`.
- **Ai quyết:** TL.

### MD-162 · 🟠 · Không biết việc ở Chương nào, không lọc được theo Quyển

- **Tài liệu muốn:** «Mở các việc theo Truyện/Quyển. Lọc theo nguồn, đối tượng và tình trạng» (16 `:125`); trang Quyển có Cần xử lý (16 `:73`).
- **Hiện đang:** chỉ có hai ô lọc Nguồn và Tình trạng, danh sách luôn đọc cả Truyện (`live-list.ts:37`), xếp theo ngày phát sinh. Hàng của cảnh, hồ sơ không ghi Chương. Trang Quyển không có lối vào. P-B81 `:41` để ô Quyển ở «Chỗ lệch», chưa phiếu nào nhận lại.
- **Tác giả gặp gì:** đang biên tập Quyển 2 trong truyện 60 Chương. Việc của ba Quyển trộn nhau, muốn dọn cho xong Quyển 2 thì phải nhớ cảnh nào thuộc Chương nào.
- **Đề xuất nhỏ nhất:** hàng của cảnh ghi «Chương 12 · Bến sớm»; thêm ô lọc Quyển. Lối vào từ trang Quyển để sau.
- **Phiếu hoặc bảng phải đổi:** phiếu cỡ S: lõi trả thêm Chương và Quyển của đích, rồi màn.
- **Ai quyết:** TL.

### MD-163 · 🟠 · Câu hỏi, chỗ cần sửa do tác giả tự ghi không có chỗ xem cho cả Truyện

- **Tài liệu muốn:** khi quay lại, tác giả cần «đoạn dở, quyết định gần nhất, các câu hỏi mở» (LD `01:69`); truyện dài cần «ghi đầu mối và câu hỏi mở» (Hồ sơ `:120`). T4 `:26`: ghi chú có phạm vi «Chương này / Quyển / Cả truyện».
- **Hiện đang:** P-G01 làm ghi chú trong một Chương, để «đưa ghi chú chưa xong vào Cần xử lý» và «ghi chú của Quyển, của Truyện» ở ngoài miền (`:82`). Danh mục và màn đã chừa sẵn loại «Ghi chú cần xử lý» nhưng không ai ghi. Kế hoạch đợt 5 và 6 không có dòng nào.
- **Tác giả gặp gì:** nghỉ hai tháng, trước đó để lại 14 ghi chú kiểu «kiểm lại tuổi ông Sáu» ở chín Chương. Mở Cần xử lý thì thấy việc của app, không thấy việc của chính mình. Phải mở từng Chương để nhặt.
- **Đề xuất nhỏ nhất:** sau P-G01, Cần xử lý đọc được ghi chú chưa xong, nguồn «Ghi chú», bấm thì mở đúng đoạn. Không tính vào số ở thanh trạng thái, vì đó là lời nhắc chứ không phải lỗi.
- **Phiếu hoặc bảng phải đổi:** thêm một dòng ở Kế hoạch đợt 5 và 6, sau P-G01.
- **Ai quyết:** TL.

### MD-164 · 🟡 · Bỏ qua không ghi được lý do, sau này không nhớ vì sao

- **Tài liệu muốn:** «Ngoại lệ lưu lý do và tập căn cứ đã được tác giả xác nhận» (Hồ sơ `:256`); LD `01:34` nêu rủi ro «nhầm dụng ý với lỗi».
- **Hiện đang:** «Bỏ qua» đổi trạng thái ngay, không có ô nào. Thiết kế có «Bỏ qua, đây là chủ ý» cho mâu thuẫn (A26 `:421`), nhưng app thật luôn ghi «Bỏ qua» (`ReviewRow.svelte:56`). Nhóm Đã bỏ qua chỉ hiện ngày việc phát sinh.
- **Tác giả gặp gì:** cố ý cho hai lời kể về nơi ở của Hạnh chênh nhau, bỏ qua việc đó. Ba tháng sau rà lại, không biết mình đã cân nhắc hay chỉ bấm cho gọn.
- **Đề xuất nhỏ nhất:** dùng lại chữ «Bỏ qua, đây là chủ ý» cho mâu thuẫn dữ kiện. Ô ghi lý do một dòng, tùy chọn, để đợt 6.
- **Phiếu hoặc bảng phải đổi:** chữ thêm vào P-E44; ô lý do thêm vào hàng N6 bước 2 của Kế hoạch đợt 6 (mức kiểm tra).
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Cảnh chưa ghi giờ có phải là việc cần làm không?** Nay là có, theo 09 `:936` và P-M89 bất biến 5 (đồng ý 28/12): gắn giờ cho một cảnh thì mọi cảnh đã viết sau nó mà chưa có giờ đều thành việc. Đã thử trên lõi: 60 cảnh, gắn giờ cảnh thứ ba thì có 58 việc, thanh trạng thái sẽ ghi «Cần xử lý 58». Muốn hết phải gắn giờ hoặc bỏ qua từng cảnh, vì chưa có cách làm cả nhóm. Điều này ngược với «khi việc đó đáng công» (LD `01:151`): tác giả chỉ muốn đánh dấu đêm trăng rằm mà bị đòi giờ của cả truyện. *Đề xuất:* không tính là việc. Chỉ báo khi giờ mâu thuẫn, hoặc cảnh đã có giờ đầu mà không suy được giờ cuối vì cảnh sau sớm hơn hay cách quá xa. Cảnh chưa có giờ chỉ nằm ở nhóm «Chưa đặt được lên trục» của Timeline, đã có trong P-E40. Nếu vẫn muốn tính thì gom thành một dòng cho cả Truyện, bỏ qua một lần là xong. Nên quyết trước khi P-E40 mở màn gắn giờ.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: đổi chỗ Chương làm đổi ai biết (MD-80, P-G12); món đồ mất người giữ khi dời Chương (MD-88, P-G13); việc duyệt Wiki sau Chương (MD-43, P-K05); cất Chương có mệnh đề, dữ kiện (MD-156, P-E42); mở việc của mệnh đề (P-E42); gắn giờ từ việc thiếu giờ (P-E40); chỗ của tab trong trang Truyện (P-F18); mức kiểm tra (MD-138, Kế hoạch đợt 6).

Cập nhật ở sổ: MD-151 đến MD-156 ghi `TL nhận` theo bình luận của TL ở PR #1200 (30/12, 13:39).
