# Đối chiếu mục đích · Lưu trữ, xóa, khôi phục: dọn được mà không sợ · 2026-12-31 14:14

- **Tạo lúc** 2026-12-31 14:14 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 13:11](../2026-12-30/1311-luu-tru-xoa.md).
- **Main** 57eca735826495ee5d62c2dd7aed94ff129c8d9b · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: Timeline độc lập chỉ thêm vào được, không bỏ ra được gì. Trên kho thật, xóa một mục trong đó luôn báo lỗi, còn cả Timeline thì không có lệnh đổi tên hay cất. 0 🔴, 2 🟠, 1 🟡, không có câu hỏi mới. Sáu mục của lượt trước đều đã có phiếu, nhưng trên màn chưa mục nào đổi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Ba ca chạy thêm trên lõi thật (Linux) bằng một chương trình tạm ngoài repo, kèm hai trong các điểm nối app đang dùng, `FactsShift` và `SceneTimeReviews`: xóa mục ở Timeline độc lập; cất cảnh, rồi cất Chương, rồi lấy lại cảnh; đọc ý và hồ sơ của một Truyện đã cất.

**Chưa kiểm:** cửa sổ Tauri; Windows; 1100x900 và chủ đề khác (việc của prompt A). Lấy lại Quyển đủ hồ sơ, ý, cảnh dự kiến (P-G33) chỉ đọc phiếu và bàn giao, chưa đi thử. Lấy lại Quyển sau khi đổi thứ tự các Quyển: P-A96 chưa gộp. Cất cả Truyện chưa có lệnh, nên ca đó dựng trạng thái thẳng trong kho.

