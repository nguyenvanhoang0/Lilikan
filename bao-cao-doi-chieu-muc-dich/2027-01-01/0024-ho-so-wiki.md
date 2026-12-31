# Đối chiếu mục đích · Hồ sơ nhân vật, nơi chốn: tra nhanh khi viết, không thành việc nhập liệu · 2027-01-01 00:24

- **Tạo lúc** 2027-01-01 00:24 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; hai lượt trước là [29/12 22:12](../2026-12-29/2212-ho-so-wiki.md) và [30/12 23:12](../2026-12-30/2312-ho-so-wiki.md).
- **Main** 94ce9acbcfc4433940f13e08175c1c81aef38dfa · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Gọi hồ sơ bằng «@» khi đang viết, ghi trường, gộp và dùng hồ sơ chung nay đã chạy trong app. Chỗ lệch nặng nhất ở series: «Sao chép để chỉnh riêng», lối mà bản beta sẽ mời bấm, để lại hai Ông Sáu trong cùng Truyện, không gỡ, không gộp được. 0 🔴, 3 🟠, 2 🟡, 1 câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Luật sao chép, thôi dùng, gộp và dò tên chạy thêm trên lõi thật (Linux) bằng một ca thử ở bản chép ngoài repo.

**Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI, kho nhiều hồ sơ. Hộp Quan hệ (P-E38), Duyệt Wiki (P-E48), viết bài ở mục (P-E53) chưa có trong app nên chỉ đọc phiếu. Các PR chưa gộp #1569 (P-F17), #1584 (P-K20) chưa chạy.

