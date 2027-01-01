# Đối chiếu giao diện · Màn Tìm kiếm · 01/01/2027 20:11 (UTC+07:00)

- **Main** 6fcb7f280631104e4bfd7c3fe42189606e97f4a4
- **Chuẩn dùng** theo bản sao B5 (`1798520565-0dc5`), kèm mục 16/12 của `docs/thiet-ke/README.md`. Phiên này không đọc canvas gốc. M06 là bảng cũ, không dùng.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium. Lượt ba của màn này, sau khi P-F43 (#1676) gộp.
  - 1440 × 900 và 1100 × 900, Sáng và Tối; Ngà, Giấy ấm, Đồng cỏ ở 1440, mức Nâng cao; Tương phản cao mô phỏng bằng `forced-colors`.
  - Cơ bản và Nâng cao; kết quả theo Đoạn, Chương, Quyển; 361 đoạn trong 96 Chương; 10 dòng khớp tên Chương; chỉ khớp tên; tìm theo tên và bí danh.
  - «Trong» với 25 Truyện, tên 93 ký tự, Quyển, Chương, Thư viện; menu «Thêm điều kiện», bảng Loại bản thảo và Nhãn hồ sơ; băng điều kiện đang giữ.
  - Chưa gõ, không có kết quả, câu 66 ký tự, tìm lỗi, đang dựng lần đầu, dựng lại, chưa có chỉ mục, đang cập nhật, chỉ mục kẹt; kho chỉ đọc; bốn tình huống đích, mỗi tình huống hai nút mở.
  - Bàn phím: Tab, mũi tên, Esc, Ctrl+Shift+F, chỗ con trỏ về.
- **Cách dựng tình huống** đều là bộ mẫu (`search_size`, `search_index`, `search_target`, móc `lilikanSample`), không phải lõi thật. Ca chỉ khớp tên thay kết quả bằng đúng dạng lõi trả (`n5_search/query.rs`: dòng khớp tên không vào số đoạn, số Chương).
- **Chưa xem** Windows/WebView2; lõi thật với kho lớn; «Tìm trong Ý tưởng», «Tìm trong Wiki» khi công cụ bật (mới xem lúc tắt); Tìm kiếm trong tab Soạn thảo (P-F19 chưa làm); trạng thái đang tìm câu mới. `?sample=empty`, `?sample=error` không đổi gì ở màn này.
- **Tóm tắt** Lệch đáng sửa nhất: khối «Khớp tên Chương» không có tiêu đề, không thu gọn được; mười dòng là đủ che hết kết quả, và sang trang 2 thì màn trông như chưa đổi. 🔴 0 · 🟠 1 · 🟡 6. Sáu mục cũ của P-F43 đều đã sửa.

## Sai lệch

«HTML» là `docs/thiet-ke/bang/B5-Tim-toan-kho.dc.html`. Tệp app nằm ở `app/src/lib/features/search/` nếu không ghi khác. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-491 · 🟠 · Khối «Khớp tên Chương» che hết kết quả, sang trang trông như không đổi

- **Thiết kế** B5 chưa vẽ dòng khớp tên. Các nhóm B5 có vẽ đều có tiêu đề, số mục và thu gọn được (HTML dòng 534, 705, 741); dòng đang xem luôn nằm trong danh sách. P-F43 đã chốt khối này đứng đầu ở mọi trang: không bàn lại chỗ đó.
- **App** `SearchResults.svelte:292`: khối chỉ có `aria-label` «Khớp ở tên», không tiêu đề, không nút thu gọn, không giới hạn số dòng. Với 10 tên khớp («Hạnh», bộ mẫu `titles`), khối cao 576 px:

  | Cửa sổ | Mức | Vùng danh sách cao | Thấy được |
  |---|---|---|---|
  | 1440 | Cơ bản | 542 px | chỉ dòng khớp tên |
  | 1100 | Cơ bản | 511 px | chỉ dòng khớp tên |
  | 1440 | Nâng cao | 336 px | chỉ dòng khớp tên |
  | 1100 | Nâng cao | 305 px | chỉ dòng khớp tên |

  - **Lúc mới tìm:** Xem nhanh mở đoạn đầu của Bản thảo (`SearchPage.svelte:248`), nhưng dòng đó ở 633 px tính từ đầu danh sách, ngoài tầm nhìn. Trên màn không dòng nào sáng.
  - **Sang trang 2:** danh sách cuộn về đầu (`:811`) nên vẫn đúng năm dòng «Chương 1» đến «Chương 5»; chỉ số trang và Xem nhanh đổi.
  - **Mức 100 dòng:** lõi xếp dòng khớp tên trước và tính chúng vào 100 dòng trả về. 10 tên khớp thì chỉ còn đọc được 90 trên 95 đoạn, nên «N đoạn» ở từng Chương cũng bị ẩn.
- **Tác giả gặp** đặt tên Chương theo nhân vật («Hạnh về bến», «Hạnh và Lan»…) rồi tìm «Hạnh»: chỉ thấy tên Chương, không biết bên dưới còn đoạn trong bài.
- **Cách thấy lại** `?search_size=titles#/search`, gõ «Hạnh»; Nâng cao, theo Đoạn, bấm trang 2.
- **Đề xuất** Tiêu đề «Khớp ở tên · 10», thu gọn được như hai nhóm kia; hiện 3 dòng đầu rồi «Hiện thêm». Sang trang thì cuộn tới nhóm Bản thảo. Mới tìm thì dòng đang xem phải nằm trong tầm nhìn. Phần 100 dòng nên vào P-G08. Cần vẽ thêm vào B5.
- **Phiếu đã dựng** P-F43 hàng 8, P-G16. Chưa thấy phiếu nào nhận.

### HD-492 · 🟡 · Dòng khớp tên Chương: Xem nhanh không có gì để đọc, dòng đếm ghi 0

- **Thiết kế** HTML dòng 778–788: Xem nhanh của một Chương luôn có chữ trong bài. Chỗ khớp ở tên được tô ngay trong danh sách, như hồ sơ Wiki (dòng 705).
- **App** tìm «Bến Gió», chỉ tên «Cầu Bến Gió» khớp:
  - Xem nhanh ghi «Cầu Bến Gió» hai lần, một ở tiêu đề, một trong ô «đoạn đang xem»; phần còn lại trống. Nút chính vẫn là «Mở ở đoạn này» dù không có đoạn nào.
  - Dòng trong danh sách không tô chữ khớp (`SearchResults.svelte`, nhánh `row.title`); hồ sơ Wiki ngay dưới thì có.
  - Dòng đếm: «0 đoạn trong 0 Chương (trên 21)» nằm ngay trên một Chương tìm thấy.
- **Đề xuất** Xem nhanh hiện vài đoạn đầu của Chương (đã có `verRevisionGet`), tô chỗ khớp ở tiêu đề, nút là «Mở Chương». Danh sách tô chỗ khớp. Dòng đếm thêm «1 tên Chương» khi có.
- **Phiếu đã dựng** P-F43 hàng 8. Chưa thấy phiếu nào nhận; P-G08 ca 5c chỉ lo số đoạn.

### HD-493 · 🟡 · Kết quả theo Đoạn: đoạn kề cũng khớp mà hiện chữ nhạt, không tô

- **Thiết kế** HTML dòng 787: đoạn khớp kế tiếp trong Xem nhanh vẫn tô chỗ khớp, ở mọi cấp kết quả.
- **App** `SearchPreview.svelte:110` chỉ đưa các đoạn khớp của dòng đang chọn. Cấp Đoạn mỗi dòng có một đoạn, nên các đoạn khớp đứng cạnh bị coi là chữ xung quanh. Cùng Chương «Cầu Bến Gió», tìm «chép dòng», đang ở Đoạn 6:
  - Theo Chương: Đoạn 5, 7, 8 có tô, chữ `#20302A`.
  - Theo Đoạn: Đoạn 5, 7, 8 không tô, chữ nhạt `#58655E`.
  - Mới đọc 100 trên 361 đoạn thì theo Chương cũng vậy: «Hạnh ra bến lần 2» nhạt, không tô.
- **Tác giả gặp** tưởng mấy đoạn đó không khớp, trong khi bấm › là tới chúng.
- **Đề xuất** Truyền các đoạn khớp của cả Chương (`siblings` đã có ở `SearchPage.svelte`). Ca chưa đọc đủ sẽ hết khi P-G08 xong.
- **Phiếu đã dựng** P-F43 hàng 5, 6. Trước P-F43 chưa có đoạn kề nên chưa có lỗi này.

### HD-494 · 🟡 · Theo Quyển: bản thảo chưa vào Quyển ghi «Ngoài Quyển · 0 / 0 Chương có khớp»

- **Thiết kế** HTML dòng 735: nháp đếm riêng, dạng «m / x Chương có khớp · N nháp».
- **App** `SearchResults.svelte:154, 184`: «Ngoài Quyển», «1 đoạn · 0 / 0 Chương có khớp». Cùng bản thảo đó, theo Chương thì nhóm tên «Nháp». Xem nhanh đã bỏ «0 / 0» (P-E13), dòng danh sách thì chưa. Theo mã, một Quyển có cả Chương lẫn nháp khớp cũng không nói số nháp; bộ mẫu không có ca này nên chưa thấy trên màn.
- **Cách thấy lại** Nâng cao, theo Quyển, «ông Sáu», dòng cuối.
- **Đề xuất** Nhóm chỉ có nháp thì tên «Nháp», ghi «1 đoạn · 1 nháp»; nhóm lẫn thì thêm «· N nháp».
- **Phiếu đã dựng** P-E13, P-F32. Chưa thấy phiếu nào nhận.

### HD-495 · 🟡 · Tìm trong một Chương vẫn hiện dải mật độ một vạch

- **Thiết kế** HTML dòng 745: phạm vi Chương thì không có dải.
- **App** `SearchPage.svelte:1189` chỉ xét có Chương khớp hay không. Dải còn một vạch 432 × 30 px, khối cao 113 px ở 1100 (98 px ở 1440), trong khi danh sách chỉ còn 309 px.
- **Cách thấy lại** Mở Chương «Cầu Bến Gió», Ctrl+Shift+F, Nâng cao, «Trong» chọn «Chương · Cầu Bến Gió».
- **Đề xuất** Ẩn dải khi phạm vi là một Chương.
- **Phiếu đã dựng** P-E13, P-F32. Chưa thấy phiếu nào nhận.

### HD-496 · 🟡 · Tên Truyện dài: ô «Trong» chiếm gần hết hàng, danh sách chọn rộng 795 px

- **Thiết kế** HTML dòng 42: danh sách rộng tối đa 420 px, cao tối đa 340 px. Ô chọn thì B5 chỉ có `max-width: 100%` (dòng 36), nên **nên sửa cả thiết kế**.
- **App** Truyện mẫu tên 93 ký tự:
  - Chỉ cần kệ có một tên dài, danh sách đã rộng 795 px, cao 686 px, phủ gần hết màn ở 1100.
  - Chọn Truyện đó: ô rộng 711 px, cách khớp và trạng thái chỉ mục xuống hàng hai; ở 1100 bốn cấp dài bốn dòng (80 px). Tên lặp nguyên vẹn ở bốn chỗ: ô chọn, bốn cấp, câu báo, dải trạng thái.
- **Đề xuất** Danh sách theo P-F42 hàng 6c, thêm trần chiều cao 340 px. Ô chọn rộng tối đa 320 px, cắt bằng «…», đủ tên ở chú giải; bốn cấp và câu báo cắt như câu tìm dài của P-F43.
- **Phiếu đã dựng** P-F43 hàng 1, 10. Bề rộng danh sách: P-F42 hàng 6c (#1667 đang mở); phần còn lại chưa thấy phiếu nào nhận.

### HD-497 · 🟡 · Bốn chỗ nhỏ về bố cục

| Chỗ | Thiết kế | App |
|---|---|---|
| Kẻ trên hàng phân trang | HTML dòng 426: hết bề ngang cột | `ui/basic/Pagination.svelte:61`: dừng trước «Mỗi trang»; 188–610 trên 188–814 px (1440), 188–433 trên 188–638 px (1100) |
| Hàng phân trang ở 1100, Nâng cao | HTML dòng 426, 542: một hàng | trang 1 và 4 cao 41 px; trang 2 và 3 cao 60 px vì «26–50» rơi lên hàng riêng, danh sách nhảy 19 px mỗi lần sang trang |
| Xem nhanh khi không có kết quả | HTML dòng 552: chân giữ nút ↑ ↓ mờ | `SearchPreview.svelte:386, 429`: «Chọn một kết quả để xem nhanh.» dù không có gì để chọn; chân là dải trống 17 px |
| Đầu Xem nhanh ở 1100, có «Đoạn 1 / 14» | HTML dòng 435: một hàng 44 px | hai hàng, 66 px; từ 1120 px thì một hàng. Phông hẹp hơn thì vừa, nên cần xem trên Windows |

- **Đề xuất** Kẻ đặt ở cả hàng; số trang và «26–50» không gãy hàng, như đã làm với nút › ở HD-100. Không có kết quả thì bỏ câu đó và ẩn chân. Ở 1100 bớt «Mốc trong kết quả» trước khi xuống hàng.
- **Phiếu đã dựng** P-E13, P-F32. Chưa thấy phiếu nào nhận.

## Đã khớp

- **Khung:** ô tìm, nhãn khớp, nhóm Hồ sơ Wiki trước Bản thảo, Quyển thu gọn được, 5 đoạn đầu rồi «Hiện thêm»; phân trang một hàng ở 1440.
- **P-F43 trên app:** Quyển thụt dưới Truyện đang chọn, «Truyện đang mở» chỉ ghi khi đúng; đoạn kề chữ nhạt; «bản chính hiện tại» ở bốn cấp; câu «chưa tìm trong bản cũ»; dải báo chỉ mục kẹt.
- **Menu:** ô lọc ở «Trong» gõ không dấu vẫn ra; hai nhóm điều kiện có dòng mô tả; Esc đóng bảng, con trỏ về đúng nút.
- **Đích khi mở:** bốn tình huống × hai nút đúng bảng B5 mục 4.
- **Chủ đề:** năm chủ đề giữ đủ màu tô, vạch, nền chọn. Kho chỉ đọc vẫn tìm và xem được.
- **Nợ hình đã xem trên Chromium:** P-F43 khớp phần đã chốt, trừ HD-491 đến HD-493 và HD-496; dấu «⋯ Đoạn 33» chưa dựng lại được trên màn vì bộ mẫu không có đoạn cách xa, mới có ca thử. P-F32 khớp, trừ HD-495 và HD-497. Chưa xem Windows.
- **Đã có phiếu, không ghi:** đếm đủ, tải tiếp, đoạn dài, đọc «Trong» lỗi (P-G08); giữ trang và dòng khi quay lại, «Tìm trong cả Truyện» (P-F39); Hồ sơ Wiki trên kho thật (P-K19); Esc ở hộp «Ghi ý» (P-F45); tên bản thảo chưa đặt ở nút về (P-F94); F6 (P-F33).
- **Đã chốt khác thiết kế, không ghi:** không có Toàn kho, giờ chỉ mục, «2 chỗ khớp», đường về «Tìm có dấu».

## Mục cũ của màn này

- **Đã sửa (P-F43, #1676):** HD-343, HD-344, HD-345, HD-346, HD-347, HD-349. HD-344, HD-345 và phần băng điều kiện, nhãn khi ô trống của HD-346 đã thấy lại trên app; các phần còn lại xác nhận bằng bộ thử. `search-lines-keys.spec.js` và `search-story-scope.spec.js`: 29/29 ca đạt trên `main` này.
- **Còn:** HD-348 (Tương phản cao, P-F42, #1667 đang mở): dòng đang chọn vẫn chỉ khác màu viền 1 px, chấm chỉ mục vẫn rỗng; dòng khớp tên cũng vậy. HD-368 (P-F45) và HD-482 (P-F94) chưa gộp, không thử lại.
- **Đã sửa từ trước:** HD-92 đến HD-101.
