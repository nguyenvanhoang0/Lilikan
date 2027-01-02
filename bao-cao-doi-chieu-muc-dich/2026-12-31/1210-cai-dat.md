# Đối chiếu mục đích · Cài đặt và mặc định: ít phải chỉnh, chỉnh đúng nơi · 2026-12-31 12:10

- **Tạo lúc** 2026-12-31 12:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 11:12](../2026-12-30/1112-cai-dat.md).
- **Main** 44fa5c76fbd2298a85e828c42677eb14d114bdd7 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Sáu mục cũ đều đã có phiếu nhưng chưa phiếu nào làm, nên app vẫn như lượt trước. Chỗ lệch mới nặng nhất: «Kiểu ngoặc kép» là thiết lập của máy, trong khi tài liệu ghi là theo tác phẩm; nay phím `"` luôn ra ngoặc cong, nên một Chương đang dùng ngoặc thẳng thành lẫn hai kiểu. 0 🔴, 3 🟠, 1 🟡, 1 câu hỏi. MD-265 và MD-267 nên vào P-E57 trước khi có người nhận.

**Cách kiểm.** App trên `main`, bộ lệnh mẫu, Chromium 1440x900: Cài đặt, bản thảo mới, tìm trong bài, kho chỉ đọc, màn mẫu nhóm Soạn thảo. MD-265, MD-266 thử hai lần, hai bản thảo khác nhau.

**Chưa kiểm:** cửa sổ Tauri; Windows, gồm gạch chân chính tả thật của WebView2 (MD-267) và bộ gõ. MD-268 đọc từ mã và ca thử của lõi, chưa chạy trên kho thật; bộ mẫu không cho thấy lỗi này vì vẫn hiện ngày của gói cũ sau khi đổi nơi lưu.

