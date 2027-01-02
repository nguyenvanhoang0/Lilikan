# Đối chiếu mục đích · Đưa truyện vào, mang truyện ra, đổi máy · 2027-01-02 16:25

- **Tạo lúc** 2027-01-02 16:25 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 14:20](../2027-01-01/1420-nhap-xuat.md).
- **Main** 7f88a85589725b41f311cf10fec112dae3dbcf01 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Lõi nhập bản thảo và nút xuất gói đã gộp; một Truyện sang máy mới còn đủ số Chương, kiểu ngoặc, công cụ. Chỗ lệch nặng nhất: muốn thử vài Chương rồi nhập nốt thì phải bỏ từng hàng, và lần sau các Chương đã có vẫn được chọn sẵn nên vào kho lần hai. 0 🔴, 3 🟠, 1 🟡, 1 câu hỏi. Ba mục 🟠 nên xử lý trước khi có người nhận P-F66.

**Cách kiểm.** Lượt này soát phần mới gộp: nhập bản thảo (P-G35, P-G69), xuất gói (P-A90), câu chữ ở màn nhập gói (P-F98).

- Lõi và lệnh thật trên `main` (Linux): bốn ca tạm, đã xóa, không vào repo. Có một ca hai máy đi trọn: nhập tệp, xuất gói, nhập ở kho mới, viết tiếp, mang về.
- Bộ thử sẵn có: nhập bản thảo 37 đạt, đọc bản thảo 93 đạt, xuất 74 đạt (mỗi bộ bỏ qua 1 ca đo cỡ lớn); qua lệnh thật: nhập bản thảo 4 đạt, xuất gói 8 đạt.
- App, Chromium 1440x900, bộ lệnh mẫu: Thư viện trống, trang Truyện, Cài đặt › Dữ liệu, màn Xuất, màn Nhập gói (màn mẫu).

