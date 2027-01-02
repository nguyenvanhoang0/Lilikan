# Đối chiếu mục đích · Hồ sơ nhân vật, nơi chốn: tra nhanh khi viết, không thành việc nhập liệu · 2027-01-02 02:16

- **Tạo lúc** 2027-01-02 02:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; ba lượt trước là [29/12 22:12](../2026-12-29/2212-ho-so-wiki.md), [30/12 23:12](../2026-12-30/2312-ho-so-wiki.md) và [01/01 0:24](../2027-01-01/0024-ho-so-wiki.md).
- **Main** 5919d978045d55e7b514b2a2363179e47037493f · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Tag, dòng «Nguồn» và tên chỉ khác dấu nay đã chạy. Chỗ lệch nặng nhất: lỡ xóa hay gõ đè một trường của hồ sơ rồi rời trang là mất hẳn, vì app không có Hoàn tác và kho không giữ bản trước. 0 🔴, 3 🟠, 2 🟡, không có câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Ở lõi thật (Linux) chỉ chạy lại bộ thử sẵn có của Wiki: 664 ca đạt, 8 ca bỏ qua. Chỗ nói về kho ở MD-390 là đọc mã lõi.

**Chưa kiểm:** app đóng gói trên Windows, bộ gõ Telex và VNI, kho nhiều hồ sơ. Viết bài ở mục (P-E53), tên trong vùng viết (P-E47), hộp Quan hệ (P-E38), trang soạn ở khung phụ (P-E49) chưa có trong app nên chỉ đọc phiếu.

