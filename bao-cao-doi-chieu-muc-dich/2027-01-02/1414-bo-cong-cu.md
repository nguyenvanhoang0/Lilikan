# Đối chiếu mục đích · Cách viết, gói công cụ, mức Cơ bản và Nâng cao · 2027-01-02 14:14

- **Tạo lúc** 2027-01-02 14:14 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 12:12](../2027-01-01/1212-bo-cong-cu.md).
- **Main** baa880ece4bbe50beaf8ff3197136da5b04e4b85 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** P-F62 vẫn sẵn sàng, chưa ai nhận. Chỗ lệch nặng nhất nằm trong chính phiếu đó: hàng 8 dựng một hộp hỏi khi bấm «+ Tạo Truyện», nơi nay bấm một cái là vào Truyện, còn ô Gói của Truyện đã có thì vẫn khóa. 0 🔴, 4 🟠, 0 🟡, 1 câu hỏi mới. Cả bốn nên vào P-F62 trước khi có người nhận.

**Cách kiểm.** App trên `main` với bộ lệnh mẫu, Chromium 1440x900: trang Truyện, Bộ công cụ ở Truyện, Quyển và mặc định, Thư viện chức năng, Soạn thảo. Hai ca tạm trên lõi thật (Linux), viết trong một bản chép ngoài repo, cùng hai ca sẵn có của P-M72 về cảnh tạo từ vùng chọn.

**Chưa kiểm:** cửa sổ Tauri với kho thật, Windows, cửa sổ dưới 1440 px. Hậu quả của P-F62 là đọc từ phiếu, vì phiếu chưa làm.

