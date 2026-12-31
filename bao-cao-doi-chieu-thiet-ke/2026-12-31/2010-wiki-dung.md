# Đối chiếu giao diện · Wiki: đổi tên, gộp, nơi dùng · 31/12/2026 20:10 (UTC+07:00)

- **Main** 35d4586c802ab594d67c65b314b08b9c70f8753b
- **Chuẩn dùng** theo bản sao, không mở canvas gốc: F7 mục 3, 5; A20 mục 2, 7, 10; A26 bảng nguồn việc; A11.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Lượt hai. Hộp Gộp nay nằm ở trang hồ sơ thật (P-E30), nên lượt này xem chủ yếu ở `#/p/wiki-profile`, và mở lại màn mẫu `#/p/wiki-usage`.
  - 1440 × 900, 1100 × 900, 1100 × 600; Sáng và Tối.
  - Hộp Gộp: chọn, đổi bên, mở từng nhóm, hỏi lần hai, đang đếm, kho bận, hai hồ sơ đã đổi, chưa có hồ sơ nào khác, tên dài, hồ sơ trùng tên, hai hồ sơ có quan hệ với nhau. Gộp xong từ cả hai phía, gộp hai lượt liền, mở lại hồ sơ đã bị gộp, kết quả có mục cần xem lại.
  - Menu ⋯ khi bình thường, chỉ đọc, ở Lưu trữ. Màn mẫu: trang, ba hộp, mọi mục ở ô Tình huống.
  - Enter, mũi tên, Tab, Esc, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; gõ Telex thật; lõi thật (số chỗ dùng, quan hệ, mục cần xem lại đều đặt ở cầu mẫu); chủ đề Ngà, Đồng cỏ, Giấy ấm và Tương phản cao.
- **Tóm tắt** Lệch đáng sửa nhất: gộp hai hồ sơ trùng tên thì hộp không cho biết đang giữ hồ sơ nào. 🔴 0 · 🟠 3 · 🟡 1.

## Sai lệch

