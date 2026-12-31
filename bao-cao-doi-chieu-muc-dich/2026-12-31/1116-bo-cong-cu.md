# Đối chiếu mục đích · Cách viết, gói công cụ, mức Cơ bản và Nâng cao · 2026-12-31 11:16

- **Tạo lúc** 2026-12-31 11:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 10:16](../2026-12-30/1016-bo-cong-cu.md).
- **Main** 14505b312cc015b4899eeecfb59aaa3ad5453f1d · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Bộ công cụ nay chạy trên kho thật (P-E04), và P-F62 đã nhận gần hết mục cũ. Chỗ lệch mới nặng nhất: «Mặc định cho Truyện mới» ghi «Chỉ áp cho Truyện tạo sau này», nhưng chọn «Viết tự do» ở đó thì Wiki Dùng chung của cả Thư viện cũng tắt. 0 🔴, 4 🟠, 2 🟡, 1 câu hỏi. P-F62 đang sẵn sàng, chưa ai nhận: nên thêm trước khi có người làm.

**Cách kiểm.** App trên `main`, bộ lệnh mẫu, Chromium 1440x900: trang Truyện, Bộ công cụ, Thư viện, Soạn thảo, Bảng lệnh. Bốn ca tạm trên lõi thật (Linux), viết trong một bản chép ngoài repo, đi qua `change_tools` như app (MD-259 đến MD-262, MD-264). MD-263 chỉ đọc tài liệu, phiếu, mã và DDL.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; cửa sổ dưới 1440 px; màn Cấp bậc trên kho thật (P-E38, P-F24 chưa làm). Bộ mẫu coi Hành trình viết là đang bật dù Bộ công cụ ghi tắt, nên MD-260 lấy kết quả từ lõi, không lấy từ app mẫu.

