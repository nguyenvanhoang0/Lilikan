# Đối chiếu mục đích · Dịch và đối chiếu, thuật ngữ, nhiều ngôn ngữ · 2027-01-02 13:12

- **Tạo lúc** 2027-01-02 13:12 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 11:15](../2027-01-01/1115-ban-dich.md).
- **Main** a3fd6bab1b38651d1b5c03e0967680bd6725a9df · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Bảng Thuật ngữ và «Tên theo ngôn ngữ» đã dùng được, nhưng chưa nối với phần còn lại của app. Nặng nhất: chỉ sửa ghi chú là thuật ngữ đã duyệt rơi về Đề xuất và ra khỏi gói gửi người dịch, trái với câu chủ dự án đã trả lời 31/12. 0 🔴, 3 🟠, 1 🟡, 1 câu hỏi mới, 1 câu còn chờ.

**Cách kiểm.** Một ca thử tạm trên lõi thật của `main` (Linux), viết trong một bản chép ngoài repo và không đưa lên nhánh nào: cả bốn phát hiện. App chạy trên Chromium 1440x900 với bộ lệnh mẫu: Thuật ngữ, hồ sơ «Kiếm Tâm», danh sách Wiki, màn mẫu Đối chiếu bản dịch. Các PR đang mở có liên quan chỉ xem phiếu và danh sách tệp, không chạy: [#1931](https://github.com/nguyenvanhoang0/Lilikan/pull/1931) (P-G90), [#1939](https://github.com/nguyenvanhoang0/Lilikan/pull/1939) (P-G91), [#1953](https://github.com/nguyenvanhoang0/Lilikan/pull/1953) (P-K33), [#1966](https://github.com/nguyenvanhoang0/Lilikan/pull/1966) (P-F21), [#1887](https://github.com/nguyenvanhoang0/Lilikan/pull/1887) (P-K19).

**Chưa kiểm:** tạo, mở, rà bản dịch trên app, vì P-F58, P-F59, P-F60 chưa làm; gói gửi người dịch trên màn (P-E35, chỉ thử hàm xem trước ở lõi); cửa sổ Tauri, Windows, bộ gõ, cửa sổ dưới 1440 px.

**Hai kiểu tác giả đã đi thử** («LD» là Lilikan-doc `nghien-cuu/`): người lập bảng thuật ngữ ngay trong lúc dịch (LD `01:130`, `08:264`); và người dựng hồ sơ thế giới trước, ghi luôn tên tiếng Anh ở hồ sơ rồi mới dịch (LD `01:29`, `01:77`). Người viết theo mạch, chưa dịch thì không gặp phần này, đúng mong muốn.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Ở hồ sơ «Kiếm Tâm» xem và thêm tên tiếng Anh | có ngay dòng «EN · Heart Sword · Đã duyệt» | Không |
| Mở mục đã duyệt ở Thuật ngữ, bổ sung ghi chú, Lưu | mục về Đề xuất, phải bấm Duyệt lại | Có (MD-432) |
| Đổi tên hồ sơ sau khi đã dịch | bảng và gói vẫn ghi tên gốc cũ, không câu nào nhắc | Có (MD-433) |
| Đang đọc bản tiếng Anh, tra «Heart Sword» ở Wiki | «Không có hồ sơ khớp.» kèm nút «Tạo hồ sơ» | Có (MD-434) |
| Buổi tối chỉ dịch, rồi xem Sản lượng của Truyện | từ tiếng Anh cộng thẳng vào số «tiếng» | Có (MD-435) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng. Thêm mong muốn 8; mong muốn 6 thêm vế đếm riêng. «04», «09», «13», «16» là các tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dịch một Chương cần bản gốc và bản dịch cạnh nhau, đúng phiên bản, để dịch mà không lẫn bản | LD `01:130`; 09 `:1228-1229`; 04 `:70` | **Chưa tới** | Lõi có trên `main` (P-G25). Màn: P-F58, chờ P-F62 và P-G90 |
| 2 | Tác giả quay lại sau lượt rà cần biết bên nào đã đổi và đổi chỗ nào, để chỉ xem lại chỗ đó | 09 `:1255`, `:1271`; 16 `:207` | **Đạt một phần** ở lõi | Nay so theo chữ. Danh sách và khung còn có lúc trả lời khác nhau: P-K33. Màn: P-F59 |
| 3 | Người dịch cần ghi và tra thuật ngữ ngay trong lúc dịch, vì ít ai lập bảng trước | LD `01:130`, `08:264`; 16 `:209` | **Đạt một phần** | Ghi từ bảng và từ hồ sơ: có. Sửa ghi chú: MD-432. Tại chỗ đang dịch: P-F60 |
| 4 | Người dịch cần giữ một cách dịch cho mỗi tên, kể cả qua nhiều truyện của một bộ, để không có hai kiểu | LD `01:40`, `01:77`; 09 `:1275` | **Đạt một phần** | Đổi tên hồ sơ: MD-433. Truyện thứ hai: P-G91 |
| 5 | Tác giả gửi Chương cho người dịch, biên tập rồi nhận bản về cần nó vào đúng Chương và đúng phiên bản | LD `01:103`; 13 `:204`; 09 `:1279-1284` | **Chưa tới** | Gửi: P-E35. Nhận: Kế hoạch đợt 6, «Nhập bản dịch từ tệp» |
| 6 | Tác giả viết nhiều ngôn ngữ cần mỗi bản dùng đúng bộ đếm, và số của bản gốc tách khỏi số của bản dịch | 09 `:1234`, `:1151`; 04 `:68` | **Đạt một phần** | Ô đếm và Kiểm tra theo ngôn ngữ của bài đã gộp (P-F79; đọc mã, lượt này không chạy lại). Sản lượng, mục tiêu: MD-435 |
| 7 | Tác giả dịch cả Truyện cần biết Chương nào đã dịch, chưa dịch, cần rà | 16 `:208`; LD `01:40` | **Chưa tới** | Lõi xong (P-G25). Màn: P-F60 |
| 8 | Tác giả đang ở bản dịch cần tra được hồ sơ từ tên đã dịch, để không phải nhớ ngược tên gốc | 09 `:1231`, `:1275`; 16 `:209` | **Thiếu** | MD-434 |

## Phát hiện

### MD-432 · 🟠 · Sửa ghi chú hay gắn hồ sơ là thuật ngữ đã duyệt rơi về Đề xuất, ra khỏi gói

- **Tài liệu muốn:** «nhiều người lập glossary trong lúc làm» và ghi cả «lựa chọn dịch, lý do» (LD `01:130`), tức là ghi chú được bổ sung dần. Câu hỏi 30/12 09:14 trong sổ hỏi đủ hai vế: «tự gõ có cần bấm Duyệt lần nữa không, **và sửa ghi chú có phải duyệt lại không**»; trả lời 31/12 16:06: «Không cần duyệt lại». Kế hoạch đợt 5 và 6, câu 15 (`:80`) cũng ghi «sửa ghi chú, hồ sơ thì giữ Đã duyệt. Đã chốt ở câu 44».
- **Hiện đang:** câu 44 (`:109`) chỉ chép vế đầu, nên P-F76 chỉ đổi hộp Thêm (ca 6b) và giữ nguyên hộp Sửa (`:54`). Luật cũ ở P-E12 `:39` («kể cả chỉ sửa ghi chú hay gắn hồ sơ») còn nguyên: `m10_tr/terms.rs:333` luôn đặt `pending`.
  - Trên app: mở «Kiếm Tâm → Heart Sword» đã duyệt, ⋯ › Sửa…, đổi mỗi ghi chú, Lưu. Thông báo «Mục về Đề xuất để duyệt lại.»
  - Ở lõi: trước khi sửa, gói có dòng «Kiếm Tâm → Heart Sword». Sau khi chỉ thêm ghi chú, dòng đó mất, và hồ sơ trong gói ghi tên gốc kèm `missing: true`, như chưa từng có tên tiếng Anh.
- **Tác giả gặp gì:** dịch tới Chương 20, ghi thêm «chỉ dùng khi Hạnh giễu» vào mười mục đã duyệt. Cả mười rời nhóm Đã duyệt. Thông báo có nói, nhưng lỡ không bấm Duyệt lại thì gói gửi người dịch thiếu đúng mười tên vừa được giải thích kỹ nhất.
- **Đề xuất nhỏ nhất:** lõi giữ nguyên trạng thái khi Gốc, Đích và hai ngôn ngữ không đổi; đổi một trong bốn thứ đó thì về Đề xuất như nay. Câu ở chân hộp Sửa (`back_hint`) chỉ hiện khi Gốc hoặc Đích đã đổi.
- **Phiếu hoặc bảng phải đổi:** phiếu nhỏ ở `m10_tr/`, hoặc thêm hàng vào P-C53 (đã có hai hàng về Thuật ngữ; cần nới Phạm vi sửa). Câu 44 chép thêm vế hai. Ca thử `every_edit_returns_to_pending_and_status_can_be_put_back` đổi kỳ vọng. Nên làm trước P-E35.
- **Ai quyết:** TL, vì chủ dự án đã trả lời.

### MD-433 · 🟠 · Đổi tên hồ sơ thì bảng Thuật ngữ và gói vẫn ghi tên gốc cũ, không ai nhắc

- **Tài liệu muốn:** rủi ro của bản dịch là «Lệch nội dung, định dạng, thuật ngữ» (LD `01:40`); «Wiki giữ một hồ sơ cho cùng một thực thể, với tên gốc… và thuật ngữ theo ngôn ngữ» (09 `:1275`).
- **Hiện đang:** thuật ngữ giữ chữ Gốc riêng, đổi tên hồ sơ không chạm tới. Ca thử ở lõi: đổi «Kiếm Tâm» thành «Tâm Kiếm», thuật ngữ vẫn «Kiếm Tâm → Heart Sword» dù đang gắn đúng hồ sơ «Tâm Kiếm», và dòng thuật ngữ trong gói cũng ghi tên cũ. Trang đọc chỉ báo khi tên **đích** lệch («Wiki ghi «…»»), không báo khi tên **gốc** lệch.
  P-F21 (#1966) sẽ thay chữ trong mọi Chương theo tên mới, nên tên cũ biến mất khỏi bản gốc. Phiếu không nhắc tới thuật ngữ. P-F60 `:50` lại khớp thuật ngữ theo chữ Gốc.
- **Tác giả gặp gì:** đã dịch 30 Chương, đổi «Ông Sáu» thành «Ông Tám» và thay chữ ở 42 chỗ. Mở Chương 31 để dịch, bôi «Ông Tám»: app sẽ nói chưa có và mời thêm thuật ngữ mới, dù «Old Sáu» đã duyệt từ lâu. Gói gửi người dịch có «Ông Sáu → Old Sáu», mà cả Chương không còn chữ «Ông Sáu» nào.
- **Đề xuất nhỏ nhất:** hai việc.
  1. Trang đọc và hàng thuật ngữ có dòng «Hồ sơ nay tên «Ông Tám»» khi chữ Gốc trùng một **tên khác** của hồ sơ mà không trùng tên chính, kèm nút «Đổi Gốc theo hồ sơ». Nút này giữ Đã duyệt vì cách dịch không đổi. Chữ Gốc cố ý là bí danh («Sáu Đò») thì tác giả bỏ qua dòng đó, app không tự sửa.
  2. Thông báo sau khi đổi tên của P-F21 nêu thêm «2 thuật ngữ còn ghi «Ông Sáu»» và mở đúng bảng.
- **Phiếu hoặc bảng phải đổi:** việc 1 vào P-F60 (đang chờ, đã thêm một dòng ở trang đọc cho ca 8b) hoặc phiếu nhỏ cùng MD-432. Việc 2 để phiếu nối sau, không thêm vào #1966 đang xin duyệt.
- **Ai quyết:** TL.

### MD-434 · 🟠 · Hồ sơ ghi «EN · Heart Sword · Đã duyệt» mà tra «Heart Sword» thì «Không có hồ sơ khớp»

- **Tài liệu muốn:** «**Tra** tên và thuật ngữ Wiki đa ngôn ngữ», Cơ bản cho tên và thuật ngữ (09 `:1231`); «Trong Đối chiếu, tra đúng ngôn ngữ đích» (16 `:209`).
- **Hiện đang:** «Tên theo ngôn ngữ» lưu ở bảng Thuật ngữ, còn mọi lối tra hồ sơ chỉ đọc tên của Wiki.
  - Trên app, cùng một kho mẫu: trang hồ sơ có dòng «EN · Heart Sword · Đã duyệt»; danh sách Wiki gõ «Heart Sword» ra «0 hồ sơ · Không có hồ sơ khớp.» và nút «+ Tạo hồ sơ» (`wiki-browse/browse.ts:46`). Nguồn tên của «@» cũng chỉ có tên chính và Tên khác (`command-palette/palette.ts:179`, đọc mã).
  - Ở lõi: `wiki_profile_find` trả 0, ứng viên tên trong bản tiếng Anh trả rỗng. Thêm «Heart Sword» vào «Tên khác» thì cả hai ra đúng, tức là lại phải gõ tên đó hai nơi, đúng việc P-F76 Phần 2 muốn bỏ.
  - P-E47 `:66` để «liên kết ở bản dịch» ngoài miền. Phần đó không phải phát hiện. Nhưng phiếu chưa nói Ctrl+Shift+K làm gì khi đang ở bản dịch; theo Hợp đồng thì hộp sẽ mời «Tạo hồ sơ «Heart Sword»».
- **Tác giả gặp gì:** đang rà bản tiếng Anh Chương 30, không nhớ «Windward Wharf» là bến nào. Gõ tên đó vào Wiki: không có, kèm lời mời tạo mới. Bấm theo thì có hồ sơ thứ hai cho cùng một bến.
- **Đề xuất nhỏ nhất:** danh sách Wiki và «@» tra thêm tên đích **đã duyệt**, hàng kết quả ghi «EN · Heart Sword». Giao diện đã có sẵn bảng nhớ theo Truyện (`bridge/story-terms.ts`), nên không cần lệnh mới và không chép tên về Wiki. P-E47 thêm một ca: ở bản dịch, Ctrl+Shift+K mờ kèm lý do.
- **Phiếu hoặc bảng phải đổi:** phiếu cỡ S sau P-K19 (#1887 đang sửa đúng `browse.ts`); một ca ở P-E47, đang `san_sang` và chưa có người nhận.
- **Ai quyết:** TL.

### MD-435 · 🟡 · Từ tiếng Anh của bản dịch cộng thẳng vào số «tiếng» của Sản lượng và mục tiêu

- **Tài liệu muốn:** «Lưu rõ đơn vị tiếng, từ hoặc ký tự… Hiển thị số riêng cho chương gốc và bản dịch» (04 `:68`); «Thống kê có thể xem riêng từng bản» (09 `:1151`).
- **Hiện đang:** ca thử ở lõi: gõ 300 tiếng ở bản gốc và 900 từ ở bản tiếng Anh, Sản lượng của Truyện trả 1.200. Câu truy vấn lọc theo Truyện, không xét bài là bản dịch (`m08_journey/output.rs:395-411`); mục tiêu theo chữ cũng chỉ lọc theo phạm vi (đọc mã). Màn ghi «tiếng viết thêm» và «Hôm nay … trên … tiếng», trong khi ô đếm của chính bản đó ghi «từ». Chữ ở hồ sơ Wiki thì đã có dòng «Trong đó …» riêng; bản dịch không có.
- **Tác giả gặp gì:** đặt 1.000 tiếng mỗi ngày để kịp kỳ đăng. Ba tối liền chỉ dịch Chương cũ, app báo đạt mục tiêu cả ba tối, còn truyện không thêm Chương nào.
- **Đề xuất nhỏ nhất:** Sản lượng có dòng «Trong đó 900 từ ở bản dịch», theo khuôn dòng của Wiki. Mục tiêu có tính chữ dịch hay không: câu 1 dưới đây.
- **Phiếu hoặc bảng phải đổi:** phiếu nhỏ ở `m08_journey/` và `journey/`, sau P-F58, vì trước đó chưa ai tạo được bản dịch trên app.
- **Ai quyết:** TL phần Sản lượng; chủ dự án phần mục tiêu.

## Câu hỏi cho chủ dự án

1. **Mới: chữ gõ ở bản dịch có tính vào mục tiêu viết không?** Nay có, và cộng chung với tiếng Việt (MD-435). **Đề xuất:** không tính theo mặc định, vì mục tiêu thường để kịp Chương mới; khi tạo mục tiêu có lựa chọn «Tính cả bản dịch», cùng chỗ với lựa chọn hồ sơ Wiki đang hỏi ở lượt 02/01 11:17. Sau bản beta là kịp.
2. **Còn chờ từ 30/12 (Kế hoạch đợt 5 và 6, câu 16): bản đầu có xuất được cả Truyện theo bản dịch không?** **Đề xuất:** có, ô «Ngôn ngữ» ở hộp Xuất; Chương chưa dịch thì nêu tên và bỏ qua. Tới khi có câu trả lời, P-G52 ca 10 làm mờ lệnh Xuất ở bản dịch.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-126 🔴 | **Còn, một nửa.** Lõi xong từ 31/12. Chưa có lối bấm: P-F05 chờ P-C44 (#1923), P-F58 chờ P-F62 và P-G90 |
| MD-127 | **Đã sửa ở lõi:** P-G25 (#1726, gộp 01/01). Ghi lần đăng theo ngôn ngữ ở Kế hoạch đợt 6; xuất là câu 2 ở trên |
| MD-128 | Còn. P-F59, chờ P-F58 và P-K33 |
| MD-129, MD-130, MD-258 | Còn. P-F60, chờ P-F59 |
| MD-131, MD-257 | Còn. P-E35, chờ P-F58. Ca thử ở lõi vẫn ra hồ sơ chỉ ghi «Heart Sword» |
| MD-132 | Ở Kế hoạch đợt 6, «M10 bước 2» |
| MD-253 | **Đã sửa:** P-F79 (#1724, gộp 01/01) |
| MD-254 | Lõi đã trả bản có chữ hay chưa (P-G25). Cột ở P-F60 |
| MD-255 | Còn. P-F05 ca 7a, chờ P-C44 |
| MD-256 | **Đã sửa:** P-F76 Phần 2 (#1788, gộp 01/01), đã thấy trên app. Phần tra ngược từ tên đích: MD-434 |
| MD-352 | Chốt 01/01 20:08: làm sau beta, Kế hoạch đợt 6. Câu báo ở P-F66 ca 6b |
| MD-353 | **Đã sửa:** P-G25 ca 9d, hai câu truy vấn nay so nội dung |
| MD-354 | Đang làm: P-G91, #1939 |
| MD-355 | **Đã sửa ở lõi:** P-G25 ca 9e. Cột ở P-F60 ca 1 |

Đã có nơi nhận nên không ghi lại: danh sách và khung trả lời khác nhau khi bản gốc có v2 (P-K33); con trỏ sau khi lấy thuật ngữ, gửi lại lượt lấy (P-C53 hàng 4, 5); con trỏ ở hộp Thêm mở từ hồ sơ (P-K42 hàng 8).
