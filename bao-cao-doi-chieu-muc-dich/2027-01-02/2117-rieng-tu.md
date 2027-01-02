# Đối chiếu mục đích · Chạy ngoại tuyến, dữ liệu ở máy, số đo và chẩn đoán · 2027-01-02 21:17

- **Tạo lúc** 2027-01-02 21:17 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 20:08](../2027-01-01/2008-rieng-tu.md).
- **Main** 96a829574595ad382ff93da88d77e89ed067cb80 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: tác giả tắt «Đưa nhật ký vào bản sao lưu kho» để giờ viết không rời máy, nhưng các bản sao lưu đã có vẫn giữ nhật ký và app không nói. 0 🔴, 1 🟠, 1 🟡, không có câu hỏi mới.

**Cách kiểm.** Chạy app trên `main`, Chromium 1440x900, bộ lệnh mẫu, ghi mọi yêu cầu mạng của trang. Viết một ca thử tạm ở lõi cho MD-458, chạy ngoài repo, không đưa lên nhánh nào. Đọc mã của `n1_vault/backup`, `n6_framework/session_recorder`, `journal/worker.rs`; đọc phiếu P-F51, P-G60, P-G65, P-U02, P-A94, P-C30, P-F94; đọc nhánh #1967.

**Chưa kiểm:** bản cài trên Windows, gồm ca mạng của P-C30. Nhánh #1967 mới đọc mã và chữ, chưa chạy. Lưu, tìm kiếm và sao lưu lúc mất mạng chạy bằng bộ lệnh mẫu, không thay được lõi.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước khi viết.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Ngắt mạng → «Tạo nháp» → gõ | 1 lần bấm, chữ vào | Không |
| Ngắt mạng → Tìm kiếm «Bến Gió» | Ra hồ sơ «Bến Gió» | Không |
| Mở Thư viện, Cài đặt, Trợ giúp, Soạn thảo, Tìm kiếm | Trang không gửi yêu cầu nào ra ngoài máy | Không |
| Cài đặt › Dữ liệu › Hoạt động trên máy này → tắt ghi | 1 lần bấm; câu bên dưới nói đúng nhật ký còn đi theo bản sao lưu | Không |
| Làm theo câu đó: sang «Kho và sao lưu», tắt «Đưa nhật ký vào bản sao lưu kho» | Công tắc tắt, không câu nào về các bản đã có | Có (MD-458) |
| Xuất gói Truyện | Hộp nói gói có bản cũ, ý tưởng, hồ sơ, mục đã cất | Không |
| Trợ giúp → «Sao chép báo lỗi» | Chép số phiên bản và một câu | Có, tới khi #1967 gộp (MD-379) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «05», «09», «10», «12», «13», «16» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả ở nơi không có mạng cần viết, lưu, tìm được để không phụ thuộc đường truyền | 12 `:8`, `:41`; LD `06:11` | **Đạt**, phần đã kiểm | Ba hàng đầu ở bảng trên |
| 2 | Tác giả giữ bản nháp riêng cần biết lời «truyện nằm trên máy» đúng với thực tế để tự quyết điều gì được gửi đi | LD `07:42`, `07:18`; LD `01:107` | **Đạt trong mã**; đo trên bản cài: **Chưa tới**, P-C30 | Tìm trong mã không thấy lệnh gọi mạng nào; SmartScreen bị tắt (`webview2/environment.rs:28`). Gói một Truyện đã nói nó mang gì (P-A90) |
| 3 | Tác giả không muốn bị theo dõi cần tắt, xóa, xuất được nhật ký viết | 05 `:181`; 17 `:417`; 16 `:193` | **Đạt một phần** | Tắt: có trên `main` (P-F51). Xóa: P-G60. Xuất: Kế hoạch đợt 6 |
| 4 | Tác giả cho người khác giữ bản sao lưu cần chọn được nhật ký có đi theo hay không | 10 `:65`; 17 `:578`; 13 `:163` | **Sai** ở bản đã có | MD-458 |
| 5 | Tác giả có nhật ký nhiều năm cần chọn giữ chi tiết bao lâu và thấy nó chiếm bao nhiêu chỗ | 09 `:1155`; 16 `:193`; 17 `:421` | **Thiếu**, chưa phiếu nào nhận | MD-459 |
| 6 | Người thử gặp lỗi cần gửi được thông tin đủ tìm ra nguyên nhân mà không lộ chữ của truyện | 05 `:182`, `:185`; 13 `:92`; LD `07:68` | **Đạt một phần** | Lưu, sao lưu, phục hồi lỗi: có trên `main`. Sập, treo: **Chưa tới**, P-U02 (#1967) |
| 7 | Tác giả đổi máy, hay khi app ngừng, cần đọc lại được truyện bằng thứ khác | LD `07:95`, `07:103` | **Đạt một phần** | Xuất Markdown có; bản Markdown ở nơi sao lưu: **Chưa tới**, P-A94 (#1960). Gỡ cài có nói truyện ở đâu (`Vietnamese.nsh:20`) |

## Phát hiện

### MD-458 · 🟠 · Tắt «Đưa nhật ký vào bản sao lưu kho» thì các bản đã có vẫn giữ nhật ký, app không nói

- **Tài liệu muốn:** nhật ký vào bản sao lưu kho «khi tác giả bật» (17 `:578`), «tắt được» (10 `:65`). Chính sách riêng tư phải «khớp hành vi» (13 `:163`).
- **Hiện đang:**
  - Câu dưới công tắc ghi hoạt động: «Nhật ký nằm trên máy này và đi theo bản sao lưu Toàn Thư viện. Không muốn vậy thì tắt «Đưa nhật ký vào bản sao lưu kho» ở Kho và sao lưu.» (`i18n/vi.json:1075`). Trợ giúp › «Dữ liệu của bạn» nói như vậy (`settings-general/vi.json:183`).
  - Tắt xong, chữ cạnh công tắc vẫn là «Nhật ký cá nhân đi thành tệp riêng, không có trong gói của từng Truyện.» (`i18n/vi.json:1000`). Không câu nào nói về các bản đã có.
  - Công tắc chỉ quyết định bản tạo **sau** đó. Bản cũ chờ luật giữ: 2 bản tự động, 5 bản tạo tay, đếm riêng (`backup/publications.rs:870` đến `:904`).
  - Thử ở lõi, bắt đầu có 1 bản tạo tay và 2 bản tự động, đều có nhật ký:

    | Lúc | Số bản còn nhật ký |
    |---|---|
    | Vừa tắt | 3 trên 3 |
    | Bấm «Sao lưu ngay» 1 lần | 3 trên 4 |
    | Thêm 3 bản tự động | 1 trên 4 (bản tạo tay) |
    | Bấm «Sao lưu ngay» tới lần thứ 4 | 1 trên 7 |
    | Lần thứ 5 | 0 trên 7 |

    Người chỉ bấm sao lưu tay một lần rồi để app tự chạy thì bản đó giữ nhật ký mãi.
- **Tác giả gặp gì:** tác giả viết trong giờ làm, không muốn ai biết. Đọc câu ở Cài đặt, tắt đúng công tắc được chỉ, bấm «Sao lưu ngay» cho chắc rồi chép thư mục sao lưu ra USB nhờ người khác giữ. Trong USB có ba tệp `journal.sqlite3` cũ: từng phiên, ngày giờ, số tiếng. Ai phục hồi một bản cũ thì Hành trình viết hiện lại đủ (P-G65).
- **Đề xuất nhỏ nhất:**
  1. Khi công tắc đang tắt mà nơi lưu còn bản có nhật ký, chữ cạnh công tắc thêm: «Các bản sao lưu đã có vẫn giữ nhật ký cũ.» P-G60 ca 8 đã chốt đúng câu này cho hộp xóa nhật ký, nên dùng chung một khóa dịch. Danh sách bản sao lưu đã trả sẵn từng bản có nhật ký hay không.
  2. Câu ở `vi.json:1075` và câu P-F94 hàng 29c sắp viết: «…thì tắt «Đưa nhật ký vào bản sao lưu kho» ở Kho và sao lưu; bản đã có không đổi.»
  3. Không tự sửa hay xóa bản sao lưu cũ: đó là lối lấy lại truyện.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-G60 (cùng thư mục `features/settings/`, chưa ai nhận); thêm một vế vào P-F94 hàng 29c. Nên có trước P-C30.
- **Ai quyết:** TL.

### MD-459 · 🟡 · Quãng viết chi tiết giữ mãi: hạn 12 tháng đã chốt nhưng app không gọi lượt dọn, cũng không có ô chọn

- **Tài liệu muốn:** «Quãng viết chi tiết giữ 12 tháng mặc định (chọn 3 tháng, 12 tháng hoặc giữ hết) rồi gộp vào tổng theo ngày […]; tùy chọn hiện dung lượng nhật ký» (09 `:1155`; 16 `:193`; chủ dự án chốt 02/12, Tổng hợp quyết định `:317`).
- **Hiện đang:**
  - Lõi có hàm dọn (`session_recorder/mod.rs:817`) và khóa `journal.span_retention` mặc định `12m` (`danh_muc_ma.toml:332`). Ngoài bộ thử, không nơi nào gọi hàm và không nơi nào đọc khóa, trên `main` lẫn các nhánh PR đang mở.
  - P-C03 `:97` giao «lịch ghi/dọn» cho P-B05; P-B05 không có phần này. Kế hoạch đợt 6, hàng «M8 bước 2», cũng không kể. BS-25 (22/12, #521) từng nêu cả mục Cài đặt này; P-F51 chỉ nhận phần tắt ghi.
  - P-G65 `:47` lại viết như thể đã có «phần tự dọn theo thiết lập».
- **Tác giả gặp gì:** sau hai năm, nhật ký vẫn giữ từng quãng viết với giờ bắt đầu, giờ dừng và bài đang viết, và mang hết vào mỗi bản sao lưu. Người muốn chỉ giữ ba tháng không có chỗ chọn. Theo phép tính ở đặc tả 02/12 `:185`, người viết dày nhất thêm khoảng 54 MB mỗi năm thay vì dừng quanh 55 MB. Chưa hại ai trong bản beta, vì chưa kho nào đủ 12 tháng.
- **Đề xuất nhỏ nhất:** thêm vào hàng «M8 bước 2» ở Kế hoạch đợt 6: gọi lượt dọn lúc rảnh theo `journal.span_retention`, cùng ô chọn 3 tháng, 12 tháng, giữ hết kèm dung lượng ở «Hoạt động trên máy này». Bộ chạy lúc rảnh của P-G70 dùng lại được. Trong lúc chờ, không viết ở app hay trang web rằng nhật ký tự gộp sau 12 tháng.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 6, hàng «M8 bước 2»; làm trước khi có kho đủ 12 tháng.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay | Ghi chú |
|---|---|---|
| MD-179 | đã sửa phần chặn, còn chờ đo | Ca mạng trên bản cài vẫn ở P-C30 |
| MD-180 | đã sửa 02/01: P-F51 | Công tắc và câu về tệp báo lỗi có trên `main`. Tắt, xóa tệp báo lỗi: Kế hoạch đợt 6 |
| MD-181 | đã sửa 01/01: P-A90 | Hộp Xuất gói Truyện đã nói gói mang gì |
| MD-182, 183, 184, 290 | đã sửa | Không thấy lại |
| MD-289 | đã sửa 02/01: P-F88 | Nút «Sao chép báo lỗi» có trên `main`; phần sập, treo là MD-379 |
| MD-291 | còn | #1100 chưa có commit mới từ 29/12 |
| MD-379 | còn chờ gộp | TL chuyển sang P-U02 (#1967). Nhánh đó đọc thêm lần giao diện sập, treo và lượt app đóng bất thường, và câu ở màn khớp chữ được chép. `main` vẫn đáp «Máy chưa ghi lỗi nào gần đây.» |
| MD-380 | đã sửa 02/01: P-F51 | Hai câu đã đúng với mặc định; phần bản sao lưu cũ là MD-458 |

Cập nhật ở sổ: MD-450 đến 457 ghi `TL nhận`, theo P-C53 và P-F94 đã gộp; câu hỏi 02/01 1912 đang chờ chủ dự án ở Kế hoạch câu 69.