Số dòng của F7, A20, A26, A11 là bản chữ ở `docs/thiet-ke/van-ban/`; ghi «HTML» là tệp ở `docs/thiet-ke/bang/`. Tệp app nằm ở `app/src/lib/features/wiki-browse/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

### HD-391 · 🟠 · Hai hồ sơ trùng tên: không biết đang chọn hồ sơ nào, giữ hồ sơ nào

- **Thiết kế** A26 dòng 274 lấy đúng ca này làm ví dụ: «Hai hồ sơ cùng tên Ông Sáu», nút «So hồ sơ», mở hộp Gộp. F7 HTML dòng 1116: mỗi bên là một thẻ có tên, dòng mô tả, «… trường · … liên kết» và vai «Đích · giữ ID» hoặc «Bị gộp · thành bí danh».
- **App** Ba hồ sơ tên «Ông Sáu», tóm tắt khác nhau, mở hộp từ hồ sơ «Người giữ đò»:
  - Hai dòng để chọn giống hệt nhau: «Ông Sáu / Nhân vật · Mùa gió chướng» (`MergeDialog.svelte:62`).
  - Chọn xong: «Giữ «Ông Sáu». «Ông Sáu» thành bí danh.», nút «Gộp vào «Ông Sáu»». «Đổi bên giữ lại» đổi xong vẫn đúng câu đó, chỉ con số chuyển từ 2 thành 9 chỗ.
  - App tự giữ hồ sơ kia vì nó có nhiều chỗ dùng hơn. Gộp xong, trang chuyển sang hồ sơ «Chủ quán nước»; thông báo là «Đã gộp «Ông Sáu» vào «Ông Sáu»».
- **Hại** Trùng tên là một lý do chính để gộp, và đúng ca đó thì hộp không giúp chọn. Gộp nhầm chỉ biết sau khi xong; Hoàn tác được.
- **Đề xuất** Mỗi dòng chọn và mỗi bên trong hộp thêm một dấu để phân biệt: tóm tắt, không có thì số trường và số chỗ dùng (`wiki_merge_preview` đã trả cho từng bên). Ghi «hồ sơ đang mở» ở bên đang mở. Nên vào P-K22, vì phiếu đó sửa tiếp hộp này. P-F54 hàng 21 đã nhận cùng lỗi ở hộp chọn hồ sơ cho trường (HD-385), nên dùng chung một cách.
- **Phiếu đã dựng** P-E30.

### HD-392 · 🟠 · Bước hỏi lần hai hiểu ngược dấu «có quan hệ với nhau»

- **Thiết kế** F7 dòng 197: cùng có mặt ở một cảnh hoặc có quan hệ với nhau «kéo điểm xuống mạnh vì đó là dấu hiệu hai người khác nhau». Cặp mẫu ở F7 dòng 92 là Ông Sáu và Sáu Bé, quan hệ «anh em»: dải báo hiện ngay khi chọn, nút là «Vẫn gộp…», phải xác nhận lần hai.
- **App** Thử đúng cặp đó, có một quan hệ nối thẳng: không dải báo, bấm một lần là gộp. App chỉ hỏi lại khi hai hồ sơ **không** có quan hệ và không chung từ nào trong tên (`MergeDialog.svelte:143`), và nêu «không có quan hệ với nhau» làm lý do nghi ngờ.

  | Cặp | App | Theo F7 |
  |---|---|---|
  | có quan hệ, tên chung một từ | gộp ngay | hỏi lại |
  | có quan hệ, tên không chung từ | gộp ngay | hỏi lại |
  | không quan hệ, tên không chung từ | hỏi lại | tên không khớp là lý do; «không có quan hệ» thì không |

- **Hại** Hai anh em, cha con là cặp dễ gộp nhầm nhất, và là cặp app không hỏi.
- **Đề xuất** Có quan hệ nối thẳng thì hỏi lại, kèm tên quan hệ: ««Ông Sáu» và «Sáu Bé» có quan hệ với nhau nên có thể là hai người.». Giữ lý do «tên không chung từ nào», bỏ lý do «không có quan hệ». Hiện dải ngay khi chọn, không đợi bấm. Dữ liệu đã có (`unrelated`).
- **Cần TL quyết** App làm đúng P-E30 ca 13, nên phải sửa ca đó trước. Ca này không nằm ở bảng Chỗ lệch của phiếu, còn HD-167 đề xuất hỏi khi **có** quan hệ, nên nhiều khả năng ca 13 viết ngược chứ không phải cố ý.
- **Phiếu đã dựng** P-E30.

### HD-393 · 🟠 · «Cần xem lại» hiện khoảng 8 giây rồi mất, không ở đâu giữ lại

- **Thiết kế** F7 dòng 147: chỗ vướng sau khi gộp «vào Cần đối chiếu». A26 dòng 279 có nguồn việc «gộp hồ sơ (A20)» ở Cần xử lý, với nút «Xem chỗ trỏ».
- **App** Cho kết quả gộp có một quan hệ và một mệnh đề cần xem: thông báo ghi «Đã gộp … Cần xem lại: 1 quan hệ, 1 mệnh đề.», chỉ có nút «Hoàn tác» (`merge.ts:227`). Sau 8,4 giây thông báo tắt. Trang hồ sơ và dòng «Đã gộp «Ông lái đò» · Hoàn tác» không nhắc gì, mở lại trang cũng không.
- **Phần lõi** Đọc mã, chưa chạy thử: danh sách này chỉ nằm trong nhật ký gộp (`m02_wiki/lifecycle.rs:266`). Phần gộp của Quan hệ, Mệnh đề không mở việc ở Cần xử lý, và `danh_muc_ma.toml` chưa có loại việc cho lượt gộp.
- **Hại** App báo có chỗ sai cần xem mà không chỉ chỗ nào. Quay đi vài giây là không còn biết.
- **Chưa phiếu nào nhận** Đã tìm ở P-F67, P-G37, P-G50, P-K12, P-K22.
- **Đề xuất** Mỗi chỗ thành một việc ở Cần xử lý, tự đóng khi hoàn tác; thông báo có nút «Xem». Nếu chưa làm kịp thì ít nhất để số này lại ở dòng «Đã gộp …».
- **Phiếu đã dựng** P-E30, P-K12.

### HD-394 · 🟡 · Hộp Gộp: bốn lúc con trỏ về sai chỗ

- **Thiết kế** A20 dòng 279: gộp xong «Focus tiêu đề hồ sơ giữ lại». A11 dòng 98: bàn phím đầy đủ, con trỏ không ra ngoài cửa sổ.
- **App**

  | Lúc | Con trỏ ở |
  |---|---|
  | Gộp xong, hồ sơ đang mở là bên giữ | nút ⋯; mở từ bên bị gộp thì đúng, vào tên hồ sơ |
  | «Đổi bên giữ lại» khi lượt đếm chưa trả về ngay | `body`, đếm xong vẫn ở `body` |
  | Bấm Gộp mà hai hồ sơ đã đổi | `body`, không vào «Xem trước lại» |
  | Bấm «Xem trước lại» xong | `body` |

  Tab lần kế vào «Hủy», Esc vẫn đóng được hộp. Nguyên nhân: nút đang giữ con trỏ bị khóa hoặc bị gỡ (`MergeDialog.svelte:208`, `:158`, `:279`).
- **Đề xuất** Đổi bên xong giữ ở nút đó; đã đổi thì vào «Xem trước lại»; xem lại xong về ô chọn; gộp xong luôn vào tên hồ sơ. P-K22 Phần 2 hàng 8 mới nhận riêng nút «Thử lại» (HD-380), thêm bốn lúc này vào cùng hàng.
- **Phiếu đã dựng** P-E30.

## Lưu ý về màn mẫu

`#/p/wiki-usage` còn hộp Gộp cũ («Gộp vào đây», không đổi bên), khác hẳn hộp thật. Danh mục soát (`cong-cu/ra_soat.toml`, mục `wiki-dung`) vẫn chỉ vào màn mẫu này. Nên trỏ sang `#/p/wiki-profile` và các tệp `Merge*.svelte`, `merge.ts` ở `wiki-browse/`. Màn mẫu còn giữ thẻ «Đang được dùng» cho P-G50, xong phiếu đó thì có thể bỏ.