**Hai kiểu tác giả đã đi thử.** Người sửa trong lúc viết, cần Wiki bên cạnh (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:98`, viết tắt «HS»). Và người dựng thế giới trước, chưa có Chương nào (HS `:94`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang gõ dở câu, đọc hồ sơ Hạnh ở khung bên bằng «@hạnh», Ctrl+Enter | 1 phím tắt, gõ tên, 1 phím | Không; con trỏ ở lại bài |
| Từ khung bên, sửa một trường đã có của Hạnh rồi về viết tiếp | 4 lần bấm | Có: «Soạn» mở trang đọc, phải bấm «Soạn» lần nữa (MD-393). Về bài thì khung bên và con trỏ còn nguyên |
| Đưa mục «Tính cách và động cơ» lên đầu để dễ tra, về khung bên | 5 lần bấm | Có: khung bên vẫn để mục đó cuối cùng (MD-392) |
| Xóa nhầm chữ ở một trường, rời trang, quay lại | không lấy lại được | Có (MD-390) |
| Gắn tag đầu tiên cho một hồ sơ, về danh sách, lọc theo tag | 3 lần bấm và gõ tên; 1; 2 | Không |
| Đang lọc tag «Bến đò» và loại Địa điểm, tạo thêm một nơi cùng nhóm | 1 lần bấm, gõ tên, Enter; rồi phải gắn lại loại và tag | Có: hồ sơ mới không có trong danh sách đang lọc (MD-394) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09», «10» là tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết cần tra một chi tiết ngay cạnh bản văn, để giữ nhịp viết | LD `06:54`, `01:55`; 09 `:720` | **Đạt một phần**: mở nhanh, nhưng không đưa được phần hay tra lên đầu | Đi thử; MD-392 |
| 2 | Người viết theo mạch cần bắt đầu từ một cái tên rồi bổ sung dần lúc tra và viết, để khỏi điền biểu mẫu | LD `01:115`, `01:120`; 09 `:735` | **Đạt một phần**; viết bài **Chưa tới** (P-E53), sửa ngay ở khung phụ **Chưa tới** (P-E49) | Đi thử; MD-393 |
| 3 | Tác giả trích chi tiết từ bản văn cần giữ nguồn, để biết lấy từ đâu | LD `01:120`; 09 `:718` | **Chưa tới**: trang hồ sơ đọc được nguồn (P-K20), lối gắn ở P-E47, P-F53 | Đọc mã, phiếu |
| 4 | Tác giả có nhiều hồ sơ cần tìm và lọc theo tên, bí danh, loại, tag, phạm vi | 09 `:716` | **Đạt** | Đi thử |
| 5 | Tác giả series cần một hồ sơ dùng cho nhiều Truyện, và một bản riêng khi Truyện đó đi khác | 09 `:717`, `:737`; HS `:272` | **Đạt một phần**: lõi xong, màn chưa | MD-391; P-F41 ca 8b |
| 6 | Người dựng thế giới cần lập nhiều hồ sơ khi chưa có Chương mà không nhập lặp | HS `:94`, `:126`, `:33` | **Đạt một phần** | MD-394; MD-311 còn chờ P-F54 |
| 7 | Điều đã ghi trong hồ sơ cần còn lấy lại được sau một lần lỡ tay | 10 `:91`; `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md:318` | **Thiếu** | MD-390 |

## Phát hiện

### MD-390 · 🟠 · Lỡ xóa hay gõ đè một trường của hồ sơ rồi rời trang thì không lấy lại được

- **Tài liệu muốn:** «Không mất dữ liệu vì một lần bấm: mọi lượt xóa đi qua Lưu trữ, có xem trước khi kéo theo mục khác, hoàn tác được trong phiên» (`docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md:318`). Hồ sơ giữ «lịch sử» (10 `:91`).
- **Hiện đang:**
  - Đã thử: «Tính cách» có hai câu. Chọn hết, xóa, rời ô: app lưu ngay, không thông báo. Về trang hồ sơ rồi mở lại thì cả ô cũng không còn.
  - Đã thử: chọn hết, gõ «x», rời trang, mở lại: còn «x», Ctrl+Z không làm gì. Ctrl+Z chỉ cứu được khi chưa rời trang soạn.
  - Kho không giữ bản trước. Lượt ghi đè thay thẳng giá trị; lượt xóa bỏ cả hàng, kèm nguồn đã gắn của trường đó (`crates/lilikan-core/src/modules/m02_wiki/value.rs:154`, `:209`). Chỗ này nặng hơn MD-389: với ý tưởng thì kho còn giữ bản trước.
- **Phiếu đang chờ không phủ:** P-F53 ca 5b và P-K20 ca 2b có Hoàn tác, nhưng chỉ cho trường **đang có nguồn**. P-E31, P-F54 không nhắc.
- **Tác giả gặp gì:** mở hồ sơ Hạnh để đọc, con trỏ nằm trong ô «Giọng nói», tưởng đang ở ô tìm nên Ctrl+A rồi gõ. Quay về viết. Mười Chương sau cần viết thoại cho Hạnh thì phần giọng nói đã mất. Muốn lấy lại phải phục hồi một bản sao lưu cũ.
- **Đề xuất nhỏ nhất:** xóa trống một trường thì hiện thông báo «Đã xóa Giọng nói» có Hoàn tác, đúng cách ca 2b của P-K20 đã tả, áp cho mọi trường. Gõ đè thì trang nhớ giá trị lúc mở ô và cho «Lấy lại chữ trước» ở ô đó tới khi đóng app. Cả hai chưa cần đổi kho.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F54 Phần 2 (`san_sang`, đang sửa trang soạn), hoặc mở rộng P-F53 ca 5b. Lịch sử lâu dài nên xét chung khuôn với MD-389.
- **Ai quyết:** TL.

### MD-391 · 🟠 · P-F54 sẽ thêm nút «Sao chép để chỉnh riêng» mà không chuyển các chỗ đã nối, trái chốt 1/1

- **Tài liệu muốn:** chủ dự án chốt 1/1 07:20: «có, chỉ trong Truyện đó, nói trước số chỗ, có Hoàn tác» (`docs/phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md:112`).
- **Hiện đang:**
  - Lõi đã làm xong (P-G82), qua cờ `take_over`. Chưa màn nào gửi cờ này.
  - Đã thử: Ông Sáu ở Dùng chung, Mùa gió chướng đang dùng. ⋯ › «Sao chép sang Truyện…» › Mùa gió chướng vẫn cho chép, lượt gửi không có `take_over`, danh sách có hai Ông Sáu (`app/src/lib/features/wiki-browse/profile-writer.ts:230`).
  - P-E38 `:60` đã nhận sửa menu này, nhưng phiếu đó cỡ L và còn chờ P-G83, P-G13.
  - P-F54 hàng 14 (`:45`) đặt thêm nút «Sao chép để chỉnh riêng» ở trang Soạn, không nhắc `take_over`, số chỗ hay Hoàn tác. Phiếu này `san_sang` nên có thể gộp trước P-E38. Danh sách phiếu phải gửi cờ ở P-G82 cũng không có P-F54.
- **Tác giả gặp gì:** sau khi P-F54 gộp, tác giả viết bộ hai bấm đúng nút app mời. Truyện có hai Ông Sáu, 20 Chương cũ vẫn trỏ bản chung, hai hồ sơ không gộp được. Khi P-E38 tới thì Truyện đó đã lỡ: chép lại có `take_over` chỉ ra bản riêng thứ hai.
- **Đề xuất nhỏ nhất:** dời câu ở P-E38 `:60` sang P-F54 hàng 14: cả nút mới lẫn menu ⋯ gửi `take_over` khi Truyện đích đang dùng bản chung, nêu số chỗ từ lệnh xem trước, thông báo có Hoàn tác. P-E38 dùng lại.
- **Phiếu hoặc bảng phải đổi:** P-F54 hàng 14, P-E38 `:60`. Nên sửa trước khi có người nhận P-F54.
- **Ai quyết:** TL.

### MD-392 · 🟠 · Xếp lại thứ tự mục ở trang Soạn không đổi gì ở trang đọc và khung bên

- **Tài liệu muốn:** hồ sơ giữ «danh sách mục đã chọn và thứ tự» (10 `:91`); «Thứ tự áp cho hồ sơ này hoặc mọi hồ sơ cùng loại» (`docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md:78`). Khoảng trống sản phẩm muốn lấp là tra được đúng chi tiết «mà vẫn giữ nhịp viết» (LD `06:54`).
- **Hiện đang:** đã thử, đưa «Tính cách và động cơ» lên đầu bằng ⋯ › «Lên trên». Trang Soạn đổi và kho lưu thứ tự mới. Trang đọc và khung bên vẫn là Tổng quan, Tình trạng, Chỉ số và năng lực, rồi mới tới Tính cách. Hai nơi này xếp theo danh sách nhóm ghi cứng (`app/src/lib/features/wiki-browse/browse.ts:83`). Việc gom tám nhóm khi đọc là điều đã chốt 12/12; chốt đó không nói thứ tự của tác giả bị bỏ.
- **Tác giả gặp gì:** đang viết đoạn thoại, tra giọng nói của Hạnh nhiều lần một buổi. Đưa mục đó lên đầu, quay lại khung bên thì nó vẫn ở cuối, lần nào cũng phải cuộn. Khi P-E53 đưa bài viết vào từng mục, quãng cuộn sẽ dài hơn nhiều.
- **Đề xuất nhỏ nhất:** giữ tám nhóm, nhưng hồ sơ đã được tác giả xếp lại thì nhóm đứng theo mục đầu tiên của nó trong thứ tự tác giả đặt; chưa xếp thì như nay. Chỉ sửa giao diện, lõi đã trả thứ tự.
- **Phiếu hoặc bảng phải đổi:** một ca ở P-E53 (đang sửa trang đọc và `pageOf`) hoặc một hàng ở P-F54 Phần 2. «Áp cho mọi hồ sơ cùng loại» chưa thấy phiếu nào giữ, có thể để đợt 6.
- **Ai quyết:** TL.

### MD-393 · 🟡 · «Soạn» ở khung bên mở trang đọc, phải bấm «Soạn» lần nữa

- **Tài liệu muốn:** dữ liệu hồ sơ «có thể hình thành dần khi tác giả tra cứu, viết hoặc dịch» (LD `01:120`); bài thử sản phẩm đo «thời gian nhập» và «mức gián đoạn» (LD `01:159`).
- **Hiện đang:** đã thử, bấm «Soạn» ở khung bên thì ra trang hồ sơ chỉ đọc, gần như chính nội dung vừa xem (`app/src/app/StudioPage.svelte:390`, `:2622`). Bàn giao của P-F15 (`:96`) đã hỏi có nên mở thẳng trang soạn khi #1398 gộp không. #1398 đã gộp mà chưa thấy câu trả lời.
- **Tác giả gặp gì:** đang viết, nghĩ ra Hạnh có sẹo ở cằm, bấm «Soạn» để ghi. Thấy một trang không gõ được, phải tìm lại đúng nút vừa bấm.
- **Đề xuất nhỏ nhất:** nút đó mở thẳng trang soạn. P-E49 về sau đưa trang soạn vào khung phụ.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F54, cạnh hàng 16 (tạo xong mở thẳng trang Soạn).
- **Ai quyết:** TL.

### MD-394 · 🟡 · Đang lọc theo tag hay loại mà tạo hồ sơ thì hồ sơ mới không mang tag, loại đó

- **Tài liệu muốn:** cấu trúc phải «tránh nhập lặp» (HS `:33`), cho người dựng thế giới khi chưa có Chương (HS `:94`).
- **Hiện đang:** đã thử, lọc tag «Bến đò» và loại Địa điểm, bấm «+ Tạo hồ sơ», gõ «Xóm Chài», Enter, Quay lại. Danh sách vẫn một hồ sơ. Thông báo ghi «Đã tạo hồ sơ «Xóm Chài» ở Mùa gió chướng.», không cho biết vì sao nó không hiện. Nút tạo chỉ mang theo bộ lọc «Dùng chung» (`app/src/lib/features/wiki-browse/WikiBrowseView.svelte`, `oncreate`), theo MD-203.
- **Tác giả gặp gì:** lập một lượt 20 người của phe Bến Gió, người nào cũng phải chọn lại loại rồi vào trang gắn lại tag.
- **Đề xuất nhỏ nhất:** trang tạo chọn sẵn loại đang lọc và hiện tag đang lọc thành một viên bỏ được; tạo xong thì gắn tag.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F54.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-31 | **Còn một phần**: dòng đầu của bài ở P-F54 hàng 13 |
| MD-34 | **Còn**: P-K19, `san_sang` |
| MD-35 | **Đã sửa**: đi thử gắn tag và lọc theo tag (P-F17) |
| MD-36 | **Còn một phần**: lệnh và dòng «Nguồn» đã có (P-K20); chưa màn nào gắn được, chờ P-E47, P-F53 |
| MD-202 | **Đã sửa** ở lõi: tên chỉ khác dấu là hai tên (P-G47, ca `names_that_differ_only_in_accents_are_different_names`) |
| MD-204, MD-206 | **Còn**: P-F54 hàng 11, 12 |
| MD-205 | **Để đợt 6** |
| MD-308 | **Còn phần màn**: lõi xong (P-G82); màn ở P-E38 và MD-391 |
| MD-309 | **Còn**: P-E47 ca 7, P-E48 Phần 2 ca 4a, P-E38 |
| MD-310 | **Còn**: P-F41 ca 8b đến 8d |
| MD-311 | **Còn**: P-F54 hàng 25 |
| MD-312 | **Để đợt 6** |
