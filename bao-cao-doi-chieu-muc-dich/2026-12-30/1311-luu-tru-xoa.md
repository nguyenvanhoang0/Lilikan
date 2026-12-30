# Đối chiếu mục đích · Lưu trữ, xóa, khôi phục: dọn được mà không sợ · 2026-12-30 13:11

- **Tạo lúc** 2026-12-30 13:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 427ff871046808d902473446624d5dd5f9ad12c7 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: cất đi thì an toàn, nhưng muốn lấy lại thì không biết lấy cái nào. Lưu trữ không cho đọc chữ, và nháp chưa đặt tên đều hiện là «Chưa đặt tên». 0 🔴, 5 🟠, 1 🟡, 1 câu hỏi.

**Cách kiểm.** Màn chạy thật trên `main`, Chromium 1440x900, bộ lệnh mẫu. MD-151 đến MD-155 kiểm thêm trên lõi thật (Linux) bằng một chương trình tạm nằm ngoài repo.

**Chưa kiểm:** cửa sổ Tauri; Windows; 1100x900 và các chủ đề khác (việc của prompt A); khôi phục sau khi đổi chỗ các Quyển bên cạnh (chỉ đọc phiếu). Hồ sơ Wiki và cảnh ở Lưu trữ chỉ đọc mã, chưa đi thử trên màn. MD-156 chỉ đọc mã và phiếu, vì màn Mệnh đề và Dữ kiện chưa nối.