**Hai kiểu tác giả đã đi thử.** Người sửa trong lúc viết, cần Wiki bên cạnh (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:98`, viết tắt «HS»), đang viết bộ hai của một series. Và người dựng thế giới trước, chưa có Chương nào (HS `:94`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết, đọc hồ sơ Ông Sáu ở khung bên bằng «@ông sáu», Ctrl+Enter | 1 phím tắt, gõ tên, 1 phím | Không; con trỏ ở lại bài. Hai lượt trước chưa làm được |
| Cũng việc đó với hồ sơ ở Dùng chung mà Truyện chưa dùng | không ra | Có: app nói «Không có kết quả khớp» (MD-309) |
| Đưa một hồ sơ Dùng chung vào Truyện, tính từ danh sách Wiki | 5 lần bấm | Có: phải tự biết là cần làm, và làm từng hồ sơ (MD-310) |
| Sao chép hồ sơ đó để chỉnh riêng trong chính Truyện đang dùng | 4 lần bấm | Có: sau đó «@» ra hai dòng cùng tên (MD-308) |
| Lập một nhân vật và mở ba mục để điền, tính từ danh sách | 9 lần bấm, gõ tên, Enter; mỗi trường thêm 2 đến 3 lần bấm | Có: sáu lần bấm chọn mục lặp lại ở mỗi hồ sơ (MD-311) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09», «16» là tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần tra một chi tiết ngay cạnh bản văn, để giữ nhịp viết | LD `06:54`, `01:55`; 09 `:720` | **Đạt** với hồ sơ của Truyện; **Sai** với hồ sơ chung chưa dùng | Đi thử; MD-309 |
| 2 | Người viết theo mạch cần có hồ sơ chỉ với một cái tên rồi thêm dần, để không phải điền biểu mẫu | LD `01:115`, `01:120`; 09 `:735` | **Đạt** với trường và tóm tắt; **Chưa tới** với bài viết: P-E53 | Đi thử |
| 3 | Người dựng thế giới cần lập nhiều hồ sơ khi chưa có Chương mà không nhập lặp, để có bộ tư liệu riêng | HS `:94`, `:33`, `:126` | **Đạt một phần** | MD-311, MD-312 |
| 4 | Tác giả đã ghi một ý cần đưa ý đó vào hồ sơ mới hay hồ sơ có sẵn, còn dấu nguồn, để không gõ lại | 09 `:719` và mục 2 của M2 | **Chưa tới**: P-T23, P-E46; lõi và lệnh đã có | Đọc phiếu |
| 5 | Tác giả có nhân vật mang nhiều tên hay nhiều vai cần tìm ra bằng mọi tên | 09 `:716`, `:735`; 02 `:89` | **Đạt**, trừ tên chỉ khác dấu (**Chưa tới**: P-G47) | MD-202 |
| 6 | Tác giả series cần một hồ sơ dùng cho nhiều Truyện, và một bản riêng khi Truyện đó đi khác, để không chép hai lần | 09 `:717`, `:737`; HS `:272` | **Đạt một phần**: dùng chung được; bản riêng thì đứt đoạn | MD-308, MD-310 |
| 7 | Tác giả cần đổi tên, gộp, cất hồ sơ mà thấy trước nơi đang dùng, để không làm hỏng liên kết | 09 `:722`, `:739` | **Đạt** với đổi tên, gộp; **Chưa tới** với lời nhắc khi cất: P-F54 hàng 14, P-G50 | Đọc phiếu, bộ thử P-E30 |

## Phát hiện

### MD-308 · 🟠 · «Sao chép để chỉnh riêng» để lại hai Ông Sáu trong Truyện, không gỡ và không gộp được

- **Tài liệu muốn:** «Hồ sơ riêng có thể dùng khi một truyện cần phát triển dị bản riêng» (09 `:737`). «Muốn khác riêng cho Truyện này thì sao chép» (`docs/thiet-ke/van-ban/A15-Soan-Wiki.md:70`). Tức là sau đó Truyện dùng bản riêng.
- **Hiện đang:** chạy trên lõi thật, một Chương có hai chỗ «Ông Sáu» đã nối với hồ sơ chung, rồi sao chép hồ sơ đó vào chính Truyện này:
  - Hai chỗ đã nối vẫn trỏ hồ sơ chung. Hộp có nói «liên kết trong bài vẫn ở bản cũ» (`app/src/lib/features/wiki-browse/vi.json`, khóa `copy.left`), nhưng không nói Truyện từ nay có hai hồ sơ cùng tên và không có lối chuyển.
  - «Thôi dùng» hồ sơ chung bị từ chối: `conflict.state`, `text_link=2` (`crates/lilikan-core/src/modules/m02_wiki/scope.rs:77`). Màn bảo «Gỡ hết các chỗ đó rồi mới thôi dùng được».
  - Gộp hai bản cũng bị từ chối: `other_scope`.
  - Chương viết sau đó: dò tên trả **cả hai** hồ sơ cho từng chỗ «Ông Sáu», đều là khớp chắc. P-E48 `:40` ghi «Tên trùng hai hồ sơ luôn hỏi riêng», nên từ đây chỗ nào cũng phải chọn.
  - Trên màn, «@đèn bão» sau khi chép ra hai dòng cùng tên, chỉ khác chữ «Dùng chung» và «Mùa gió chướng».
- **Vì sao nên xét ngay:** bản beta chưa cho hồ sơ chung có quan hệ, cấp bậc, mệnh đề (chốt 31/12 08:03). Vì vậy P-E38 `:52`, P-F24 `:53`, P-E42 `:72` đặt nút «Sao chép để chỉnh riêng» ngay ở ô chọn hồ sơ, còn P-F54 hàng 14 đặt ở trang Soạn. Không phiếu nào nói về các chỗ đã nối.
- **Tác giả gặp gì:** viết bộ hai được 20 Chương, tên Ông Sáu đã nối với hồ sơ chung. Muốn ghi «Ông Sáu là cha nuôi của Hạnh», bấm nút app mời. Quan hệ nằm ở Ông Sáu mới, 20 Chương cũ nằm ở Ông Sáu cũ. Mở từ tên trong bài thì không thấy quan hệ vừa ghi, và mỗi Chương sau phải chọn giữa hai Ông Sáu.
- **Đề xuất nhỏ nhất:** sao chép vào Truyện **đang dùng** hồ sơ chung thì làm trọn trong một lượt ghi, có Hoàn tác: chép, chuyển mọi chỗ trỏ của Truyện đó sang bản mới, rồi thôi dùng bản chung ở Truyện đó. Hộp nói trước «20 chỗ trong Mùa gió chướng sẽ trỏ sang bản riêng; Truyện khác không đổi». Lõi gộp hồ sơ đã biết chuyển liên kết và hoàn tác, có thể dùng lại.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ M ở `m02_wiki/copy.rs`, `scope.rs`, nên xong trước P-E38, P-F24, P-E42 và P-F54 hàng 14.
- **Ai quyết:** chủ dự án (Câu hỏi 1), rồi TL.

### MD-309 · 🟠 · Hồ sơ có ở Dùng chung mà Truyện chưa dùng thì khi viết app nói là không có, rồi mời tạo mới

- **Tài liệu muốn:** «Tên trùng trả về các ứng viên để tác giả chọn» (09 `:737`). Tra hồ sơ trong Soạn thảo là Cơ bản (09 `:720`).
- **Hiện đang:** P-F16 ca 8 mới sửa đúng một lối, là trang «Hồ sơ mới» (đã thử, có dải «Dùng chung đã có «Đèn bão».»). Các lối dùng khi đang viết thì chưa:
  - Đã thử: đang viết ở Mùa gió chướng, gõ «@đèn bão», app đáp «Không có kết quả khớp. Thử sửa chữ tìm.» dù Đèn bão có ở Dùng chung. Nguồn chỉ đọc theo Truyện (`app/src/lib/features/command-palette/profiles.ts:62`). Ở Truyện mới, gõ «@» cũng ra đúng câu đó.
  - Lõi thật: dò tên trong Chương với hồ sơ chung chưa dùng ra rỗng. P-E48 Phần 2 ca 4, 4b chỉ xét hồ sơ «đang dùng» và ở Lưu trữ, nên sẽ gợi ý «Ông Sáu · 14 chỗ» để **tạo mới**.
  - P-E47 («Tạo hồ sơ «Alex»» ngay trong hộp) và P-E38 («gõ «Bà Tư» không khớp thì hiện «Tạo hồ sơ «Bà Tư»»») cũng không nhắc Dùng chung.
- **Tác giả gặp gì:** mở bộ hai, viết ba Chương, gõ «@ông sáu» để xem lại mắt ông màu gì. App bảo không có. Tác giả tưởng mất, hoặc bấm tạo ngay tại chỗ, và có hai Ông Sáu khác phạm vi, không gộp được (cùng kết cục với MD-201).
- **Đề xuất nhỏ nhất:** giữ luật danh sách của Truyện như chốt ở P-M27. Khi trong Truyện không có hồ sơ khớp thì tra thêm Dùng chung; có thì hiện một dòng riêng «Ông Sáu · Dùng chung, Truyện này chưa dùng», bấm thì đọc được, kèm «Dùng trong Truyện này». Ở mọi hộp có «Tạo hồ sơ …», dòng đó đứng trên dòng tạo. Hàm `findUnusedShared` ở `wiki-browse/new-profile.ts` đã làm đúng phép tra này.
- **Phiếu hoặc bảng phải đổi:** một phiếu giao diện cỡ S cho «@»; thêm một ca vào P-E47, P-E38 và P-E48 Phần 2 (`san_sang` hoặc `cho`, chưa ai nhận).
- **Ai quyết:** TL.

### MD-310 · 🟠 · Bắt đầu bộ hai thì phải đưa từng hồ sơ chung vào Truyện, không nơi nào nói là cần làm

- **Tài liệu muốn:** quản lý Wiki dùng chung là Cơ bản (09 `:717`). «Hồ sơ hoặc sự kiện có nhiều Truyện cùng sử dụng đặt trong **Dùng chung** và tham chiếu theo quyền» (HS `:126`). Cấu trúc phải «tránh nhập lặp» (HS `:33`).
- **Hiện đang:** lối duy nhất là mở từng hồ sơ, ⋯ › «Dùng trong Truyện…», chọn Truyện, bấm «Dùng»: đếm được 5 lần bấm từ danh sách, thêm «Quay lại» cho hồ sơ kế. Hai mươi hồ sơ là khoảng 120 lần bấm. Danh sách Wiki không chọn được nhiều; P-T25 `:61` và P-F73 `:66` để Wiki ở ngoài khung danh sách mới. P-F41 ca 8 định cho tab Wiki của Truyện mới câu «chưa có hồ sơ nào», không nhắc hồ sơ chung.
- **Tác giả gặp gì:** bộ một có 20 nhân vật và nơi chốn ở Dùng chung. Tạo Truyện cho bộ hai, mở Wiki của nó thấy trống. Phải tự tìm ra lệnh nằm trong ⋯ của từng hồ sơ ở Thư viện.
- **Đề xuất nhỏ nhất:** ở tab Wiki của Truyện có «Thêm từ Dùng chung…»: một hộp danh sách có ô tìm, đánh dấu nhiều hồ sơ, bấm một lần. Tab còn trống mà Dùng chung có hồ sơ thì câu lần đầu nêu số và kèm nút đó. Màn gọi `wiki_profile_share` lần lượt, chưa cần đổi lõi.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F41 Phần 1 (`san_sang`, chưa ai nhận), đang dựng đúng tab đó.
- **Ai quyết:** TL.

### MD-311 · 🟡 · Hồ sơ nào cũng phải chọn lại từng mục, nút «Thêm bộ gợi ý» chưa phiếu nào nhận

- **Tài liệu muốn:** «**Thêm bộ gợi ý** tích một lần mọi mục dùng chung và mục theo nhãn» (`docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md:42`; A15 `:19`). Biểu mẫu có «công điền và bảo dưỡng» (LD `01:115`).
- **Hiện đang:** P-B66 `:110` bỏ nút này ở bản mẫu («Không vẽ»). P-E31, P-E53, P-F54 và Kế hoạch đợt 6 không nhắc lại. Đã đếm: mở ba mục cho một nhân vật là Mục Wiki ▾, «Thêm hoặc bỏ mục…», ba ô, «Xong», tức 6 lần bấm. Hộp cũng không nhớ bộ mục của hồ sơ trước.
- **Tác giả gặp gì:** dựng 20 nhân vật cùng một kiểu trước khi viết: 120 lần bấm chỉ để có chỗ gõ.
- **Đề xuất nhỏ nhất:** thêm «Thêm bộ gợi ý» vào Mục Wiki ▾ và vào câu của trang trống. Lõi đã trả sẵn danh sách gợi ý theo nhãn, và mục trống đã tự thu thành một dòng.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F54 Phần 2 hoặc P-E53.
- **Ai quyết:** TL.

### MD-312 · 🟡 · Hồ sơ không có chỗ đặt ảnh, và không đợt nào giữ việc này

- **Tài liệu muốn:** nhóm Tổng quan của mọi loại hồ sơ gồm «mô tả, ảnh», mức Cơ bản (`docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md:84`).
- **Hiện đang:** kho có cột `cover_asset_id`, sao lưu và gói đều mang (`crates/lilikan-core/src/modules/m02_wiki/package/records.rs:143`), P-K22 ca 6b còn tính cách gộp «ảnh đại diện». Nhưng ngoài đường nạp gói thì không ca dùng nào ghi cột này, và màn không có ô. P-E31, P-E53, P-K07 đều để ảnh ngoài miền; Kế hoạch đợt 5 và 6 không có dòng nào. Kho ảnh và hộp đổi ảnh bìa thì đã có (P-A50, P-B58).
- **Tác giả gặp gì:** người dựng thế giới có bản đồ vùng và hình phác nhân vật phải để ở thư mục khác, và chuyển ứng dụng mỗi lần xem, đúng chi phí mà LD `01:57` nêu.
- **Đề xuất nhỏ nhất:** ghi một dòng vào Kế hoạch đợt 6, nhóm «M2 bước 3»: một ảnh đại diện cho mỗi hồ sơ, dùng lại hộp đổi ảnh bìa. Không cần cho bản beta.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Sao chép một hồ sơ Dùng chung để chỉnh riêng trong Truyện đang dùng nó: các tên đã nối trong Truyện đó có chuyển sang bản riêng không?** Nay thì không: 20 Chương cũ vẫn trỏ bản chung, Truyện có hai Ông Sáu và không gộp được (MD-308). **Đề xuất:** có, chuyển hết trong Truyện đó và thôi dùng bản chung ở đó, hộp nói trước số chỗ, có Hoàn tác; Truyện khác giữ nguyên. Nên trả lời trước khi P-E38 có người nhận, vì phiếu đó mời tác giả bấm nút này.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-30 | **Đã sửa**: đi thử «@ông sáu», ra hồ sơ và mở được ở khung bên |
| MD-31 | **Còn một phần**: ô Tóm tắt đã có ở trang Soạn (P-E31). Dòng đầu của bài khi chưa có tóm tắt ở P-F54 hàng 13 |
| MD-32 | **Đã sửa**: «+ Trường» có «Gợi ý cho mục này» (P-K18, P-E31) |
| MD-33 | **Đã sửa**: dùng trong Truyện, sao chép, thôi dùng (P-F16). Phần còn lại là MD-308, MD-310 |
| MD-34 | **Còn**: P-K19, chờ P-G02 |
| MD-35 | **Còn**: P-F17 ở #1569, chờ gộp |
| MD-36 | **Còn**: P-K20 ở #1584, chờ gộp; màn ở P-F53 |
| MD-201 | **Đã sửa** ở trang Hồ sơ mới (P-F16 ca 8). Các lối tạo khác là MD-309 |
| MD-202 | **Còn**: P-G47, chưa ai nhận |
| MD-203 | **Đã sửa**: đang lọc «Dùng chung» thì trang tạo chọn sẵn Dùng chung (P-F16 ca 9) |
| MD-204, MD-206 | **Còn**: P-F54 hàng 11, 12 |
| MD-205 | **Để đợt 6**, chờ P-E48 |
| Câu 29/12 về «Tình trạng tại mốc» | Đã làm (P-F15 ca 11) |