**Chưa kiểm:** màn nhập bản thảo, vì chưa có (P-F66): số lần bấm ở đó tính theo phiếu. Tệp do chính Word lưu, cửa sổ Tauri, Windows, hộp chọn tệp thật. Phục hồi cả kho không chạy lại (P-G72 còn mở ở #1734).

**Kiểu tác giả đã đi thử:** người đăng kỳ có sẵn bộ Chương trong Word, muốn thử vài Chương trước rồi chuyển nốt; người viết theo mạch, có «Mở đầu» và «Vĩ thanh», viết ở hai máy.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Tệp 12 Chương, lần đầu chỉ lấy 5 | Được, nhưng phải bỏ riêng từng Chương trong 7 Chương còn lại | Có (MD-443) |
| Sau đó nhập nốt từ chính tệp đó, không chỉnh gì | Kho có 17 Chương, năm Chương đầu có hai lần | Có (MD-443) |
| Xuất Markdown cả Truyện rồi nhập lại thư mục đó | «Mở đầu», «Vĩ thanh» không vào | Có (MD-444) |
| Biên tập sửa một câu ở tệp đã xuất, nhập về đúng Truyện | Thành Chương mới ở cuối, Chương cũ giữ nguyên | Có (MD-445) |
| Xuất gói, nhập ở máy mới | Đủ tên, số 41 đến 45, «Mở đầu» không số, ngoặc thẳng, công cụ | Không |
| Nhập gói xong, muốn viết tiếp | Khung chỉ có «Đóng»; nút chính ở Thư viện là «Tạo nháp» | Có (MD-446) |
| Chương có gạch thoại, `*`, `#`, `1.` ở đầu dòng: xuất Markdown rồi nhập lại | Giống từng chữ | Không |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «10», «13», «16» là các tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu; «TH» là Tổng hợp quyết định đã chốt.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dùng Word, còn đang cân nhắc, cần đưa vài Chương vào rồi chuyển dần phần còn lại, để không phải chuyển hết một lần | LD `06:44`, `06:50`; 13 `:104` | **Chưa tới** ở màn (P-F66); thiết kế và lõi **đạt một phần** | MD-443 |
| 2 | Tác giả xuất truyện ra rồi đưa lại vào cần nhận đủ Chương, đúng thứ tự, và giải thích được | 13 `:54`; LD `01:103` | **Đạt một phần** | Chữ giống hệt. Chương không số: MD-444 |
| 3 | Tác giả nhận lại bản đã biên tập cần đưa vào đúng Chương, đúng phiên bản | LD `01:103`; 03 `:91` | **Đạt** với từng Chương (dán vào, P-G18 so được); **Thiếu** khi có nhiều Chương | MD-445 |
| 4 | Tác giả mang một Truyện sang máy khác cần các quyết định của Truyện đi theo | TH `:43`; 17 `:651` | **Đạt** | Ca hai máy |
| 5 | Tác giả viết ở hai máy cần thấy bên nào mới hơn để chọn đúng bản | 10 `:42`; 16 `:237` | **Đạt một phần** | Đã có giờ và tên mục được giữ (P-F98). Hướng mới hơn: P-G94 |
| 6 | Tác giả vừa nhập xong cần viết tiếp ngay | LD `06:44`, `06:45` | **Đạt một phần** | MD-446 |
| 7 | Tác giả luôn cần xuất được tác phẩm, kể cả khi kho chỉ đọc | 13 `:233` | **Đạt** | P-A90 ca 10, 13, bộ thử đạt |

## Phát hiện

### MD-443 · 🟠 · Nhập vài Chương trước rồi nhập nốt: phải bỏ từng hàng, và Chương đã có vẫn vào lần hai

- **Tài liệu muốn:** «Nhập được một phần truyện thật và tiếp tục viết ngay» (LD `06:44`); «để tác giả có thể chuyển từng phần» (LD `06:50`); «Nhập vài chương và tiếp tục một nhiệm vụ thật» (13 `:104`).
- **Hiện đang:** ba chỗ cộng lại.
  - **Không chọn được một dải.** P-F66 ca 3 chỉ có «Bỏ» trong ⋯ của từng hàng. Tệp 60 Chương, muốn thử 5 Chương đầu thì bỏ 55 hàng, mỗi hàng hai lần bấm: 110 lần. Ctrl, Shift đã chốt cho mọi danh sách trong Truyện (P-T25 `:30`), phiếu chưa nhắc.
  - **Lần sau không nhắc.** Lõi có dấu `title_exists` nhưng vẫn chọn sẵn Chương trùng, theo P-G35 ca 6. P-F66 không có ca nào nói màn hiện dấu đó ra sao. Ca thử: nhập 5 trong 12 Chương, rồi nhập lại cả tệp mà không chỉnh gì, kho thành 17 Chương.
  - **Chương không đặt tên thì không có dấu.** Lõi chỉ so tên (`file_import/preview.rs:182`). Tệp toàn «Chương 1», «Chương 2» thì cả năm Chương trùng đều `title_exists = false`, dù lõi đọc được số 1 đến 5 và chữ giống hệt.
- **Tác giả gặp gì:** thử 5 Chương thấy hợp, tuần sau chuyển nốt từ chính tệp đó. Bản xem trước hiện 60 hàng, câu về số ghi «Chương 1–60 thành 6–65», rất dễ hiểu là app đánh số lạ. Bấm Nhập: Chương 1 đến 5 có hai lần, Chương 6 thật mang số 11. Còn nếu ngại bỏ 55 hàng ngay từ đầu thì tác giả phải quay về Word cắt riêng một tệp.
- **Đề xuất nhỏ nhất:**
  1. Danh sách nhận Shift, Ctrl để chọn nhiều hàng, rồi «Bỏ n Chương» hoặc «Chỉ nhập n Chương này».
  2. Có Chương trùng thì một dòng trên danh sách: «5 Chương có thể đã có trong Truyện», kèm nút «Bỏ 5 Chương này». Không tự bỏ, nên P-G35 ca 6 giữ nguyên.
  3. Lõi đánh dấu cả Chương không tên khi số trong tệp trùng số một Chương cũng chưa đặt tên.
  4. Đích là Truyện chưa chia Quyển thì chọn sẵn «Cuối Truyện». Nay ca 4 chọn sẵn «Quyển mới», nên 5 Chương đầu nằm ngoài Quyển còn phần sau nằm trong Quyển. Lý do cũ là để bỏ cả lượt cho dễ, nay đã có «Bỏ lượt nhập này».
- **Phiếu hoặc bảng phải đổi:** P-F66, thêm ca 3c (chọn nhiều), ca 4b (dòng trùng), sửa ca 4. Ý 3 cần thêm `n2_library/file_import/preview.rs` vào Phạm vi sửa.
- **Ai quyết:** TL.

### MD-444 · 🟠 · Nhập lại thư mục Markdown do Lilikan xuất thì «Mở đầu», «Vĩ thanh» bị bỏ ra

- **Tài liệu muốn:** «Nhập lặp có kết quả có thể giải thích» (13 `:54`); nhận lại thì «cần nhận đúng chương» (LD `01:103`).
- **Hiện đang:** hai luật ở hai phiếu nay vướng nhau. P-G34 ca 9 bỏ chọn sẵn tệp `KS-` (Chương không số) cùng với `LT-` (Lưu trữ). P-G67, P-G35 lại cho «Mở đầu», «Vĩ thanh» thành đúng loại không số, nên khi xuất chúng mang `KS-`. Ca thử qua lệnh thật:
  - Nhập tệp có Mở đầu, Chương 1, Chương 2, Vĩ thanh: đủ bốn, đúng chỗ.
  - Xuất Markdown cả Truyện: `001-Bến Gió.md`, `002-Mưa.md`, `KS-Mở đầu.md`, `KS-Vĩ thanh.md`.
  - Nhập lại bốn tệp đó: chỉ còn hai Chương. Hai tệp kia `selected = false` (`manuscript/split.rs:162`), và loại là `main`, nên chọn lại thì thành Chương có số, đứng sau Chương cuối.
- **Tác giả gặp gì:** xuất cả Truyện ra Markdown cho biên tập sửa, nhận về, nhập thành Truyện mới. Danh sách 62 hàng có hai hàng mờ ở cuối, bấm «Nhập 60 Chương». Truyện mới mất phần mở đầu. Nhận ra thì phải chọn lại, đổi loại, rồi đưa «Mở đầu» từ cuối lên đầu; P-F66 ca 3b chỉ có «Lên một chỗ». Tệp gốc và Truyện cũ vẫn còn, không mất chữ.
- **Đề xuất nhỏ nhất:** tệp `KS-` được chọn sẵn, mang loại Không số, và theo danh sách tên ở P-F66 ca 3b: «Mở đầu» đứng đầu, «Vĩ thanh» đứng cuối. Chỉ `LT-` giữ bỏ chọn. Ca 3b hiện chỉ khớp cả tên, nên phải nói rõ là xét tên sau khi bỏ dấu `KS-`.
- **Phiếu hoặc bảng phải đổi:** P-F66 ca 3b; phạm vi của phiếu đã có `n1_vault/manuscript/`. Sửa kỳ vọng của bộ thử P-G34 ca 9, P-G35 ca 7d.
- **Ai quyết:** TL.

### MD-445 · 🟠 · Biên tập trả lại cả Quyển thì không có lối nhận vào đúng các Chương đang có

- **Tài liệu muốn:** «nhận lại bản biên tập, cần nhận đúng chương và phiên bản, giữ neo vào cảnh, Wiki hoặc ghi chú» (LD `01:103`). Thiết kế F8 cũng đã vẽ: trùng tên Chương có sẵn thì «hỏi thêm mới, thay nội dung (tạo phiên bản mới) hay bỏ qua» (`van-ban/F8-Ca-du-lieu-con-lai.md:106`).
- **Hiện đang:** tệp luôn thành Chương mới. P-G35 và P-F66 để «thay nội dung Chương đang có» ngoài miền. Kế hoạch đợt 6 có dòng «Nhập bản dịch từ tệp», ghép tệp vào đúng Chương, nhưng chỉ cho bản dịch. Bản đã biên tập thì chưa phiếu hay đợt nào nhận. Ca thử: sửa một câu trong tệp vừa xuất rồi nhập vào đúng Truyện đó, ra thêm «3 · Bến Gió», «4 · Mưa», hai Chương cũ không đổi.
- **Tác giả gặp gì:** gửi Quyển 2 gồm 25 Chương, chị Lam sửa rồi trả lại. Nhập bằng «Nhập bản thảo…» thì có hai bản của mỗi Chương; cảnh, tên đã nối, ghi chú vẫn ở bản cũ. Muốn đúng thì mở từng Chương, tạo phiên bản, dán, 25 lần. Khi có Xuất Word thì đây là việc gặp ở mỗi vòng biên tập.
- **Đề xuất nhỏ nhất:** trong beta, dưới ô đích (P-F66 ca 6b) nói thêm một câu: «Bản đã biên tập của Chương đang có: mở Chương, tạo phiên bản rồi dán vào.» Phần ghép cả loạt: Câu hỏi 1.
- **Phiếu hoặc bảng phải đổi:** P-F66 ca 6b; Kế hoạch đợt 6, dòng «Nhập bản dịch từ tệp».
- **Ai quyết:** TL phần câu chữ; chủ dự án phần ghép cả loạt.

### MD-446 · 🟡 · Nhập gói xong chỉ có «Đóng», không có lối tới Truyện vừa nhập

- **Tài liệu muốn:** nhập xong thì «tiếp tục viết ngay» (LD `06:44`); «Cho viết tiếp ngay khi mở app» (LD `06:45`).
- **Hiện đang:** khung kết quả ghi «Đã nhập 2 mục» và một nút «Đóng» (`ImportPackage.svelte:264`–`:269`), đưa về trang trước đó. Lõi đã trả ID Truyện đích cho việc này (`target_scope_id`, P-G46 ca 6), nhưng giao diện không đọc, và P-C54 không nhắc. Nhập bản thảo thì có «Mở Chương cuối» (P-F66 ca 8).
  - Ở máy mới, lõi không có điểm Viết tiếp nào sau khi nhập, đúng đặc tả 09 `:268`, `:272`. Thư viện vì vậy không có nút «Viết tiếp», nút chính là «Tạo nháp» (`LibraryPage.svelte:920`).
- **Tác giả gặp gì:** sang máy xách tay, nhập gói để viết tiếp Chương 45. Đóng, về Thư viện, mở Truyện, tìm Chương cuối rồi mở. Ai vội bấm nút chính thì viết vào một nháp rời. Không mất gì nên xếp 🟡.
- **Đề xuất nhỏ nhất:** khung kết quả có nút chính «Mở Truyện» khi có `target_scope_id`, «Đóng» thành nút phụ.
- **Phiếu hoặc bảng phải đổi:** P-C54, thêm một hàng; biên nhận của việc nhập đã có ID Truyện ở `scope`; riêng bản sao cần adapter chuyển `target_scope_id` ra màn. B4 chưa vẽ khung kết quả: ghi Chỗ lệch.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Có cho nhập bản đã biên tập từ tệp vào đúng các Chương đang có, thành phiên bản mới của từng Chương không, và lúc nào?** Nay tệp luôn thành Chương mới, nên 25 Chương biên tập trả về phải dán từng Chương. *Đề xuất:* có, sau bản beta và trước bản bán đầu, làm chung với «Nhập bản dịch từ tệp» (đã chốt 1/1 20:08) vì cùng bước ghép tệp với Chương. Mỗi Chương nhận một phiên bản mới, bản đang có giữ nguyên, rồi So sánh để xem đã sửa gì.

## Mục cũ của việc này

| Mục | Nay |
|---|---|
| MD-145, MD-146 | Đã sửa từ trước |
| MD-147 «Sao chép» ra dấu sao hoặc mất nghiêng | **Còn**, P-F05 `cho`, chờ P-C44 |
| MD-148 Xuất Word | **Còn**, Kế hoạch đợt 6 |
| MD-149 Kho chỉ đọc không xuất Markdown được | **Đã sửa 1/1**, P-A90 (#1698); bộ thử đạt |
| MD-150 Gói tên `.zip`, không có ngày | **Đã sửa 1/1** cả phần xuất, P-A90: «Tên Truyện · ngày.lilikan» |
| MD-269, MD-272 | Lõi đã sửa; màn chờ P-F66 |
| MD-270 Nhập từ Chương 41 | Lõi **đã sửa 2/1**: nhập với số đầu 41 thì ra 41 đến 45, giữ nguyên khi sang máy khác (đã thử). Câu báo và ô nhập chờ P-F66 |
| MD-271 Nhiều tệp Word | Lõi và lệnh **đã sửa 2/1**, P-G35 (#1797); màn chờ P-F66 |
| MD-363 Nhập gói không nói bản nào mới hơn | Ý 1, 4 **đã sửa 2/1**, P-F98 (#1836): có giờ, nêu tên mục được giữ. Ý 2, 3 và chọn sẵn «Nhận» chờ P-G94, sẵn sàng, chưa ai nhận |
| MD-364 Chương mới của hai máy xen nhau | **Còn**, P-G94 ca 8 đến 11 |

Câu hỏi 1 của lượt trước (chọn sẵn «Nhận từ gói»): đã chốt có, P-G94 ca 3b.

Đã có nơi nhận nên không ghi lại: «Chọn tệp khác…» làm mất danh sách gói (HD-544) và ô chọn Truyện ở khối Xuất gói (HD-545), đều ở P-C54; Bảng lệnh tìm «xuất gói» không ra (HD-549, P-F94); phục hồi đủ buổi viết cuối (P-G72); rời màn khi đang nhập (P-F42).

Cập nhật ở sổ: MD-149, 150 thành đã sửa; MD-270, 271, 363 ghi phần đã xong; MD-440 đến MD-442 ghi `TL nhận` theo P-F33, P-C53 đang có trên `main`.