**Hai kiểu tác giả đã đi thử:** người viết theo mạch, muốn Truyện sau cũng gọn, nhưng có hồ sơ dùng chung cho cả bộ (HS `:79`, `:126`); và người dựng thế giới trước, viết tu chân (HS `:94`, Lilikan-doc `01:77`). Thêm một ca người tự dịch truyện của mình (HS `:83`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Thư viện → «Bộ công cụ cho Truyện mới» → Viết tự do → Áp | 4 lần bấm; xem trước ghi tắt Wiki, Quan hệ, Timeline | Không |
| Rồi Thư viện → Wiki → «+ Tạo hồ sơ» → Thuộc về: Dùng chung | «Tính năng này đang tắt ở đây.», không có lối bật | Có (MD-259) |
| Truyện mới → Bộ công cụ → hàng Quan hệ, bấm «Nâng cao» | «Cơ bản → Nâng cao»; hệ cấp bậc vẫn tắt | Có (MD-261) |
| Bật Đối chiếu bản dịch, sau đó thêm gói «Dịch, Song ngữ» | «Không có công cụ nào đổi.» | Có (MD-262) |
| Thêm gói «Truyện ngắn, Tản văn» | «Không có công cụ nào đổi.» | Có (MD-264) |
| Tắt Timeline → mở Chương → gõ «cong cu» ở Bảng lệnh | nút Timeline đã mất khỏi cột; có «Mở Bộ công cụ của Truyện này» | Không, MD-137 đã sửa |

## Mong muốn và hiện trạng

Đọc lại nguồn trước khi xem phiếu và mã. Bảy mong muốn của lượt trước vẫn đúng; số 3, 4 nói rõ thêm, số 8 là mới. «LD» là Lilikan-doc `nghien-cuu/`; «HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «17» là `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md`; «09», «16» là các tệp cùng số ở đó. «A10», «A22» là bản chữ ở `docs/thiet-ke/van-ban/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới tạo Truyện cần viết được ngay, để không bị ép quyết định khi chưa biết đủ | LD `01:26`; HS `:209`, `:303` | **Đạt** | Truyện mới theo Kết hợp, không hỏi gì |
| 2 | Người viết theo mạch cần chỉ thấy Ý tưởng và Tìm kiếm, không bị nhắc thiếu Wiki, để giữ mạch | HS `:79`, `:90`, `:266` | **Đạt** | Cột công cụ ẩn đúng (P-F14); cột Kiểm tra ẩn mục Từ khóa Wiki khi Wiki tắt (đọc mã, `live-checks.ts:49`) |
| 3 | Người dựng thế giới hoặc viết theo thể loại cần mở đúng nhóm công cụ của mình trong ít bước | HS `:94`, `:106`; LD `01:77`; A10 mục 4 | **Đạt một phần** | Đã có phiếu: MD-133, MD-134, MD-136 (P-F62). Chưa có: MD-260, MD-261, MD-264 |
| 4 | Tác giả đổi cách làm giữa chừng cần xem trước, giữ mục tự chỉnh, hoàn tác được, và không bị đổi khi chưa bấm gì | HS `:83`, `:307`, `:323` | **Đạt một phần** | Xem trước, Hoàn tác chạy đúng. Còn MD-262, MD-263 |
| 5 | Tác giả viết bộ nhiều Quyển cần mỗi Quyển một mức riêng | HS `:217`, `:272`; 09 `:174` | **Chưa tới** | P-F62 hàng 5, 9, 15 |
| 6 | Tác giả cần biết mức đang dùng, từ đâu ra, và vì sao một thứ chưa dùng được | HS `:217`; 09 `:174` | **Sai** ở hai chỗ | MD-259, MD-260; phần còn lại ở P-F62 hàng 2, 7, 12 |
| 7 | Tác giả cần được gợi ý công cụ đúng lúc, hoãn hay bỏ được | HS `:213`, `:318` | **Chưa tới** | Kế hoạch đợt 6 (MD-138) |
| 8 | Tác giả viết nhiều truyện cùng một thế giới cần hồ sơ Dùng chung luôn dùng được, dù từng truyện chọn cách viết khác nhau | HS `:126`; 17 `:130`, `:158` | **Sai** | MD-259 |

## Phát hiện

### MD-259 · 🟠 · Đổi «Mặc định cho Truyện mới» làm tắt luôn Wiki Dùng chung và ô ghi ý của Thư viện, trong khi màn ghi «Chỉ áp cho Truyện tạo sau này»

- **Tài liệu muốn:** hồ sơ nhiều Truyện cùng dùng «đặt trong **Dùng chung**» (HS `:126`). Màn phải cho biết nguồn thiết lập và lý do thiếu khả dụng (09 `:174`). 17 `:130` có nói mặc định này cũng «dùng ở cấp Thư viện», nhưng không màn nào nói lại điều đó.
- **Hiện đang:** đầu trang ghi «Chỉ áp cho Truyện tạo sau này» (`toolset/vi.json:103`); xem trước chỉ ghi «Tắt Wiki. Tắt Quan hệ và thế giới. Tắt Timeline.». Thử tiếp:
  - Chọn «Viết tự do»: tạo hồ sơ Dùng chung bị từ chối, hồ sơ Dùng chung đang có chỉ còn xem được. Lõi thật trả `module.off` (`wiki.prof`). Truyện cũ đang bật Wiki không đổi, nhưng hồ sơ Dùng chung thì sửa từ đâu cũng xét công tắc của Thư viện.
  - Chọn «Tự chọn từ đầu»: Ctrl+Shift+I ở Thư viện báo «Ý tưởng đang tắt ở Thư viện nên chưa ghi được. Bật lại ở Bộ công cụ.». Không có màn nào tên như vậy cho Thư viện; phải đoán ra là «Mặc định cho Truyện mới».
  - P-F62 hàng 11 đưa lối này vào Cài đặt, vẫn với tên «Mặc định cho Truyện mới». Không phiếu nào nói tới phần Thư viện.
- **Tác giả gặp gì:** viết bộ ba truyện chung một thế giới, 40 hồ sơ để ở Dùng chung. Định viết thêm một truyện ngắn cho nhẹ nên đặt mặc định là Viết tự do. Tuần sau mở hồ sơ Dùng chung để sửa thì «Tính năng này đang tắt ở đây.». Vào Bộ công cụ của Truyện thấy Wiki đang bật, nên tin là app hỏng.
- **Đề xuất nhỏ nhất:** theo câu hỏi 1. Nếu giữ như nay thì ít nhất: câu đầu trang ghi «Áp cho Truyện tạo sau này và cho công cụ của Thư viện: Wiki Dùng chung, ý ở Thư viện, Hành trình viết»; xem trước có dòng «Hồ sơ Dùng chung chỉ còn xem được»; mọi câu «đang tắt» ở cấp Thư viện có nút mở đúng phạm vi đó.
- **Phiếu hoặc bảng phải đổi:** P-F62 hàng 11, 12; 17 `:130`; A22 `:114`.
- **Ai quyết:** chủ dự án (câu hỏi 1), rồi TL.

### MD-260 · 🟠 · Bật Hành trình viết ở Truyện, hay chọn gói Đăng kỳ, Đời thường: app báo đã bật mà công cụ vẫn tắt

- **Tài liệu muốn:** màn phải nêu «lý do thiếu khả dụng» (09 `:174`). Gói Đời thường là «mục tiêu chữ giữ nhịp» (A10, dữ liệu gói `life`).
- **Hiện đang:** Hành trình viết chỉ xét công tắc của Thư viện (`m08_journey/mod.rs:55-61`), mà mặc định của Thư viện không có nó. Thử trên lõi: kho mới, bật Hành trình viết ở Truyện, trạng thái Truyện là bật, đặt mục tiêu vẫn trả `module.off` (`jour.goal`). Thêm cả gói Đăng kỳ và Đời thường cũng vậy. Chỉ khi bật ở «Mặc định cho Truyện mới» mới chạy.
  - Trên Truyện theo Kết hợp, gói Đời thường chỉ thêm đúng công cụ này, nên chọn gói đó là không được gì.
  - P-F51 hàng 8b đã sửa nút ở tab Hành trình viết cho dẫn đúng phạm vi. Bộ công cụ của Truyện, của Quyển và hai gói thì chưa phiếu nào nhận.
- **Tác giả gặp gì:** đăng kỳ, muốn giữ 2.000 tiếng mỗi ngày. Chọn gói «Đăng kỳ, Web novel», thấy «Đã áp». Mở Hành trình viết thì «đang tắt ở Truyện này», quay lại Bộ công cụ của Truyện thì công tắc đang bật.
- **Đề xuất nhỏ nhất:** như P-F62 hàng 9 đã làm cho Quyển: ở phạm vi Truyện và Quyển, hàng Hành trình viết ghi «Theo cả Thư viện», kèm nút bật ở đó. Chọn gói có Hành trình viết khi Thư viện đang tắt thì xem trước có dòng «Hành trình viết: bật cho cả Thư viện», bỏ được.
- **Phiếu hoặc bảng phải đổi:** P-F62, thêm một hàng cạnh hàng 9.
- **Ai quyết:** TL.

### MD-261 · 🟠 · Quan hệ đang bật, lên cả «Nâng cao», mà hệ cấp bậc vẫn tắt và không nơi nào nói

- **Tài liệu muốn:** thang bậc lớn là mức **Cơ bản** của Quan hệ (09 `:797`; 17 bảng §4.2, hàng Quan hệ: «Quan hệ trực tiếp, gia phả, thang bậc lớn»). «Bật NC là mở đúng phần đó, dữ liệu dùng chung một mô hình» (A10 mục 3).
- **Hiện đang:** «Kết hợp» và «Lập kế hoạch» bật `wiki.rel` mà không bật `wiki.stat` (`danh_muc_ma.toml:254-255`). Trong 13 gói, chỉ Tiên hiệp và LitRPG thêm nó. Thử trên lõi, Truyện mới: hàng Quan hệ ghi «Cơ bản», `wiki.stat` tắt; bấm lại «Cơ bản» không có gì; lên «Nâng cao» thì phần nâng cao bật mà hệ cấp bậc vẫn tắt. Chỉ tắt hẳn Quan hệ rồi bật lại mới có.
  - Chốt không bật từng tính năng (A1.2 #109) khiến công tắc `wiki.stat` không có chỗ bấm. P-F24 `:40`, P-F30 `:37`, P-E38 `:40` đều ẩn cả phần khi nó tắt.
  - P-F62 hàng 2 chỉ nêu phần thêm, phần bớt, nên không cho thấy phần còn thiếu. Cùng loại với MD-134, nhưng ca đó chỉ sửa bốn gói.
- **Tác giả gặp gì:** viết huyền huyễn tự do, dùng Truyện mới với Kết hợp. Bản có P-F24 ra, Trợ giúp nói có «Cấp bậc». Mở Quan hệ của Hạnh không thấy, bật Nâng cao cũng không thấy. Không ai đoán ra là phải tắt đi bật lại.
- **Đề xuất nhỏ nhất:** thêm `wiki.stat` vào mọi cách viết và gói đã có `wiki.rel`, cùng lượt P-F62 sửa danh mục; và cho «Lên Nâng cao» bật luôn phần Cơ bản còn thiếu. Đổi lại, Truyện không có tu luyện sẽ thấy thêm mục «Cấp bậc» trong danh sách cách xem của nhân vật (P-E64 `:77`).
- **Phiếu hoặc bảng phải đổi:** P-F62 (hàng 4, Phạm vi danh mục); P-C25 Bất biến 3 là chỗ đặt luật «Lên Nâng cao»; A10 mục 2.
- **Ai quyết:** TL.

### MD-262 · 🟠 · Đã tự bật một công cụ rồi mới chọn gói thì gói không thêm phần nâng cao của công cụ đó, và app nói «Không có công cụ nào đổi»

- **Tài liệu muốn:** giữ lựa chọn chỉnh tay khi đổi mẫu (HS `:83`). Nhưng ghim ở mức X chỉ là lựa chọn cho các tính năng «có mức ≤ X» (17 `:144`); phần cao hơn vẫn theo gói.
- **Hiện đang:** bấm bật một công cụ thì lõi ghi kèm dòng «tắt» đã ghim cho mọi phần Nâng cao mà tác giả chưa hề chạm (`tool_edit.rs:149`). Thử trên app và lõi: bật Đối chiếu bản dịch, rồi thêm gói «Dịch, Song ngữ»: Thuật ngữ vẫn tắt, xem trước ghi «Không có công cụ nào đổi.». Truyện khác chọn thẳng gói đó thì có Thuật ngữ.
  - Ý tưởng cũng vậy: tắt rồi bật lại, sau đó chọn «Lập kế hoạch» thì vòng đời của ý vẫn tắt. P-F62 hàng 17 sẽ gặp đúng ca này: nó ghi «mục tác giả tự tắt vẫn tắt», mà đây là phần tác giả tự **bật**.
- **Tác giả gặp gì:** thử bật Đối chiếu bản dịch trước cho biết, thấy hợp nên thêm gói «Dịch, Song ngữ» để có Thuật ngữ. App nói không có gì đổi. Tin là gói này trống, và tự ghi thuật ngữ ra tệp ngoài.
- **Đề xuất nhỏ nhất:** «Bật» và «Về Cơ bản» không ghim tắt phần Nâng cao khi chưa có nguồn nào đang bật nó. Nếu giữ như nay thì xem trước có dòng «Đối chiếu bản dịch giữ mức Cơ bản bạn đã chọn, gói có thêm: Thuật ngữ», kèm «Dùng theo gói».
- **Phiếu hoặc bảng phải đổi:** P-F62, thêm một hàng và một ca lõi.
- **Ai quyết:** TL.

### MD-263 · 🟡 · Đổi nội dung một cách viết hay gói ở bản app sau thì Truyện đang dùng nó đổi theo, không báo

- **Tài liệu muốn:** «Cập nhật định nghĩa mẫu chỉ có hiệu lực khi tác giả chọn áp lại» (HS `:83`). Khi danh mục có bản 2 thì thêm cột phiên bản vào `kit_applies` «trước khi đổi danh mục» (17 `:138`).
- **Hiện đang:** `kit_applies` chưa có cột đó (`0007_n6_cau_hinh.sql:76`), lượt áp chỉ giữ tên bộ. P-F62 đổi năm gói và hai cách viết, ghi rõ Truyện đang dùng sẽ theo nội dung mới. Làm trước bản beta thì chưa ai bị; #409 (30/12 09:30, mục 9) và MD-134 đã nhắc thứ tự này. Điều chưa ai nhận là cột phiên bản cho những lần đổi sau. Hai Truyện cùng ghi «Kết hợp» cũng sẽ khác nhau: Truyện nhận mặc định lúc tạo thì đứng yên, Truyện tự chọn thì đổi.
- **Tác giả gặp gì:** cập nhật app giữa Chương 80, Truyện «Viết tự do» tự có thêm hoặc mất công cụ. Không có lượt nào để Hoàn tác.
- **Đề xuất nhỏ nhất:** P-F62 sửa danh mục xong thì coi đó là bản 1. Một phiếu lõi nhỏ thêm cột phiên bản trước lần đổi danh mục kế tiếp, và phải xong trước lần đó nếu bản beta đã ra.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi mới cỡ XS, hoặc một dòng ở Kế hoạch đợt 5.
- **Ai quyết:** TL.

### MD-264 · 🟡 · Gói «Truyện ngắn, Tản văn» không làm gì cả, và app không nói vì sao

- **Tài liệu muốn:** bảng A10 có một câu cho mỗi gói; gói này là «Không thêm công cụ; hợp với Viết tự do» (dữ liệu của `A10-Bo-cong-cu.dc.html:1122`).
- **Hiện đang:** danh mục chỉ chép tên và tính năng (`danh_muc_ma.toml:279`, danh sách rỗng), bỏ câu đó. Chọn gói trên cả bốn cách viết đều ra «Không có công cụ nào đổi.». P-F62 hàng 3 sẽ hiện «Thêm …» lấy từ danh mục, nên gói này thành dòng trống; hàng 8 lại đưa danh sách gói lên hộp Truyện mới.
- **Tác giả gặp gì:** viết truyện ngắn, chọn đúng tên thể loại của mình để được gọn. Wiki, Quan hệ, Timeline vẫn còn nguyên. Thứ cần chọn là «Viết tự do», nhưng không gì chỉ ra điều đó.
- **Đề xuất nhỏ nhất:** dòng phụ của gói này là «Không thêm công cụ; hợp với Viết tự do». Hoặc bỏ nó khỏi danh sách chọn.
- **Phiếu hoặc bảng phải đổi:** P-F62 hàng 3.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Đổi «Mặc định cho Truyện mới» có đổi luôn công cụ của Thư viện không?** Công cụ của Thư viện là Wiki Dùng chung, ý ghi ở Thư viện, Timeline độc lập và Hành trình viết. Nay là có, theo 17 `:130`, nhưng màn nói ngược lại. *Đề xuất:* không. Mặc định chỉ áp cho Truyện tạo sau; ở Thư viện thì Wiki, Ý tưởng, Timeline luôn dùng được, còn Hành trình viết có một công tắc riêng cho cả máy ở Cài đặt. **Nên trả lời sớm:** P-F62 dựng nhóm «Công cụ» ở Cài đặt và đang sẵn sàng.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-133, MD-134, MD-135, MD-136 | Còn, thử lại vẫn như cũ ở phần đã thử (gói Tiên hiệp, Trinh thám, Đồng nhân, Đa tuyến vẫn thiếu `tl.cal`; xem trước chỉ ghi «Cơ bản → Nâng cao»). P-F62 sẵn sàng, chưa ai nhận |
| MD-137 | **Đã sửa 31/12.** Cột công cụ ẩn nút của công cụ tắt (P-F14); Bảng lệnh có «Mở Bộ công cụ của Truyện này» (P-E99) |
| MD-138 | Kế hoạch đợt 6 |
| Câu hỏi 1, 2 của lượt trước | Đã trả lời 30/12 14:09, vào P-F62 hàng 8, 9 |

Đã có nơi nhận nên không ghi lại: câu «đang tắt» không có lối bật, ở cấp Truyện và Quyển (P-F62 hàng 7, 12); Quay lại không về đúng liên kết (HD-267); nút lớn ở đầu Thư viện (MD-143, P-E57, P-F62); mức hiện của Ý tưởng ở Truyện mới (Kế hoạch mục 4 câu 12); nhắc thiếu giờ khi gói bật Thời gian thế giới (P-G39).

Cập nhật ở sổ: MD-253 đến MD-258 ghi `TL nhận` theo phiếu đang có trên `main`; hai câu hỏi 30/12 08:15 về tiến độ ghi câu trả lời 31/12 10:05 ở Kế hoạch mục 4 câu 13, 14.
