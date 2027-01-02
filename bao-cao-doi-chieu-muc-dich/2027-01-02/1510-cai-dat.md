# Đối chiếu mục đích · Cài đặt và mặc định: ít phải chỉnh, chỉnh đúng nơi · 2027-01-02 15:10

- **Tạo lúc** 2027-01-02 15:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 13:11](../2027-01-01/1311-cai-dat.md).
- **Main** 3078060a703156d30b59e110bc1a018e35bf644a · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Bốn phiếu của việc này đã gộp (P-G69, P-F79, P-F88, P-G11), ba mục cũ nay hết (MD-265, 267, 268). Chỗ lệch nặng nhất: đổi «Kiểu ngoặc kép» ở Cài đặt thì Truyện đang viết không đổi, trong khi câu cạnh ô nói là có. 0 🔴, 1 🟠, 2 🟡, không có câu hỏi.

**Cách kiểm.** App trên `main`, bộ lệnh mẫu, Chromium 1440x900; riêng đường vòng ở MD-440 chạy ở 1100x900. Mỗi phát hiện thử hai lần. MD-440 có thêm ca đối chứng (Truyện có từ trước) và ca thử của lõi.

**Chưa kiểm:** cửa sổ Tauri với kho thật, Windows, từ điển chính tả của WebView2. Chưa chạy ca thử của lõi, chỉ đọc. Ngoặc ở bài hồ sơ Wiki và lượt sao lưu đầu ở ổ mới cũng chỉ đọc mã và tên ca thử.

**Hai kiểu tác giả đã đi thử:** người viết theo mạch, tạo Truyện rồi viết ngay, chưa đặt tên, viết vài câu thoại mới muốn đổi ngoặc; và người viết nhiều Truyện, muốn một Truyện không bị ghi giờ.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Tạo Truyện → Chương mới → gõ thoại → Ctrl+, → Soạn thảo → ngoặc «Thẳng» → «Trở lại chỗ đang viết» → gõ tiếp | vẫn ra “ ” | Có (MD-440) |
| Cùng lúc đó, đi đường đúng: Thư viện → Truyện → ⋯ → «Cài đặt của Truyện…» → «Thẳng» → Đóng → «Trở lại vùng viết» | 7 lần bấm, gõ ra " " | Có: phải tự biết ⋯ nào |
| Cài đặt tìm «số chương», «chương đầu»; Bảng lệnh tìm «cài đặt của truyện», «số chương» | không có kết quả | Có (MD-440) |
| Truyện chưa đặt tên → Cài đặt › Dữ liệu, cả hai tab | dòng trống, ô «Truyện» trống | Có (MD-441) |
| Tắt «Ghi hoạt động trên máy» → nhìn ô riêng của Truyện | mờ, «Bật ở Thư viện trước.» | Có (MD-442) |
| Độ dài dự kiến 3.000 → trở lại bài → cột Kiểm tra | «Dự kiến 3.000 tiếng · 1 %» | Không, nếu đang mở cột Kiểm tra |
| Đổi nơi lưu sang ổ khác | ghi nơi mới, kèm «Các bản trước vẫn ở D:\Viết\Kho Lilikan.» và nút «Dùng thư mục kho» | Không |

## Mong muốn và hiện trạng

Đọc lại nguồn trước khi xem phiếu và app; bảy mong muốn của lượt trước vẫn đúng, nguồn không đổi. «LD» là Lilikan-doc `nghien-cuu/`; «03», «04», «10», «16» là tệp cùng số ở `docs/hien-hanh/`; «HS» là `Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «P10» là `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới mở app cần viết ngay mà không phải chỉnh gì, để không bị ép quyết định khi chưa biết đủ | 03 `:11`; HS `:303` | **Đạt** | Hai lần bấm là tới trang trống |
| 2 | Tác giả viết lâu hoặc mắt kém cần chỉnh phông, cỡ chữ, giãn dòng, bề rộng mà bản văn giữ nguyên, để đọc và sửa đỡ mệt | 03 `:31` (ED-06, P0); LD `01:73` | **Đạt một phần** | Như lượt trước. Giãn dòng, bề rộng, phóng to: Kế hoạch đợt 6 |
| 3 | Tác giả làm việc bằng bàn phím cần đổi được phím, và phím của bộ gõ luôn thắng, để không rời tay khỏi bài | 10 `:107`; P10 `:189`; LD `01:73` | **Chưa tới** | P-E85 sẵn sàng, chưa ai nhận; đổi phím ở đợt 6 |
| 4 | Tác giả cần dấu câu và chính tả theo tác phẩm, theo ngôn ngữ tài liệu, và tắt được, để app không sửa hay chê chữ mình cố ý dùng | 04 `:29`, `:31`, `:94`; 03 `:35` | **Đạt một phần** | Ngoặc theo Truyện và chính tả «Trừ bản tiếng Việt» đã có. Còn ô Ý tưởng (MD-361) và lối đổi (MD-440) |
| 5 | Tác giả viết nhiều Truyện cần đặt mặc định cho Truyện mới ở Cài đặt mà Truyện đang viết không đổi | 16 `:79`, `:190`; HS `:217` | **Đạt một phần** | Kiểu ngoặc đã chạy đúng vậy; công cụ: P-F62 hàng 11 |
| 6 | Tác giả cần biết một thiết lập áp cho đâu và có tác dụng gì, để không sợ đổi nhầm | HS `:217`; 16 `:79`, `:190` | **Sai** ở kiểu ngoặc; **đạt một phần** ở chỗ khác | MD-440, MD-441, MD-442 |
| 7 | Tác giả cần biết bản sao lưu đang phủ tới đâu ở nơi mình đã chọn, để dám dựa vào nó | 10 `:46`, `:53` | **Đạt một phần** | Đổi nơi lưu thì sao lưu ngay (P-F88). Còn tên Truyện trống (MD-441) |

