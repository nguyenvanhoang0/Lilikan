# Đối chiếu mục đích · Dịch và đối chiếu, thuật ngữ, nhiều ngôn ngữ · 2026-12-31 10:21

- **Tạo lúc** 2026-12-31 10:21 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 9:14](../2026-12-30/0914-ban-dich.md).
- **Main** ef195736c72a858152d88a6bfd29d16c2bcff0d9 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Lõi đã đổi được ngôn ngữ của tài liệu (MD-126), các mục cũ khác đều có phiếu, chưa làm. Chỗ lệch mới nặng nhất: Soạn thảo vẫn coi mọi bài là tiếng Việt, nên mục Kiểm tra báo «“the” × 12», «“and” × 5» trên bản dịch tiếng Anh. 0 🔴, 6 🟠, 0 🟡, không có câu hỏi mới, 2 câu còn chờ.

**Cách kiểm.** Soạn thảo thật trên `main` với bộ lệnh mẫu, Chromium 1440x900 (MD-253). Bộ tính của Kiểm tra chạy riêng với hai ngôn ngữ (MD-253). Bốn ca tạm trên lõi thật (Linux), viết trong một bản chép ngoài repo (MD-254 đến MD-257). Hai màn mẫu Thuật ngữ và Đối chiếu bản dịch chỉ mở xem lại.

**Chưa kiểm:** tạo, mở và rà bản dịch trên app, vì P-F58, P-F59, P-F60, P-E35 chưa làm: phần đó chỉ đọc phiếu và lõi. MD-258 chỉ đọc phiếu, thiết kế và mã. Cửa sổ Tauri, Windows, bộ gõ, cửa sổ dưới 1440 px cũng chưa kiểm.

**Hai kiểu tác giả đã đi thử:** người tự dịch truyện của mình sang tiếng Anh, ghi thuật ngữ trong lúc dịch (Lilikan-doc `08:264`); và người dựng thế giới trước, đã có hồ sơ Wiki cho mọi tên riêng (Lilikan-doc `01:77`). Người viết theo mạch, chưa dịch thì không gặp phần này, đúng mong muốn.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Viết hai đoạn tiếng Anh, mở Kiểm tra | 8 dòng «từ lặp», đều là the, and, in, had, was… | Có (MD-253) |
| Tạo bản dịch, chưa gõ chữ nào, hỏi trạng thái | «Khớp với bản gốc» | Có (MD-254) |
| Đặt Truyện là tiếng Anh khi đã có hai Chương | hai Chương cũ vẫn là tiếng Việt | Có (MD-255) |
| Ghi «Heart Sword» ở Tên khác của hồ sơ Kiếm Tâm, rồi xem Thuật ngữ | vẫn là «chưa có tên đích» | Có (MD-256) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng; mong muốn 4 và 6 nói rõ thêm. «LD» là Lilikan-doc `nghien-cuu/`; «04», «09», «16» là các tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dịch một Chương cần bản gốc và bản dịch cạnh nhau, đúng phiên bản, để dịch mà không lẫn bản | LD `01:130`; 09 `:1228-1229`; 04 NN-08 | **Chưa tới** | P-F58 |
| 2 | Tác giả sửa bản gốc sau khi đã dịch cần biết chỗ nào đổi, để chỉ dịch lại chỗ đó | 04 NN-08, KT-NN-03; 09 `:1271` | **Chưa tới** | P-F59 |
| 3 | Người dịch cần ghi và tra thuật ngữ ngay trong lúc dịch, vì ít ai lập bảng trước | LD `01:130`, `08:264`; 16 `:209` | **Chưa tới** | P-F60 |
| 4 | Người dịch cần giữ một cách dịch cho mỗi tên suốt truyện, kể cả khi đổi ý giữa chừng, để không có hai kiểu | LD `01:40`, `01:77`; 09 `:1275-1277` | **Đạt một phần** | Tên trong Wiki: MD-256. Đổi cách dịch: MD-258 |
| 5 | Tác giả gửi Chương cho người dịch, biên tập cần một gói đủ ngữ cảnh và không lộ bí mật | 04 NN-08; 09 `:1279-1284` | **Chưa tới** | P-E35, còn hở MD-257 |
| 6 | Tác giả viết nhiều ngôn ngữ cần mỗi khung dùng đúng bộ đếm và công cụ của ngôn ngữ đang mở | 09 `:352`, `:1234`; 04 NN-06 | **Sai** | MD-253, MD-255 |
| 7 | Tác giả dịch cả Truyện cần biết Chương nào đã dịch, chưa dịch, cần rà | 16 `:208`; LD `01:40` | **Chưa tới** | P-G25, P-F60; nhãn sai nghĩa: MD-254 |