**Kiểu tác giả đã đi thử:** người dựng thế giới trước khi viết, dùng Timeline độc lập; người lập dàn ý bằng cảnh dự kiến; người có truyện bỏ dở muốn lấy lại nhân vật cho truyện khác.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Thư viện › Timeline › + Timeline › Độc lập › gõ tên › Tạo | 5 thao tác, mở ngay Timeline mới | Không |
| Muốn đổi tên hay bỏ Timeline vừa tạo | ⋯ chỉ có «Arc…»; chuột phải, F2, Delete ở danh sách đều không có gì | Có (MD-273) |
| Xóa một mục trong Timeline độc lập, trên lõi thật | `input.invalid` | Có (MD-273) |
| Cất hai cảnh cùng tên «Gặp ông lái đò», mở Lưu trữ | hai hàng giống hệt nhau, bấm tên không mở gì | Có (MD-274) |
| Cất cảnh, cất Chương chứa nó, lấy lại cảnh | báo «Đã khôi phục … về Mùa gió chướng», không thấy ở đâu | Có (MD-274) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09» là tệp cùng số ở `docs/hien-hanh/`; «02/12» là `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả cắt một Chương khỏi mạch truyện cần cất nó cùng cảnh, bản thảo, phiên bản, có Hoàn tác, để cắt mà không mất chữ | 02/12 `:113`; 09 `:193` | **Đạt** | Lượt trước đã đi thử; đường cất Chương trên màn không đổi từ đó |
| 2 | Tác giả bỏ cả một Quyển ở giữa cần lấy lại được đúng chỗ, đủ mọi thứ | 02/12 `:64`–`:73` | **Đạt** ở lõi, theo phiếu | P-G33 đã gộp: hồ sơ, ý, cảnh dự kiến về lại Quyển |
| 3 | Tác giả gom lại cấu trúc cần xóa Quyển mà giữ nội dung | 09 `:244` | **Chưa tới** | P-A95 Phần 2, `san_sang` |
| 4 | Tác giả đổi ý sau nhiều ngày cần tìm, nhận ra và lấy lại mọi loại mục ở một chỗ | 09 `:193`; LD `01:75`, `01:107` | **Đạt một phần** | Lõi đọc được chữ và có Arc (P-G30); màn chờ P-F65. Cảnh: MD-274 |
| 5 | Tác giả cất một thứ đang được nơi khác dùng cần biết chỗ nào bị ảnh hưởng | 02/12 `:113`; 09 `:739` | **Đạt một phần** | Lõi tạo việc ở Cần xử lý sau khi cất (P-M69, P-M70). Báo trước lúc cất: P-E42 (mệnh đề), P-G50 (hồ sơ Wiki) |
| 6 | Tác giả có quyền xóa hẳn nháp, ghi chú của mình và biết trước mất gì | LD `01:107`; 09 `:193` | **Chưa tới**, chờ chủ dự án | Kế hoạch đợt 5 và 6, mục 4 câu 5 |
| 7 | Tác giả có truyện, nháp, ý, dòng thời gian không dùng nữa cần đưa khỏi đường mà vẫn giữ và lấy lại dùng tiếp | LD `01:75`; 09 `:193`, `:630` | **Đạt một phần** | Ý, hồ sơ: được. Nháp: P-F65. Truyện: P-G31, thiếu MD-275. Timeline độc lập: MD-273 |

## Phát hiện

### MD-273 · 🟠 · Timeline độc lập chỉ thêm vào được, không đổi tên, không cất, không xóa được mục nào

- **Tài liệu muốn:** «Lưu trữ và khôi phục mọi loại mục» (09 `:193`). A20 `:298` có hàng «Timeline, Cảnh», cất từ «Chi tiết Timeline»; F3 `:32` cũng kể Timeline trong các loại có Lưu trữ và Hoàn tác. Người dựng thế giới độc lập được dùng «Wiki/Timeline độc lập với chương» (Hồ sơ sáng tác và cấu hình chức năng `:30`).
- **Hiện đang:**
  - **Cả Timeline:** ⋯ chỉ có «Arc…» (`TimelineTab.svelte:408`). Lõi chỉ có tạo và đổi tên (`m04_tl/timeline.rs:140`), không có cất hay xóa. Lệnh đổi tên đang làm ở #1557 nhưng P-F27 `:99` ghi rõ «nút đổi tên Timeline ngoài phiếu này». Bốn phiếu P-E01, P-E19, P-B43, P-B48 đều để đổi tên hoặc xóa Timeline ra ngoài; không phiếu nào nhận.
  - **Từng mục trong đó:** `tl_scene_archive` ở Timeline độc lập trả `input.invalid`, vì `FactsShift` coi ID Thư viện là ID một Truyện (`m07_facts/shift.rs:22`). Người làm và người duyệt #1557 đã báo TL lỗi này; trên `main` chưa thấy phiếu. Lượt này chạy lại, đúng như vậy. Bộ lệnh mẫu không có lỗi này nên màn thử vẫn chạy.
- **Tác giả gặp gì:** người dựng thế giới tạo «Biên nien Bến Gió», gõ sai tên. Tạo lại cho đúng thì có hai dòng, dòng sai ở lại mãi. Ghi nhầm một sự kiện vào đó, bấm «Xóa cảnh…» thì báo lỗi. Dùng vài tháng thì danh sách Timeline lẫn cái thử với cái thật. Đây lại là nơi nhóm tác giả này bắt đầu, trước khi có Chương nào.
- **Đề xuất nhỏ nhất:** (1) sửa điểm nối cho ngữ cảnh Thư viện, kèm ca thử trên kho thật cho dời, xóa, lấy lại mục; làm trước vì là lỗi đang có. (2) ⋯ của Timeline độc lập có «Đổi tên…» và «Lưu trữ», mục bên trong đi cùng, lấy lại ở trang Lưu trữ. Timeline của Truyện chỉ cần «Đổi tên…».
- **Phiếu hoặc bảng phải đổi:** (1) phiếu lõi cỡ S. (2) một phiếu lõi và màn cỡ S đến M; dòng Timeline hiện chỉ nằm ở `tl_timelines`, nên cách ghi trạng thái cất cần TL chọn. A25 mục 3 thêm hai lệnh.
- **Ai quyết:** TL.

### MD-274 · 🟠 · Cảnh ở Lưu trữ không nhận ra được, và lấy lại rồi có khi vẫn không thấy

- **Tài liệu muốn:** khôi phục được mọi loại mục (09 `:193`); bản nháp, ghi chú cũ «có thể giúp hiểu quyết định của tác giả» (LD `01:107`). A20 `:298`: cảnh về «nhóm Timeline của phạm vi cũ».
- **Hiện đang:**
  - Hàng cảnh chỉ có tên và tên Truyện (`vault-rows.ts:47`–`:56`), không có Quyển, Chương, tóm tắt. Lõi cũng không trả các phần đó, và `vault_archive_doc_get` từ chối cảnh (P-G30, Bàn giao). P-F65 có ca cho Chương, bản thảo (1), Arc (6), ý và hồ sơ (7), **không có ca nào cho cảnh**.
  - Cất cảnh, rồi cất Chương chứa nó, rồi lấy lại cảnh: lõi nhận, thông báo ghi «Đã khôi phục «Gặp ông lái đò» về Mùa gió chướng.», cảnh rời Lưu trữ. Nhưng cảnh của Chương đang ở Lưu trữ thì bị ẩn (P-F26, bất biến 1), nên cả Timeline lẫn Lưu trữ đều không có. Với Chương trong Quyển đang cất thì app có hộp hỏi; với cảnh thì không.
- **Tác giả gặp gì:** người lập dàn ý 60 cảnh, mỗi cảnh một tên và một câu tóm tắt, bỏ hai cảnh cùng tên ở Quyển 1 và Quyển 3. Hai tuần sau muốn lấy lại cảnh ở Quyển 3: hai hàng giống nhau, phải lấy lại một cái, mở Timeline xem, sai thì cất lại. Ở ca thứ hai, tác giả đọc thấy đã lấy lại mà tìm không ra, dễ tưởng app làm mất cảnh; lấy lại Chương thì cảnh mới hiện.
- **Đề xuất nhỏ nhất:** danh sách Lưu trữ trả thêm cho cảnh: tóm tắt, Quyển hoặc Chương cũ, và Chương đó có đang ở Lưu trữ không. Trang đọc hiện tóm tắt. Chương đang ở Lưu trữ thì ghi «Chương 9 đang ở Lưu trữ, lấy lại Chương thì cảnh mới hiện» ngay ở hàng và ở thông báo; không cần hộp hỏi.
- **Phiếu hoặc bảng phải đổi:** P-F65 thêm hai ca. Phần lõi thêm vào P-G31, vì phiếu đó đang sửa đúng danh sách này và P-F65 đang chờ nó; cả hai chưa ai nhận.
- **Ai quyết:** TL.

### MD-275 · 🟡 · Cất cả Truyện (P-G31) thì hồ sơ, ý của nó không xem được, muốn dùng lại phải lấy cả Truyện ra

- **Tài liệu muốn:** tác giả có thể «ngừng hẳn hoặc viết một phiên bản khác», «giữ dữ liệu và quyết định quay lại theo ý mình» (LD `01:75`). Ý đã cất thì nội dung, liên kết «vẫn tra được» (09 `:630`).
- **Hiện đang:** P-G31 `:46` cho danh sách của Truyện đã cất trả «Quyển, Chương, bản thảo»; ca 11 chỉ đọc Chương để chép một đoạn. Không nhắc ý, hồ sơ. Dựng thử một Truyện đã cất trên lõi: danh sách ý ở «Mọi nơi» trống, mở hồ sơ trả `notfound.archived`. Lệnh sao chép hồ sơ và ý sang Truyện khác thì lõi **vẫn chạy được**, chỉ thiếu chỗ thấy để bấm.
- **Tác giả gặp gì:** bỏ truyện cũ, một năm sau viết phiên bản khác, muốn mang «Ông Sáu» và ba ý sang. Mở Truyện đã cất chỉ thấy Chương. Phải lấy cả Truyện ra Kệ, sao chép từng mục rồi cất lại. Không mất gì, nên xếp 🟡.
- **Đề xuất nhỏ nhất:** P-G31 ca 11b trả thêm hồ sơ và ý của Truyện, đọc được ở chế độ chỉ xem; P-F65 ca 11 thêm hai nhóm đó, có «Sao chép sang Truyện…» sẵn có.
- **Phiếu hoặc bảng phải đổi:** P-G31, P-F65, trước khi có người nhận. Muốn gọn thì bản đầu chỉ cần hồ sơ và ý; cảnh, mệnh đề để sau.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Xóa vĩnh viễn vẫn chờ ở Kế hoạch đợt 5 và 6, mục 4 câu 5; lượt này vẫn thấy bản beta chưa cần.

## Mục cũ của việc này

| Mục | Nay |
|---|---|
| MD-151 Mục trong Lưu trữ không đọc được chữ | **Còn trên màn.** Lõi xong (P-G30, gộp 31/12). Màn ở P-F65, `cho` |
| MD-152 Mục chưa tên cùng thành «Chưa đặt tên» | **Còn trên màn.** Lõi đã trả dòng đầu, màn chưa dùng; thử lại vẫn «Chưa đặt tên» |
| MD-153 Không có Arc trong Lưu trữ | **Đổi một phần:** Arc nay có hàng, nhưng ghi «Loại khác», không có nút Khôi phục. P-F65 ca 6 |
| MD-154 Nháp rời ở Thư viện không cất được | **Còn**, P-F65 ca 8; hàng vẫn chỉ có «Đưa vào Truyện…» |
| MD-155 Không cất được một Truyện | **Còn**, P-G31 `san_sang`, chưa ai nhận; nút ở P-E82 |
| MD-156 Cất Chương có mệnh đề, dữ kiện thì không báo | **Chưa tới**, P-E42 |
| Câu hỏi 1: lấy lại Quyển thì hồ sơ, ý, cảnh dự kiến có về không | **Đã làm**, P-G33 gộp 30/12 |

**Gợi ý thứ tự cho TL:** P-F65 chờ P-G31, nhưng chỉ ca 11, 12 cần phiếu đó. Tách hai ca này ra thì ca 1 đến 10 (MD-151 đến MD-154) làm được ngay, vì P-G30 đã gộp.

Đã có nơi nhận nên không ghi lại: số chỗ dùng trước khi cất hồ sơ (P-G50); hộp cất Chương, Quyển còn câu cũ «chuyển sang Neo cần gắn lại» (P-A95); Hoàn tác khi lấy lại cả Quyển (HD-248, P-F65); Ctrl+Z ngoài vùng gõ (P-F74); bảng Lịch sử cấu trúc (để bản thử thứ hai, chốt của A20 mục 5).

Cập nhật ở sổ: MD-269 đến MD-272 ghi `TL nhận` theo P-G67, P-G35, P-F66 trên `main`; TL chưa bình luận ở PR này về lượt 31/12 13:18.