## Đã khớp

- **Lối vào, số bước:** ⋯ › «Gộp với hồ sơ khác…» › chọn › gộp, đúng 4 thao tác của A20 dòng 359. Đi hết được bằng bàn phím.
- **Chiều gộp:** nêu bên giữ và bên thành bí danh, chọn sẵn bên nhiều dữ liệu, đổi bên thì mọi số tính lại; tên khác nhau thì đọc hiểu ngay.
- **Nhóm chỗ dùng:** thứ tự như A20; nhóm trống mờ và không mở được; mở ra thì nói phần đó đi đâu.
- **Hộp:** rộng 560 px, con trỏ vào «Hủy»; cao 600 px vẫn thấy hai nút và dải hỏi lần hai; tên 104 ký tự không làm cuộn ngang. Dải hỏi lần hai màu đỏ, đúng F7 (`--errBg`).
- **Đang đếm, kho bận, đã đổi:** nút Gộp khóa ở cả ba lúc; Thử lại giữ đúng chiều đang chọn.
- **Sau khi gộp:** tên cũ thành «Ông lái đò (đã gộp)» ở Tên gọi khác; mở hồ sơ cũ thì có «Mở Ông Sáu»; lượt cũ hơn nêu lượt phải hoàn tác trước.
- **Màn mẫu:** trang, hộp Đổi tên, Lưu trữ như lượt 30/12; mã chỉ đổi phần khóa nút lúc đang đếm.
- **Nợ hình P-E30** (#1568): đã xem hộp Gộp và dòng «Đã gộp … · Hoàn tác» ở Sáng, Tối trên Chromium; khớp, trừ các mục trên. Bốn chủ đề còn lại, Tương phản cao và WebView2 chưa xem.
- **Đã chốt khác thiết kế, không ghi:** không hiện điểm độ khớp; không chọn sẵn hồ sơ (P-E30).
- **Đã có phiếu, không ghi:** «3 trường ở lại hồ sơ cũ» trong khi hồ sơ cũ không mở xem được nữa, chỉ lấy lại bằng Hoàn tác (P-K22); danh sách từng chỗ dùng (P-G50); hồ sơ khác nhãn vẫn chọn được (HD-379).

## Mục cũ của màn này

- **HD-164** còn, chờ P-K22.
- **HD-165, HD-166** đã sửa 31/12 (P-E30), xem lại trên màn thật.
- **HD-167** sửa một phần: đã hỏi lần hai kèm lý do, nhưng hiểu ngược dấu quan hệ (HD-392).
- **HD-168** sửa một phần: mở được từng nhóm; từng chỗ dùng ở P-G50.
- **HD-169** đã sửa 31/12: ở Lưu trữ thì ⋯ không còn Gộp, các lệnh sửa mờ, chỉ «Khôi phục» bấm được.