## Phát hiện

### MD-440 · 🟠 · Đổi «Kiểu ngoặc kép» ở Cài đặt thì Truyện đang viết không đổi, mà câu cạnh ô nói là có

- **Tài liệu muốn:** tác giả thấy «mức hiệu lực, nguồn kế thừa» (HS `:217`); Cài đặt cho thấy «giá trị cấp áp dụng, nguồn thiết lập» (16 `:79`) và «dẫn tới cấu hình Truyện/Quyển theo ngữ cảnh» (16 `:190`).
- **Hiện đang:** Truyện mới chép kiểu của máy lúc tạo, máy đổi sau đó thì Truyện giữ nguyên. Cách chạy này đúng chốt 31/12 16:06 và P-G69 ca 2; **phát hiện không đổi chốt đó**. Chỗ sai là lời nói và lối đi:
  - Câu cạnh ô: «Dùng cho Truyện mới, bản thảo ở Thư viện và **Truyện chưa đặt riêng**» (`settings-writing/vi.json:120`, lấy từ P-G69 `:73`). Từ bản này, Truyện tác giả chưa hề chỉnh vẫn mang kiểu đã chép nên không theo máy. Câu chỉ đúng với Truyện tạo trước P-G69, tức là không đúng với Truyện nào của người dùng bản beta.
  - Thử hai lần: Truyện vừa tạo, máy đổi sang «Thẳng», gõ tiếp vẫn ra “Ừ,”. Truyện mẫu có từ trước thì ra "Hai,". Hai bộ thử cũng ghi đúng như vậy (`live-writing-settings.spec.js:128`, `story_settings.rs` ca 1 và 2).
  - Câu chỉ «Đổi riêng ở ⋯ › Cài đặt của Truyện». Nút ⋯ tác giả vừa thấy ở Soạn thảo là «Lệnh của tài liệu», không có mục đó; mục đó chỉ ở ⋯ của trang Truyện. Cài đặt và Bảng lệnh đều không có lối tới, kể cả khi tìm «số chương».
  - Bài hồ sơ Wiki của Truyện luôn theo máy (`DocEditor.svelte:86`, `BodyEditor.svelte` không truyền kiểu), câu này cũng không kể. Đây là câu P-G69 đang hỏi TL.
- **Tác giả gặp gì:** viết được nửa Chương đầu thì nhận ra mình quen ngoặc thẳng. Mở Cài đặt, chọn «Thẳng», đọc thấy áp cho «Truyện chưa đặt riêng», mà mình chưa đặt gì riêng. Trở lại gõ tiếp vẫn ngoặc cong. Vào lại, ô vẫn là «Thẳng». Tưởng thiết lập hỏng, hoặc không để ý và viết tiếp mười Chương ngoặc cong.
- **Đề xuất nhỏ nhất:**
  1. Đổi câu: «Dùng cho Truyện tạo từ nay và bản thảo ở Thư viện. Truyện đã có giữ kiểu của nó.»
  2. Khi vào Cài đặt từ một Truyện mà kiểu của Truyện khác kiểu của máy, ngay dưới ô có một dòng «Truyện đang viết vẫn dùng ngoặc cong.» và nút «Cài đặt của Truyện…» mở hộp sẵn có.
  3. Bảng lệnh có «Cài đặt của Truyện…» cho Truyện đang viết; tìm trong Cài đặt với «số chương», «chương đầu» ra cùng lối đó.
- **Phiếu hoặc bảng phải đổi:** P-F33, một ca mới (tìm trong Cài đặt đã ở hàng 1); câu ở phần 1 có thể đi trước trong P-C50 hàng 12. Câu về hồ sơ Wiki trả lời cùng lúc.
- **Ai quyết:** TL.

### MD-441 · 🟡 · Truyện chưa đặt tên là dòng trống ở Cài đặt › Dữ liệu

