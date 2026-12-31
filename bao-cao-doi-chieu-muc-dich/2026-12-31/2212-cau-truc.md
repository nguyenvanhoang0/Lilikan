# Đối chiếu mục đích · Truyện, Quyển, Chương, bản thảo: tạo, dời, gom, đánh số · 2026-12-31 22:12

- **Tạo lúc** 2026-12-31 22:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [30/12 21:21](../2026-12-30/2121-cau-truc.md).
- **Main** 6fb9dd127c1c56ee9a98246445d8112f1744a7f6 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Thêm Chương vào cuối Quyển đã có Chương nay đúng chỗ (MD-16 đã sửa). Chỗ lệch nặng nhất: viết Quyển 2 trước rồi mới viết Quyển 1 thì Quyển 1 thành Chương 3, 4, kể sau Quyển 2, và không lệnh nào ở trang Quyển sửa thẳng được. 1 🔴, 2 🟠, 0 🟡, 2 câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Trên lõi thật (Linux) chạy lại hai nhóm ca thử sẵn có: ca «Quyển còn trống» của `tests/chapter_place.rs` xác nhận MD-301, bộ `tests/volume_order.rs` xác nhận MD-302; đều đạt, tức là lõi đang làm đúng như phiếu ghi.

**Chưa kiểm:** app đóng gói trên Windows; dời Chương đã đăng; kho lớn; lượt gom vào Quyển trước, sau (P-A96 Phần 2) đã chạy ca thử của lõi, chưa đi thử trên màn. «Đưa lên trước», «Đưa xuống sau» của Quyển chưa có trên màn nên MD-302 xét theo lõi và phiếu.

