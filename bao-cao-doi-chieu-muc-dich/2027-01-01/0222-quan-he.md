# Đối chiếu mục đích · Quan hệ, gia đình, cấp bậc, kỹ năng · 2027-01-01 02:22

- **Tạo lúc** 2027-01-01 02:22 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; hai lượt trước là [30/12 0:20](../2026-12-30/0020-quan-he.md) và [31/12 1:11](../2026-12-31/0111-quan-he.md).
- **Main** dfad980aa738e6f06c7875e0ed263f6fa42657e9 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: nhân vật đổi nơi ở thì app từ chối và khuyên gỡ nơi ở cũ; làm theo là mất nơi ở của các Chương trước. 0 🔴, 3 🟠, 1 🟡, hai câu hỏi.

**Cách kiểm.** Lõi thật (Linux): bốn ca thử tạm trong bản sao ngoài repo, đã chạy đạt. Màn mẫu của P-E37 (`#/p/relations`) trên Chromium 1440x900, từ lúc thêm tới lúc đổi nơi ở. Phần còn lại đọc phiếu, thiết kế, mã.

**Chưa kiểm:** kho thật qua giao diện, vì màn chưa nối (P-E38, P-E62, P-F24, P-F30 `cho`; P-E64, P-G48 `san_sang`). 18 lệnh mới của P-E36 chỉ đọc mã, không gọi qua cửa sổ thật. Windows, bàn phím.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, ghi dần theo Chương (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:91`, viết tắt «HS») và người dựng thế giới, dựng cả họ trước khi viết (HS `:94`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Theo mạch: Hạnh ở Bến Gió từ Chương 1, tới Chương 9 lên Kinh thành (lõi) | Bị từ chối «đã đủ số» | Có (MD-318) |
| Cũng việc đó, kết thúc nơi cũ trước (màn mẫu) | Được, hai hộp, 12 lần bấm; thêm mới một nơi là 8 | Có: phải tự biết kết thúc ở Chương liền trước |
| Theo mạch: chú Sơn mất ở Chương 20, đóng hôn nhân, xem ở Chương 30 (lõi) | Lan còn trong cây, không còn là thím | Có (MD-319) |
| Dựng trước: nhà có mẹ kế, em chồng, cụ (lõi) | Có trong cây, không có từ nào | Có (MD-320) |

## Mong muốn và hiện trạng

Đọc lại nguồn trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» ở `docs/hien-hanh/`; «ĐT» là `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Người dựng thế giới cần ghi quan hệ, gia phả, hệ bậc khi chưa có Chương, để có nền trước khi viết | HS `:94`; 09 `:797` | **Chưa tới**: lõi đủ (P-G06 đã gộp); màn ở P-E38, P-F24 ca 1b | Phiếu |
| 2 | Người viết theo mạch cần thêm quan hệ dần, lúc thấy đáng công, để ít gián đoạn, không nhập hai lần | LD `01:151`, `01:159`; HS `:91` | **Đạt một phần** | MD-318 |
| 3 | Tác giả ngôn tình cần theo biến động tình cảm và quan hệ, để cảnh nào đúng cảnh đó | LD `01:77`; 02 `:222` | **Đạt một phần**: nhiều khoảng đã vào P-E38; cách gọi nhau thì **thiếu** | MD-321 |
| 4 | Tác giả sửa Chương cũ cần biết ai ở đâu, ở bậc nào lúc đó, để không dùng trạng thái về sau | LD `01:124`, `01:128`; 09 `:808` | **Đạt** ở lõi; câu báo của màn dẫn tới xóa lịch sử | MD-318 |
| 5 | Tác giả truyện có gia đình, dòng họ cần app tự nói ai là gì của ai, để không phải tự tính | 09 `:795`, `:808`; ĐT `:284`, `:366` | **Đạt một phần** | MD-319, MD-320 |
| 6 | Tác giả tiên hiệp, LitRPG cần nhiều hệ bậc, cây kỹ năng, gồm hệ của vật phẩm | LD `01:77`; ĐT `:276` | **Chưa tới**: P-G48, P-E62, P-E64, P-F24, P-F30 nhận đủ | Phiếu |
| 7 | Tác giả cần gỡ, lấy lại, và chỉ bị báo khi chắc chắn sai | 09 `:799`, `:808`; ĐT `:305` | **Đạt** ở lõi và lệnh (P-E36) | Mã, ca thử có sẵn |

## Phát hiện

### MD-318 · 🟠 · Nhân vật đổi nơi ở: app từ chối, rồi khuyên gỡ nơi ở cũ

- **Tài liệu muốn:** Cơ bản trả lời «ai đang ở đâu» (09 `:808`), và phân biệt «vị trí cuối được thấy và vị trí hiện tại» (LD `01:128`).
- **Hiện đang:** «đang ở» tối đa một nơi, tính ở nhân vật (`m03_rel/catalog.rs:120`). Thử trên lõi: ở Bến Gió từ Chương 1, thêm Kinh thành từ Chương 9 thì ra `max_count_exceeded`. Câu của màn là «đã đủ số quan hệ cho phép. **Gỡ bớt một quan hệ loại này rồi thêm lại.**» (`features/relations/vi.json:32`); P-E38 `:41` giữ lỗi này trong hộp, không sửa câu. Kết thúc nơi cũ ở Chương 9 vẫn bị từ chối, phải là Chương 8.
- **Phiếu «Chuyển cho…» chưa lo việc này:** P-G13 `:41`, `:58` chỉ nói đổi **người nhận** của một món đồ. Ở «đang ở» thì nhân vật giữ nguyên, nơi mới đổi. «Đặt tại», «nằm trong» cũng vậy.
- **Dễ thành hai nơi ghi:** bản mẫu của lưới Wiki × Timeline có trường chữ «Đang ở» riêng (`facts-timeline/sample.ts:36`), còn P-F37 `:33` chỉ đưa quan hệ lên lưới cho vật phẩm.
- **Tác giả gặp gì:** Hạnh rời làng ở Chương 9. Làm đúng câu báo là gỡ «đang ở Bến Gió», rồi thêm Kinh thành. Tháng sau sửa Chương 5, cây nơi chốn không có Hạnh ở đâu. Truyện phiêu lưu đổi nơi mười lần là mười lần như vậy.
- **Đề xuất nhỏ nhất:** `rel_transfer` nhận cả loại tối đa một ở **đầu nguồn**: giữ nhân vật, đổi nơi. Dòng «đang ở» có «Chuyển tới…». Khi thêm mà vướng số tối đa, hộp mời «Kết thúc ở Bến Gió hết Chương 8 và thêm», không khuyên gỡ; lời khuyên gỡ chỉ còn ở cha mẹ ruột thứ ba. Lưới có hàng «Đang ở» chỉ đọc cho Nhân vật.
- **Phiếu hoặc bảng phải đổi:** P-G13 (một ca, đang `cho`), P-F37 (ca 4, 5), P-E38 (câu báo).
- **Ai quyết:** TL.

### MD-319 · 🟠 · Chú mất thì thím không còn là thím, chồng mất thì mẹ chồng cũng vậy

- **Tài liệu muốn:** «cây gia đình và xưng hô tự tính» (09 `:795`). Bản chạy thử của A18 vẫn tính thím qua hôn nhân đã hết: chỉ xét hôn nhân đã bắt đầu chưa (`A18-Quan-he-Wiki.dc.html:1631`, `:1635`).
- **Hiện đang:** hôn nhân có Chương kết thúc thì không suy họ hàng qua đó nữa (P-M71 `:41`, `direct/family.rs:245`), không phân biệt chia tay với qua đời. Thử trên lõi, hôn nhân của Sơn và Lan hết ở Chương 20:

| Nhìn từ | Chương 19 | Chương 30 |
|---|---|---|
| Hạnh, về Lan | bác, thím | không có vai |
| Lan, về ông Lạc | bố chồng | không có vai |

- **Đợt 6 sẽ làm rõ hơn:** loại «vợ chồng» «phải cùng sống» (ĐT `:237`), và Kế hoạch đợt 5 và 6 `:44` sẽ nhắc tác giả khi một bên đã mất. Làm theo lời nhắc là mất vai của cả bên vợ hoặc bên chồng.
- **Tác giả gặp gì:** chú Sơn chết ở Chương 20, tác giả đóng hôn nhân cho đúng. Chương 30, Hạnh về giỗ chú. Cây vẫn vẽ Lan, nhưng không nói Lan là gì của Hạnh.
- **Đề xuất nhỏ nhất:** khi đặt «Đến» cho vợ chồng, hỏi «Chia tay» hay «Một người mất», chọn sẵn «Chia tay». «Một người mất» thì vẫn suy họ hàng, kèm chữ «đã kết thúc». Chia tay giữ như nay.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ S (M3, một cột ở khoảng), trước hàng «M3 bước 2»; P-E38 thêm lựa chọn.
- **Ai quyết:** chủ dự án, câu 1.

### MD-320 · 🟠 · Mẹ kế, em chồng, em vợ có trong cây mà app không nói là gì của ai

- **Tài liệu muốn:** Cơ bản trả lời «ai là gì của ai» (09 `:808`); gói Lịch sử thêm «gia phả» (ĐT `:366`).
- **Hiện đang:** bảng vai có 13 đường (`direct/family.rs:214`, P-M71 `:46`–`:62`). Thiếu vợ hoặc chồng của cha mẹ, và anh chị em của vợ hoặc chồng. Thử trên lõi, đủ giới tính: mẹ kế, con riêng của mẹ kế, em chồng, em vợ, vợ của em chồng đều **có trong cây, không có vai**. Cụ cũng vậy, nhưng P-M71 `:101` đã ghi cụ ở ngoài miền; mẹ kế và em chồng thì không được nhắc.
- **Không có lối ghi thay:** ghi mẹ kế là «cha/mẹ của» ruột thì bị từ chối khi đã đủ hai người; chọn «nuôi» thì thành «mẹ nuôi». P-E64 cũng chưa nói người không có từ thì cây ghi gì.
- **Tác giả gặp gì:** P-G06 vừa cho ghi vợ trước và vợ sau, nên Cha Hạnh lấy vợ kế ở Chương 30. Mở cây của Hạnh, người đàn bà đó đứng cạnh cha, không một chữ. Mẹ kế, em chồng là vai chính của truyện gia đình; tác giả tưởng mình ghi thiếu.
- **Đề xuất nhỏ nhất:** thêm hai đường: cha mẹ rồi hôn nhân («mẹ kế», «cha dượng», chỉ khi người đó không phải cha mẹ đã ghi); hôn nhân, cha mẹ, con («anh chồng», «chị chồng», «em chồng», «anh vợ», «chị vợ», «em vợ»). Người nào vẫn không có từ thì cây ghi đường đi: «vợ của em chồng», «cha của ông nội».
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ S, làm cùng P-G56 vì cả hai sửa `terms.rs`; P-E64 thêm một ca «không có từ» trước khi có người nhận.
- **Ai quyết:** TL.

### MD-321 · 🟡 · Hai người gọi nhau là gì, và đổi từ lúc nào: chưa có chỗ ghi

- **Tài liệu muốn:** «cách xưng hô theo tuổi, cấp bậc, mức thân mật», «đổi xưng hô sau thay đổi quan hệ» (02 `:222`); lối xưng hô «có thể đổi cách nói theo người đối thoại» (02 `:93`).
- **Hiện đang:** app chỉ tính vai họ hàng. P-M71 `:101` để «cách nhân vật thật sự gọi nhau trong lời thoại» ra ngoài miền, và không phiếu hay hàng nào của đợt 6 nhận. Ô «Ghi chú» của quan hệ (P-E38) không theo Chương. Lõi ghi được giá trị theo mốc cho một quan hệ (P-M68), nhưng chưa có lệnh hay màn. Lối tạm là tự tạo trường ở hồ sơ, mỗi cặp một trường.
- **Tác giả gặp gì:** Hạnh gọi Minh là «cậu» tới Chương 20, sau đó là «anh». Hai tháng sau chèn một cảnh vào Chương 18, tác giả phải mở bài cũ tìm lại.
- **Đề xuất nhỏ nhất:** mỗi quan hệ giữa hai nhân vật có ô «Gọi là» cho từng phía, không bắt buộc, ghi theo Chương bằng phần lõi của P-M68.
- **Phiếu hoặc bảng phải đổi:** một hàng ở Kế hoạch đợt 5 và 6, mục 3.
- **Ai quyết:** chủ dự án, câu 2.

## Câu hỏi cho chủ dự án

1. **Một người mất thì họ hàng bên người đó có còn được gọi như cũ không** (thím, mẹ chồng, bố vợ)? Nay hôn nhân kết thúc là hết, theo luật của P-M71; chốt 30/12 14:09 về con nuôi cũng lấy luật đó làm mẫu. **Đề xuất:** qua đời thì còn, chia tay thì hết như nay.
2. **Có cho ghi hai nhân vật gọi nhau là gì, đổi theo Chương, không?** **Đề xuất:** có, không bắt buộc, để đợt 6.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-46 | **Đã sửa** ở lõi (P-G05); câu báo ở màn mẫu còn luật cũ, vào P-E64 |
| MD-47 | **Còn**: P-F24, P-F30 đều `cho` |
| MD-48 | **Đã sửa** ở lõi và lệnh (P-G05, P-E36 #1607); màn ở P-E64 |
| MD-49 | **Đã sửa** ở lõi (P-G06, #1499): có «Trước truyện», vợ hai chỉ nhắc; ô chọn ở P-E38 |
| MD-50 | **Đã sửa một phần**: có «bạn của», «anh chị em của»; «Loại khác…» ở P-E38 |
| MD-51, 53, 54 | **Còn**: P-E38 đã ghi đủ |
| MD-52 | **Còn**: chủ dự án đã chốt xếp thứ tự các con, phiếu P-G56 (`cho`) |
| MD-55, 218 | **Còn**: hàng «M3 bước 2» của đợt 6; MD-319 nên xong trước hàng này |
| MD-212, 213 | **Còn**: P-E38 đã ghi đủ, có ca 1, 2 ở Bảng ca |
| MD-214 | **Đã sửa một phần**: lệnh nêu đúng ai thiếu giới tính, ai thiếu thứ bậc (P-E36); màn ở P-E64, P-E38 |
| MD-215 | **Còn**: P-E64 đã sửa câu chốt, P-F24 ca 1c |
| MD-216 | **Còn**: P-F24 ca 1b, P-F30, P-E38 |
| MD-217 | **Còn**: lõi tách sang P-G48 (`san_sang`); màn ở P-F24 ca 5b, P-F30 ca 6b |