**Kiểu tác giả đã đi thử:** người viết theo mạch, có nhiều nháp rời không đặt tên; người dựng dàn ý trước, có Quyển, cảnh dự kiến và Arc.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Trang Truyện → ⋯ của Chương → Lưu trữ | 2 lần bấm, có Hoàn tác và «Xem trong Lưu trữ» | Không |
| Trang Quyển → ⋯ → Lưu trữ cả Quyển → xem → khôi phục | 3 lần bấm để cất, 2 để lấy lại; 6 Chương về đủ | Có, câu «Hoàn tác không đưa chúng về lại Quyển» (Câu hỏi 1) |
| Cất nháp chưa tên của Truyện, mở Lưu trữ tìm lại | Thông báo gọi nháp bằng câu đầu; trong Lưu trữ là «Chưa đặt tên» | Có (MD-152) |
| Bấm, bấm đúp, chuột phải vào hàng để đọc thử | Không có gì xảy ra; hàng chỉ có nút Khôi phục | Có (MD-151) |
| Thêm Arc, xóa Arc, mở Lưu trữ | «Chưa có mục nào trong Lưu trữ.» | Có (MD-153) |
| Dọn một nháp rời ở Thư viện | Không có lệnh nào ngoài «Đưa vào Truyện…» | Có (MD-154) |
| Bỏ một Truyện khỏi Kệ | Không có lệnh ở thẻ hay ở trang Truyện | Có (MD-155) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu; «02/12» là `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả cắt một Chương khỏi mạch truyện cần cất nó đi cùng cảnh, bản thảo, phiên bản, có Hoàn tác, để cắt mà không mất chữ | 02/12 `:113`; 09 `:193` | **Đạt** | Đi thử; `archive_ipc` ở `src-tauri/src/tests.rs:958`. Phiên bản, cảnh: đọc ca thử của P-A60, P-E33 |
| 2 | Tác giả bỏ cả một Quyển ở giữa cần cất Quyển rồi lấy lại đúng chỗ cũ, để thử bỏ mà không sợ | 02/12 `:68`, `:73` | **Đạt một phần** | Chương, bản thảo về đủ. Hồ sơ, ý, cảnh dự kiến thì không: Câu hỏi 1 |
| 3 | Tác giả gom lại cấu trúc cần xóa Quyển mà giữ nội dung | 09 `:244` | **Chưa tới** | P-A95 Phần 2 |
| 4 | Tác giả lỡ tay hay đổi ý sau nhiều ngày cần tìm và lấy lại mọi loại mục ở một chỗ, để quay lại khi muốn | 09 `:193`; LD `01:75` | **Đạt một phần** | MD-151, MD-152, MD-153 |
| 5 | Tác giả cất một thứ đang được nơi khác dùng cần biết chỗ nào bị ảnh hưởng, để không vỡ mạch mà không hay | 02/12 `:71`, `:113`; 09 `:54` | **Đạt một phần** | Lõi tạo việc ở Cần xử lý (P-M69, P-M70). Lúc cất thì không báo: MD-156 |
| 6 | Tác giả có quyền xóa hẳn nháp, ghi chú của mình, và biết trước mất gì | LD `01:107`; 09 `:193` | **Chưa tới**, chờ chủ dự án | Kế hoạch đợt 5 và 6, mục 4 câu 5 |
| 7 | Tác giả có ý, hồ sơ, nháp hay truyện không viết nữa cần đưa khỏi đường mà vẫn giữ | LD `01:75`; 09 `:193`, `:630` | **Đạt một phần** | Ý, hồ sơ cất được và còn đọc được ở trang của chúng. Nháp rời: MD-154. Truyện: MD-155 |

## Phát hiện

### MD-151 · 🟠 · Mục trong Lưu trữ không đọc được, không tìm được theo chữ; phải khôi phục mới biết bên trong là gì

- **Tài liệu muốn:** «bản nháp, ghi chú rời và lịch sử sửa có thể giúp hiểu quyết định của tác giả» (LD `01:107`); tác giả «có thể giữ dữ liệu và quyết định quay lại theo ý mình» (LD `01:75`).
- **Hiện đang:** hàng ở Lưu trữ chỉ có tên và nút Khôi phục (`ArchiveRowItem.svelte:31`). Bấm, bấm đúp, chuột phải vào hàng đều không có gì. Mở Doc đó thì lõi trả `notfound.archived` (đã thử trên lõi).
  - Tìm một câu có trong bản thảo đã cất: «Không có đoạn hay hồ sơ nào khớp…», không nhắc còn Lưu trữ (`i18n/vi.json:726`). Lưu trữ thì chỉ tìm theo tên.
  - Lối vòng: Xuất Markdown có ô «Gồm cả Chương đang ở Lưu trữ», nhưng phải xuất cả Truyện, và chỉ có Chương, không có bản thảo.
  - Ý và hồ sơ Wiki đã cất thì vẫn đọc được ở trang của chúng. Chỉ Chương và bản thảo là không.
- **Tác giả gặp gì:** cắt Chương 9 từ tháng trước, nay muốn lấy lại đoạn tả bến sông cho Chương 21. Phải khôi phục Chương 9: nó trở lại mạch truyện, các Chương sau đổi số, mệnh đề và dữ kiện tính lại; chép xong lại cất. Có ba Chương đã cắt thì làm ba lần mới biết đoạn ấy ở Chương nào.
- **Đề xuất nhỏ nhất:** bấm tên hàng Chương, bản thảo thì mở khung xem chỉ đọc ngay trong trang Lưu trữ, bôi chọn và sao chép được, có nút Khôi phục. Tìm kiếm không có kết quả thì thêm «Chưa tìm trong Lưu trữ». Tìm theo chữ trong Lưu trữ để sau.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ M: một lệnh đọc bản đã lưu của Doc ở Lưu trữ, rồi màn. P-F43 hàng 9 thêm một vế. Bảng A20 mục 1 chưa vẽ khung xem.
- **Ai quyết:** TL.

### MD-152 · 🟠 · Nháp và ý chưa đặt tên vào Lưu trữ thì cùng thành «Chưa đặt tên»

- **Tài liệu muốn:** «Lưu trữ và khôi phục mọi loại mục» (09 `:193`). Tiêu đề của ý là tùy chọn (`m01_idea/ideas.rs:37`), nên không có tên là chuyện thường.
- **Hiện đang:** danh sách nháp, trang Ý tưởng và cả thông báo lúc cất đều gọi mục bằng câu đầu (`draft-text.ts:49`). Trang Lưu trữ chỉ đọc tên đã lưu (`archive_list.rs:121`, `m01_idea/mod.rs:226`) nên ghi «Chưa đặt tên» (`vault-rows.ts:43`). Trên lõi thật, một nháp và hai ý đều trả tên trống.
- **Tác giả gặp gì:** cất «Đoạn cũ: Lan bước xuống bến lúc trời chưa sáng.», thông báo ghi đúng câu đó. Mở Lưu trữ thì là «Chưa đặt tên». Dọn mười nháp một buổi thì có mười hàng giống hệt nhau, cùng ngày, cùng vị trí cũ, gõ «Lan» vào ô tìm cũng không ra. Vì MD-151, cách duy nhất là khôi phục từng cái.
- **Đề xuất nhỏ nhất:** danh sách Lưu trữ trả thêm dòng chữ đầu cho nháp, Chương và ý chưa có tên; màn hiện như danh sách nháp, và ô tìm khớp cả dòng đó.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi và màn cỡ S; nên làm trước hoặc cùng MD-151.
- **Ai quyết:** TL.

### MD-153 · 🟠 · App nói «Arc vào Lưu trữ» nhưng Lưu trữ không có Arc nào

- **Tài liệu muốn:** Arc khôi phục ở Lưu trữ «với đúng phạm vi Chương» (A20 `:303`; A25 `:298`, đã chốt). Mục tiêu của P-M49 `:31` cũng ghi Arc nằm ở trang Lưu trữ chung và khôi phục từ đó.
- **Hiện đang:** hộp xóa ghi «Arc vào Lưu trữ.» (`timeline/vi.json:40`), thông báo ghi «Đã đưa Arc … vào Lưu trữ». Danh sách của lõi không có loại `tl_arc` (`archive_list.rs:211`, `library.rs:274`), màn cũng không (`vault-rows.ts:8`). Đi thử: xóa Arc xong, trang ghi «Chưa có mục nào trong Lưu trữ.» Trên lõi thật, Arc ở trạng thái `archived` mà danh sách trống. P-A74 `:114` để Arc ở «Không làm», từ đó không phiếu nào nhận.
- **Tác giả gặp gì:** xóa nhầm Arc «Lá thư gấp tư» đã gắn 14 Chương, lỡ thông báo Hoàn tác. Vào đúng chỗ app chỉ thì không thấy, và không lệnh nào khác lấy lại được, phải dựng lại từ đầu. Arc vẫn nằm trong kho, Chương và cảnh không mất, nên không xếp 🔴.
- **Đề xuất nhỏ nhất:** thêm Arc vào danh sách Lưu trữ, Khôi phục gọi `tl_arc_restore` đã có.
- **Phiếu hoặc bảng phải đổi:** phiếu cỡ S. Lịch đã bỏ có lối lấy lại riêng ở P-E40 `:42`, mệnh đề ở P-E42 `:66`, nên không cần gộp vào đây.
- **Ai quyết:** TL.

### MD-154 · 🟠 · Nháp rời ở Thư viện không cất, không xóa được

- **Tài liệu muốn:** bản thảo cất được từ mọi chỗ, về lại «Chỗ cũ ở Thư viện, Truyện, Quyển hoặc Chương» (A20 `:297`; 09 `:193`).
- **Hiện đang:** hàng nháp ở Thư viện chỉ có «Đưa vào Truyện…» (`LibraryPage.svelte:409`). Cùng loại hàng ở trang Truyện thì có Lưu trữ (`StoryPage.svelte:728`), vì P-E33 chỉ nối trang Truyện và trang Quyển. Lõi cất nháp rời được (đã thử). P-F05 sẽ có Lưu trữ trong Soạn thảo, tức là phải mở từng nháp một.
- **Tác giả gặp gì:** «Tạo nháp» và Ctrl+N là lối viết nhanh nhất, nên người viết theo mạch có nhiều nháp vài dòng. Muốn dọn thì phải đưa nháp bỏ đi vào một Truyện rồi cất ở đó. Hầu hết sẽ để nguyên, và nháp đang cần lẫn trong nháp bỏ.
- **Đề xuất nhỏ nhất:** thêm «Lưu trữ» vào hàng nháp ở Thư viện, dùng lại nguyên luồng của P-E33. Sau này chọn nhiều nháp (P-F08) thì cất được cả nhóm.
- **Phiếu hoặc bảng phải đổi:** phiếu cỡ XS, hoặc thêm một ca vào P-F08.
- **Ai quyết:** TL.

### MD-155 · 🟠 · Không đưa được một Truyện ra khỏi Kệ, và không phiếu nào nhận

- **Tài liệu muốn:** tác giả có thể «ngừng hẳn hoặc viết một phiên bản khác», và «giữ dữ liệu và quyết định quay lại theo ý mình» (LD `01:75`). Thiết kế có «Lưu trữ Truyện» ở ⋯ (A21 `:85`; A20 `:294`).
- **Hiện đang:** thẻ Truyện và trang Truyện không có lệnh này. Lõi từ chối (`vault_archive` trả `input.invalid`). P-A74 `:114` để «Lưu trữ cả Truyện» ở «Không làm», P-E82 `:58` ghi «chưa có lệnh ở lõi: không hiện». Kế hoạch đợt 5 và 6 không nhắc.
- **Tác giả gặp gì:** bấm «Truyện mới» để thử, gõ một tên rồi bỏ: Truyện đó nằm trên Kệ mãi. Người có năm truyện bỏ dở thấy cả năm mỗi lần mở app, và danh sách chọn Truyện ở Lưu trữ cũng dài theo.
- **Đề xuất nhỏ nhất:** «Lưu trữ Truyện» ở ⋯, cất cả Truyện trong một lượt, khôi phục nguyên vẹn. Kệ, Tìm kiếm, Cần xử lý, Viết tiếp bỏ qua Truyện đã cất. Chưa cần xóa vĩnh viễn.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ M rồi phiếu màn cỡ S; P-E82 bỏ câu «không hiện».
- **Ai quyết:** TL.

### MD-156 · 🟡 · Cất một Chương có mệnh đề hay dữ kiện gắn vào thì không được báo, cũng không chọn «ẩn luôn» được

- **Tài liệu muốn:** «Hộp xóa có tùy chọn **ẩn luôn**» cho lượt mệnh đề ở cảnh bị xóa (02/12 `:113`; A1.2 `:87`, #77, đã chốt). F8 `:24` vẽ hộp nêu 2 lượt và 4 bản ghi theo mốc.
- **Hiện đang:** hộp của Chương chỉ mở khi có ghi chú hoặc hơn một bản thảo (`live-archive.ts:51`), mà app chưa có lệnh nào tạo hai thứ đó (P-A83 `:24`). Vì vậy Chương nào cũng cất ngay, thông báo chỉ có tên. Lõi vẫn tạo việc ở Cần xử lý sau đó. Không phiếu nào nhắc «ẩn luôn».
- **Tác giả gặp gì:** cất Chương 17 có hai lượt mệnh đề và bốn dữ kiện, thông báo chỉ nói đã cất. Hôm sau thấy thêm mấy việc mới mà không rõ vì đâu. Hiện chưa ai gặp vì hai màn này chưa nối; sẽ gặp ngay khi P-E42 và P-E44 xong.
- **Đề xuất nhỏ nhất:** bản xem trước trả thêm số lượt mệnh đề và số dữ kiện bị động tới; khác 0 thì mở hộp, có ô «Ẩn luôn các lượt này». Thông báo ghi số việc đã vào Cần xử lý.
- **Phiếu hoặc bảng phải đổi:** thêm ca vào P-E42, hoặc phiếu nhỏ sau P-E42 và P-E44.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Bấm Hoàn tác ngay sau khi cất cả Quyển, có trả hồ sơ, ý tưởng và cảnh dự kiến về lại Quyển không?** Nay là không, theo chốt 23/12 (P-A60, bất biến 4), và hộp có nói trước. Nhưng Hoàn tác lượt *xóa* Quyển thì trả lại (P-A32, ca 7). Người dựng dàn ý bấm nhầm rồi Hoàn tác ngay sẽ thấy Chương về đủ, còn cảnh dự kiến của Quyển nằm ở «Chưa phân bổ» của Truyện. P-A95 thêm ô «đi theo Quyển» nhưng để trống sẵn, nên bấm nhầm vẫn gặp. *Đề xuất:* có, cho cả Hoàn tác và khôi phục về sau; mục nào đã dời đi chỗ khác thì giữ chỗ mới, giống lượt xóa.

Xóa vĩnh viễn đã chờ ở Kế hoạch, mục 4 câu 5, nên không hỏi lại. Lượt này thấy bản beta chưa cần có: MD-151 đến MD-155 giúp dọn được mà không phải xóa hẳn.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: Xóa Quyển giữ nội dung, và câu «Neo cần gắn lại» trong hộp (P-A95); Lưu trữ từ Soạn thảo (P-F05); lần đăng của Chương đã cất (MD-123, P-F56, P-G22); dải «đang ở Lưu trữ» lúc mở lại app (HD-69, P-F20, P-F40); chỗ của tab Lưu trữ (HD-06, P-E73); lấy lại lịch đã bỏ (P-E40); cất nhiều mục một lượt (P-T25).

Cập nhật ở sổ: MD-145 đến MD-150 ghi `TL nhận` theo phiếu và Kế hoạch đang có trên `main`, vì TL chưa bình luận ở PR này về lượt 12:15.