## Phát hiện

### MD-253 · 🟠 · Kiểm tra coi bản tiếng Anh là tiếng Việt, nên báo «the», «and», «was» là từ lặp

- **Tài liệu muốn:** «Mỗi khung đọc đúng ngôn ngữ của tài liệu đang mở» (09 `:352`); «Từng khung áp dụng ngôn ngữ bản đang mở cho bộ đếm và công cụ ngôn ngữ phù hợp» (09 `:1234`; `L3-Quy-tac-bo-cuc.md:115`).
- **Hiện đang:** vùng viết và cột Kiểm tra lấy ngôn ngữ **giao diện** (`DocPane.svelte:177`, `StudioPage.svelte:1024`), dù `ed_doc_open` nay đã trả `language_tag`. Thử hai đoạn văn tiếng Anh bình thường, 85 từ: 8 dòng từ lặp, đầu bảng là «“the” × 12», «“and” × 5»; ghi «85 tiếng» và «câu quá 40 (Tiếng Việt)». Bộ tính đã có sẵn ngưỡng và hư từ tiếng Anh: ba đoạn, chạy với `vi` ra 9 dòng, với `en` ra 0. TL đã đồng ý đổi «khi P-G24 gộp» (#1497, 30/12). P-G24 đã gộp, mà không phiếu nào ghi việc này.
- **Tác giả gặp gì:** dịch xong Chương 12 sang tiếng Anh, mở Kiểm tra để rà. Danh sách đầy mạo từ và liên từ, chỗ lặp thật bị đẩy xuống dưới «Xem thêm». Bấm «Bỏ qua» từng từ, sang Chương 13 lại đủ, rồi bỏ luôn công cụ. Câu dài 35 từ thì không báo, vì ngưỡng tiếng Việt là 40, tiếng Anh là 30.
- **Đề xuất nhỏ nhất:** hai chỗ trên đọc `language_tag` của Doc đang mở, đọc lại sau khi đổi ngôn ngữ. Ô đếm ghi «từ» với tài liệu không phải tiếng Việt.
- **Phiếu hoặc bảng phải đổi:** P-F79 (đang sửa đúng cột này, `san_sang`) thêm một ca. Nên xong trước P-F58.
- **Ai quyết:** TL.

### MD-254 · 🟠 · Bản dịch còn trống hay mới dịch vài câu sẽ hiện «Khớp với VI v2» ở danh sách Chương

- **Tài liệu muốn:** ba trạng thái «Chưa rà, Đã rà, Cần rà» (09 `:1271`); trang của Truyện có lọc «Chưa rà» (16 `:208`).
- **Hiện đang:** P-F60 ca 1 ghi cột có «Chưa rà», nhưng Hợp đồng (`:50`) bảo cột ghi «Khớp với VI v2», «không gọi «Chưa rà»». Câu đó được chốt 28/12 cho **đầu khung**, nơi tác giả đang nhìn thấy bản dịch (P-B86 `:131-132`). Ca tạm trên lõi: bản dịch vừa tạo, chưa có chữ, là `Current`; gõ hai từ vẫn `Current`; thêm một dấu phẩy ở bản gốc thì thành `NeedsReview`. Lượt đọc `tr_story_status` của P-G25 không cho biết bản dịch có chữ hay chưa.
- **Tác giả gặp gì:** tạo sẵn bản tiếng Anh cho 10 Chương, dịch xong 4, đang dở 1. Ba tuần sau mở trang Truyện: cả 10 hàng đều «Khớp với VI v2», đọc như đã xong. Phiếu không nói lọc «Chưa dịch» có gồm 5 Chương trống không. Phải mở từng Chương để biết.
- **Đề xuất nhỏ nhất:** cột dùng «Trống», «Chưa rà», «Đã rà», «Cần rà»; bản trống tính vào lọc «Chưa dịch» và không bao giờ «Cần rà». Câu ở đầu khung giữ như đã chốt. `tr_story_status` trả thêm một cờ «có chữ».
- **Phiếu hoặc bảng phải đổi:** P-G25 (`san_sang`, chưa ai nhận, nên thêm trước khi làm); P-F60 `:50` và ca 3.
- **Ai quyết:** TL.

### MD-255 · 🟠 · Truyện viết bằng tiếng Anh đã có 40 Chương thì phải đổi ngôn ngữ từng Chương

- **Tài liệu muốn:** «Ghi ngôn ngữ ở cấp bản thảo», mức Cơ bản (09 `:1226`), để bộ đếm, công cụ và đối chiếu đúng ngôn ngữ (09 `:1234`).
- **Hiện đang:** hộp tạo Truyện không có ô ngôn ngữ (theo thiết kế, `A3-Form-thiet-ke-lai.md:142-144`), nên Truyện nào cũng bắt đầu bằng tiếng Việt. Hai lối sửa đang có phiếu đều chỉ đổi một tài liệu: «Ngôn ngữ…» ở ⋯ (P-F05 ca 7) và câu báo trong hộp bản dịch (P-F58 ca A). Ô «Dùng cho Chương tạo sau» chỉ áp cho Chương mới (P-C40 Bất biến 3). Ca tạm trên lõi: hai Chương có sẵn, đặt Truyện là `en`, tạo Chương ba: `vi`, `vi`, `en`.
- **Tác giả gặp gì:** viết 40 Chương tiếng Anh, tới lúc muốn dịch sang tiếng Việt mới gặp câu «đang ghi là Tiếng Việt». Đổi được Chương này, sang Chương sau lại gặp. 40 lần mở Chương, mở menu, chọn ngôn ngữ.
- **Đề xuất nhỏ nhất:** hộp «Ngôn ngữ…» có thêm ô «Đổi luôn 39 Chương khác đang ghi Tiếng Việt», không chọn sẵn. Chương vướng bản dịch thì bỏ qua và nêu tên. Hoàn tác được cả lượt.
- **Phiếu hoặc bảng phải đổi:** P-F05 ca 7. Cần một lệnh lõi đổi nhiều Doc trong một giao dịch (phiếu cỡ S, N3), hoặc P-F05 gọi lệnh sẵn có lần lượt và báo tiến độ.
- **Ai quyết:** TL.

### MD-256 · 🟠 · Wiki không có chỗ ghi tên tiếng Anh, còn bảng Thuật ngữ lại chờ tên đó

- **Tài liệu muốn:** «Wiki giữ một hồ sơ cho cùng một thực thể, với tên gốc, tên hiển thị, bí danh và thuật ngữ theo ngôn ngữ» (09 `:1275`); tra tên đa ngôn ngữ là mức Cơ bản (09 `:1231`). Mục Tổng quan của hồ sơ có «Tên theo ngôn ngữ» (`A15-Soan-Wiki.md:23`), và từ đó mở được Thuật ngữ (`A28-Thuat-ngu-ban-dich.md:126`).
- **Hiện đang:** lõi và màn Thuật ngữ đọc tên vai «bản dịch» của hồ sơ, nhưng không lệnh hay màn nào ghi vai đó, và không phiếu nào nhận «Tên theo ngôn ngữ». Chỗ duy nhất gõ được là «Tên khác»; lõi lưu nó theo ngôn ngữ của tên chính (`m02_wiki/profile/names.rs:185`). Ca tạm với Wiki thật: hồ sơ «Kiếm Tâm», thêm tên khác «Heart Sword»: lưu là `vi`, `alias`, và hồ sơ vẫn nằm trong danh sách «chưa có tên đích».
- **Tác giả gặp gì:** người dựng thế giới trước ghi tên tiếng Anh của 60 nhân vật, địa danh vào «Tên khác» khi lập hồ sơ. Bắt đầu dịch, mở Thuật ngữ: 60 hồ sơ «chưa có tên đích», gõ lại từ đầu. Mở hồ sơ thì không thấy cách dịch đã duyệt ở bảng kia.
- **Đề xuất nhỏ nhất:** không thêm chỗ lưu thứ hai. Khi `lang.term` bật, Tổng quan của hồ sơ có dòng «Tên theo ngôn ngữ» đọc từ thuật ngữ đã gắn hồ sơ («EN · Heart Sword · Đã duyệt»), kèm «Thêm…» mở hộp Thêm thuật ngữ điền sẵn hồ sơ. Ở nhóm «Chưa có tên đích», hộp Thêm gợi ý các «Tên khác» của hồ sơ để bấm chọn.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S sau P-F76; năm lệnh thuật ngữ sẵn có đủ dùng.
- **Ai quyết:** TL.

### MD-257 · 🟠 · Gói gửi người dịch chỉ ghi tên đích của hồ sơ, không ghi đó là tên của ai trong bản gốc

- **Tài liệu muốn:** gói có «bảng tên và thuật ngữ» (09 `:1282`); người nhận «xác định được người nói, người nghe và bối cảnh» (04, KT-NN-03).
- **Hiện đang:** dòng hồ sơ trong gói chỉ lấy một tên (`m10_tr/context.rs:264`). Ca tạm: hồ sơ «Kiếm Tâm» có thuật ngữ đã duyệt «Heart Sword», chọn hồ sơ vào gói; tệp xuất ra chỉ có «- Heart Sword». Hồ sơ chưa có tên đích thì ghi «- Lão Lục (Chưa có tên đích)». P-E35 đã thêm ghi chú cho dòng **thuật ngữ**, chưa nói gì về dòng **hồ sơ**.
- **Tác giả gặp gì:** chọn ba hồ sơ cho người dịch. Người dịch nhận «Heart Sword», «Old Sau», «Windward Wharf» mà không biết chữ nào trong bản tiếng Việt, phải hỏi lại hoặc đoán.
- **Đề xuất nhỏ nhất:** dòng hồ sơ ghi như dòng thuật ngữ: «Kiếm Tâm → Heart Sword». Chọn cả hồ sơ lẫn thuật ngữ của nó thì gộp một dòng. Gói đã xuất trước đó giữ nguyên.
- **Phiếu hoặc bảng phải đổi:** P-E35 (đang chờ, đã được sửa `m10_tr/`): thêm một câu ở Hợp đồng và một dòng Nghiệm thu.
- **Ai quyết:** TL.

### MD-258 · 🟠 · Đổi cách dịch của một tên thì không có lối tới các Chương đã dịch theo cách cũ

- **Tài liệu muốn:** khi một thuật ngữ được duyệt hoặc đổi, Soạn thảo «có thể hiển thị gợi ý rà lại ở bản dịch liên quan. Tác giả quyết định chấp nhận hoặc sửa cách dùng tại từng chỗ» (09 `:1277`). Bản dịch cần «ghi tên riêng và quyết định dịch» (LD `01:77`).
- **Hiện đang:** sửa Đích của một mục đã duyệt chỉ đổi dòng đó và đưa về Đề xuất (`m10_tr/terms.rs`, `save_term`). Khối «Câu có tên đó ở hai thứ tiếng» của A28 thì P-F76 `:48` để ngoài, không phiếu nào nhận. P-F60 chỉ tra lúc đang dịch câu mới. P-F21 thay chữ hàng loạt chỉ theo liên kết Wiki, mà liên kết ở bản dịch nằm ngoài miền (P-E47 `:56`).
- **Tác giả gặp gì:** dịch tới Chương 20 thì đổi «Heart Sword» thành «Heart of the Sword». Bảng ghi tên mới, 19 Chương trước vẫn tên cũ, và app không nói gì. Phải tự nhớ tên cũ rồi đi tìm.
- **Đề xuất nhỏ nhất:** sau khi đổi Đích, thông báo và trang đọc có «Tìm «Heart Sword» trong bản dịch EN», mở Tìm kiếm đã điền tên cũ. Không tự thay chữ.
- **Phiếu hoặc bảng phải đổi:** P-F60 thêm một ca; cần P-G25 ca 10b (tìm ra chữ trong bản dịch) xong trước.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Hai câu của lượt trước còn chờ, ở Kế hoạch đợt 5 và 6, mục 4:

1. **Câu 15: thuật ngữ do chính tác giả gõ có cần bấm Duyệt lần nữa không?** Đề xuất: «Thêm và duyệt» là nút chính, giữ «Để Đề xuất»; sửa ghi chú hay hồ sơ thì giữ Đã duyệt. **Nên trả lời sớm:** P-F76 (dựng lại đúng màn này) đang sẵn sàng, làm xong rồi mới đổi thì sửa hai lần.
2. **Câu 16: bản đầu có xuất được cả Truyện theo bản dịch không?** Đề xuất: có, ô «Ngôn ngữ» ở hộp Xuất; Chương chưa dịch thì nêu tên và bỏ qua.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-126 🔴 | **Còn, một nửa.** Lõi xong: đổi ngôn ngữ của tài liệu (P-G24, #1487), ngôn ngữ mặc định của Truyện (P-C40). App chưa có lối bấm: P-F05, P-F58, đều đang chờ. Truyện đã có nhiều Chương: MD-255 |
| MD-127 | Còn. P-G25 sẵn sàng, chưa ai nhận; mọi phiếu màn của bản dịch đều chờ nó |
| MD-128 | Còn. P-F59, chờ P-F58 và P-F46 |
| MD-129, MD-130 | Còn. P-F60, chờ P-F59 |
| MD-131 | Còn. P-E35, chờ P-F58; thêm MD-257 |
| MD-132 | Đã vào Kế hoạch đợt 6, «M10 bước 2» |

Đã có nơi nhận nên không ghi lại: ngôn ngữ khi nhập bản thảo từ tệp (P-G35 ca 13, P-F66 ca 8b); tìm và đổi tên bản dịch (P-G25 ca 10b, 10c); chữ dịch tính vào Sản lượng (P-G25 ca 10, TL chọn); mục tiêu tuần sau khi đổi ngôn ngữ (TL chọn giữ như nay) và ngôn ngữ của Chương ở trang Tiến độ (P-F58 dùng), đều trả lời ở #1487, 31/12 08:09.
