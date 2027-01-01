# Đối chiếu giao diện · Cài đặt › Dữ liệu (lượt ba) · 01/01/2027 22:11 (UTC+07:00)

- **Main** 921d3f59dd40b56c218fc347525b814ac2971efd
- **Chuẩn dùng** theo bản sao: B4 mục 1, 2, 7, 8, khung chạy thử; A19 hình 4b; P10b cho nguyên tắc chung. Canvas gốc nay là `1798811808-2416`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, bộ dữ liệu mẫu 25 Truyện. Trọng tâm là phần mới từ lượt 31/12: danh sách kho và đặt tên kho phục hồi (P-G43), lý do không dùng được thư mục kho (P-F71), dòng Xuất gói Truyện (P-A90).
  - 1440 × 900 ở Sáng, 1100 × 900 ở Tối. Tương phản cao mô phỏng bằng `forced-colors` cho khối Kho.
  - Đủ dữ liệu, kho rỗng, đang đọc, kho chỉ đọc, mất thư mục kho, đọc danh sách kho lỗi.
  - Hộp phục hồi với 3 và 5 thế hệ: chọn bản, xem lại, tên hỏng, tên trùng, chọn nơi đặt, hủy, Esc, lượt lỗi, lượt xong; rời trang, về viết và đổi kho trong lúc đang phục hồi.
  - Danh sách kho có 1, 2 và 4 kho, tên dài 113 ký tự; mở kho khác, mở chậm, mở lỗi. Năm câu hỏi của «Mở kho…», chỉ mở từ màn Chưa mở kho.