- **Tài liệu muốn:** «Tác giả xem vị trí và độ phủ sao lưu theo phạm vi» (10 `:46`). Tạo Truyện là viết được ngay, không phải đặt tên, nên Truyện chưa tên là chuyện thường.
- **Hiện đang:** bảng sao lưu có một dòng không chữ, «Chưa có · Chờ sao lưu · Sao lưu ngay» (`SettingsPage.svelte:315` lấy thẳng `title`; đường dữ liệu thật cũng vậy, `tauri-backup.ts:87`). Ô «Truyện» ở tab «Hoạt động trên máy này» cũng trống (`RecordingSettings.svelte:70`). Hai hộp Xuất ở cùng trang thì ghi đúng «Truyện chưa đặt tên».
- **Tác giả gặp gì:** Truyện đầu tiên viết ba ngày chưa đặt tên. Vào xem đã sao lưu chưa, thấy «Toàn Thư viện: Đã sao lưu» và một dòng vô danh «Chưa có», không biết đó là Truyện của mình hay bảng bị lỗi. Ở tab kia thì tắt ghi cho một Truyện không tên.
- **Đề xuất nhỏ nhất:** cả hai chỗ dùng hàm chung «Truyện chưa đặt tên» mà P-K42 hàng 6 sắp làm.
- **Phiếu hoặc bảng phải đổi:** P-F42 hàng 7 (sẽ sửa bảng này, chưa kể tên trống); ô ở tab ghi vào P-G98, phiếu sẽ sửa `RecordingSettings.svelte`. Cùng loại với MD-307, HD-517.
- **Ai quyết:** TL.

### MD-442 · 🟡 · Ô ghi hoạt động của Truyện bảo «Bật ở Thư viện trước.», mà ở Thư viện không có gì để bật

- **Tài liệu muốn:** tác giả thấy «lý do khả dụng» của từng mức (HS `:217`).
- **Hiện đang:** công tắc phải bật nằm ngay phía trên, tên là «Ghi hoạt động trên máy» (`vi.json:1072`). Lý do ở ô bị mờ lại gọi nó là «Thư viện» (`vi.json:1074`), trùng tên với trang Thư viện ở thanh bên. Trang đó không có công tắc này. Câu tả lúc đang bật cũng nói «theo Thư viện» (`vi.json:1078`).
- **Tác giả gặp gì:** tháng trước tắt ghi cho cả máy, nay chỉ muốn ghi cho một Truyện. Chọn Truyện, ô mờ, đọc «Bật ở Thư viện trước.», bấm sang Thư viện tìm không thấy.
- **Đề xuất nhỏ nhất:** «Bật «Ghi hoạt động trên máy» ở trên trước.»; câu tả: «Đang bật thì theo công tắc ở trên. …».
- **Phiếu hoặc bảng phải đổi:** P-G98, cạnh ca 6 (cùng thành phần, cùng chỗ nói lý do).
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-139 | Đã sửa 01/01 (P-G11), không thử lại |
| MD-140, 141, 144 | Đã sửa từ lượt trước. Giãn dòng, bề rộng, phóng to còn ở Kế hoạch đợt 6 |
| MD-142 | Còn. P-E85 sẵn sàng; đổi phím ở đợt 6 |
| MD-143 | Còn phần lối ở Cài đặt: P-F62 hàng 11, sẵn sàng |
| MD-265 | **Đã sửa** (P-G69): mỗi Truyện một kiểu. Lời nói và lối đi còn sót là MD-440 |
| MD-266 | Còn. P-F39 sẵn sàng |
| MD-267 | **Đã sửa** (P-F79): «Mọi bản», «Trừ bản tiếng Việt», «Tắt» |
| MD-268 | **Đã sửa** (P-F88 hàng 4c, 4d): ổ mới còn trống thì sao lưu ngay (đọc mã và ca thử), câu báo nơi cũ đã thấy trên app |
| MD-360 | Phần lõi đã có (P-G35 nhận kiểu ngoặc của tệp); ô ở bản xem trước chờ P-F66 ca 2c6 |
| MD-361 | Còn. P-F94 hàng 1b |
| MD-362 | Còn một phần: cột Kiểm tra nay hiện số dự kiến (P-F79); câu ở Cài đặt vẫn chỉ nói thanh trạng thái. P-F94 hàng 1c |

Đã có nơi nhận nên không ghi lại: tìm trong Cài đặt không ra «hoạt động», «tối», «truyện mới», «bộ công cụ» (P-F33 hàng 1, P-F62 hàng 11); thẻ sao lưu không nói phạm vi nào (HD-113, P-F42); câu đầu trang Dữ liệu chưa kể lượt sau 10 phút ngừng gõ (P-F94 hàng 29).

**Thấy thêm, ngoài việc này:** rời trang Truyện sang màn khác ngay sau khi đóng hộp Cài đặt của Truyện, lúc chú giải của nút ⋯ còn hiện, thì trang báo lỗi `state_unsafe_mutation` ở `icon-tip.svelte.ts:23`. Thấy hai lần trên bản phát triển; màn sau vẫn hiện đúng. Chưa đặt mã vì không phải lệch mong muốn.

Cập nhật ở sổ: MD-265, 267, 268 thành đã sửa; MD-436 đến MD-439 ghi `TL nhận` theo P-F62 đang có trên `main`.
