# Đối chiếu mục đích · Cách viết, gói công cụ, mức Cơ bản và Nâng cao · 2027-01-01 12:12

- **Tạo lúc** 2027-01-01 12:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 11:16](../2026-12-31/1116-bo-cong-cu.md).
- **Main** c1c6b2fafbbde4fa2a959cf191c3b27ed65c851f · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** P-F62 đã nhận mọi mục cũ nhưng chưa ai làm. Chỗ lệch mới nặng nhất: dời một Chương sang Quyển đang bật Timeline mà cảnh của nó vẫn bị khóa, vì cảnh còn theo công tắc của Quyển cũ. 0 🔴, 3 🟠, 1 🟡, 1 câu hỏi. MD-357 và MD-358 nên vào P-F62 trước khi có người nhận.

**Cách kiểm.** Hai ca tạm trên lõi thật của `main` (Linux), viết trong một bản chép ngoài repo: MD-356, MD-357. App trên `main` với bộ lệnh mẫu, Chromium 1440x900: Bộ công cụ, Thư viện chức năng, trang Truyện, hộp Dời. Mã của Bộ công cụ và phần cấu hình ở lõi không đổi từ lượt trước, nên các mục cũ không thử lại. Đọc thêm [#1714](https://github.com/nguyenvanhoang0/Lilikan/pull/1714) (P-F51, `1c20e07c`), không chạy.

**Chưa kiểm:** cửa sổ Tauri với kho thật, Windows, cửa sổ dưới 1440 px. Hậu quả của P-F62 ở MD-357, MD-358 là đọc từ phiếu, vì phiếu chưa làm. Ở MD-356, phần lõi đã thử, còn menu của cảnh ở cột Timeline chỉ đọc mã.

**Hai kiểu tác giả đã đi thử:** người dựng dàn ý bằng Timeline rồi bật, tắt theo từng Quyển (HS `:217`); và người viết theo mạch, chỉ có nháp ngoài Truyện, sau đó mới dịch (HS `:79`, `:90`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Xong Quyển 1 nên tắt Timeline ở đó, rồi dời một Chương có cảnh sang Quyển 2 đang bật | thêm cảnh mới được; sửa, cất cảnh cũ thì `module.off` | Có (MD-356) |
| Nháp ở Thư viện → tạo bản tiếng Anh | `module.off`; chỉ được khi mặc định cho Truyện mới có gói Dịch | Có (MD-357) |
| Thư viện chức năng → «Mục tiêu, phiên viết» đang tắt → «Bật…» | mở trang ghi «Chỉ áp cho Truyện tạo sau này» (đọc mã; bộ mẫu coi công cụ này là đang bật) | Có (MD-358) |
| Tắt Timeline ở Quyển đích → Dời Chương → Tiếp → Dời Chương | hộp chỉ nói số Chương | Có (MD-359) |

## Mong muốn và hiện trạng

Tám mong muốn của lượt trước đọc lại nguồn vẫn đúng; số 9 là mới. «LD» là Lilikan-doc `nghien-cuu/`; «HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «17» là `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md`; «09» là tệp cùng số ở đó.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới tạo Truyện cần viết được ngay, để không bị ép quyết định khi chưa biết đủ | LD `01:26`; HS `:209`, `:303` | **Đạt** | Truyện mới theo Kết hợp, không hỏi gì |
| 2 | Người viết theo mạch cần chỉ thấy Ý tưởng và Tìm kiếm, không bị nhắc thiếu Wiki, để giữ mạch | HS `:79`, `:90`, `:266` | **Đạt** | Như lượt trước |
| 3 | Người dựng thế giới, hoặc viết theo thể loại, cần mở đúng nhóm công cụ của mình trong ít bước | HS `:94`, `:106`; LD `01:77`; A10 mục 4 | **Chưa tới** | P-F62 hàng 1 đến 4, 8, 18 |
| 4 | Tác giả đổi cách làm giữa chừng cần xem trước, giữ mục tự chỉnh, hoàn tác được | HS `:83`, `:307`, `:323` | **Đạt một phần** | Phần còn lại ở P-F62 hàng 2, 19, 20 |
| 5 | Tác giả viết bộ nhiều Quyển cần mỗi Quyển một mức riêng, theo giai đoạn đang làm | HS `:217`, `:272`; 17 `:158` | **Chưa tới** | P-F62 hàng 5, 9, 12b, 15; thêm MD-356 |
| 6 | Tác giả cần biết mức đang dùng, từ đâu ra, và vì sao một thứ chưa dùng được | HS `:217`; 09 `:174` | **Chưa tới** | P-F62 hàng 7, 12, 14; thêm MD-358 |
| 7 | Tác giả cần được gợi ý công cụ đúng lúc, hoãn hay bỏ được | HS `:213`, `:318` | **Chưa tới** | Kế hoạch đợt 6 (MD-138) |
| 8 | Công cụ dùng ở cấp Thư viện cần chạy được dù mặc định cho Truyện mới là gì | HS `:126`; chốt 31/12 16:06 | **Chưa tới**, và phiếu còn thiếu một công cụ | P-F62 hàng 11, 11b; MD-357 |
| 9 | Tác giả dời Chương, bản thảo cần công cụ theo nơi đến, và được nói trước chỗ khác nhau | 09 `:174`; HS `:219` | **Sai** ở cảnh; **Thiếu** ở hộp Dời | MD-356, MD-359 |

## Phát hiện

### MD-356 · 🟠 · Chương đã dời sang Quyển đang bật Timeline, mà cảnh của nó vẫn theo công tắc của Quyển cũ

- **Tài liệu muốn:** «Dời Doc dùng thiết lập ở đích» (09 `:174`). Bật tắt theo Quyển là việc thường: «đổi các công cụ cho giai đoạn đang làm» (HS `:217`).
- **Hiện đang:** cảnh giữ Quyển lúc lập kế hoạch ở `tl_scenes.volume_id`. Dời Chương không đổi cột này, còn sửa, dời, cất, khôi phục cảnh đều xét công tắc theo nó (`m04_tl/scene.rs:227`, `:288`, `:370`, `:420`). Cột Timeline và lệnh tạo cảnh mới lại xét theo Quyển của Chương (`chapter_scenes.rs:95`, `:169`). Ca tạm:
  - Quyển 1 tắt, Quyển 2 bật, dời Chương từ 1 sang 2: cột báo đang bật, tạo cảnh mới được; sửa và cất cảnh cũ đều `module.off` (`tl.lin`).
  - Chiều ngược lại: Quyển đích tắt thì cột báo tắt, tạo mới bị chặn, nhưng gọi lệnh sửa cảnh cũ vẫn được.
  - P-F62 không có ca này. Hàng 5 và 12b của nó cho bấm hay không theo Quyển đang xem, nên sẽ gặp đúng chỗ lệch. P-A95 ca 4c đã dùng luật đúng: «cảnh đã có bản văn theo Chương của nó».
- **Tác giả gặp gì:** viết xong Quyển 1, tắt Timeline ở đó cho gọn. Sau thấy Chương 12 hợp với Quyển 2 hơn nên dời sang. Mở cảnh «Lời hẹn ở bến» để sửa tên: «Tính năng này đang tắt ở đây.». Bộ công cụ của Quyển 2 ghi Timeline đang bật. Phải bật lại ở Quyển 1 mới sửa được, và không gì chỉ ra điều đó.
- **Đề xuất nhỏ nhất:** cảnh đã có bản văn thì xét công tắc theo Quyển của Chương chứa phần đầu; cảnh dự kiến giữ như nay. Không đổi cột, không migration.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi mới cỡ XS ở `m04_tl/`, hoặc một hàng 5b ở P-F62 (phải thêm `m04_tl/` vào Phạm vi sửa).
- **Ai quyết:** TL.

### MD-357 · 🟠 · Sau P-F62, nháp ngoài Truyện không còn cách nào tạo hay rà bản dịch

- **Tài liệu muốn:** đánh dấu một bản thảo là bản dịch ở mức Cơ bản (09 `:1228`), và Doc «có thể đặt trực tiếp ở Thư viện» (09 `:167`). Mục tiêu của P-G90 `:26` bắt đầu đúng từ đó: «Nháp «Cầu Bến Gió» còn ở Thư viện đã có bản tiếng Anh».
- **Hiện đang:** với nháp ngoài Truyện, lõi xét `lang.pair` của Thư viện (`m10_tr/source.rs:126`). Ca tạm: theo mặc định Kết hợp thì `module.off`; thêm gói «Dịch, Song ngữ» vào «Mặc định cho Truyện mới» thì tạo được.
  - P-F62 `:90` để công cụ của Thư viện «luôn bật đúng bốn mã `idea.quick`, `idea.review`, `wiki.prof`, `tl.lin`, không đọc từ bộ mặc định». Lối duy nhất hôm nay vì vậy mất theo, và người đang dùng lối đó bị tắt.
  - Chỗ hở này có từ đề xuất ở lượt 31/12 của báo cáo này: câu hỏi lúc đó kể thiếu Đối chiếu bản dịch.
- **Tác giả gặp gì:** có mười truyện ngắn để ngoài Truyện, muốn dịch sang tiếng Anh để gửi tạp chí. Công cụ báo tắt, mà ở cấp Thư viện sẽ không có dòng nào cho Đối chiếu bản dịch để bật. Chỉ còn cách đưa từng truyện ngắn vào một Truyện.
- **Đề xuất nhỏ nhất:** theo câu hỏi 1.
- **Phiếu hoặc bảng phải đổi:** P-F62 hàng 11b, 11c và Hợp đồng «Công cụ của Thư viện»; P-F58 cho chỗ báo tắt ở nháp.
- **Ai quyết:** chủ dự án (câu hỏi 1), rồi TL.

### MD-358 · 🟠 · Nút «Bật…» của Hành trình viết dẫn tới trang mà P-F62 sẽ bỏ dòng đó

- **Tài liệu muốn:** nơi mở công cụ phải cho biết «lý do thiếu khả dụng» (09 `:174`). Thư viện chức năng hứa «Mọi chức năng đang có: làm gì, mở ở đâu, bật ở đâu.».
- **Hiện đang:** Hành trình viết tắt sẵn ở kho mới, và có hai nút bật dẫn tới «Mặc định cho Truyện mới», một đã có, một đang làm:
  - Thư viện chức năng (`FeatureLibraryView.svelte:133`), đã có trên `main` từ P-F70.
  - Tab Hành trình viết, theo P-F51 hàng 8b, đang làm ở #1714.
  - Hôm nay trang đó ghi «Chỉ áp cho Truyện tạo sau này», nên đọc như không dành cho Truyện đang viết, dù bấm thì chạy.
  - P-F62 `:92` ghi «Màn mặc định không vẽ dòng Hành trình viết» và đưa công tắc sang Cài đặt › Công cụ (hàng 11c). Hàng 12 chỉ nói chung là nút mở «đúng dòng đó»; không hàng nào kể hai nút này. Làm đủ hai phiếu theo đúng chữ thì cả hai nút mở một trang không có gì để bật.
- **Tác giả gặp gì:** muốn đặt mục tiêu 1.000 tiếng mỗi ngày. Tìm ra «Mục tiêu, phiên viết» ở Thư viện chức năng, bấm «Bật…». Trang hiện ra nói về Truyện tạo sau này, và sau P-F62 thì không còn dòng nào tên Hành trình viết. Kết luận là bản này chưa có.
- **Đề xuất nhỏ nhất:** P-F62 thêm hàng 12d: «mọi nút bật Hành trình viết (tab, Thư viện chức năng, Trợ giúp nếu có) mở Cài đặt › Công cụ, đúng công tắc đó; Quay lại về chỗ cũ». Phiếu nào gộp sau thì đổi nút của phiếu trước.
- **Phiếu hoặc bảng phải đổi:** P-F62 (hàng 12, Phạm vi sửa: thêm `FeatureLibraryView.svelte`); một câu ở P-F51 hàng 8b.
- **Ai quyết:** TL.

### MD-359 · 🟡 · Hộp Dời không nói Quyển đến đang tắt công cụ mà Chương đang dùng

- **Tài liệu muốn:** «Khi dời Doc hoặc nhập Quyển, bản xem trước nêu thiết lập đích, phần khác cấp cha» (HS `:219`).
- **Hiện đang:** tắt Timeline ở Quyển đích rồi dời một Chương sang. Cả hai bước của hộp và thông báo sau đó chỉ nói vị trí, số Chương. Lõi cũng không trả gì về công cụ. P-F90, P-F74, P-E91 không nhận. Khi **xóa** Quyển thì P-A95 ca 6b đã nói trước đúng loại việc này.
- **Tác giả gặp gì:** dời ba Chương có 14 cảnh sang Quyển đang tắt Timeline. Hôm sau mở Chương thì cột Timeline báo tắt. Sau P-F62 hàng 12b sẽ có câu và nút bật, nên không mất gì, chỉ bất ngờ.
- **Đề xuất nhỏ nhất:** ở bước Xem trước, một dòng khi hai Quyển khác mức và Chương có dữ liệu của công cụ đó: «Quyển 2 đang tắt Timeline: 5 cảnh của Chương chỉ xem được.». Không thêm hộp hỏi, không chặn. Để sau P-F62 cũng được.
- **Phiếu hoặc bảng phải đổi:** P-F90, hoặc phiếu màn cấu trúc kế tiếp.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Bản thảo để ngoài Truyện có dịch được không, và bật ở đâu?** Chốt 31/12 16:06 kể Wiki, Ý tưởng, Timeline, Hành trình viết ở cấp Thư viện, chưa nói Đối chiếu bản dịch. **Đề xuất:** có; thêm một công tắc «Dịch bản thảo ngoài Truyện» ở Cài đặt › Công cụ, cạnh Hành trình viết, mặc định tắt. Ai đang bật nhờ gói Dịch thì giữ nguyên là bật. **Nên trả lời trước khi P-F62 có người nhận.**

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-133 đến MD-136 | Còn. P-F62 hàng 1 đến 5, sẵn sàng, chưa ai nhận |
| MD-137 | Đã sửa 31/12 (P-F14, P-E99) |
| MD-138 | Kế hoạch đợt 6 |
| MD-259 | Còn. Chốt 31/12 16:06; P-F62 hàng 11, 11b. Phần sót: MD-357 |
| MD-260 | Còn. P-F62 hàng 9b, 11c đến 11e. Phần sót: MD-358 |
| MD-261, MD-262, MD-263, MD-264 | Còn. P-F62 hàng 18, 19, 20, 3 |
| MD-287 | Còn. P-F62 hàng 3b |

Cập nhật ở sổ: MD-346 đến MD-355 ghi câu trả lời của TL ngày 1/1, lấy ở #1714, #1725, #1726 và các phiếu trên `main`; MD-291 theo #1100.
