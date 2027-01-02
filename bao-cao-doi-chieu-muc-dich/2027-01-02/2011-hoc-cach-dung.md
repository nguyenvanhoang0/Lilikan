# Đối chiếu mục đích · Tự hiểu app: màn trống, trợ giúp, tên gọi, chỗ tìm chức năng · 2027-01-02 20:11

- **Tạo lúc** 2027-01-02 20:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 19:11](../2027-01-01/1911-hoc-cach-dung.md).
- **Main** 2748e1c1d71400678ea103bacbe51d038439004e · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: mất một đoạn trong bài, tra «khôi phục» ở Thư viện chức năng thì chỉ được dẫn sang Lưu trữ, nơi không có đoạn đó. 0 🔴, 2 🟠, 2 🟡, không có câu hỏi mới. Cả bốn mục đều có thể thành hàng trong P-F94, phiếu chưa có người nhận.

**Cách kiểm.** Chạy app trên `main`, Chromium 1440x900, bộ lệnh mẫu. Gõ khoảng 60 từ vào «Thư viện chức năng», 38 từ vào Bảng lệnh, 23 từ vào ô tìm của Cài đặt. Đi bằng Tab qua các nút của Soạn thảo. Mở kho rỗng, tạo nháp. Chạy `help.spec.js`: 18 ca đạt.