- **Cách dựng tình huống** tham số trên địa chỉ và móc `lilikanSample` của bộ mẫu, không phải lõi thật.
- **Chưa xem** Windows/WebView2 và hộp chọn thư mục thật; ba chủ đề Giấy ấm, Ngà, Đồng cỏ; bên trong màn Xuất và Nhập gói (mục soát riêng); `?sample=error` không làm phần sao lưu lỗi nên trang vẫn hiện như thường; không đi hết trang bằng Tab.
- **Tóm tắt** Lệch đáng sửa nhất: phục hồi xong lúc tác giả đã quay về viết thì hộp kết quả bật lên, chữ đang gõ mất, rồi dấu cách tự đóng hộp. 🔴 1 · 🟠 2 · 🟡 2.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/settings/` nếu không ghi khác. «B4» là `docs/thiet-ke/van-ban/B4-Cai-dat.md`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-505 · 🔴 · Phục hồi xong thì hộp bật lên giữa lúc đang viết, chữ đang gõ bị mất

- **Thiết kế** B4 dòng 236 ghi ở thẻ việc: «Bạn vẫn viết được trong lúc chạy.»; dòng 252: thẻ nằm ở góc dưới phải. B4 mục 2 vẽ hộp «Đã phục hồi» nhưng không nói khi tác giả đã sang màn khác: **nên bổ sung**.
- **App** `SettingsPage.svelte:472` mở hộp kể cả khi trang Cài đặt không còn hiện (`RestoreDialog.svelte:343`).
  - Bấm «Phục hồi», về Chương 3, gõ liền tay: «Ông Sáu chèo ghe ra giữa sông mà không nói gì, nước lên tới mép ván.» Bài chỉ còn «Ông Sáu chèoữa sông mà không nói gì, nước lên tới mép ván.» Lượt này không giữ lệnh, việc mẫu chạy khoảng một giây.
  - Hộp mở với con trỏ ở ×, nên dấu cách kế tiếp đóng luôn hộp. Tác giả có thể không kịp đọc là đã xong và kho mới nằm ở đâu.
  - Đóng hộp bằng Enter, Esc hay dấu cách thì con trỏ về `body`; chữ đầu tiên gõ sau đó cũng mất («Nước lớn.» thành «ước lớn.»).
  - Đang ở Thư viện thì hộp cũng bật lên. Đổi sang kho khác trong lúc đang phục hồi thì ngược lại: thẻ mất, không câu nào báo kết quả, kho mới chỉ lặng lẽ có trong danh sách.
- **Mức** để 🔴 vì mất chữ đang gõ, dù mỗi lần chỉ cỡ chục ký tự và chỉ xảy ra khi phục hồi.
- **Cách thấy lại** Mở một Chương, Cài đặt › Dữ liệu › «Phục hồi toàn Thư viện…» › «Tiếp» › «Phục hồi», bấm ngay «Trở lại vùng viết» rồi gõ. Muốn có thời gian thì giữ `vaultJobStatus` lượt 2.
- **Đề xuất** Chỉ mở hộp khi trang Cài đặt đang hiện. Ở màn khác thì thẻ ở góc đổi thành «Xong», có «Mở kho mới» và «Đóng», không lấy con trỏ. Thẻ còn lại sau khi đổi kho. Nên vào P-F42 Phần 2, cạnh hàng 1b và 2: phiếu có câu «không mở hộp giữa lúc đang viết», nhưng chỉ cho lượt hỏi tiến độ bị lỗi.
- **Phiếu đã dựng** P-B26, P-G43.

### HD-506 · 🟠 · Lượt phục hồi lỗi vì chỗ đặt: chọn chỗ khác xong thì bản đã chọn đổi về bản mới nhất

- **Thiết kế** B4 mục 2: thế hệ do tác giả chọn ở bước đầu, bước xem lại nhắc đúng thế hệ đó. B4 chưa vẽ đường quay lại sau lỗi.
- **App** Hộp đóng là bỏ lựa chọn và tên (`RestoreDialog.svelte:119`, `:120`).
  - Năm bản, chọn bản 09/12, đặt tên «Kho Lilikan» (trùng), bấm «Phục hồi»: báo «Thư mục này đang là của một kho khác trên máy».
  - «Chọn thư mục khác…», chọn nơi mới: hộp mở lại ở bước đầu, chọn sẵn bản **12/12**, tên về «Kho phục hồi 2026-12-12 04-44». Với ba bản cũng vậy.
- **Tác giả gặp** muốn lấy lại Chương lỡ xóa nên chọn bản cũ; bấm «Tiếp», «Phục hồi» theo đà thì được kho từ bản mới nhất, không có Chương đó. Bước xem lại có ghi ngày nên còn cơ hội nhận ra, vì vậy để 🟠.
- **Đề xuất** Giữ bản và tên đã chọn tới khi phục hồi xong hoặc tác giả tự hủy, mở lại thẳng ở bước xem lại. Tên trùng kho đã có thì báo ngay ở ô tên: hộp đã có sẵn danh sách kho (`taken`). Nên vào P-F88 hàng 1, vì cùng sửa đường quay lại sau lỗi.
- **Phiếu đã dựng** P-G43 (ca 4, 7).

### HD-507 · 🟠 · Mở một kho khác không được thì bị đưa ra ngoài, không có lối về kho đang viết

- **Thiết kế** A19 hình 4b vẽ màn này cho lúc khởi động, khi chưa có kho nào đang mở. Ca bấm «Mở» từ Cài đặt chưa được vẽ: **nên vẽ thêm**.
- **App** Đang ở «Kho Lilikan», bấm «Mở» ở «Kho cũ» mà kho đó bị giữ hoặc không có quyền đọc: cả app thay bằng màn «Chưa mở được kho», chỉ có «Mở kho khác…» và «Thử lại». Cài đặt mờ, Thư viện mất khỏi thanh bên.
  - Muốn về thì phải bấm «Mở kho khác…» rồi tự tìm thư mục kho đang viết. Dòng «Kho lần trước… Mở lại» chỉ có ở màn chưa mở kho nào (`app/src/app/VaultGate.svelte:318`).
  - Đọc mã: lõi chỉ thay phiên sau khi mở được kho mới (`src-tauri/src/vault.rs:419` đến `:424`), nên kho cũ vẫn sẵn sàng. Chưa thử trên lõi thật.
- **Cách thấy lại** Phục hồi ra một kho, đặt lỗi `vault.locked` hoặc `io.permission` cho lượt `vaultOpen` kế tiếp, bấm «Mở».
- **Đề xuất** Ở lại Cài đặt và báo lỗi tại dòng kho đó, kèm «Thử lại». Nếu giữ màn riêng thì thêm «Về kho đang viết». P-G43 ca 10 chốt dùng màn có sẵn, nhưng không nói lối về. Nên vào P-G97.
- **Phiếu đã dựng** P-G43.

### HD-508 · 🟡 · Ba câu báo lỗi nói không đúng việc đang làm

- **Thiết kế** B4 mục 8: mỗi lỗi có câu cho tác giả và một nút làm tiếp. Câu về thư mục đồng bộ viết cho lượt sao lưu; **nên thêm câu cho phục hồi**.
- **App**
  - Đặt kho mới trong OneDrive hay Dropbox: «…nên Lilikan không lưu **gói** vào đây», trong khi tác giả đang dựng kho.
  - Tên thư mục là «con» hoặc để trống: «Bỏ các ký tự \ / : * ? …», mà tên không có ký tự nào như vậy (`RestoreDialog.svelte:265`). Ngược lại, tên 300 ký tự vẫn bấm «Phục hồi» được (`vault-path.ts:36`).
  - Đọc danh sách kho lỗi `io.unreadable`: «Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.», không nói tệp nào, không có «Thử lại» (`VaultList.svelte:43`). Dễ tưởng kho đang viết bị hỏng.
- **Đề xuất** «Thư mục này đang được OneDrive hoặc Dropbox đồng bộ nên không đặt kho ở đây được.» Ô tên có câu riêng cho tên trống, tên Windows giữ riêng, tên quá dài. Danh sách ghi «Chưa đọc được danh sách kho. Kho đang mở không bị ảnh hưởng.» và luôn có «Thử lại». Nên vào P-F88.
- **Phiếu đã dựng** P-G43.

### HD-509 · 🟡 · Danh sách «Các kho trên máy này»: nút trùng tên, đường dẫn bị cắt dù còn chỗ

- **Thiết kế** B4 chưa vẽ danh sách này: **nên vẽ thêm**. Khuôn gần nhất là các dòng khác của trang: tên 14 px đậm, lùi 14 px.
- **App** Bốn kho, 1440 px.
  - Ba nút cùng tên «Mở» với trình đọc màn hình, không có tên kho.
  - Đường dẫn cắt còn 37 ký tự (`backup-text.ts:229`) trong dòng rộng 916 px: «D:\Viết\Kho phục h…26-12-11 04-44 (2)». Đường dẫn đủ chỉ có ở chú giải của tên kho, bàn phím không mở được.
  - Tiêu đề «Các kho trên máy này» 12 px, nhỏ hơn tên kho bên dưới (14 px). Chữ bắt đầu ở x 484, các dòng khác ở 486.
- **Đề xuất** Tên gọi của nút là «Mở Kho cũ», như P-F42 Phần 2 hàng 7 đã định cho «Sao lưu ngay». Chỉ cắt đường dẫn khi hết chỗ. Tiêu đề 14 px, lùi 14 px. Nên vào P-F42 Phần 2.
- **Phiếu đã dựng** P-G43.

## Đã khớp

- **Hộp phục hồi:** 3 bản dùng thẻ, 5 bản dùng danh sách thả xuống; các dòng ở bước xem lại, hai nút và thứ tự nút đúng B4 mục 2. Câu «Kho mới nằm ở Cài đặt › Dữ liệu › Kho» khác B4 là TL chốt ở P-G43. «Quay lại» giữ tên đã gõ, con trỏ về thẻ đang chọn; Esc ở cả hai bước về đúng nút mở hộp; chọn hay hủy nơi đặt thì con trỏ ở nguyên nút.
- **Danh sách kho:** kho đang mở đứng đầu và ghi «Đang mở»; kho phục hồi ghi «bản sao từ bản sao lưu»; mất thư mục thì ghi «không thấy thư mục». Tên dài xuống dòng, không tràn ở 1100 px. Hủy «Mở kho khác…» thì con trỏ ở nguyên nút.
- **Lượt phục hồi lỗi khi đang viết:** thẻ ở góc báo lỗi, không mất chữ.
- **Nhập và xuất:** ba dòng cùng khuôn B4. «Xuất gói Truyện…» mở đúng khối, con trỏ sẵn ở nút; kho chỉ đọc vẫn vào được.
- **Nợ hình:**
  - P-F71: đã xem ba lý do đồng bộ, không ở ổ trên máy, chưa có thư mục; đúng chữ của phiếu, cùng khuôn dòng «Nơi lưu cùng ổ». Chưa xem lý do đang mất khi có nơi lưu riêng.
  - P-G43: đã xem danh sách (HD-509), hàng nơi đặt và ô tên (HD-506, HD-508). Dải «Đây là bản sao» chỉ nhìn ở Thư viện, chưa soát.
  - P-A90: dòng ở Cài đặt khớp khuôn. Các chỗ trên đều còn Windows.

## Mục cũ của màn này

P-F42 vẫn sẵn sàng, chưa ai nhận, nên các mục TL đã nhận ở đó đều còn.

- **Còn, đã chạy lại:** HD-112 (bốn giây sau vẫn «Đang sao lưu»), HD-113 («phạm vi này»), HD-114 (kho chỉ đọc: không có dải báo, mờ 1 trên 48 nút), HD-116 (đang đọc: «Nơi lưu gói» ở y 511, đọc xong ở y 1770), HD-117 (26 dòng), HD-118 (lệch 45 và 84 px), HD-119 (bấm «Phục hồi» hay đóng hộp kết quả thì về `body`), HD-120 và HD-121 phần chữ, HD-353, HD-354 (phần Dựng lại), HD-355, HD-356, HD-357.
- **Còn theo phiếu, lượt này chưa chạy lại:** HD-115, HD-354 phần nối lại, HD-358.
- **Đã sửa, từng nhắc ở lượt trước:** «Dùng thư mục kho» xong con trỏ về «Đổi nơi lưu…», kho đồng bộ có lý do (P-F71).
- **TL đã nhận các mục lượt 21:11:** HD-498, 501, 502, 503 ở P-F33; HD-499, 504 ở P-F94; HD-500 ở P-F62. Đã chép vào sổ.