**Hai kiểu tác giả đã đi thử:** người viết theo mạch, viết đêm, muốn nền tối rồi quay lại viết ngay; người dựng thế giới trước, có nhiều Truyện và 40 Chương cũ dán từ Word. Thêm một ca người tự dịch truyện của mình (HS `:83`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết → Ctrl+, → Chủ đề → Tối → «Trở lại chỗ đang viết» → gõ tiếp | 4 bước; chữ nối đúng chỗ | Không |
| Tìm trong Cài đặt: «cỡ chữ», «ngoặc», «chính tả», «truyện mới», «công cụ», «sao lưu», «nhật ký» | cả bảy báo «Không có thiết lập khớp»; «phông» chỉ ra giấy phép của Source Serif 4 | Có (P-E57, P-F33, P-F62 đã nhận) |
| Dán hai đoạn có ngoặc thẳng, gõ tiếp một câu thoại | đoạn dán `"…"`, câu vừa gõ “…” | Có (MD-265) |
| Ctrl+F, gõ `"Mưa` để tìm câu vừa viết | «Không có kết quả trong Chương này» | Có (MD-266) |
| Dữ liệu → «Đổi nơi lưu…» → ổ khác | đường dẫn đổi; không câu nào nói về bản cũ hay lúc nào có bản mới | Có (MD-268) |

## Mong muốn và hiện trạng

Đọc lại nguồn trước khi xem phiếu và mã. Mong muốn 4 và 7 nói rõ thêm so với lượt trước. «LD» là Lilikan-doc `nghien-cuu/`; «03», «04», «09», «10», «16» là các tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu; «HX» là `Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md`; «HS» là `Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «P10» là `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới mở app cần viết ngay mà không phải chỉnh gì, để không bị ép quyết định khi chưa biết đủ | 03 `:11`; HS `:303`; LD `01:26` | **Đạt** | Ctrl+N rồi gõ được ngay |
| 2 | Tác giả viết lâu hoặc mắt kém cần chỉnh phông, cỡ chữ, giãn dòng, bề rộng mà bản văn giữ nguyên, để đọc và sửa đỡ mệt | 03 `:31` (ED-06, P0); LD `01:73` | **Chưa tới** | Phông, bốn cỡ, chữ mẫu: P-E57. Giãn dòng, bề rộng, phóng to: Kế hoạch đợt 6 |
| 3 | Tác giả làm việc bằng bàn phím cần đổi được phím, và phím của bộ gõ luôn thắng, để không rời tay khỏi bài | 10 `:107`; P10 `:189`; LD `01:73` | **Chưa tới** | Đổi phím: đợt 6 (chốt 30/12 14:09). Phím sang Chương trước, sau: P-E85 |
| 4 | Tác giả cần dấu câu và chính tả theo tác phẩm, theo ngôn ngữ từng tài liệu, và tắt được, để app không sửa hay chê chữ mình cố ý dùng | 04 `:29`, `:31`, `:94`; 03 `:35`; 10 `:107` | **Sai** ở phạm vi áp | MD-265, MD-267. Tắt được: P-E57 |
| 5 | Tác giả viết nhiều Truyện cần đặt mặc định cho Truyện mới ở Cài đặt mà Truyện đang viết không đổi | 16 `:79`, `:190`; HS `:217` | **Chưa tới** | P-F62 hàng 11. Phần Thư viện đổi theo: MD-259 |
| 6 | Tác giả cần biết một thiết lập đang áp cho máy, Truyện hay Quyển, để không sợ đổi nhầm | HS `:217`; 16 `:79` | **Đạt** | «Theo Truyện», «kho đang mở trên máy này»; kho chỉ đọc thì khóa và nói lý do |
| 7 | Tác giả cần biết bản sao lưu đang phủ tới đâu ở nơi mình đã chọn, để dám dựa vào nó | 10 `:46`, `:50`, `:53`; 16 `:191` | **Đạt một phần** | Có bảng độ phủ. Ngay sau khi đổi nơi lưu thì hở: MD-268. Phục hồi giữ thiết lập: P-G11 |

## Phát hiện

### MD-265 · 🟠 · Kiểu ngoặc kép đặt cho cả máy, nên truyện đang dùng kiểu khác bị lẫn hai kiểu trong cùng một Chương

- **Tài liệu muốn:** «Kiểu ngoặc, lời thoại, dấu nhấn … theo tác phẩm hoặc bản xuất» (04 `:31`). «Từ riêng, quy ước dấu câu và ngoại lệ đi theo phạm vi tác giả đã xác nhận», tách khỏi nhóm cục bộ như cỡ chữ (10 `:107`). Cấu hình của Truyện đi theo gói (HX `:77`).
- **Hiện đang:** `ed.quote_style` nằm ở nhóm thiết lập máy, «không vào gói» (`danh_muc_ma.toml:319`, `:296`), theo bảng P10b `:40`. P-F75 vừa gộp: phím `"` ra “ ” ở mọi tài liệu, và chưa có chỗ đổi. P-E57 `:56` sẽ thêm một dòng cho cả máy.
  - Thử: dán `"Em về rồi," Hạnh nói.`, gõ tiếp `"Mưa to quá," Hạnh nói.` thì ra “Mưa to quá,”. App không báo gì.
- **Tác giả gặp gì:** có 40 Chương dán từ Word, toàn ngoặc thẳng, nay viết Chương 41 và sửa vài câu ở Chương cũ: truyện có hai kiểu ngoặc, tới lúc gửi biên tập mới thấy. Sau P-E57 thì đặt «Thẳng» được, nhưng Truyện thứ hai đang viết ngoặc cong lại sai. Đổi máy thì thiết lập về «Cong» và truyện lẫn trở lại.
- **Đề xuất nhỏ nhất:** giữ khóa máy làm mặc định cho Truyện mới, thêm lựa chọn «Kiểu ngoặc» cho từng Truyện bằng lệnh `cfg_scope_set` đã có (P-C40). Bản thảo rời theo mặc định. Tạm thời ở P-E57: câu dưới dòng này nói rõ «Áp cho mọi Truyện trên máy này».
- **Phiếu hoặc bảng phải đổi:** P-E57 (câu chữ); một phiếu lõi nhỏ cho khóa theo Truyện; P10b `:40`, `danh_muc_ma.toml`.
- **Ai quyết:** chủ dự án (câu hỏi 1), vì 04, 10 và P10b nói khác nhau.

### MD-266 · 🟠 · Gõ đúng câu thoại vừa viết vào ô tìm thì báo không có kết quả

- **Tài liệu muốn:** tìm trong Chương «Dùng khóa so sánh phù hợp và ánh xạ kết quả về đúng vùng ký tự gốc» (03 `:29`, ED-04, P0).
- **Hiện đang:** từ P-F75, vùng viết đổi `"` thành “ ”, `'` thành ’, còn ô tìm giữ nguyên dấu thẳng (P-F75, ca 15). So khớp chỉ bỏ qua hoa thường (`find-match.ts:35`). Thử: gõ `"Đi đi," Hạnh nói.` vào bài, rồi Ctrl+F.

| Gõ ở ô tìm | Kết quả |
|---|---|
| `"Đi` | Không có kết quả trong Chương này |
| `Đi đi,"` | Không có kết quả trong Chương này |
| “Đi (dán vào) | 1 / 1 kết quả |

  Bài lẫn hai kiểu thì `"` chỉ đếm dấu thẳng. Ca 10 của P-G57 có chạm Ctrl+F nhưng không nói tới dấu ngoặc.
- **Tác giả gặp gì:** tìm lại câu thoại mở đầu bằng `"Mưa` để sửa, app nói không có. Bàn phím không gõ được “ trong ô tìm, nên tưởng câu đó đã mất hoặc nằm ở Chương khác. Tìm và thay một câu thoại cũng bỏ sót.
- **Đề xuất nhỏ nhất:** ở khóa so sánh, coi `"` “ ” là một, `'` ‘ ’ là một; chữ thay vào vẫn giữ nguyên như đã gõ.
- **Phiếu hoặc bảng phải đổi:** P-G57 thêm một ca cạnh ca 10. P-G57 còn chờ phiếu khác, nên tách thành phiếu cỡ XS thì nhanh hơn.
- **Ai quyết:** TL.

### MD-267 · 🟡 · Gạch chân chính tả sẽ chỉ có một công tắc cho mọi ngôn ngữ

- **Tài liệu muốn:** chính tả «theo từng tài liệu» (03 `:35`); «Khi có nhiều khung, mỗi khung trình bày theo cấu hình của tài liệu đang mở» (04 `:29`).
- **Hiện đang:** nay luôn bật (`create-editor.ts:144`, MD-140). P-E57 `:53` đổi thành một khóa máy, đổi thuộc tính của mọi vùng viết đang mở. Lý do mặc định tắt là tên riêng **tiếng Việt** bị gạch đỏ, nhưng công tắc không phân biệt tài liệu tiếng Việt với tiếng Anh. P-F79 ca 13 sẽ cho mỗi khung biết ngôn ngữ thật của tài liệu.
- **Tác giả gặp gì:** (sau P-E57) tự dịch truyện sang tiếng Anh, để hai bản cạnh nhau, muốn soát chính tả bản Anh. Bật lên thì bản Việt bên cạnh cũng bị kiểm. Mỗi lần đổi việc lại vào Cài đặt bật, tắt. Mức gạch đỏ tùy từ điển của máy, **chưa thấy trên Windows**.
- **Đề xuất nhỏ nhất:** thay công tắc bằng ba lựa chọn «Tắt», «Trừ bản tiếng Việt», «Mọi bản»; mặc định vẫn Tắt như đã chốt. Làm sau hoặc cùng P-F79, vì cần ngôn ngữ của tài liệu. Nên chọn dạng khóa ngay ở P-E57, để khỏi đổi kiểu dữ liệu về sau.
- **Phiếu hoặc bảng phải đổi:** P-E57 `:53`.
- **Ai quyết:** TL.

### MD-268 · 🟠 · Đổi nơi sao lưu sang ổ khác xong thì ổ mới còn trống, và app không nói khi nào mới có bản

- **Tài liệu muốn:** «Tạo bản đầu tiên nếu chưa có bộ tệp hợp lệ» khi kết phiên hoặc thoát app (10 `:50`). Tác giả «xem vị trí và độ phủ sao lưu theo phạm vi» (10 `:46`).
- **Hiện đang:** lưu nơi mới chỉ xóa lỗi cũ, không xếp lượt nào (`configuration.rs:75`, `automatic.rs:260`). Lượt tự động chỉ chạy khi rời trang viết hoặc mở kho lần sau (`App.svelte:274-279`, `:1223-1231`). P-E75 `:84` ghi rõ «không tạo bù ngay».
  - Bảng độ phủ chuyển thành «Chưa có», «Chờ sao lưu». Không có câu nào nói các bản trước vẫn ở thư mục cũ, hay lúc nào ổ mới có bản. Mục Kho lại ghi ngay «Bản sao lưu nằm ở nơi lưu bạn đã chọn.» (`SettingsPage.svelte`, `vaultNote`), dù ở đó chưa có gì.
  - P-E75 đã cho mọi người bắt đầu với thư mục kho làm nơi lưu, thường cùng ổ. P-E78 ca 9 (chốt sau, 30/12 22:42, chưa làm) sẽ mời «Chọn nơi khác…» từ ngày thứ ba, và ca 10 không nhắc lại sau khi đổi. Đổi nơi lưu thành đường đi thường gặp.
- **Tác giả gặp gì:** thấy câu «Nơi lưu cùng ổ với dữ liệu của Lilikan, chưa chống được hỏng ổ.», cắm USB, chọn ổ E, thấy đường dẫn mới, đóng app rồi rút USB. USB không có gì. Hôm sau mở app, lượt tạo bù báo «không thấy nơi lưu». Nếu ổ C hỏng tối hôm đó thì mất cả bản làm việc lẫn các bản cũ, đúng lúc tác giả tin mình vừa phòng xong.
- **Đề xuất nhỏ nhất:** chọn nơi lưu mới mà ở đó chưa có gói Toàn Thư viện thì chạy luôn lượt «Sao lưu ngay» của Toàn Thư viện, có thẻ việc nền sẵn có. Dưới đường dẫn thêm một câu: «Các bản trước vẫn ở D:\Viết\Kho Lilikan.»
- **Phiếu hoặc bảng phải đổi:** P-E78, thêm một ca sau ca 10; câu ở P-E75 `:84` không còn đúng cho ca này.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Kiểu ngoặc kép (“ ” hay " ") đặt cho từng Truyện hay cho cả máy?** Tài liệu 04 và 10 ghi theo tác phẩm; bảng P10b và phiếu đang làm theo cả máy. *Đề xuất:* theo từng Truyện, Truyện mới lấy mặc định của máy (“ ”). Bản beta có thể chỉ có một lựa chọn cho cả máy, miễn là nói rõ điều đó.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-139 | Còn. P-G11 ca 10, 10b nhận đủ; sẵn sàng, chưa ai nhận |
| MD-140 | Còn, `spellcheck` vẫn luôn bật. P-E57 có công tắc, mặc định tắt (chốt 30/12 14:09) |
| MD-141, MD-144 | Còn. P-E57 có nấc 26 px và hai dòng chữ mẫu; giãn dòng, bề rộng, phóng to ở Kế hoạch đợt 6 |
| MD-142 | Còn. P-E85 đặt Alt+PageUp, Alt+PageDown; đổi phím ở đợt 6 |
| MD-143 | Còn, nút vẫn ở đầu Thư viện. P-F62 hàng 11 nhận lối ở Cài đặt; P-F62 hoặc P-E57 dời nút |
| Câu hỏi 1, 3 của lượt trước | Đã trả lời 30/12 14:09 |
| Câu hỏi 2 (độ dài Chương theo Truyện) | TL đã đưa vào Kế hoạch đợt 6, nhóm N6 bước 3 |

Đã có nơi nhận nên không ghi lại: ô tìm trong Cài đặt, đủ danh sách phím, ↺, Esc (P-F33); quay về Chương thì mất Hoàn tác (P-F19); tắt ghi giờ viết (P-F51); đổi mặc định Truyện mới làm tắt Wiki Dùng chung (MD-259, Kế hoạch mục 4 câu 41).

Cập nhật ở sổ: MD-259 đến MD-264 ghi `TL nhận` theo P-F62 đang có trên `main`.