**Hai kiểu tác giả đã đi thử.** Người viết phi tuyến, viết cao trào trước (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:96`, viết tắt «HS»; Lilikan-doc `01:49`) và người dựng thế giới trước, có sẵn các Quyển khi chưa có Chương (HS `:94`).

| Đường đi | Số lần bấm | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Quyển 1 có 2 Chương, Quyển 2 có 2: «+ Chương cuối Quyển 1» | 1 | Không: ra Chương 3, báo «2 chương sau đổi số» |
| Lập sẵn Quyển 1, Quyển 2; viết Quyển 2 trước, rồi viết Quyển 1 | 1 mỗi Chương | Có: Quyển 1 là Chương 3, 4, không báo gì (MD-301) |
| Đưa hai Chương ấy của Quyển 1 lên trước Quyển 2 | 22 | Có: phải đưa từng Chương ra ngoài Quyển rồi gom lại (MD-301) |
| Dời Chương cuối của Quyển 2 vào Quyển 1 còn trống | 4 | Có: chỉ có «Giữ chỗ kể, chỉ đổi Quyển» (MD-301) |
| Có Quyển ngoại truyện đứng thứ ba, tạo thêm Quyển chính | 1 | Có: thành «Quyển 4» (MD-303) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «TH» là Tổng hợp quyết định đã chốt; «LD» là Lilikan-doc `nghien-cuu/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo mạch, lúc bắt đầu, cần gõ ngay mà không phải dựng cấu trúc, để không đứt mạch | HS `:303` (CFG-01); TH `:87` | **Đạt** | Một lần bấm |
| 2 | Tác giả viết phi tuyến cần viết Quyển nào trước cũng được mà các Quyển vẫn kể đúng thứ tự đã lập, để không phải sắp lại | LD `01:49`; HS `:96`; TH `:118` | **Sai** | MD-301 |
| 3 | Tác giả sửa bản thảo cần đổi chỗ Chương, nhóm Chương hay cả Quyển, xem trước số đổi và hoàn tác, để thử trật tự khác | LD `06:56`; HS `:138-140`, `:145`; 16 `:123` | **Đạt một phần** | Một Chương: đạt. Nhiều Chương: **Chưa tới**, P-E91. Cả Quyển: MD-302 |
| 4 | Tác giả có Quyển ngoại truyện hay truyện ngắn riêng cần để nó trong Truyện mà không lẫn với các Quyển chính | TH `:117`, `:124` | **Thiếu** | MD-303. Từng Chương ngoại truyện: **Chưa tới**, P-F13 |
| 5 | Tác giả có hàng chục nháp cần đưa cả loạt vào Truyện và xếp theo ý mình | HS `:264` (Ca B), `:306` | **Chưa tới** ở màn | P-F08, chờ P-T25, P-G44 |
| 6 | Tác giả sửa bản thảo cần chia Chương, chuyển cảnh sang Chương khác mà cảnh và liên kết đi theo | HS `:141-142`, `:164` | **Chưa tới** | P-A99, P-F84, P-G45 |
| 7 | Tác giả có nhiều Truyện cần sao một bản thảo sang nơi khác mà bản gốc còn nguyên | 09 `:216` (LIB-07), `:238`; TH `:205` | **Chưa tới** | P-G44, P-F08 |

## Phát hiện

### MD-301 · 🔴 · Viết Quyển 2 trước rồi mới viết Quyển 1 thì Quyển 1 kể sau Quyển 2

- **Tài liệu muốn:** tác giả có thể viết «phi tuyến, viết cao trào trước, theo POV/tuyến» (LD `01:49`). «Quyển không bắt buộc phải có Chapter ngay lúc tạo» (TH `:118`). Số Chương theo thứ tự kể của Truyện (TH `:310`).
- **Hiện đang:**
  - Lập Quyển 1 «Thời loạn», Quyển 2 «Sau bão». Viết hai Chương ở Quyển 2, rồi bấm «+ Chương cuối Quyển 1» hai lần. Trang Truyện hiện «Quyển 1: Chương 3, 4», ngay dưới là «Quyển 2: Chương 1, 2». Không có thông báo.
  - Quyển được chọn chưa có Chương thì lõi đặt Chương ở cuối cả Truyện (`crates/lilikan-core/src/foundation/n2_library/chapter.rs:219-221`), theo ca 3 của P-A96 (`:45`) và câu ở 17 §6.10. «Tạo Chương từ bản thảo…» cũng vậy (`drafts.rs:320`, đọc mã).
  - **Không sửa thẳng được.** Thử với Quyển 2 có ba Chương, Quyển 1 là Chương 4, 5. Ở trang Quyển 1, «Lên» của Chương đầu bị mờ (`app/src/lib/features/structure/story-order.ts:42-44`). Hộp Dời với Quyển 1 chỉ có «Đầu Quyển 1» và «Sau Chương 5». Lối duy nhất tìm được: dời từng Chương ra «Chương ngoài Quyển», «Đầu Truyện», rồi gom lại vào Quyển 1; hai Chương mất 22 lần bấm.
  - Dời một Chương vào Quyển còn trống cũng chỉ có «Giữ chỗ kể, chỉ đổi Quyển» (`MoveDialog.svelte:95`).
  - Câu «Quyển chưa có Chương thì giữ như nay» là do báo cáo 29/12 20:12 của chính lượt soát này đề xuất ở MD-16. Đề xuất đó thiếu ca này.
- **Tác giả gặp gì:** lập ba Quyển, viết mười Chương cao trào ở Quyển 3 trước cho kịp hứng, rồi quay về viết Quyển 1. Quyển 1 thành Chương 11 trở đi. Tệp xuất đánh số theo đó (`n1_vault/export/naming.rs:52-54`), nên người đọc thử mở tệp 001 là gặp đoạn cao trào. Timeline theo thứ tự kể và mốc «độc giả biết» cũng hiểu Quyển 1 kể sau Quyển 3. Càng viết nhiều càng khó sửa.
- **Đề xuất nhỏ nhất:** Quyển còn trống thì Chương đầu tiên đứng ngay sau Chương cuối của Quyển gần nhất đứng trước nó trong danh sách mà đã có Chương; không có Quyển nào như vậy thì đứng ngay trước Chương đầu của Quyển gần nhất đứng sau. Các Quyển khác đều trống thì như nay. Câu «Đã tạo Chương 1. 10 chương sau đổi số» đã có sẵn. Áp cùng luật cho «Tạo Chương từ bản thảo…» và cho dời vào Quyển trống. Không sửa Truyện đã lệch; MD-302 là lối sửa cho chúng.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ S (`chapter.rs`, `drafts.rs`, bộ lệnh mẫu), đổi kỳ vọng ca «empty volume» ở `tests/chapter_place.rs`, câu ở 17 §6.10 và mô tả `lib_chapter_create`. Nên xong trước bản beta và trước P-F74 Phần 2, vì ca 1b của phiếu đó đã tính tới người lập sẵn ba Quyển.
- **Ai quyết:** TL.

### MD-302 · 🟠 · «Đưa lên trước» sẽ đổi chỗ Quyển trong danh sách nhưng các Chương bên trong vẫn kể ở chỗ cũ

- **Tài liệu muốn:** «Tái cấu trúc cả quyển/series» là việc hiếm nhưng hậu quả cao (HS `:145`); lệnh cấu trúc phải «xem ảnh hưởng, đánh số lại theo chính sách và hoàn tác cả thao tác» (16 `:123`).
- **Hiện đang:**
  - Lõi `lib_volume_move` chỉ đổi chỗ Quyển trong danh sách, không đổi thứ tự hay số của Chương nào (P-A96 `:78`, `:87`; `volume_order.rs:1-2`). P-E91 `:78` sẽ đưa lệnh này lên ⋯ của Quyển với tên «Đưa lên trước», «Đưa xuống sau», không nói gì về Chương.
  - Lối khác để đổi trật tự hai Quyển đã viết chỉ có đường vòng ở MD-301: hộp Dời đặt Chương so với các Chương cùng Quyển đích, nên phải đưa hết Chương ra ngoài Quyển rồi gom lại.
- **Tác giả gặp gì:** viết thêm Quyển «Tiền truyện» ba Chương sau khi xong Quyển 1. Bấm «Đưa lên trước»: danh sách ghi «Quyển 1 · Tiền truyện», tác giả tin là đã xong. Các Chương vẫn là 13 đến 15, tệp xuất vẫn để tiền truyện sau cùng. Người đổi chỗ Quyển 2 với Quyển 3 cũng vậy.
- **Đề xuất nhỏ nhất:** lệnh này xem trước như dời Chương và đưa cả Chương đi theo khi cần để danh sách khớp thứ tự kể («Chương 13–15 thành 1–3, 12 Chương khác đổi số»), một Hoàn tác. Danh sách đang lệch mà đổi chỗ Quyển là khớp lại (ca của MD-20) thì không Chương nào đổi, như nay.
- **Phiếu hoặc bảng phải đổi:** P-E91 Phần 2 trước khi mở lại; một phiếu lõi cỡ S đến M dùng lại `lib_chapters_move`. A21 chưa vẽ.
- **Ai quyết:** chủ dự án (Câu hỏi 1), vì phiếu P-A96 để «dời Quyển kéo theo thứ tự Chương» ngoài miền.

### MD-303 · 🟠 · Quyển ngoại truyện vẫn chiếm một số Quyển, và mỗi Chương mới trong đó lại vào dãy số chính

- **Tài liệu muốn:** «Một quyển có thể là phần chính, ngoại truyện, truyện ngắn nằm trong truyện dài» (TH `:117`). Ví dụ ngay dưới gọi tên «Quyển 1», «Quyển 2», rồi «một Quyển ngoại truyện độc lập», không phải Quyển 3 (TH `:124`).
- **Hiện đang:**
  - Mọi Quyển đánh số theo chỗ trong danh sách (`app/src/lib/features/structure/labels.ts:36`). Đi thử: Quyển 1, Quyển 2, «Ngoại truyện: Đêm hội đèn», rồi thêm một Quyển chính. App hiện «Quyển 3 · Ngoại truyện: Đêm hội đèn» và «Quyển 4 · Bến mới».
  - P-F13 chỉ đánh dấu từng Chương, để «đánh dấu nhiều Chương một lượt» ngoài miền (`:87`), và ca 6 (`:58`) quy định Chương tạo sau một ngoại truyện là Chương thường. Không phiếu nào nói tới Quyển.
- **Tác giả gặp gì:** đang đăng tới Quyển 2, chen một Quyển ngoại truyện 12 Chương. Dù P-F13 xong, mỗi Chương viết trong Quyển ấy vẫn ra số của dãy chính, phải nhớ mở ⋯ đánh dấu, 12 lần; quên một lần thì số các Chương chính phía sau nhảy. Quyển chính kế tiếp đăng là «Quyển 3» nhưng trong app, ở nút tạo Chương và hộp Dời, là «Quyển 4».
- **Đề xuất nhỏ nhất:** ⋯ của Quyển có «Đánh dấu là Quyển ngoại truyện»: Chương đang có và Chương tạo sau trong Quyển là ngoại truyện; Quyển hiện «Ngoại truyện · Đêm hội đèn», không chiếm số. Trước mắt, thêm một ca vào P-F13: tạo Chương ở cuối một Quyển mà mọi Chương đều là ngoại truyện thì Chương mới cũng là ngoại truyện.
- **Phiếu hoặc bảng phải đổi:** P-F13 (một ca, đang sẵn sàng, chưa ai nhận); phần đánh dấu cả Quyển là phiếu sau P-F13, cần chỗ lưu cho Quyển. A21, F8 mục 1 chưa vẽ.
- **Ai quyết:** TL với ca thêm ở P-F13; chủ dự án với Câu hỏi 2.

## Câu hỏi cho chủ dự án

1. **Đưa một Quyển lên trước hay xuống sau thì các Chương bên trong có đi theo không?** Nay lõi chỉ đổi chỗ Quyển trong danh sách, Chương vẫn giữ số và thứ tự kể cũ. **Đề xuất:** có đi theo, xem trước số đổi và có Hoàn tác; chỉ giữ nguyên Chương khi đổi chỗ Quyển là đủ để danh sách khớp thứ tự kể.
2. **Bản đầu có đánh dấu được cả một Quyển là ngoại truyện không?** Chốt 29/12 mới có từng Chương. **Đề xuất:** có, sau P-F13, trước bản bán đầu; Quyển đó không chiếm số Quyển, Chương mới trong đó tự là ngoại truyện.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-16 | **Đã sửa** (P-A96, #1296, gộp qua #1612) khi Quyển đã có Chương: đi thử ra «Đã tạo Chương 3. 2 chương sau đổi số.» Quyển còn trống: MD-301 |
| MD-17 | Đã sửa từ lượt trước (P-F06) |
| MD-18, MD-19 | Còn trên màn: P-F08, chờ P-T25, P-G44 |
| MD-20 | **Lõi xong** (P-A96 Phần 2): gom vào Quyển mới thì Quyển đứng theo chỗ kể. Menu đổi chỗ chưa có: P-E91; nên xem MD-302 trước |
| MD-21 | Còn. P-F13 sẵn sàng, chưa ai nhận |
| MD-22 | Còn. Dời nhiều Chương: P-E91. Chia Chương: P-A99 nay sẵn sàng, màn P-F84 |
| MD-192 | Còn. Đi thử lại: «Chương mới» ở trang Truyện vẫn ra ngoài Quyển, không báo. P-F74 Phần 2 sẵn sàng, chưa ai nhận |
| MD-193 | Còn. Câu ở hộp Dời vẫn chỉ sang «Sao chép ở bản thảo»: P-F74 Phần 2; lệnh sao chép: P-G44 |
| MD-194 | Còn. P-A99, rồi P-G45 (chủ dự án chốt có, 30/12 22:42) |