**Chưa kiểm:** app trên Windows; người mới thật có hiểu các tên hay không.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước, mở Wiki, Ý tưởng, Timeline khi chưa có Chương.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Kho rỗng → viết câu đầu | 1 lần bấm «Tạo nháp», con trỏ đã ở trang viết | Không |
| Kho rỗng → Wiki, Ý tưởng, Timeline, Lưu trữ | Mỗi tab một câu nói để làm gì | Không |
| Mất một đoạn → Thư viện chức năng → «khôi phục» → «Mở» | Tới Lưu trữ: «Chưa có mục nào trong Lưu trữ.» | Có (MD-454) |
| Bốn việc mà 04 `:91` bảo đem ra thử tên nút | 0 trên 4 tra ra, ở cả Thư viện chức năng lẫn Bảng lệnh | Có (MD-455) |
| Muốn gửi một Chương cho người đọc thử → Trợ giúp | Không mục nào nói | Có (MD-456) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «04», «13», «15», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới, kho còn rỗng, cần bắt đầu bằng ý, nháp, Timeline hay thế giới để không phải học trước | Hồ sơ `:9`, `:209`; LD `06:45` | **Đạt** | Hai hàng đầu ở bảng trên. Nhập bản thảo từ tệp: **Chưa tới**, P-F66 (#2017) |
| 2 | Tác giả biết việc cần làm mà không biết tên cần tra ra chức năng để khỏi mò từng menu | 16 `:192`; LD `06:56` (chi phí học Scrivener) | **Đạt một phần** | MD-454, MD-455; phần cũ ở P-F94 hàng 28, 30 |
| 3 | Tác giả cần hiểu ngay tên nút ở bốn việc: mở chương dở, khôi phục nháp, tìm Wiki, xuất chương | 04 `:91` | **Đạt một phần** | Nút ở đúng chỗ thì rõ; tra bằng lời thì không ra (MD-455) |
| 4 | Tác giả gặp trục trặc, đổi máy hay cần đưa truyện ra ngoài cần hướng dẫn làm theo được, đọc ngoại tuyến | 13 `:224`; 16 `:191` | **Đạt một phần** | Thiếu phần xuất (MD-456); một mục khó đọc (MD-457); hai câu chậm hơn app: P-F94 hàng 29 |
| 5 | Tác giả gặp nút chỉ có hình cần thấy tên khi rê chuột hoặc khi tới bằng bàn phím | 15 `:171` | **Đạt**, trừ một nút | Nút quay lại, Tab mới, Bố cục, ⋯, thanh định dạng, cuối thanh trạng thái đều hiện tên; cây bút đổi tên cạnh tên bài thì chưa |
| 6 | Tác giả tắt bớt công cụ cần biết dữ liệu còn đó và chỗ bật lại | Hồ sơ `:186`, `:318` | **Đạt một phần** | Trợ giúp và Thư viện chức năng đã nói; màn của công cụ đang tắt: P-F62 (#2024) |
| 7 | Tác giả gặp màn trống cần một câu ngắn tại chỗ và đường đi tiếp | 15 `:169`; 16 `:228` | **Đạt** | Bốn tab ở kho rỗng; màn Mệnh đề mới nối cũng có câu «là một câu hỏi của truyện mà mỗi người biết một kiểu» |

## Phát hiện

### MD-454 · 🟠 · Tra «khôi phục» ở Thư viện chức năng thì chỉ tới Lưu trữ, trong khi đoạn bị mất nằm ở Phiên bản

- **Tài liệu muốn:** thử tên nút qua việc «khôi phục nháp» (04 `:91`); trang này có «mọi chức năng» (16 `:192`).
- **Hiện đang:** app có ba chỗ lấy lại, mỗi chỗ dùng một từ, và mỗi ô tìm chỉ biết một chỗ.

  | Gõ | Thư viện chức năng | Bảng lệnh hôm nay | Bảng lệnh sau P-F94 hàng 14b |
  |---|---|---|---|
  | «khôi phục» | chỉ Lưu trữ | không có | chỉ Kho và sao lưu |
  | «phục hồi» | chỉ Kho và sao lưu | không có | chỉ Kho và sao lưu |
  | «lấy lại» | chỉ Phiên bản | không có | không có |

  Câu của ba mục ở `settings-general/vi.json:39`, `:42`, `:106`. Ô tìm của Cài đặt gõ «khôi phục» chỉ ra «Khôi phục tab khi mở lại».
- **Tác giả gặp gì:** sáng ra thấy thiếu cảnh chia tay trong Chương 12. Gõ «khôi phục», ra đúng một dòng, bấm «Mở», thấy «Chưa có mục nào trong Lưu trữ.» Tác giả tin là đã mất hẳn và viết lại từ trí nhớ, trong khi đoạn đó còn ở cột Phiên bản. Sau hàng 14b, cùng từ đó ở Bảng lệnh lại dẫn tới bản sao lưu; phục hồi cả kho chỉ để lấy một đoạn là đi đường nặng nhất.
- **Đề xuất nhỏ nhất:** ở cả hai ô tìm, «khôi phục», «phục hồi», «lấy lại», «mất chữ» ra đủ ba dòng, theo thứ tự Phiên bản, Lưu trữ, Kho và sao lưu. Câu giải thích nói rõ lấy lại thứ gì: «Lấy lại đoạn đã xóa hoặc bản cũ của một bài», «Lấy lại Chương, bản thảo đã xóa hoặc đã cất», «Lấy lại cả Truyện hay Thư viện từ bản sao lưu».
- **Phiếu hoặc bảng phải đổi:** P-F94 hàng 14b, thêm vế cho Thư viện chức năng; P-F33 hàng 1 thêm từ «khôi phục».
- **Ai quyết:** TL.

### MD-455 · 🟠 · Gõ một việc bằng hai từ trở lên thì hầu như không ra: cả bốn việc mẫu của tài liệu đều «Không thấy»

- **Tài liệu muốn:** «Thử tên nút qua mở chương dở, khôi phục nháp, tìm Wiki và xuất chương» (04 `:91`).
- **Hiện đang:**
  - Gõ đúng bốn cụm đó: Thư viện chức năng đáp «Không thấy trong danh mục», Bảng lệnh đáp «Không có kết quả khớp», dù app làm được cả bốn. Hai nơi đều tìm nguyên cụm liền nhau (`feature-library.ts:193`, `:205`; `matchTier` ở `palette.ts`), nên «xuất» ra mà «xuất chương» thì không.
  - Cho khớp từng từ thì mới cứu được «tìm wiki»; ba cụm kia còn thiếu chữ «dở», «nháp», «chương» ở đúng mục.
  - Trang ghi «Mọi chức năng đang có» nhưng thiếu «Xuất gói Truyện» (có từ P-A90, trong khi «Nhập gói» thì có) và «Cài đặt của Truyện» (có từ P-G69). Bộ thử chỉ so với danh sách màn, mà hai việc này là một khối và một hộp, nên không đỏ.
- **Tác giả gặp gì:** viết xong Chương 30, muốn gửi bạn đọc thử, gõ «xuất chương» hay «gửi», app nói không có. Người chép một Truyện sang máy tính xách tay gõ «xuất gói» cũng nhận câu đó, trong khi nút có ở cuối trang Xuất Markdown.
- **Đề xuất nhỏ nhất:**
  1. Nhiều từ thì mỗi từ khớp riêng, đủ mọi từ là ra; khớp liền cụm đứng trước. Làm ở cả hai ô tìm.
  2. Thêm các chữ hay gõ: Soạn thảo «viết tiếp, chương dở, đang viết dở»; Phiên bản, Lưu trữ «nháp»; Xuất Markdown «xuất chương, gửi, chia sẻ, đọc thử».
  3. Thêm hai dòng «Xuất gói Truyện», «Cài đặt của Truyện».
  4. Bốn cụm của 04 `:91` thành ca thử ở cả hai nơi.
- **Phiếu hoặc bảng phải đổi:** P-F94 hàng 30, vì hàng đó sửa đúng hai hàm này. P-F66 (#2017) đang thêm dòng vào cùng danh mục: bên gộp sau lấy `main`.
- **Ai quyết:** TL.

### MD-456 · 🟡 · Trợ giúp không có mục nào nói cách đưa truyện ra ngoài

- **Tài liệu muốn:** «hướng dẫn cài, chuyển dữ liệu, sao lưu, khôi phục, xuất và báo lỗi» (13 `:224`).
- **Hiện đang:** sáu mục hỏi đáp (`settings.ts`, `HELP_TOPICS`) đủ các việc khác, riêng xuất thì không. Chữ «xuất» không có ở đâu trong trang Trợ giúp, ngoài tên nhóm «Dữ liệu». Câu duy nhất giúp chọn («Gửi cho người đọc thì dùng Xuất Markdown») nằm ở cuối chính trang xuất.
- **Tác giả gặp gì:** người chưa từng nghe «Markdown» muốn gửi ba Chương cho bạn đọc thử. Mở Trợ giúp không thấy gì. Lối nhanh nhất cho họ là ⋯ › «Sao chép văn bản thuần» rồi dán vào thư, nhưng không nơi nào gợi ý. Xuất Word chỉ có sau bản beta (Kế hoạch đợt 5 và 6 `:58`), nên trong beta câu hỏi này sẽ gặp thường.
- **Đề xuất nhỏ nhất:** thêm mục «Gửi truyện cho người khác đọc»: «Một Chương thì mở ⋯ trong Soạn thảo, chọn Sao chép văn bản thuần rồi dán vào thư hay tin nhắn. Cả Quyển hoặc cả Truyện thì dùng Xuất Markdown: mỗi Chương thành một tệp chữ, mở được bằng Notepad.» Nút «Mở Xuất Markdown». Ca thử đang ghi cứng sáu mục thì đổi theo.
- **Phiếu hoặc bảng phải đổi:** P-F94 hàng 29.
- **Ai quyết:** TL.

### MD-457 · 🟡 · «Dữ liệu của bạn» dồn năm điều vào một câu 66 chữ, và không nói tab nào để tắt ghi

- **Tài liệu muốn:** «Đặt hướng dẫn ngắn cạnh chỗ cần» (15 `:169`). P-F70, mục Hợp đồng: viết «cho người không rành máy».
- **Hiện đang:** mục này 118 chữ, ba câu dài 23, 66 và 29 chữ (`settings-general/vi.json:183`). Câu giữa nối bằng dấu chấm phẩy: ghi gì, tắt ở đâu, đi theo bản sao lưu, tắt phần đó ở đâu, tệp lỗi giữ bao lâu. Ca thử đếm dấu chấm nên vẫn đạt «hai, ba câu». Câu ghi «tắt được ở Cài đặt › Dữ liệu»; nút bên dưới mở tab «Kho và sao lưu», còn công tắc ghi nằm ở tab kia, «Hoạt động trên máy này».
- **Tác giả gặp gì:** không muốn app ghi giờ viết, bấm nút, tới tab Kho và sao lưu. Công tắc duy nhất về nhật ký ở đó là «Đưa nhật ký vào bản sao lưu kho». Tắt nó xong, tác giả tưởng app đã thôi ghi; thật ra chỉ bản sao lưu thôi mang nhật ký.
- **Đề xuất nhỏ nhất:** tách làm hai mục, mỗi mục một nút:
  - «Dữ liệu của bạn» chỉ nói truyện nằm ở đâu, tệp lỗi và bản chụp bộ nhớ tự xóa sau 14 ngày.
  - «Lilikan ghi gì khi bạn viết»: «Lilikan ghi giờ viết và số tiếng cho Hành trình viết. Muốn thôi ghi, tắt ở Dữ liệu › Hoạt động trên máy này. Nhật ký đi theo bản sao lưu Toàn Thư viện, tắt riêng được ở Kho và sao lưu.» Nút mở thẳng tab «Hoạt động trên máy này».
- **Phiếu hoặc bảng phải đổi:** P-F94 hàng 29. P-F33 hàng 16 (#2028) chỉ sửa cỡ chữ và độ rộng của khối này, không sửa câu.
- **Ai quyết:** TL. Ý của MD-380 giữ nguyên, chỉ đổi cách xếp.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay | Căn cứ |
|---|---|---|
| MD-173 | còn | P-F05, trạng thái `cho` |
| MD-287 | còn | P-F62 hàng 3b, #2024 đang làm |
| MD-288 | đã sửa 02/01 | P-F88 hàng 18 (#1706): đi bằng Tab, các nút đã nêu đều hiện tên |
| MD-284 | phần Tập trung đã xong | Gõ «tập trung», «toàn màn hình» ra đúng dòng (ca thử của danh mục) |
| MD-376 | còn | P-F94 hàng 28: «cỡ chữ», «ngoặc» vẫn không ra |
| MD-377 | còn | P-F94 hàng 29 |
| MD-378 | còn | P-F94 hàng 30: «đăng» vẫn ra «Tìm và thay» trước |

**Đã xem mà không ghi:** ô tìm của Cài đặt gõ «sao lưu», «xuất», «phục hồi», «nhật ký» không ra việc nào của nhóm Dữ liệu (P-F33 hàng 1). Bảng lệnh gõ «thuật ngữ», «bản thảo», «tag» không ra (P-F94 hàng 10, 16 và P-F05 nhận một phần). Nút chỉ có hình «Đổi tên» cạnh tên bài chưa hiện tên khi tới bằng Tab: một nút, nên làm kèm khi sửa đầu trang.
