# Đối chiếu mục đích · Truyện, Quyển, Chương, bản thảo: tạo, dời, gom, đánh số · 2026-12-29 20:12

- **Tạo lúc** 2026-12-29 20:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 6aaadf74e250137c03f80462ace06cfa808f2515 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Dời, gom một lượt thì xem trước và hoàn tác tốt; chỗ lệch nặng nhất là «+ Chương cuối Quyển 1» đặt Chương mới sau cả Quyển 2, và Truyện chưa chia Quyển thì không xếp lại được thứ tự Chương. 2 🔴, 5 🟠, 2 câu hỏi.

**Cách kiểm.** Giao diện chạy thật trên Chromium 1440x900 với bộ lệnh mẫu. MD-16 và phần lõi của MD-17 chạy thêm trên lõi thật (Linux) bằng một chương trình thử ngoài repo. **Chưa kiểm:** app đóng gói trên Windows; dời Chương đã đăng (gói Đăng kỳ bật thì nhãn «Đã đăng» mờ ở trang Quyển, phải đi qua trang Tiến độ); xóa, lưu trữ Quyển và Chương, vì màn chưa làm.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, nhiều nháp rời (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người dựng thế giới trước (HS `:94`).

| Đường đi | Số lần bấm | Chỗ phải dừng lại nghĩ |
|---|---|---|
| 35 nháp ở Thư viện, đưa nháp cũ nhất vào Quyển 1 | 8 mỗi nháp, 3 lần trong đó là «Hiện thêm» | Có: dời xong danh sách thu về 10 dòng, phải mở lại từ đầu (MD-19) |
| Tạo Chương từ một nháp trong Quyển | 3 | Có: nháp mới sửa đứng trên, bấm từ trên xuống thì Chương ngược thứ tự |
| Dời 3 Chương liền nhau sang Quyển khác | 24 | Không, nhưng lặp lại (MD-22) |
| Gom 6 Chương vào Quyển mới | 11 | Không; số không đổi, có Hoàn tác |
| Đổi chỗ hai Chương ở Truyện chưa có Quyển | không làm được | Có (MD-17) |
| Thêm Chương vào cuối Quyển 1 khi đã có Quyển 2 | 1 | Có: ra «Chương 13», không phải «Chương 10» (MD-16) |
| Tạo Truyện, thêm Quyển, chưa có Chương | 2 | Không. Bấm «Quyển mới» lần hai thì báo «Đang có Quyển trống» |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và app.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo mạch, lúc bắt đầu, cần gõ ngay vào một nháp mà không phải tạo Truyện, Chương trước, để không đứt mạch | HS `:303` (CFG-01), `Lilikan-Tong-hop-quyet-dinh-da-chot:87` | **Đạt** | «+ Tạo nháp» một lần bấm; nháp nằm trong Truyện, Quyển là hợp lệ |
| 2 | Tác giả có hàng chục nháp cần sắp xếp, đưa cả loạt vào Truyện rồi chọn nháp nào thành Chương, để nháp rời thành truyện | HS `:118`, `:264` (Ca B), `:306` (CFG-04); `Lilikan-09:228` | **Đạt một phần** | ID, lịch sử giữ nguyên. MD-18, MD-19 |
| 3 | Tác giả biên tập cấu trúc cần đổi chỗ, chèn, dời một hay nhiều Chương, chia, gộp, xem trước và hoàn tác, để thử trật tự khác | HS `:121`, `:138-141`, `:310`; Lilikan-doc `nghien-cuu/Lilikan-06:56` | **Đạt một phần**; **Sai** ở Chương mới | Trong Quyển: tốt. MD-16, MD-17, MD-22 |
| 4 | Tác giả dựng thế giới trước cần Truyện, Quyển chưa có Chương nào vẫn dùng được, để không phải tạo Chương giả | HS `:94`, `Lilikan-Tong-hop…:118` | **Đạt** phần cấu trúc | Truyện, Quyển 0 Chương mở được. Wiki theo Quyển: **Chưa tới**, P-M87, P-E32 |
| 5 | Tác giả đã có Chương rời cần gom vào Quyển mà chỗ kể không xáo trộn, để chia Quyển lúc nào cũng được | `Lilikan-Tong-hop…:274`, `Lilikan-16:123` | **Đạt một phần** | Gom giữ chỗ kể, có Hoàn tác. Thứ tự Quyển: MD-20 |
| 6 | Tác giả đăng kỳ có ngoại truyện cần đặt nó giữa mạch mà không làm nhảy số Chương chính, để số khớp nơi đăng | `Lilikan-Tong-hop…:310` (Q-01), `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md:77-78` | **Thiếu** | MD-17, MD-21 |
| 7 | Tác giả muốn bỏ một Quyển, một Chương cần biết chữ đi đâu và lấy lại được, để dám sắp lại | `Lilikan-Tong-hop…:308-309` | **Chưa tới** | P-E33, P-E66, P-A95 |

## Phát hiện

### MD-16 · 🔴 · «+ Chương cuối Quyển 1» đặt Chương mới ở cuối Truyện, sau cả Quyển 2

- **Tài liệu muốn:** mỗi Quyển có «+ Chương cuối Quyển» (`docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md:69`). Số Chương theo thứ tự kể của Truyện (`Lilikan-Tong-hop…:310`).
- **Hiện đang:**
  - Nút ghi «+ Chương cuối Quyển {number}» (`app/src/lib/i18n/vi.json:257`), nhưng lõi luôn lấy khóa sau Chương cuối của **cả Truyện**, không xét Quyển (`crates/lilikan-core/src/foundation/n2_library/chapter.rs:168-169`). «Chương mới» ở trang Quyển cũng vậy.
  - Chạy trên lõi thật: Quyển 1 có Chương 1, 2, Quyển 2 có 3, 4; thêm vào Quyển 1 thì ra **Chương 5**. Trên màn, Quyển 1 có Chương 1–9 rồi 13; Quyển 2 là 10–12.
  - «Tạo Chương từ bản thảo…» vào cùng Quyển đó lại đặt đúng, sau Chương cuối của Quyển (`n2_library/drafts.rs:278`). Hai lối cho hai kết quả.
  - P-A29 ca 8, 9, 23 kiểm đúng cách làm này («đứng sau Chương cuối»), nên bộ thử không báo. Phiếu nói về việc mở lại Chương trống, không nói tới Quyển ở giữa.
- **Tác giả gặp gì:** Quyển 2 đã viết 25 Chương, quay lại thêm một Chương kết cho Quyển 1. App ghi số nối tiếp Chương cuối của Quyển 2. Timeline, mốc «độc giả biết» và số ở mọi nơi hiểu Chương này được kể sau Quyển 2. Muốn đúng phải biết mà mở ⋯ › Dời…
- **Đề xuất nhỏ nhất:** có `volume_id` thì đặt sau Chương cuối của Quyển đó, dùng lại `placement_key` của `drafts.rs`; Quyển chưa có Chương thì giữ như nay. Có Chương phía sau đổi số thì báo «Đã tạo Chương 10. 3 Chương sau đổi số».
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S ở lõi N2 và bộ lệnh mẫu; mô tả `lib_chapter_create` ở `lenh_nen_v0.toml:51`; nên xong trước P-E85, vì phiếu đó dùng «đúng đường của trang Truyện».
- **Ai quyết:** TL.

### MD-17 · 🔴 · Chương ngoài Quyển không xếp được thứ tự; Truyện chưa chia Quyển thì mọi Chương đều như vậy

- **Tài liệu muốn:** «Sắp thứ tự và dời Chương trong cùng Truyện» (`Lilikan-16:123`). «Chương ngoài Quyển vẫn có thể nằm giữa các Chương của một Quyển… hiện xen đúng chỗ với nhãn **Ngoài Quyển**» (đặc tả 02/12 `:77`, `Lilikan-Tong-hop…:310`; F7 vẽ ngoại truyện giữa Ch.5 và Ch.6, `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md:47`).
- **Hiện đang:**
  - Khối Chương ngoài Quyển chỉ có Mở và Dời…; không Lên, Xuống, không kéo được (`app/src/lib/features/structure/LiveChapters.svelte:458`).
  - Hộp Dời, chọn «Chương ngoài Quyển», chỉ có một chỗ: «Cuối Truyện» (`MoveDialog.svelte:69-70`). Chạy thử Truyện 6 Chương, không Quyển: không cách nào đưa Chương 5 lên sau Chương 1.
  - Đưa Chương 3 của Quyển 1 ra ngoài Quyển: nó thành Chương 8, cuối Truyện. Không đặt được giữa Quyển 1, cũng không giữa Quyển 1 và Quyển 2.
  - Lõi làm được: dời Chương ngoài Quyển lên trước một Chương khác thì chạy đúng. Chỗ thiếu ở P-B79 («đặt ở cuối Truyện») và P-E02 («menu chỉ có Mở, Dời…»); A21 cũng chỉ vẽ sắp thứ tự ở trang Quyển.
  - P-E82 ca 6 sắp xếp khối này riêng sau các Quyển, không xen đúng chỗ như chốt 02/12.
- **Tác giả gặp gì:** người mới viết, 20 Chương, chưa chia Quyển (mặc định của mọi Truyện). Muốn đưa hồi tưởng ở Chương 9 lên sau Chương 3 thì không có lệnh nào. Lối vòng duy nhất là tạo một Quyển, gom cả 20 Chương vào rồi xếp trong đó, tức phải chia Quyển trước khi muốn.
- **Đề xuất nhỏ nhất:** khối này dùng Lên, Xuống, kéo như trang Quyển, và ô Vị trí của hộp Dời liệt kê mọi Chương của Truyện kèm tên Quyển. Trang Quyển hiện Chương ngoài Quyển nằm xen giữa bằng một dòng mờ «Ngoài Quyển».
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S đến M ở `features/structure/`; A21 mục 1, 2; ca 6 của P-E82 (đang `san_sang`, nên sửa trước khi có người nhận).
- **Ai quyết:** TL, vì chủ dự án đã chốt 02/12.

### MD-18 · 🟠 · Đưa bản thảo vào nhầm Truyện, nhầm Quyển thì không lấy ra được

- **Tài liệu muốn:** dời, sao bản thảo là Cơ bản (`Lilikan-09:216`). «Hoàn tác dời áp vị trí trước» (`Lilikan-09:242`).
- **Hiện đang:** lõi chỉ nhận bản thảo đang ở Thư viện (`n2_library/draft_move.rs:67`). Đã vào Truyện thì menu ⋯ trong Soạn thảo và dòng ở trang Quyển chỉ còn «Tạo Chương từ bản thảo…». Thông báo sau khi dời có «Mở», không có Hoàn tác. Hộp dời không nói trước điều này. P-A52, P-B60 ghi «để phiếu sau», nhưng chưa phiếu nào nhận.
- **Tác giả gặp gì:** có hai Truyện, chọn nhầm Truyện khi đưa nháp thứ 12. Từ đó nháp nằm ở Truyện kia mãi; muốn chuyển phải chép chữ sang bản mới và mất lịch sử.
- **Đề xuất nhỏ nhất:** «Dời…» cho bản thảo giữa các Quyển của cùng Truyện, và Hoàn tác lượt đưa vào Truyện khi bản thảo chưa sửa thêm. Dời sang Truyện khác làm sau.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi N2 và phiếu giao diện, đều cỡ S đến M. Lệnh trong cùng Truyện không đổi ngữ cảnh nên nhẹ hơn P-A52 nhiều.
- **Ai quyết:** TL.

### MD-19 · 🟠 · Nhiều nháp phải đưa từng cái, và app không giữ thứ tự tác giả muốn

- **Tài liệu muốn:** «60 bản nháp…: sắp xếp tự do trong tập tài liệu. Đưa 35 nháp vào cấu trúc truyện» (HS `:264`). Bản thảo trong Truyện hoặc Quyển «Sắp xếp tự do» (`Lilikan-09:228`).
- **Hiện đang:**
  - Mỗi nháp một hộp hai bước, 5 lần bấm. Hộp không nhớ Quyển vừa chọn. Dời xong danh sách về 10 dòng đầu, nên nháp cũ phải bấm «Hiện thêm» lại từ đầu: 8 lần bấm. Tạo Chương thêm 3 lần nữa.
  - Danh sách luôn xếp theo lần sửa gần nhất (`n2_library/drafts.rs:102`), dù lõi đã lưu khóa thứ tự (`doc_placements.sort_key`). Không có cách kéo hay đổi thứ tự.
- **Tác giả gặp gì:** viết 35 cảnh rời suốt nửa năm, giờ dựng thành Quyển 1. Mỗi cảnh 5 lần bấm để đưa vào và 3 lần để thành Chương, tổng 280 lần, chưa kể «Hiện thêm»; và phải tự nhớ thứ tự 35 cảnh vì danh sách đảo lại mỗi khi mở ra sửa một cảnh.
- **Đề xuất nhỏ nhất:** ở Thư viện, đánh dấu nhiều nháp rồi «Đưa vào Truyện…» một lần, nhớ nơi nhận của lượt trước, giữ số dòng đã mở. Ở Truyện, Quyển, thêm cách xếp «Theo thứ tự của tôi» và Lên, Xuống.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi (dời nhiều, đổi thứ tự bản thảo), một phiếu giao diện; tab Bản thảo ở P-E92 là chỗ đặt.
- **Ai quyết:** TL.

### MD-20 · 🟠 · Quyển xếp theo lúc tạo và không đổi được chỗ, nên «Quyển 1» có thể kể sau «Quyển 2»

- **Tài liệu muốn:** «Tái cấu trúc cả quyển/series» là việc hiếm nhưng hậu quả lớn (HS `:145`). Quyển có thể là ngoại truyện hoặc phần riêng (`Lilikan-Tong-hop…:117`). Gom được vào Quyển mới bất cứ lúc nào (`:274`).
- **Hiện đang:** Quyển mới luôn vào cuối danh sách (`n2_library/volume.rs:136-141`); không lệnh nào đổi `volumes.sort_key`. Chạy thử Truyện 12 Chương: gom Chương 7–12 trước, 1–6 sau. App hiện «Quyển 1: Chương 7–12», rồi «Quyển 2: Chương 1–6». Số «Quyển N» đi vào bìa, hộp Dời, đường dẫn.
- **Tác giả gặp gì:** đang viết dở Quyển hai nên gom phần đó trước, rồi mới gom phần đầu. Từ đó Quyển đầu mang tên «Quyển 2». Muốn sửa phải dời hết Chương qua lại giữa hai Quyển và đổi lại tên, bìa. Viết thêm một Quyển tiền truyện cũng không đưa lên đầu được.
- **Đề xuất nhỏ nhất:** ⋯ của Quyển có «Đưa lên trước», «Đưa xuống sau», chỉ đổi chỗ Quyển trong danh sách, có Hoàn tác. Khi gom vào Quyển mới, đặt Quyển theo chỗ kể của Chương đầu tiên được gom.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S; menu ⋯ ở P-E92; A21, F7.
- **Ai quyết:** TL. Nếu muốn đổi chỗ Quyển kéo theo cả Chương bên trong thì hỏi chủ dự án.

### MD-21 · 🟠 · Không đánh dấu được ngoại truyện, nên mọi ngoại truyện làm nhảy số Chương chính

- **Tài liệu muốn:** chốt 02/12: «Mỗi loại Chương chọn tính hay không tính vào thứ tự kể và số theo dãy chính, dãy riêng hoặc không số» (`Lilikan-Tong-hop…:310`; F8 mục 1).
- **Hiện đang:** lõi đọc được loại và ba cách đánh số, nhưng Truyện chỉ có loại `main` (`n2_library/story.rs:160`); không lệnh nào thêm loại hay đổi loại của Chương, không màn nào. TL ghi ở P-E20 (`:101`) là chờ «khi có phiếu loại Chương»; phiếu đó chưa có và không có trong kế hoạch đợt 4, 5, 6.
- **Tác giả gặp gì:** truyện đăng kỳ đã đăng tới Chương 80, thêm ngoại truyện sau Chương 20. App đổi Chương 21–80 thành 22–81, trong khi độc giả vẫn thấy số cũ. Từ đó tra «Chương 45» trong app và trên trang đăng ra hai Chương khác nhau.
- **Đề xuất nhỏ nhất:** một loại dựng sẵn «Ngoại truyện», dãy số riêng; ⋯ của Chương có «Đánh dấu là ngoại truyện». Trang cài đặt nhiều loại của F8 để sau.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi và phiếu giao diện mới. Câu hỏi 1.
- **Ai quyết:** chủ dự án (có vào bản đầu không), rồi TL.

### MD-22 · 🟠 · Chia, gộp Chương và dời nhiều Chương chưa có phiếu nào nhận

- **Tài liệu muốn:** «80 chương và chưa muốn quản lý Wiki: vẫn soạn, chia/gộp, tìm kiếm được» (HS `:266`); chia, gộp «có thể lặp lại khi biên tập» (`:141`). Dời 20 Chương cùng lúc, hoàn tác được (`:310`, CFG-08; `Lilikan-Huong-xu-ly…:155`, C07).
- **Hiện đang:**
  - Không có lệnh chia, gộp ở lõi, app hay A21; `Lilikan-15:217` chỉ nói cách làm, không xếp bước. Kế hoạch đợt 4, 5, 6 không nhắc.
  - Dời nhiều Chương: lõi có `lib_chapters_move`, nhưng app chỉ dùng cho Gom Chương **ngoài** Quyển. Trang Quyển không chọn nhiều được; dời 3 Chương mất 24 lần bấm và Hoàn tác chỉ trả lại Chương cuối.
- **Tác giả gặp gì:** Chương 14 dài 9.000 chữ, cần chia đôi để đăng. Phải tạo Chương mới, cắt dán nửa sau, rồi dời về sau Chương 14; nửa sau mất lịch sử. Chuyển một Arc 10 Chương sang Quyển khác mất khoảng 80 lần bấm.
- **Đề xuất nhỏ nhất:** trang Quyển đánh dấu nhiều Chương rồi «Dời…», dùng lại hộp Gom và `lib_chapters_move`. Chia, gộp: Câu hỏi 2.
- **Phiếu hoặc bảng phải đổi:** phiếu giao diện cỡ S cho dời nhiều; chia, gộp cần thiết kế trước.
- **Ai quyết:** TL với dời nhiều; chủ dự án với Câu hỏi 2.

## Câu hỏi cho chủ dự án

1. **Bản đầu có đánh dấu được «Ngoại truyện» với số riêng không?** Quyết định 02/12 đã có, nhưng chưa phiếu nào nhận. **Đề xuất:** có, chỉ một loại dựng sẵn «Ngoại truyện 1, 2…»; trang chọn cách đánh số cho nhiều loại để sau bản đầu.
2. **Bản đầu có chia và gộp Chương không?** **Đề xuất:** có «Chia Chương tại con trỏ»: nửa sau thành Chương kế tiếp, xem trước số đổi, hoàn tác cả lượt. Gộp hai Chương để sau, vì phải gộp cả lịch sử và phiên bản.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: Viết tiếp, mô tả, «Hiện thêm» và thứ tự khối ở trang Truyện (P-E82), tab và ⋯ (P-E83, P-E92), trang Quyển (P-E91), lưu trữ và xóa (P-E33, P-E66, P-A95), sang Chương kế ngay trong Soạn thảo (P-E85), tìm và sắp Truyện ở Kệ (P-A91, P-E73).
