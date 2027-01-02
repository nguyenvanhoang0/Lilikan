# Đối chiếu mục đích · Cần xử lý: nhắc đúng việc, không thành danh sách nợ · 2026-12-31 15:18

- **Tạo lúc** 2026-12-31 15:18 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 14:16](../2026-12-30/1416-can-xu-ly.md).
- **Main** 6cc2cc3b3fbfbe4ebcff20a95cf44fca1ac7485f · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: dời Chương làm sinh việc ở Cần xử lý, nhưng hộp Dời, thông báo và tab đều không nói, nên tác giả không biết mà xem. 0 🔴, 2 🟠, 1 🟡, không có câu hỏi mới. Mục đỏ của lượt trước (sửa một chữ là cảnh mất chỗ) đã sửa xong.

**Cách kiểm.** Lõi thật (Linux), gọi đúng các lệnh của app qua bộ thử của `src-tauri`, bốn ca viết thêm trong một bản sao tạm ngoài repo. Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu: mở Cần xử lý với 52 việc đặt sẵn theo dạng lõi ghi; tạo Truyện ba Chương rồi dời một Chương bằng hộp Dời.

**Chưa kiểm:** cửa sổ Tauri; Windows; 1100x900 và chủ đề khác (việc của prompt A). Bộ lệnh mẫu không tự sinh việc khi dời Chương, nên phần «lõi sinh việc» và phần «màn không nói» được thử riêng, không thử liền một mạch. Việc của quan hệ, mệnh đề, trạng thái theo Chương (P-G13, P-E51, P-G55) chưa có mã, chỉ đọc phiếu.

**Kiểu tác giả đã đi thử:** người dựng dàn ý, có chia cảnh và ghi dữ kiện theo Chương, đang đổi cấu trúc; người viết theo mạch, đổi sang «Viết tự do» một thời gian rồi quay lại.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Sửa một từ ở cả hai đoạn của một cảnh, lưu (lõi) | Không việc nào | Không |
| Xóa hết chữ của cảnh, lưu; đưa chữ về, lưu (lõi) | Một việc, rồi việc tự đóng | Không |
| Dời một Chương mà mười hai dữ kiện bắt đầu ở đó xuống cuối; dời về (lõi) | Mười hai việc; về chỗ cũ thì cả mười hai tự đóng | Có (MD-277) |
| Tắt Timeline, xóa chữ của cảnh, bật lại (lõi) | Không việc nào, dù lõi đã ghi cảnh mất chỗ | Có (MD-278) |
| Dời Chương 1 xuống cuối bằng hộp Dời, có bước Xem trước | Xem trước ghi «Chương 1 → 3 · 2 Chương khác đổi số»; xong ghi «Đã dời … Chương 3.» | Có (MD-276) |
| Đóng 52 việc | Mỗi việc hai lần bấm (⋯, rồi lệnh), qua ba trang; không có cách chọn nhiều | Có (MD-277) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09», «16», «17» là tệp cùng số ở `docs/hien-hanh/` (17 là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu); «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Hướng xử lý», «Tổng hợp» là hai tệp cùng tên đề ngày 20/11.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang biên tập cấu trúc cần thấy ngay một lượt dời ảnh hưởng tới đâu, để giữ hay hoàn tác | Hồ sơ `:121`; 09 `:890`; LD `06:46` | **Thiếu** ở lúc dời | Lõi biết, màn không nói: MD-276 |
| 2 | Tác giả chỉ sửa câu chữ cần app giữ yên các chỗ gắn, để không bị báo hàng loạt | Tổng hợp `:52`–`:59`; LD `01:160` | **Đạt** | P-G36 đã gộp; MD-157 đã sửa |
| 3 | Tác giả đang viết cần app ghi việc vào một chỗ và để viết tiếp, để không đứt mạch | Hồ sơ `:193`, `:197`; 09 `:886` | **Đạt** | Không hộp nào chặn; mục ở thanh trạng thái tắt được |
| 4 | Tác giả lúc rà cần mở từ một việc tới đúng căn cứ và đúng lệnh sửa | 16 `:125`; Hướng xử lý `:126`; 09 `:407` | **Chưa tới** | P-F67, `san_sang` |
| 5 | Tác giả cố ý làm khác cần bỏ qua một lần, để không bị nhắc lại | Hồ sơ `:256`; LD `01:34`, `:160` | **Đạt** ở lõi | P-G37 đã gộp: việc đã xong không tự mở lại. Ô lý do ở đợt 6 |
| 6 | Tác giả truyện dài cần các việc cùng một gốc được gom lại, để danh sách ngắn và dọn được | 17 `:474`; Hướng xử lý `:108` | **Đạt một phần** | Lọc theo Quyển, Chương: P-F67. Dọn nhiều việc: MD-277 |
| 7 | Tác giả làm mất chỗ của một cảnh cần app giữ dữ liệu và báo «Cần gắn lại» | 09 `:886`, `:861` | **Đạt một phần** | Đạt khi Timeline đang bật. Tắt rồi bật lại: MD-278 |

