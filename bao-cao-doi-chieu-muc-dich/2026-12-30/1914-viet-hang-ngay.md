# Đối chiếu mục đích · Mở lại đúng chỗ, viết liền mạch, nhiều tab và khung · 2026-12-30 19:14

- **Tạo lúc** 2026-12-30 19:14 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [29/12 18:11](../2026-12-29/1811-viet-hang-ngay.md).
- **Main** abf3a6c89d45282f0cec11d0d84ac82eb700bfc0 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Đặt một Chương ở xa bên cạnh nay chỉ mất một lượt Mở nhanh (MD-07 đã sửa). Chỗ lệch nặng nhất lượt này: Chương dài không có mục lục để đi theo tiêu đề hay dấu cảnh, dù tài liệu xếp P0, và chưa phiếu nào nhận. 0 🔴, 3 🟠, 0 🟡, 1 câu hỏi.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900, cầu mẫu, Truyện 8 Chương mỗi Chương 40 đoạn, và một Chương 5.046 tiếng có sáu cảnh. MD-188 và MD-189 thử lại ở 1920x1080; MD-189 thử cả ở 1100x900.

**Chưa kiểm:** app đóng gói trên Windows, Telex/VNI thật, tốc độ gõ trên kho lớn. MD-05 (mở kết quả Tìm kiếm rồi quay lại) chỉ đọc mã, không chạy lại. Các PR đang mở (#1410, #1425, #1434, #1435) chỉ đọc mô tả và một phần thay đổi, không chạy.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (Hồ sơ `:90`, `:97`) và người sửa trong lúc viết, cần tài liệu bên cạnh (Hồ sơ `:98`). Người dựng thế giới trước (Hồ sơ `:94`) mới xem tới việc ghi ý và mở cột Ý tưởng cạnh bản văn; hồ sơ Wiki ở khung bên còn chờ P-F15.

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Mở lại app → gõ tiếp | 0 | Không; dòng đang viết vẫn bị cắt 3 px ở mép dưới (MD-10) |
| Đang viết Chương 8 → đặt Chương 2 bên cạnh | Ctrl+P, «2», Ctrl+Enter (lượt trước 7 lần bấm) | Không |
| Ghi một ý khi đang viết → gõ tiếp | Ctrl+Shift+I, gõ, Ctrl+Enter | Không; con trỏ về đúng chỗ |
| Đọc giữa Chương 2 ở khung bên → ra Thư viện → về | 2 | Có: khung bên đã về đầu bài (MD-188) |
| Ctrl+T → Mở nhanh Chương 3 → Enter | 4 | Có: tab mới vẫn trống, Chương 8 bị thay (MD-189) |
| Cuối Chương 5.046 tiếng → về đầu cảnh 2 | Cuộn qua khoảng 19 màn | Có: không có mục lục (MD-187) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «09», «10», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần vào đúng Chương, đúng con trỏ để gõ ngay | 16 `:53`, `:88`; LD `06:45` | **Đạt** | Đi thử: 0 lần bấm. Chỗ hiện còn lệch: MD-10, P-E81 |
| 2 | Tác giả truyện dài, giữa lúc viết, cần tra một chi tiết cũ rồi về đúng nơi đang viết để không mất mạch | LD `06:9`, `06:11`; 16 `:91` | **Đạt một phần** | Tra ở Chương khác: MD-05, MD-06, PR #1410 đang mở. Tra trong chính Chương đang viết: Câu hỏi 1 |
| 3 | Tác giả sửa trong lúc viết cần đặt Chương khác, hồ sơ, ý cạnh bản văn, khóa sửa, để đối chiếu | 09 `:368-384`; Hồ sơ `:98` | **Đạt** với Chương; còn lại **Chưa tới** | Đi thử. Hồ sơ: P-F15. Timeline và màn khác: P-E49 |
| 4 | Tác giả dùng khung bên cần khung đó giữ chỗ đang đọc khi rời đi rồi về | 09 `:370`, `:388`; 10 `:106` | **Đạt một phần** | Đổi tab, đổi bố cục: giữ đúng. Sang trang khác: MD-188 |
| 5 | Tác giả mở lại bản thảo cần có lại bố cục và khung đi cùng | 09 `:294` | **Chưa tới** | Trong một lần mở app: đạt. Qua lần mở app: P-E68 |
| 6 | Tác giả viết theo mạch cần chế độ tập trung, và sang Chương kế ngay trong Soạn thảo | 03 `:31`; Hồ sơ `:97`; 16 `:151` | **Chưa tới** | P-E87 (PR #1435), P-E85 (chờ P-A96) |
| 7 | Tác giả viết hoặc rà một Chương dài cần đi tới một tiêu đề hay một cảnh trong Chương đó | 03 `:31` (P0); 09 `:350` | **Thiếu** | MD-187 |

## Phát hiện

### MD-187 · 🟠 · Chương dài không có mục lục để đi theo tiêu đề, dấu cảnh

- **Tài liệu muốn:** không gian viết mức P0 có «Điều hướng theo tiêu đề/cảnh» (03 `:31`, 09 `:350`). Thiết kế xếp ở mức Cơ bản, phím Ctrl+Shift+O, «Luôn theo tiêu đề và dấu cảnh; theo cảnh khi có Dàn ý» (`docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md:47`). Phím này đã chốt 22/12 (A1.2 `:107`, #97).
- **Hiện đang:** app cho đặt Tiêu đề 1, Tiêu đề 2, Dấu phân cảnh, nhưng không có chỗ nào liệt kê hay nhảy tới chúng.
  - Ctrl+Shift+O không làm gì. Bảng lệnh gõ «canh» chỉ ra «Dấu phân cảnh», gõ «tieu de» chỉ ra hai lệnh đặt kiểu đoạn. Lệnh `outline` có trong danh mục (`app/src/lib/features/command-palette/commands.ts:67`) nhưng chưa nối việc (`studio-commands.ts`).
  - Chương 5.046 tiếng, sáu cảnh, sáu tiêu đề: bài dài gần 23 màn. Cột Timeline mở ra vẫn ghi «Timeline này chưa có cảnh», vì cột chỉ biết cảnh tác giả đã tạo riêng.
  - Tìm trong `docs/phieu/`: không phiếu nào làm mục lục (P-B77 chỉ chép phím vào bảng phím tắt). Kế hoạch đợt 5 và 6 cũng không có. P-F26 ca 5 mở được một cảnh, nhưng từ Timeline và chỉ với cảnh đã tạo.
- **Tác giả gặp gì:** người viết theo mạch gõ sáu cảnh liền trong một Chương, chỉ ngăn bằng dấu phân cảnh. Viết tới cảnh sáu, muốn xem lại đoạn mở của cảnh hai: phải cuộn dò hơn chục màn, hoặc nhớ đúng một cụm chữ để Ctrl+F. Dấu phân cảnh tự nó thì không tìm bằng chữ được. Muốn có lối đi nhanh, người này phải lập cảnh trong Timeline, đúng việc họ đã chọn không làm.
- **Đề xuất nhỏ nhất:** lệnh «Mục lục» (Ctrl+Shift+O, Bảng lệnh) mở một danh sách dùng lại khung của Mở nhanh: tiêu đề và các phần giữa hai dấu cảnh, phần không tên thì lấy chữ đầu; Enter đặt con trỏ ở đó. Chạy được ở khung chỉ đọc. Chưa cần bảng riêng trên cột công cụ.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S, làm sau P-F15 vì cùng sửa `command-palette/`. Thiết kế đã có (T2, A24 `:81`).
- **Ai quyết:** TL.

### MD-188 · 🟠 · Rời Soạn thảo rồi về, khung bên cạnh mất chỗ đang đọc

- **Tài liệu muốn:** khung phụ «giữ lịch sử mở, vị trí đọc» (09 `:370`); «Hiện lại khung khôi phục Doc, phiên bản và vị trí đọc» (09 `:388`). Dữ liệu cần lưu có «trạng thái đọc của các khung đi kèm» (10 `:106`).
- **Hiện đang:** đổi tab, đổi bố cục thì chỗ đọc giữ đúng. Sang bất kỳ trang nào khác rồi về thì khung chỉ đọc mở lại ở đầu bài.
  - Đi thử: Chương 2 ở khung bên đang đọc đoạn 11. Ra Thư viện rồi về: đoạn 1. Qua Tìm kiếm cũng vậy; thử lại ở 1920x1080 cũng vậy.
  - Khung Chính lúc đang khóa cũng mất: viết tới đoạn 20 của Chương 8, bấm «Sửa ở đây» ở Chương 2, qua Cài đặt rồi về thì Chương 8 hiện từ đoạn 1. Bấm «Sửa ở đây» ở Chương 8 thì con trỏ mới về đúng đoạn 20.
  - Không gian tab nhớ Doc, tỷ lệ, bố cục, không có chỗ đọc (`app/src/lib/features/studio-tabs/tabs.ts:30-42`; Hợp đồng P-B95 dòng 89).
- **Phiếu đang chờ không phủ:** P-E81 để vị trí cuộn ngoài miền và chỉ hứa con trỏ của khung đang viết. P-E68 lưu tab, khung, vai trò, không nhắc chỗ đọc. P-F19 chỉ giúp với Tìm kiếm và Cài đặt mở thành tab, không giúp khi ra Thư viện, trang Truyện, Wiki.
- **Tác giả gặp gì:** để cảnh chia tay ở giữa Chương 12 cạnh Chương 80 cho khớp lời thoại. Ra trang Wiki xem tuổi nhân vật, quay lại: Chương 12 đã về đầu, phải cuộn dò lại đúng đoạn. Mỗi lần ra tra là một lần dò.
- **Đề xuất nhỏ nhất:** mỗi khung nhớ đoạn đầu tiên đang thấy (mã đoạn và độ lệch) trong không gian tab, đặt lại khi mở; khung đang sửa vẫn theo con trỏ. Mã đoạn không còn thì về đầu bài như nay.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-E68, trước khi có người nhận: phiếu đó đang định dạng lưu của từng khung nên thêm chỗ đọc lúc này là rẻ nhất, và khi mở lại app cũng được hưởng.
- **Ai quyết:** TL.

### MD-189 · 🟠 · Mở tab mới rồi mở một Chương: tab mới vẫn trống, Chương đang viết bị thay

- **Tài liệu muốn:** tab «Giống tab của IDE, nhưng tôn trọng bản chính duy nhất» (`docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md:74`). P-F39 hàng 6 đã chọn cho kết quả Tìm kiếm: còn ô trống thì mở vào ô trống.
- **Hiện đang:** Mở nhanh theo luật chung «chưa mở thì vào khung Chính» (P-B96 dòng 50; `tabs.ts:435-453`), chưa tính lúc tác giả đang đứng ở một tab trống.
  - Đi thử: đang viết Chương 8 → Ctrl+T → Ctrl+P, «3», Enter. App nhảy về tab đầu, Chương 8 ở đó đã thành Chương 3, còn «Tab mới» vẫn trống. Bấm Ctrl+1 để về Chương 8 thì gặp Chương 3. Lặp lại được ở 1100 và 1920 px.
  - Cũng ở tab trống đó, nút «Chọn Chương khác…» thì mở đúng vào tab mới, chỉ đọc. Hai lối cùng một danh sách mà ra hai nơi.
  - Không mất chữ: Chương 8 đã lưu, mở lại thì con trỏ đúng chỗ.
- **Tác giả gặp gì:** đang viết Chương 80, mở tab mới để xem Chương 12, giữ Chương 80 ở tab cũ. Màn hiện Chương 12 sửa được ngay, tab Chương 80 không còn, và có thêm một tab trống. Tưởng đã đóng nhầm Chương đang viết, hoặc gõ nhầm vào Chương 12.
- **Đề xuất nhỏ nhất:** tab đang xem không có khung nào mà bản chính ở tab khác thì Enter ở Mở nhanh làm như «Chọn Chương khác…»: mở vào ô trống của tab này, chỉ đọc. Mọi trường hợp khác giữ luật nay. Dòng «Viết tiếp» của Mở nhanh vẫn về bản chính.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F39: phiếu đó đang làm đúng luật ô trống cho Tìm kiếm.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Tìm trong Chương đang viết xong thì có lối về câu đang viết không?** Chốt 22/12 18:40 (P-B74): Esc đóng thanh tìm và để con trỏ ở chỗ khớp đang xem. Đi thử: đang viết dở ở đoạn 20, Ctrl+F «Hạnh», Enter ba lần, Esc, gõ tiếp thì chữ chen vào giữa đoạn 24; Ctrl+Z một lần thì gỡ được, nhưng không có lệnh nào đưa về đoạn 20. Tài liệu muốn tra xong «quay lại đúng nơi đang viết» (LD `06:11`). **Đề xuất:** giữ Esc như đã chốt, thêm dòng «← Về chỗ đang viết» sau khi đóng thanh tìm, mất khi gõ hoặc bấm. P-F39 hàng 2 đã có đúng dòng này cho kết quả Tìm kiếm ở cùng Chương, chỉ cần dùng chung.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-05, MD-06 | Còn trên `main`: nút vẫn mờ khi ở Cài đặt; MD-05 chỉ đọc mã, chưa đổi. P-E81 ở PR #1410 |
| MD-07 | **Đã sửa** (P-E84, #1261): thử cả hai lối, Ctrl+P › Ctrl+Enter và «Chọn Chương khác…» ở ô trống. Ở 1100 px app hỏi trước, không thay Chương đang viết |
| MD-08 | Còn. P-E87 ở PR #1435 |
| MD-09 | Còn: mở thẳng một Chương thì nút quay lại vẫn là «← Thư viện» (P-E81, PR #1410). Chương trước, sau: P-E85, chờ P-A96 |
| MD-10 | Còn, dòng con trỏ bị cắt 3 px ở 1440x900. P-E81, PR #1410 |

Đã có nơi nhận nên không ghi lại: chữ gõ mất khi bấm «Trở lại vùng viết» đang mờ (P-E81 ca 11), Hoàn tác mất khi sang trang khác (P-F19, một phần), hai khung đổi vai trò sau khi mở lại app (P-E68 ca 1b).
