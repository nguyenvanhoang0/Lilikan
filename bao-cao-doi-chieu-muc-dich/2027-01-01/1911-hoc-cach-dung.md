# Đối chiếu mục đích · Tự hiểu app: màn trống, trợ giúp, tên gọi, chỗ tìm chức năng · 2027-01-01 19:11

- **Tạo lúc** 2027-01-01 19:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 17:11](../2026-12-31/1711-hoc-cach-dung.md).
- **Main** e38963e72f8697ae8cf97e188b98fc35219800ba · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: muốn đổi phông hay cỡ chữ mà tra ở «Thư viện chức năng» thì được trả lời là không thấy và được chỉ sang Bảng lệnh, nhưng phím mở Bảng lệnh không chạy ở trang đó, còn Bảng lệnh cũng không có. 0 🔴, 1 🟠, 2 🟡, không có câu hỏi mới. Chín mục cũ đã hết vì P-F70 (#1588) đã vào `main`.

**Cách kiểm.** Chạy app trên `main`, Chromium 1440x900, bộ lệnh mẫu. Gõ 56 từ vào «Thư viện chức năng» và 28 từ vào Bảng lệnh; bấm 12 nút «Mở»; bấm theo các bước Trợ giúp viết cho chữ lỡ xóa. Chạy `help.spec.js`: 16 ca đạt, có ca đi đủ từng nút của «Đổi sang máy khác».

**Chưa kiểm:** app trên Windows; đổi máy với hai máy thật; người mới thật có hiểu các tên hay không.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước, mở Wiki, Ý tưởng, Timeline khi chưa có Chương.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Kho rỗng → viết câu đầu | 1 lần bấm «Tạo nháp» | Không |
| Kho rỗng → Wiki, Ý tưởng, Timeline, Lưu trữ | Mỗi tab một câu nói để làm gì; ba tab đầu có nút tạo | Không |
| Thư viện chức năng → «phông», «cỡ chữ», «chính tả», «ngoặc kép» | «Không thấy trong danh mục. Thử từ khác, hoặc tìm trong Bảng lệnh.» | Có (MD-376) |
| Thư viện chức năng → «Mở» Phiên bản, Kiểm tra, Hai khung, Bảng lệnh… | 12 trên 12 nút mở đúng thứ đó | Không |
| Lỡ xóa một cảnh, làm theo Trợ giúp | Lấy lại được, sau khi tự mở thêm hai nhóm đang gập | Có (MD-377) |
| Kho hỏng → Trợ giúp | Màn lỗi có nút phục hồi; Trợ giúp đọc được, nút cần kho thì mờ kèm lý do | Không |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «04», «13», «15», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới, kho còn rỗng, cần bắt đầu ngay bằng nháp, ý, Timeline hay hồ sơ thế giới để không phải học trước | Hồ sơ `:9`, `:209`; LD `06:45` | **Đạt** | Hai hàng đầu ở bảng trên. Lối nhập bản thảo từ tệp: **Chưa tới**, P-F66 |
| 2 | Tác giả biết việc cần làm mà không biết tên cần tra ra chức năng để khỏi mò từng menu | 16 `:192`; LD `06:56` (chi phí học Scrivener) | **Đạt một phần** | MD-376, MD-378 |
| 3 | Tác giả gặp trục trặc hay đổi máy cần hướng dẫn làm theo được, đọc ngoại tuyến | 13 `:224`; 16 `:191` | **Đạt một phần** | Đủ sáu mục, đổi máy đi được; hai câu chậm hơn app (MD-377) |
| 4 | Tác giả đọc tên công cụ cần biết nó trả lời câu hỏi nào của mình | 04 `:91`; LD `01:128` | **Chưa tới** | P-F62 hàng 3, 3b |
| 5 | Tác giả gặp nút chỉ có hình cần thấy tên khi rê chuột hoặc khi tới bằng bàn phím | 15 `:171` | **Chưa tới** | Phần bàn phím: P-F88 hàng 18 (#1706) |
| 6 | Tác giả tắt bớt công cụ cần biết dữ liệu còn đó và chỗ bật lại | Hồ sơ `:186`, `:318` | **Đạt một phần** | Trợ giúp và Thư viện chức năng đã nói; màn của công cụ đang tắt: P-F62 hàng 7, 12 |
| 7 | Tác giả gặp màn trống hay màn lỗi cần một câu ngắn tại chỗ và đường đi tiếp | 15 `:169`; 16 `:228` | **Đạt** | Bốn tab ở Thư viện, bốn cột ở Soạn thảo, Cần xử lý, Tiến độ và màn «Chưa mở được kho» đều có |

## Phát hiện

### MD-376 · 🟠 · Tra «phông», «cỡ chữ», «chính tả» thì được chỉ sang Bảng lệnh, mà ở đó không mở được và cũng không có

- **Tài liệu muốn:** trang này có «mọi chức năng» (16 `:192`).
- **Hiện đang:**
  - Danh mục có Giao diện, Phím tắt, Dữ liệu nhưng không có nhóm Cài đặt › Soạn thảo (`feature-library.ts:13`, `:112`). Nhóm đó giữ phông, cỡ chữ, gạch chân chính tả, tự đóng ngoặc, kiểu ngoặc kép, độ dài Chương dự kiến. Gõ bốn từ ở tên mục đều không ra.
  - Câu trả lời bảo «tìm trong Bảng lệnh» (`settings-general/vi.json:74`). Bấm Ctrl+Shift+P ngay tại trang đó: không có gì hiện ra, vì phím chỉ chạy trong Soạn thảo (P-B96, mục Hợp đồng, «Hai phím»). Trang không có nút nào thay cho phím.
  - Vào Soạn thảo mở Bảng lệnh rồi gõ: «phông», «cỡ chữ», «chính tả» không ra gì; «ngoặc kép» chỉ ra lệnh chèn dấu. P-F94 hàng 14 sửa phần Bảng lệnh (HD-443), không nói tới trang này.
- **Tác giả gặp gì:** viết buổi tối mỏi mắt, muốn chữ to hơn. Vào trang ghi «Mọi chức năng đang có», gõ «cỡ chữ», app nói không thấy. Bấm phím như được chỉ thì không có gì xảy ra. Tác giả kết luận app không đổi được cỡ chữ, trong khi chỗ đổi nằm ngay ở trang Cài đặt vừa đi qua.
- **Đề xuất nhỏ nhất:**
  1. Thêm một dòng «Chữ và trang viết», mở Cài đặt › Soạn thảo, kèm các từ: phông, font, cỡ chữ, chính tả, ngoặc kép, độ dài Chương. Nhóm này chưa có địa chỉ riêng như `#/settings/look` (`router.ts:36`), nên cần thêm.
  2. Khi không khớp, chỉ ghi «Không thấy trong danh mục. Thử từ khác.» Muốn giữ lối sang Bảng lệnh thì đặt thành nút, mờ khi chưa có bài đang viết, như dòng Bảng lệnh ở cùng trang.
  3. Bộ thử mới so danh mục với sổ màn, nên nhóm Cài đặt bị sót không ai nhắc. Thêm phép so với danh sách nhóm Cài đặt.
- **Phiếu hoặc bảng phải đổi:** P-F88 hàng 19 (#1706 đang sửa đúng tệp này), hoặc P-F94 hàng 14.
- **Ai quyết:** TL.

### MD-377 · 🟡 · Trợ giúp chưa theo kịp hai điều app vừa làm được: mốc mỗi 10 phút và tự sao lưu khi ngừng gõ

- **Tài liệu muốn:** «Duy trì hướng dẫn cài, chuyển dữ liệu, sao lưu, khôi phục» (13 `:224`).
- **Hiện đang:**
  - «Lấy lại chữ đã xóa» bảo «mở cột Phiên bản để lấy từ bản đã lưu» (`settings-general/vi.json:150`). Cột mở ra chỉ thấy v1; đoạn đã xóa nằm sau hai nhóm gập: «Các mốc», rồi «24 giờ qua» (P-E95). Cột có nhắc «Các mốc», không nơi nào nhắc «24 giờ qua». Nút của mục này chỉ mở Lưu trữ, nơi không có chữ xóa trong bài.
  - «Sao lưu ở đâu» và câu đầu trang Dữ liệu ghi app tự sao lưu «khi bạn rời trang viết» (`settings-general/vi.json:120`, `i18n/vi.json:1022`). Từ P-E97, ngừng gõ 10 phút cũng được sao lưu.
- **Tác giả gặp gì:** sáng ra thấy thiếu cảnh chia tay viết tối qua, làm theo Trợ giúp, thấy cột chỉ có một phiên bản. Đang hoảng thì dễ dừng ở đó và viết lại từ trí nhớ. Người khác, đọc câu về sao lưu, cứ nửa tiếng lại rời trang viết một lần cho chắc.
- **Đề xuất nhỏ nhất:** đổi hai câu, không thêm câu nào:
  - «Chữ xóa trong bài thì bấm Ctrl+Z, hoặc mở cột Phiên bản › Các mốc › 24 giờ qua để lấy lại.»
  - «Lilikan tự sao lưu khi bạn rời trang viết hoặc ngừng gõ 10 phút, …»; câu ở trang Dữ liệu đổi cùng cách.
- **Phiếu hoặc bảng phải đổi:** một hàng ở P-F94. P-F46 (#1678) và P-F42 (#1667) đang sửa hai màn này; nếu đổi tên nhóm thì câu đổi theo.
- **Ai quyết:** TL.

### MD-378 · 🟡 · Gõ «đăng» ra «Tìm và thay», «Hoàn tác» trước Tiến độ

- **Tài liệu muốn:** tìm «mặc định có dấu, tùy chọn không dấu» (16 `:178`). P-F70 cũng đặt luật khớp đúng dấu đứng trước, cho Bảng lệnh.
- **Hiện đang:** «Thư viện chức năng» bỏ dấu cả hai bên rồi tìm chuỗi con (`feature-library.ts:183`, `:195`):
  - «đăng» ra bốn dòng vì khớp chữ «đang»: Tìm và thay, Phiên bản, Phím tắt, cuối cùng mới tới «Tiến độ và lần đăng»;
  - «ảnh» ra 13 trên 24 chức năng vì khớp «cảnh», «nhanh», «cạnh».
  - Bảng lệnh gõ «đăng» ra Hoàn tác, Làm lại, Đậm, Nghiêng vì khớp «Thanh định **dạng**». P-F94 hàng 10 thêm lệnh Tiến độ nhưng không đổi cách khớp này.
- **Tác giả gặp gì:** người đăng truyện theo kỳ gõ «đăng» để tìm chỗ ghi lần đăng, thấy dòng đầu là «Tìm và thay», tưởng app không có.
- **Đề xuất nhỏ nhất:** từ gõ có dấu thì dòng khớp đúng dấu đứng trước, dòng chỉ khớp khi bỏ dấu đứng sau; trong mỗi phần, khớp đầu từ đứng trước khớp giữa từ. Gõ không dấu vẫn ra đủ như nay, nên ca «lich» chỉ cần so tập kết quả.
- **Phiếu hoặc bảng phải đổi:** P-F94 hàng 10, thêm một ca cho mỗi nơi.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay | Căn cứ |
|---|---|---|
| MD-172 | đã sửa | Kho hỏng: nút Trợ giúp bấm được, đọc đủ sáu mục |
| MD-173 | còn | P-F05 ca 7b, phiếu đang chờ P-C44 |
| MD-174 | đã sửa | Bảy từ của P-F70 ca 1 đều ra đúng lệnh |
| MD-175 | đã sửa | Trang có 24 chức năng; chỗ còn sót: MD-376 |
| MD-176 | đã sửa | Đủ sáu mục; chỗ chậm hơn app: MD-377 |
| MD-177 | đã sửa | «Chưa có bài nào để ngoài Chương.» |
| MD-178 | đã sửa | Tab Timeline trống có câu nói để làm gì |
| MD-284 | đã sửa | «Tìm và thay», «nền tối», «hai khung», «mở nhanh» đều ra. Chế độ Tập trung: P-F88 hàng 19 (#1706) |
| MD-285 | đã sửa | Phiên bản, Kiểm tra, Bảng lệnh mở đúng cột, đúng bảng; chưa viết gì thì nút mờ kèm lý do |
| MD-286 | đã sửa | Câu mới dẫn qua Cài đặt › Dữ liệu › Kho; ca thử đi đủ các nút, trên bộ lệnh mẫu |
| MD-287 | còn | P-F62 hàng 3b |
| MD-288 | còn trên `main` | P-F88 hàng 18, ở #1706; chưa chạy lại |

**Đã xem mà không ghi:** trang Truyện chưa có lối tới Wiki, Ý tưởng (P-F41). Nút «Bật…» của Hành trình viết (MD-358, P-F62 hàng 12d). Ẩn cột khỏi ray thì «Mở» không mở được (P-F94 hàng 7). Tên như «Hồ sơ, mục chọn theo nhãn, hồ sơ Dùng chung» lấy từ danh mục của Bộ công cụ theo chốt của P-F70, và đứng dưới nhóm «Wiki».

Cập nhật ở sổ: chín mục trên ghi `đã sửa 01/01`; MD-371 đến MD-375 ghi `TL nhận: P-G95`, theo phiếu đã có trên `main`. MD-365 vẫn `mở`: P-G80 ca 9 còn «giữ khóa cũ».
