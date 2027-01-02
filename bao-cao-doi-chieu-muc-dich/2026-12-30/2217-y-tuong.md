# Đối chiếu mục đích · Ghi ý không cắt mạch viết, tìm lại và dùng được ý · 2026-12-30 22:17

- **Tạo lúc** 2026-12-30 22:17 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [29/12 21:12](../2026-12-29/2112-y-tuong.md).
- **Main** e393d06985c360026908de1b9e8882332ac05990 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Đang viết mà ghi một ý rồi gõ tiếp nay đã trọn; ý ở Thư viện cũng đưa vào Truyện, gắn vào nháp rời được (MD-26, MD-27 đã sửa). Chỗ lệch nặng nhất là lúc dùng lại: cột Ý tưởng chỉ hiện dòng đầu, muốn đọc hết hay đánh dấu «Đã dùng» thì phải rời trang viết. 0 🔴, 4 🟠, 2 🟡, không có câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Luật gắn, sao chép và lọc của lõi chạy trên lõi thật (Linux) bằng một ca thử tạm ngoài repo. Chạy lại bộ thử sẵn có: 30 ca trình duyệt về ghi ý trong Soạn thảo và dùng chung, sao chép ý đều đạt.

**Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI, kho nhiều ý, các PR chưa gộp (#1384 của P-F11, #1365 của P-C35). Duyệt nhanh trên danh sách chưa có trong app.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người dựng thế giới trước, Truyện chưa có Chương (HS `:94`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang gõ Chương 1, ghi một ý rồi gõ tiếp | Ctrl+Shift+I, gõ, Enter | Không; con trỏ về đúng chỗ, ý gắn sẵn vào Chương |
| Đưa ý ở Thư viện vào Truyện chưa có Chương | 3 lần bấm | Không; lượt trước không làm được |
| Đang viết, đọc lại trọn một ý năm dòng | 2 lần bấm, rời trang viết | Có: cột chỉ có dòng đầu, xong phải tìm đường về (MD-195) |
| Vừa dùng một ý trong Chương, đánh dấu «Đã dùng» | 3 lần bấm, rời trang viết | Có: như trên (MD-195) |
| Ý ghi khi viết Truyện A, muốn dùng cho Truyện B | không làm được | Có: không có nút nào (MD-196) |
| Xem những ý chưa dùng | 3 lượt lọc | Có: «Chưa gắn» ra trống (MD-197) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «05», «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «TH» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần ghi ý rồi gõ tiếp đúng chỗ cũ, để không đứt mạch | LD `01:31`; 05 `:94`; 16 `:224` | **Đạt** trong Soạn thảo | Đi thử; P-E29. Ở màn khác: P-F11 |
| 2 | Tác giả vừa nảy ra ý ở trang Ý tưởng cần ghi ngay mà không mất chữ, để không quên | LD `01:23`; 09 `:599` | **Chưa tới**: P-F11 | MD-23, MD-24 còn trên `main` |
| 3 | Tác giả có ý rải rác cần tìm lại bằng chữ, thẻ hoặc việc đã dùng hay chưa, để không lục lại từng ý | LD `01:24`; 09 `:590`, `:645`; 16 `:159` | **Đạt một phần** | Vài từ rời: P-G02. Lọc: MD-197. Tên ý: MD-199 |
| 4 | Người viết theo mạch cần mở lại ý ngay lúc viết và ghi là đã dùng ở đây, dự định ở kia, để không dùng trùng | 05 `:12`; 09 `:610`, `:668`, `:692` | **Đạt một phần** | Gắn hai nháp, trạng thái riêng: đạt (P-F12). Làm việc đó lúc đang viết: MD-195 |
| 5 | Tác giả ghi ý khi chưa biết dùng ở đâu, về sau cần đưa ý sang Truyện khác hoặc tách một biến thể, để phát triển riêng | 09 `:582`, `:594`, `:616`, `:670` | **Đạt** với ý ở Thư viện; **Thiếu** với ý của Truyện | MD-196 |
| 6 | Tác giả có nhiều ý tồn cần chấm ngay trên danh sách và hoàn tác được, để kho ý không thành đống | 09 `:595`, `:649`; TH `:279` | **Chưa tới**: P-E61, P-F55 | Phiếu P-E61 còn tả màn từng thẻ, TL đã ghi sẽ viết lại |
| 7 | Người dựng thế giới trước cần để ý riêng cho từng Quyển, để chuẩn bị Quyển sau mà không lẫn | 09 `:618`; 16 `:73`; TH `:115` | **Thiếu** | MD-198 |

## Phát hiện

### MD-195 · 🟠 · Đang viết chỉ thấy dòng đầu của ý; đọc hết hay đánh dấu «Đã dùng» phải rời trang viết

- **Tài liệu muốn:** «Tác giả có tìm và dùng lại được những gì từng ghi?», theo dõi «đối chiếu trong lúc viết, và ý tưởng được dùng lại» (05 `:12`). Ý có thể «là một dòng hoặc nhiều đoạn» (09 `:588`). Đánh dấu đã dùng là «xác nhận một lượt sử dụng tại đích cụ thể» (09 `:668`).
- **Hiện đang:**
  - Thẻ ở cột Ý tưởng chỉ có tên, tức dòng đầu, và một dòng trạng thái (`app/src/lib/features/idea-capture/LiveIdeaPanel.svelte:374`). Ý năm dòng «Hạnh và ông Sáu ở bến…» chỉ hiện «Hạnh và ông Sáu ở bến». Bấm vào thẻ không có gì.
  - Lệnh đọc danh sách đã trả sẵn 200 chữ cái đầu của nội dung (`excerpt`), cột không dùng. Trang Ý tưởng thì có.
  - ⋯ của thẻ chỉ có «Mở ý đầy đủ» và «Gắn vào Chương…». Mở ý đầy đủ là sang trang Ý tưởng của Thư viện; đứng ở đó thì «Trở lại vùng viết» đang mờ (MD-06, P-E81).
- **Phiếu đang chờ không phủ:** P-E49 (đợt 5, trạng thái `cho`) cho mở màn Ý tưởng ở khung Phụ, tức thêm một khung và cả trang danh sách, không nói tới thẻ ở cột. P-F45 chỉ sửa lỗi nhỏ ở cột. Cột Timeline gặp đúng chuyện này và đã có P-F14 hàng 11 (hiện tóm tắt ba dòng, bấm thì mở đủ).
- **Tác giả gặp gì:** ghi sẵn sáu câu thoại cho cảnh ở bến. Tới lúc viết cảnh, mở cột, thấy sáu dòng đầu na ná nhau. Mỗi lần muốn đọc một ý là rời Chương rồi tìm đường về. Dùng xong cũng không đánh dấu, vì mất công, nên hai tháng sau lại dùng đúng câu đó ở Chương khác.
- **Đề xuất nhỏ nhất:** thẻ hiện thêm hai, ba dòng nội dung, bấm vào thì mở trọn ý ngay trong cột. Với ý gắn vào Chương đang viết, ⋯ có «Đã dùng ở Chương này» và Hoàn tác (lõi có sẵn `idea_get`, `idea_use_list`, `idea_use_set`).
- **Phiếu hoặc bảng phải đổi:** thêm hai hàng vào P-F45 (`san_sang`, chưa ai nhận, đã sửa cùng tệp). A26 mục 2 vẽ thẻ chỉ có tên và một dòng phụ, ghi Chỗ lệch.
- **Ai quyết:** TL.

### MD-196 · 🟠 · Ý ghi lúc đang viết bị giữ trong Truyện đó: không đưa sang Truyện khác, không tách biến thể được

- **Tài liệu muốn:** gắn ý của truyện A sang truyện B thì «ưu tiên cho tác giả chọn Sao chép hoặc chủ động chuyển mục về Dùng chung» (09 `:616`). Tạo bản sao «để phát triển biến thể» là Cơ bản (09 `:594`), kèm ví dụ một câu thoại thử ở hai bản thảo rồi đổi giọng ở bản B (09 `:670`).
- **Hiện đang:**
  - Từ P-E29, mọi ý ghi trong Soạn thảo thuộc Truyện đang mở (`app/src/lib/features/idea-capture/capture.svelte.ts:186`). Bỏ dấu «Gắn vào Chương» thì ý vẫn thuộc Truyện, và ô ghi không nói điều này.
  - Cột chi tiết của ý thuộc Truyện chỉ có «Gắn nơi dùng…» và «Lưu trữ». Hai nút «Sao chép để dùng riêng…», «Dùng trong Truyện…» chỉ hiện với ý Thư viện (`app/src/lib/features/ideas/VaultSharing.svelte:179`).
  - Chạy trên lõi thật, một ý của Truyện A: gắn vào bản thảo của B, gắn vào nháp rời, dùng chung sang B, chép trong chính A đều bị từ chối (`input.invalid`). Chép sang B và chép về Thư viện thì **được**: lõi đã sẵn, chỉ màn chưa cho.
- **Phiếu đang chờ không phủ:** khi đóng P-F12, TL ghi «sao chép giữa hai Truyện để sau», nhưng chưa phiếu và chưa bảng đợt nào giữ việc này. Lúc đó câu hỏi chỉ nói về hai Truyện, chưa nói tới biến thể trong cùng một Truyện. P-F38 cũng chỉ tạo nháp trong phạm vi của ý.
- **Tác giả gặp gì:** đang viết «Mùa gió chướng» thì nghĩ ra một câu cho truyện khác, bấm Ctrl+Shift+I ghi ngay. Tối mở truyện kia, tìm không ra câu đó. Tìm được thì phải chép tay sang ý mới, mất thẻ, ngày ghi và dấu nguồn. Người viết theo mạch ghi gần hết ý theo lối này.
- **Đề xuất nhỏ nhất:** hiện «Sao chép để dùng riêng…» cả với ý của Truyện; hộp chọn sẵn có liệt kê các Truyện khác và thêm «Thư viện» ở đầu. Không sửa lõi. Biến thể trong cùng Truyện cần lõi nhận đích trùng phạm vi, làm sau cũng được.
- **Phiếu hoặc bảng phải đổi:** một phiếu giao diện cỡ S ở `features/ideas/`, hoặc Phần 2 của P-F38 (sửa đúng menu ⋯ của ý).
- **Ai quyết:** TL.

### MD-197 · 🟠 · Không lọc được ý chưa dùng; «Chưa gắn» nay bỏ sót mọi ý ghi lúc viết

- **Tài liệu muốn:** «Bổ sung bộ lọc Chưa gắn, Chưa sử dụng» (09 `:645`); «Lọc Chưa gắn, Chưa sử dụng» (16 `:159`). Hai điều khác nhau: «Chưa sử dụng là bộ lọc về tiến độ» (09 `:616`).
- **Hiện đang:**
  - Ô «Nơi dùng» có năm lựa chọn: Mọi nơi dùng, Chưa gắn, Tham khảo, Dự định dùng, Đã dùng (`app/src/lib/features/ideas/ideas.ts:70`; A26 `:287` cũng vậy). Không có «Chưa sử dụng».
  - Từ khi ghi ý lúc viết thì gắn sẵn dạng «Tham khảo» (chủ dự án chốt 29/12 16:04, không bàn lại ở đây), «Chưa gắn» không còn bắt được các ý đó. Đi thử: ghi hai ý trong Chương 1, đánh dấu một ý đã dùng. Lọc «Chưa gắn» ra 0; ý chưa dùng chỉ ra khi chọn «Tham khảo».
  - Lọc «Tham khảo» lại lấy cả ý đã dùng ở nơi khác, vì chỉ cần một nơi khớp (`crates/lilikan-core/src/modules/m01_idea/ideas.rs`, hàm `read_page`).
- **Tác giả gặp gì:** sắp viết Quyển cuối, muốn xem còn ý nào chưa dùng. Chọn «Chưa gắn» thấy trống, tưởng đã dùng hết. Muốn chắc thì lọc ba lượt rồi tự loại những ý đã dùng chỗ khác.
- **Đề xuất nhỏ nhất:** thêm lựa chọn «Chưa sử dụng», nghĩa là không có nơi nào «Đã dùng», đặt ngay sau «Mọi nơi dùng». Lõi thêm một giá trị lọc cạnh `none`.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-G02 (đang `cho`, đã sửa đúng hàm lọc và màn này); A26 `:287`.
- **Ai quyết:** TL. Đặc tả 09, 16 và bảng A26 trái nhau; chưa thấy chốt nào bỏ «Chưa sử dụng».

### MD-198 · 🟠 · Không để ý riêng cho một Quyển được; lõi có sẵn, chưa phiếu và chưa đợt nào nhận

- **Tài liệu muốn:** Quyển «có thể tổ chức… Ý tưởng» (TH `:115`, đã chốt); «Quyển có thể tự tạo hoặc quản lý Ý tưởng trong phạm vi của nó» (09 `:618`); Chi tiết Quyển gồm Ý tưởng (16 `:73`).
- **Hiện đang:** lõi đặt được ý vào Quyển (`m01_idea/placement.rs`, P-M17) và P-G33 còn lo trả ý về Quyển sau khi khôi phục, nhưng không lệnh nào cho màn gọi. P-B41 `:83` để «phiếu lệnh sau»; P-F12 `:65` và P-E32 `:59` đều ghi không làm; P-F41 `:56` để trang Quyển ngoài miền. Kế hoạch đợt 5 và 6 không có dòng nào. Hồ sơ Wiki và cảnh dự kiến thì đã có phiếu cho Quyển (P-E32, P-F27).
- **Tác giả gặp gì:** người dựng thế giới có ba Quyển chưa có Chương, ghi 60 ý. Lúc chuẩn bị Quyển 3 thì không gom được ý của Quyển đó: gắn được vào từng cảnh dự kiến, không gắn được vào Quyển, đành tự đặt tag «Quyển 3».
- **Đề xuất nhỏ nhất:** ghi một dòng vào bảng đợt 6: chọn Quyển khi ghi ý, lọc ý theo Quyển, tab Ý tưởng ở trang Quyển. Trước đó tag là lối tạm đủ dùng.
- **Phiếu hoặc bảng phải đổi:** `docs/phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md`.
- **Ai quyết:** TL.

### MD-199 · 🟡 · Không đặt được tên cho ý

- **Tài liệu muốn:** «Tạo/sửa ý với tiêu đề tùy chọn, tìm theo tên» (16 `:159`); «Tiêu đề tùy chọn» là Cơ bản (09 `:588`).
- **Hiện đang:** lõi giữ và tìm theo tiêu đề, nhưng hộp «Ghi ý» và cột chi tiết không có ô nào cho tên; lúc sửa, màn gửi lại nguyên tiêu đề cũ (`app/src/lib/features/ideas/idea-editor.svelte.ts`, hàm `save`). Ý ghi trong app luôn trống tên. P-F38 ca 2 đã tính tới «Ý có tiêu đề», một ca hiện không tạo ra được trong app.
- **Tác giả gặp gì:** năm ý thoại cùng mở đầu «— Con đò này…» thành năm hàng gần giống nhau. Muốn phân biệt thì phải viết tên vào dòng đầu, rồi «Viết từ ý này» mang luôn dòng đó vào bản thảo.
- **Đề xuất nhỏ nhất:** ở cột chi tiết, bấm vào tên để đặt hoặc sửa; để trống thì dùng dòng đầu như nay. Hộp ghi nhanh giữ nguyên, không thêm ô.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F45, nên có trước P-F38.
- **Ai quyết:** TL.

### MD-200 · 🟡 · Dán đoạn thoại nhiều dòng vào ô ghi ý nhanh thì các dòng dính thành một

- **Tài liệu muốn:** nội dung ý «có thể là một dòng hoặc nhiều đoạn» (09 `:588`).
- **Hiện đang:** ô ở con trỏ và ô đầu cột là ô chữ một dòng (`app/src/lib/features/idea-capture/QuickIdea.svelte:82`). Đi thử: dán ba dòng thoại, ý lưu thành «— Con đò này của ai? — Của cha tôi. — Ông ấy đâu?», không báo gì. Shift+Enter thì lưu luôn. #1384 không đổi chỗ này.
- **Tác giả gặp gì:** cắt một đoạn thoại chưa hợp khỏi Chương để dành thành ý. Lúc lấy lại thì mất chỗ xuống dòng, phải tách tay.
- **Đề xuất nhỏ nhất:** giữ dáng một dòng và Enter là lưu; dán chữ có xuống dòng thì ô cao thêm và giữ nguyên các dòng, Shift+Enter xuống dòng.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F45, sau #1384.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-23 | Còn. Đi thử lại: gõ hai dòng, Esc, mở lại thì ô trống. P-F11, #1384 đang mở và đang vướng xung đột với `main` |
| MD-24 | Còn. Mở «Ghi ý», con trỏ ở nút «Đóng», gõ «Hạnh» thì ô vẫn trống. P-F11, #1384 |
| MD-25 | Còn. Nay thuộc P-G02 (tách từ P-C35), chờ #1365 |
| MD-26 | **Đã sửa** (P-F12, #1364): «Dùng trong Truyện…» và «Sao chép để dùng riêng…» chạy, kể cả Truyện chưa có Chương |
| MD-27 | **Đã sửa** (P-F12, #1364): hộp gắn có «Bản thảo ở Thư viện» đứng đầu |
| MD-28 | Còn ở ngoài Soạn thảo: Ctrl+Shift+I ở Timeline chưa có gì. P-F11, #1384. Trong Soạn thảo đã chạy (P-E29, #1313) |
| MD-29 | Còn. Ô «Vòng đời» vẫn mờ kèm câu cũ. P-E61 và P-F55 (tách từ P-F11), chờ P-T25 |

Đã có nơi nhận nên không ghi lại: chấm ý trên danh sách (P-E61), bật sẵn vòng đời (P-F55), «Viết từ ý này» (P-F38), tab Ý tưởng ở trang Truyện (P-F41), lỗi báo xa chỗ bấm và câu in hai lần (P-F45), đưa ý vào Wiki (P-E45, P-E46), đọc chữ của ý đã cất (P-G30, P-F65), lưu bộ lọc và chọn nhiều ý (Kế hoạch đợt 5 và 6, mục 4 câu 9).