## Phát hiện

### MD-276 · 🟠 · Dời Chương sinh việc ở Cần xử lý mà không nơi nào nói

- **Tài liệu muốn:** lúc «Biên tập cấu trúc», công việc chính là «Chia/gộp, dời chương/cảnh, **xem ảnh hưởng**, hoàn tác» (Hồ sơ `:121`). Dời nhóm Chương thì «xem vùng ảnh hưởng thực của Arc, cảnh và mốc tiết lộ» (09 `:890`). A26 `:393`: ở khối Truyện, Cần xử lý kèm «số việc mở».
- **Hiện đang:** lõi mở việc ngay trong lượt dời. Phía màn:
  - bước Xem trước của hộp Dời chỉ nói số Chương đổi (`structure/vi.json:108`);
  - thông báo chỉ nói chỗ mới, kèm Hoàn tác (`ChapterPanel.svelte:178`);
  - tab «Cần xử lý» của trang Truyện không có số, dù đang có 52 việc (`StoryPage.svelte:176`);
  - số ở thanh trạng thái chỉ hiện khi đang ở vùng viết (`resume/status.ts:109`), mà dời Chương thì làm ở trang Truyện, trang Quyển.
  - P-E42 `:69` đã có câu này cho lượt **cất** Chương («Thông báo ghi số việc vừa vào Cần xử lý»). Lượt **dời** thì P-E44, P-E51, P-E82, P-E91, P-F74, P-G13, P-G55 đều không nhận; P-E44 `:41` chỉ ghi việc «vào Cần xử lý theo lõi».
- **Tác giả gặp gì:** kéo Chương 5 ra sau Chương 14 để dồn nhịp. App báo «Đã dời», tác giả làm tiếp bốn lượt nữa. Hôm sau mở một Chương mới thấy «Cần xử lý 12», không biết lượt nào gây ra, và Hoàn tác thì đã qua. Lúc dễ quyết nhất, ngay sau khi dời, lại là lúc app im lặng.
- **Đề xuất nhỏ nhất:** thông báo của lượt dời, gom, đổi thứ tự thêm «3 việc mới ở Cần xử lý · Xem» khi lượt đó thật sự mở việc; không có thì giữ như nay. Tab «Cần xử lý» kèm số việc đang mở, cùng cách đếm với thanh trạng thái. Không thêm hộp hỏi, không chặn. Xem trước ảnh hưởng trong hộp Dời để sau.
- **Phiếu hoặc bảng phải đổi:** phiếu cỡ S, dùng chung câu với P-E42: các lệnh dời, gom trả thêm số việc vừa mở. Số ở tab vào P-E82. Nên xong cùng lúc với P-G13, P-G55, P-E51, vì ba phiếu đó làm một lượt dời sinh thêm nhiều loại việc.
- **Ai quyết:** TL.

### MD-277 · 🟠 · Một lượt đổi sinh nhiều việc, nhưng phải đóng từng việc một

- **Tài liệu muốn:** «Gộp việc theo bộ tiêu thụ, đích và ngữ cảnh» (17 `:474`); số quan hệ quyết định «cách tóm tắt» (Hướng xử lý `:108`). Chủ dự án đã chốt cho mọi danh sách trong Truyện: «Chọn nhiều mục bằng Ctrl, Shift; trang đọc thành bảng lệnh cho nhóm» (P-T25 `:30`).
- **Hiện đang:** Đã thử trên lõi: mười hai dữ kiện cùng bắt đầu ở một Chương, dời Chương đó xuống sau chỗ chúng kết thúc thì có mười hai việc. Màn không chọn được nhiều; mỗi việc hai lần bấm. P-E10 `:76` và P-G37 `:75` để «xử lý nhiều việc một lượt» ngoài miền; P-F67 không nhắc tới; P-F73 `:60` chừa sẵn đường nhưng chỉ giao cho P-E91 và P-F08. Không dòng nào ở Kế hoạch đợt 5 và 6.
  - Các phiếu sắp làm không theo cùng một cách gom: P-E51 một việc cho cả lượt dời, P-G55 một việc mỗi Chương, còn P-M69 một việc mỗi dữ kiện và P-G13 một việc mỗi quan hệ.
  - P-E40 thêm «Quét cả phần trước…»: Truyện 60 cảnh cũ thì thêm 60 việc một lần (P-G39, Mục tiêu). Hoàn tác được cả lượt quét, nhưng đã gắn giờ vài cảnh rồi muốn bỏ qua phần còn lại thì phải làm từng cảnh.