**Hai kiểu tác giả đã đi thử:** người viết tiên hiệp đã có Truyện, giờ mới muốn thêm gói thể loại (LD `01:77`; HS `:106`); và người viết theo mạch, tắt Timeline ở Truyện nhưng bật riêng cho Quyển đang dựng dàn ý (HS `:79`, `:217`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| «+ Tạo Truyện» | 1 lần bấm, vào thẳng trang Truyện, không hộp nào | Không; P-F62 sẽ đổi chỗ này (MD-436) |
| Truyện đang có → Bộ công cụ → thêm gói Tiên hiệp | ô Gói khóa; chọn lại Kết hợp, xem trước «Không có công cụ nào đổi.», Áp, rồi mới mở được ô Gói | Có (MD-437) |
| Mặc định là Lập kế hoạch → tạo Truyện → Bộ công cụ → chọn Kết hợp để mở ô Gói | xem trước tắt Lịch, Dữ kiện theo mốc, hạ mức ba công cụ | Có (MD-437) |
| Truyện tắt Timeline, bật riêng cho Quyển 2 → mở Chương của Quyển 2 → tạo cảnh từ vùng chọn | «Đã tạo cảnh», mà cột công cụ không có Timeline để xem cảnh đó | Có (MD-438) |
| Thư viện chức năng → «Bật…» ở Timeline → đổi Phạm vi sang Quyển | dải báo «Gắn cảnh cần Timeline ở mức Nâng cao», còn nguyên sau khi đã bật | Có (MD-439) |

## Mong muốn và hiện trạng

Ghi lại từ nguồn trước khi xem thiết kế, phiếu và app. «LD» là Lilikan-doc `nghien-cuu/`; «HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «00», «09» là tệp cùng số ở đó.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả vừa tạo Truyện cần viết được ngay, để không bị ép quyết định khi chưa biết đủ | 00 `:7`; LD `01:26`; HS `:209`, `:303` | **Đạt** trên `main`; P-F62 hàng 8 sẽ làm mất | MD-436 |
| 2 | Người viết theo mạch cần chỉ thấy Ý tưởng và Tìm kiếm, để giữ mạch | HS `:79`, `:90`, `:266` | **Đạt** | Tắt Timeline thì nút ở cột mất ngay |
| 3 | Người viết theo thể loại cần mở đúng nhóm công cụ của mình trong ít bước, cả khi Truyện đã viết dở | HS `:94`, `:106`; LD `01:77` | **Chưa tới** ở nội dung gói (P-F62 hàng 1 đến 4, 18); **Thiếu** ở lối chọn gói | MD-437 |
| 4 | Tác giả đổi cách làm giữa chừng cần xem trước, giữ mục tự chỉnh, hoàn tác được | HS `:83`, `:323` | **Đạt một phần** | Phần còn lại ở P-F62 hàng 2, 19, 20 |
| 5 | Tác giả viết bộ nhiều Quyển cần mỗi Quyển một mức riêng, theo giai đoạn đang làm | HS `:217`, `:272`; 09 `:174` | **Đạt một phần** | P-F62 hàng 5, 9, 15 chưa kể cột công cụ: MD-438 |
| 6 | Tác giả cần biết mức đang dùng, từ đâu ra, và vì sao một thứ chưa dùng được | HS `:217`; 09 `:174` | **Sai** ở dải báo của Quyển; **Thiếu** tên cách viết đã nhận | MD-439, MD-437 |
| 7 | Tác giả cần được gợi ý công cụ đúng lúc, hoãn hay bỏ được | HS `:213`, `:318` | **Chưa tới** | Kế hoạch đợt 6 (MD-138) |

## Phát hiện

### MD-436 · 🟠 · P-F62 đặt một hộp hỏi vào chỗ «+ Tạo Truyện», nơi nay bấm một cái là vào được Truyện

- **Tài liệu muốn:** «Mở Lilikan là có thể viết ngay. Đây là điều phải đo được» (00 `:7`). Chỗ nghẽn phải tránh: «Chưa biết đủ mà đã bị ép quyết định» (LD `01:26`). «Tạo Truyện, Quyển, Chương, nháp không qua biểu mẫu: tạo ngay mục trống» (A1.2, bảng lộ trình dòng 3, bản chữ `:181`; 09 `:63` «tạo tức thì»).
- **Hiện đang:** «+ Tạo Truyện» gọi thẳng lệnh tạo rồi mở trang Truyện (`LibraryPage.svelte:560`). Không có hộp nào. P-F62 lại viết như thể đã có:
  - Hàng 8 (`:44`): «hộp Truyện mới cho chọn gói **ngay** ở cả ba cách viết». Hàng 11e (`:52`) và hai dòng Hợp đồng dựa vào cùng hộp đó.
  - Mô phỏng #1729 đã ghi «Hiện **không có hộp Truyện mới**». Vòng sau chỉ chốt phần lệnh, không hỏi lại có nên dựng hộp không.
  - Phiếu dẫn chốt 30/12 14:09. Câu được trả lời «Có» lúc đó là về **ô Gói ở Bộ công cụ**: «ghi thẳng tên cách viết đã nhận và mở ô Gói» ([lượt 30/12](../2026-12-30/1016-bo-cong-cu.md), câu 1), không phải về hộp.
  - Tài liệu trái nhau: A10 mục 4 (`:57`) và A1.2 #51 có vẽ «Bước 2 sau tên và bìa» lúc tạo Truyện. A0, 09 và app thì tạo tức thì.
- **Tác giả gặp gì:** có câu mở đầu trong đầu, bấm «+ Tạo Truyện». Thay vì trang trống là một hộp hỏi cách viết, 13 gói thể loại, và có bật Hành trình viết cho cả Thư viện không. Lần nào tạo Truyện cũng gặp.
- **Đề xuất nhỏ nhất:** bỏ hộp. Hàng 8 đổi thành ca ở MD-437. Hàng 11e: dòng «Hành trình viết: bật cho cả Thư viện» hiện ở bản xem trước lúc áp gói «Đăng kỳ» vào **mặc định**, không phải lúc tạo Truyện.
- **Phiếu hoặc bảng phải đổi:** P-F62 hàng 8, 11e, Phạm vi sửa, Hợp đồng; A10 mục 4, hàng «Tạo Truyện».
- **Ai quyết:** chủ dự án (câu hỏi 1), vì hai bảng trái nhau; rồi TL.

### MD-437 · 🟠 · Truyện đã có vẫn không chọn gói thẳng được, và không nơi nào nói nó đang theo cách viết nào

- **Tài liệu muốn:** chọn bằng bộ là «1 bấm cách viết + 1–2 bấm gói + 1 bấm Áp» (A10 `:53`). Chủ dự án chốt 30/12 14:09: «Có, ghi thẳng tên cách viết đã nhận và mở ô Gói». Phải cho thấy «nguồn kế thừa» (HS `:217`).
- **Hiện đang:**
  - Truyện chưa áp bộ nào thì ô Gói khóa (`ToolsetPage.svelte:264`), kèm «Chọn một cách viết rồi mới thêm được gói.». P-F62 hàng 8 chỉ làm lúc tạo; hàng 14 (`:61`) còn giữ chữ «Theo mặc định lúc tạo Truyện». Truyện tạo trước phiếu đó, và Truyện tạo mà không chọn gói, vẫn phải đi đường vòng.
  - Ca tạm ở lõi: mặc định là «Lập kế hoạch» thêm «Tiên hiệp», tạo Truyện. Truyện bật đủ công cụ nhưng `read_tools` trả `kit = None`, vì bản chụp chỉ giữ từng tính năng, không giữ tên bộ. Nên màn không có gì để ghi tên.
  - Chọn «Kết hợp» ở Truyện đó thì mất 9 tính năng, gồm Lịch, Dữ kiện theo mốc, hệ cấp bậc. Xem trước có nói, và Hoàn tác được.
- **Tác giả gặp gì:** viết tới Chương 12 thì muốn thêm gói «Tiên hiệp». Ô Gói mờ, bảo chọn cách viết. Không nhớ Truyện theo cách nào, chọn «Kết hợp» cho chắc, và hộp xem trước báo sắp tắt Lịch đang dùng. Dừng lại, không thêm gói nữa.
- **Đề xuất nhỏ nhất:** lúc tạo Truyện, lưu kèm cách viết và gói của mặc định, cùng lượt P-F62 thêm danh sách tính năng (hàng 20). Bộ công cụ ghi «Kết hợp · theo mặc định», ô Gói mở sẵn; thêm gói thì giữ nguyên phần đang có. Truyện cũ chưa lưu tên: so tính năng với bốn cách viết, khớp thì ghi tên đó; không khớp mới cần chọn trước, như đề xuất đã chốt.
- **Phiếu hoặc bảng phải đổi:** P-F62 hàng 8, 14 và Hợp đồng hàng 20; `bo_cong_cu.schema.json` nếu cần.
- **Ai quyết:** TL. Phần hiển thị chủ dự án đã chốt.

### MD-438 · 🟠 · Bật riêng Timeline cho Quyển đang viết, mà mở Chương của Quyển đó thì cột công cụ không có Timeline

- **Tài liệu muốn:** «Quyển dự kiến dùng Timeline dù cấp Truyện đang tắt công cụ đó» (HS `:217`); «Quyển có thể bật công cụ đang Tắt ở cấp Truyện» (09 `:174`). P-F14 ca 12 cũng ghi «cột chỉ hiện công cụ đang bật ở **nơi đang viết**».
- **Hiện đang:** cột hỏi công tắc theo Truyện, không theo Quyển của Chương (`StudioPage.svelte:1101`). Tab và Bảng lệnh cũng vậy (`:619`, `:652`, đọc mã). Thử trên app: tắt Timeline ở Truyện, bật ở Quyển 2, mở «Cầu Bến Gió» thuộc Quyển 2:
  - Cột chỉ có Kiểm tra, Ý tưởng, Phiên bản.
  - Bôi đen một câu, «Tạo cảnh từ vùng chọn…» vẫn có và chạy: «Đã tạo cảnh «Mái chèo».». Lõi cũng cho, đúng luật. Nhưng không có chỗ nào cạnh bản văn để xem cảnh vừa tạo.
  - Cùng gốc với MD-135. P-F62 hàng 5 (`:41`) chỉ kể trang Truyện, trang Quyển và địa chỉ cũ; hàng 12b là chiều ngược lại. Làm đủ hai hàng thì cột vẫn thiếu.
- **Tác giả gặp gì:** Quyển 1 viết theo mạch, Quyển 2 muốn dựng cảnh trước nên bật Timeline riêng. Viết Chương đầu của Quyển 2, chia được ba cảnh, rồi không tìm thấy cảnh nào. Tưởng là app không lưu.
- **Đề xuất nhỏ nhất:** P-F62 thêm hàng 5b: cột, tab và Bảng lệnh xét công tắc ở Quyển của Chương đang viết; bài không có Quyển thì xét ở Truyện. Đổi khung sang Chương của Quyển khác thì cột theo. `StudioPage.svelte` và `tool-rail/` đã có trong Phạm vi sửa.
- **Phiếu hoặc bảng phải đổi:** P-F62 hàng 5.
- **Ai quyết:** TL.

### MD-439 · 🟠 · Bộ công cụ của Quyển báo «Gắn cảnh cần Timeline ở mức Nâng cao», trong khi mức Cơ bản đã đủ

- **Tài liệu muốn:** nơi mở công cụ phải cho biết đúng «lý do thiếu khả dụng» (09 `:174`). 17 §4.2 xếp «Thứ tự kể, Arc, cảnh, neo» ở mức Cơ bản.
- **Hiện đang:** mở Bộ công cụ vào dòng Timeline rồi chọn một Quyển thì có dải báo này, tới khi Timeline lên Nâng cao (`ToolsetPage.svelte:118`).
  - Dải chép từ A22 mục 1, vẽ khi cảnh còn thuộc mức Nâng cao. Nay mọi lệnh cảnh chỉ xét `tl.lin`, mức Cơ bản. Thử: Truyện mới, Timeline Cơ bản, tạo cảnh từ vùng chọn chạy được trên app và ở lõi.
  - Lối tới hôm nay: Thư viện chức năng › «Bật…» ở Timeline, rồi đổi Phạm vi sang Quyển. Bật xong, dải vẫn còn.
  - Sau P-F62 thì gặp thường hơn: hàng 12b (`:56`) đưa thẳng tác giả từ cột Timeline tới đúng trang này. Hàng 1 lại làm mờ «Nâng cao» vì chưa có gì trong đó, nên dải đòi một mức không bấm được.
- **Tác giả gặp gì:** đang viết Quyển 2, cột báo Timeline đang tắt ở Quyển này, bấm «Bật Timeline…». Bật xong vẫn thấy dải cảnh báo đòi mức Nâng cao, mà nút Nâng cao mờ. Kết luận là chưa dùng được cảnh ở Quyển này.
- **Đề xuất nhỏ nhất:** bỏ dải và khóa `toolset.page.scene_hint`; dòng Timeline đã được tô sẵn. Câu 24 của Kế hoạch (gắn đoạn vào cảnh dự kiến có sẵn ở mức nào) chưa chốt, nhưng trả lời cách nào thì câu chung như nay vẫn sai.
- **Phiếu hoặc bảng phải đổi:** P-F62 hàng 12b; A22 mục 1 và `:424`; 09 TL-03 theo câu 24.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Mới: bấm «+ Tạo Truyện» có mở hộp hỏi cách viết, gói thể loại trước không?** Nay không: bấm là vào trang Truyện. Bảng A10 có vẽ bước chọn đó, còn A0 và đặc tả thì tạo ngay (MD-436). **Đề xuất:** không mở hộp. Truyện tạo ngay theo mặc định; muốn thêm gói thì vào Bộ công cụ, ở đó ô Gói mở sẵn. **Nên trả lời trước khi P-F62 có người nhận.**
2. **Còn chờ từ 30/12 (Kế hoạch đợt 5 và 6, câu 24): gắn đoạn vừa viết vào một cảnh dự kiến có sẵn có ở mức Cơ bản không?** **Đề xuất:** có, như TL; Timeline Nâng cao trong bản này chưa có gì để bật.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-133, MD-134, MD-136 | Còn. P-F62 hàng 1 đến 4, sẵn sàng, chưa ai nhận. Danh mục cách viết và gói không đổi từ lượt trước |
| MD-135 | Còn. P-F62 hàng 5, 9. Phần sót: MD-438 |
| MD-137 | Đã sửa 31/12 (P-F14, P-E99) |
| MD-138 | Kế hoạch đợt 6 |
| MD-259, MD-260 | Còn. P-F62 hàng 9b, 11 đến 11e |
| MD-261 đến MD-264, MD-287 | Còn. P-F62 hàng 18, 19, 20, 3, 3b |
| MD-356 | Còn. P-G89 ca 9, sẵn sàng, chưa ai nhận |
| MD-357 | Chốt 01/01 15:11: có. P-F62 hàng 11f, 11g; P-F58 hàng E |
| MD-358 | Còn. P-F62 hàng 12d |
| MD-359 | Còn. P-F90 ca 12 |

**Ghi thêm cho hàng 12 của P-F62, không phải phát hiện:** tab Mệnh đề lên kho thật sau khi phiếu được viết (P-E42, gộp 02/01). Khối báo tắt của nó không có nút mở Bộ công cụ, vì `LivePropositions.svelte:770` không truyền `onopentools`; `propositions/` cũng chưa có trong Phạm vi sửa.

Cập nhật ở sổ: MD-386 ghi P-G72 ca 6b; MD-432 đến MD-434 ghi P-K53, MD-435 ghi P-G21 ca 9, lấy ở các phiếu trên `main`; MD-357 sửa số hàng.