- **Tác giả gặp gì:** dời Chương 12, nơi mười hai nhân vật bắt đầu ở chỗ mới, sang một chỗ tạm trong lúc xếp lại mạch truyện. Biết rõ và muốn để sau, vẫn phải bấm hai mươi tư lần để danh sách trở lại sạch. Làm vài lần thì thôi mở trang này, và bỏ sót việc thật.
- **Đề xuất nhỏ nhất:** cho Cần xử lý dùng luật chọn nhiều đã chốt: Ctrl, Shift để chọn, trang đọc có «Bỏ qua 12 việc», «Đánh dấu xong 12 việc», một thông báo, một Hoàn tác. Đầu mỗi nhóm (Quyển, loại) có «Chọn cả nhóm». Không đổi cách lõi tạo việc.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F67, hoặc phiếu cỡ S sau P-F67 và P-E91 Phần 3 (nơi dựng chọn nhiều); lõi cần nhận nhiều `item_id` trong một lượt để Hoàn tác một lần. A26 mục 1 thêm bảng lệnh cho nhóm.
- **Ai quyết:** TL.

### MD-278 · 🟡 · Xóa chữ của cảnh khi Timeline đang tắt, bật lại thì Cần xử lý không có việc nào

- **Tài liệu muốn:** «Khi neo cảnh hoặc sự kiện mất đích, giữ dữ liệu và hiện **Cần gắn lại**» (09 `:886`).
- **Hiện đang:** Đã thử trên lõi: Timeline tắt, xóa đoạn chữ của cảnh, lưu; bật lại rồi chạy đúng lượt xét lại của app: lõi giữ một dấu «mất chỗ», Cần xử lý có 0 việc. Cùng thao tác đó khi Timeline bật thì có một việc. P-A47 `:35`, `:84` để phần này cho «phiếu sau», nay chưa có phiếu nào. Lượt xét lại khi bật công cụ gồm mệnh đề, dữ kiện, giờ của cảnh, không gồm chỗ gắn (`src-tauri/src/module_hooks.rs`, hàm `recheck`).
- **Tác giả gặp gì:** đang lập kế hoạch, đổi sang «Viết tự do» để viết cho nhanh; cách này không gồm Timeline (`danh_muc_ma.toml:253`). Viết lại hẳn ba cảnh, rồi đổi về. Mệnh đề và dữ kiện thì được nhắc, còn ba cảnh mất chỗ thì không. Phải tự mở cột Timeline ở đúng ba Chương đó mới thấy.
- **Đề xuất nhỏ nhất:** lượt xét lại khi bật Timeline mở việc cho các chỗ gắn đang mất chưa có việc, theo dấu lõi đã giữ. Việc tác giả đã đóng thì để yên.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F67 Phần 2, vì phần đó đang sửa đúng chỗ mở và đóng loại việc này.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Câu của lượt trước (cảnh chưa ghi giờ có phải là việc không) đã chốt 30/12 15:41 và 31/12 08:03, nằm ở P-G39 và P-E40.

## Mục cũ của việc này

| Mã | Nay | Ghi chú |
|---|---|---|
| MD-157 | **đã sửa** | P-G36 đã gộp (#1462). Thử lại: sửa chữ không sinh việc, xóa rồi đưa chữ về thì việc tự đóng. Bốn ca hiếm còn lại ở P-G63 |
| MD-158 | còn, có phiếu | P-F67 Phần 2, `san_sang`; màn hôm nay vẫn chỉ có Bỏ qua, Đánh dấu xong |
| MD-159 | lõi xong, màn còn | P-G37 trả tên bản ghi và lý do; màn chưa dùng, mười hai việc của Hạnh vẫn giống hệt nhau. P-F67 |
| MD-160 | còn, có phiếu | P-F67 ca 3 |
| MD-161 | **đã sửa** ở lõi | P-G37 đã gộp (#1476), có ca thử cho giờ, mệnh đề, dữ kiện (đã đọc). Câu giải thích hai lệnh ở P-F67 ca 7 |
| MD-162 | lõi xong, màn còn | P-G37 lọc được theo Quyển; màn ở P-F67 ca 6, lọc theo Chương ở ca 16 |
| MD-163 | còn | Kế hoạch đợt 6, sau P-G01 và P-F67 |
| MD-164 | còn | chữ ở P-E44, ô lý do ở Kế hoạch đợt 6 |

**Đã xem mà không ghi:** việc của hồ sơ Dùng chung sẽ thuộc Thư viện, nơi không có trang Cần xử lý. Nhưng chưa thấy đường nào trên app tạo ra việc đó: ô chọn hồ sơ của Dùng chung chỉ cho chọn hồ sơ Dùng chung, và chưa có lệnh xóa vĩnh viễn hồ sơ. Khi làm một trong hai thì cần nghĩ tới.

**Thêm vào MD-220 (P-F67 ca 7b, 7c):** hai ca đó chỉ nói cất **cảnh**. Đã thử trên lõi: cảnh đang «Cần gắn lại», cất cả **Chương** chứa nó thì việc vẫn mở, đòi gắn vào một Chương đã ở Lưu trữ; việc thiếu giờ thì tự đóng. Nên thêm «cất Chương» vào ca 7c.

Cập nhật ở sổ: MD-273 ghi `TL nhận: P-G68`; MD-274, MD-275 ghi `TL nhận: P-G31, P-F65`, theo các phiếu đã gộp ở #1614.
