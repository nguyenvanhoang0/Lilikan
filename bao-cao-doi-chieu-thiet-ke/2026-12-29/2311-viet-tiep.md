# Đối chiếu giao diện · Viết tiếp và thanh trạng thái · 29/12/2026 23:11 (UTC+07:00)

- **Main** d33dbeadefa139b05c33c8c6c1cf29ef48e88adc
- **Chuẩn dùng** theo bản sao (`1798520565-0dc5`): A24 mục 5, 6, 9; A0 (thanh trạng thái, đầu trang Thư viện); A1.1 mục 3; L3 mục 3; A1.2 #54, #96, #105. Phiên này không mở được canvas gốc.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900, Sáng và Tối, cho thẻ và thanh; các tình huống khác chủ yếu xem ở Sáng, 1440 px.
  - Thẻ: Chương, bản thảo, lỗi đọc rồi Thử lại, đang đọc, kho rỗng, kho lỗi, kho chỉ đọc.
  - Dải báo khi mở lại: đủ bảy ca của `resumeNotice`.
  - Thanh: đang sửa, đang lưu, đã lưu, lưu lỗi, sao lưu lỗi, một khung, hai khung, tab trống, tên ngắn, tên dài, kho chỉ đọc. Đã mở menu chọn mục và menu ⋯. Màn mẫu `#/p/resume`, `#/p/status-bar` xem thêm cỡ Gọn và đủ mười ba mục.
  - Bàn phím: Enter trên thẻ, Tab từ vùng viết, Enter và Esc trong menu chọn mục, Enter trên «Sao lưu lỗi».
- **Cách dựng tình huống** các ca dải báo, lưu lỗi, sao lưu lỗi dùng móc lỗi của bộ lệnh mẫu (`lilikanSample.faults`), không phải lõi thật.
- **Chưa xem** Windows/WebView2; Ngà, Đồng cỏ, Giấy ấm, Tương phản cao; Telex, VNI; lõi thật; giờ «sửa …» trên thẻ (cầu mẫu không trả revision nên thẻ thật chỉ ghi «v1»); Cần xử lý và Mục tiêu hôm nay trên thanh ở app thật; điểm ở nhánh khác.
- **Tóm tắt** Lệch đáng sửa nhất: dải báo khi mở lại không tự hết khi tác giả đã viết tiếp, cũng không có cách đóng. 🔴 0 · 🟠 4 · 🟡 5.

## Sai lệch

Đường dẫn HTML ở `docs/thiet-ke/bang/`, bản chữ ở `docs/thiet-ke/van-ban/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-68 · 🟠 · Dải báo khi mở lại ở mãi, không đóng được

- **Thiết kế** A24 mục 5 (`A24-Lenh-cua-so-phien-ban.dc.html:619`): gõ một chữ thì điểm dời và dải hết (`ban: ''`).
- **App** Viết thêm ba đoạn, đã lưu, thanh ghi «Đoạn 4 / 4», dải vẫn ghi «Đoạn đang viết lần trước không còn. Mở ở đoạn 1, chỗ gần nhất còn đúng.» Mở thêm tab trống, dải vẫn còn. Dải không có nút đóng; nó cao 36 px, cộng khe 16 px. Chỉ hết khi mở Chương khác hoặc rời Soạn thảo. `resumeCase` tính một lần lúc dựng (`app/src/app/StudioPage.svelte:274`) và không có chỗ nào xóa (`:1280`).
- **Cách thấy lại** Đặt `edResumeGet` trả `fallback: "nearest_paragraph"`, mở lại app, gõ vài đoạn, chờ lưu.
- **Đề xuất** Ẩn dải sau lần lưu đầu tiên của tài liệu vừa mở tới.
- **Phiếu đã dựng** P-E26. Chưa thấy phiếu nào nhận.

### HD-69 · 🟠 · Dải nói «đang ở Lưu trữ» nhưng không có «Xem trong Lưu trữ»

- **Thiết kế** A24 dòng 262: dải lối dự phòng có «Xem trong Lưu trữ», bấm thì mở Lưu trữ và tô hàng.
- **App** Hai ca «Bản đang viết lần trước đang ở Lưu trữ…» và «Chương đang viết lần trước đang ở Lưu trữ…» không có nút nào. `StudioPage.svelte:1281` không truyền `onarchive`. P-E26 ẩn nút tới khi P-E20 gộp, «bên gộp sau nối». Nay P-E20 đã xong, `VaultArchive.svelte:484` đã nhận `focus`, nhưng chưa ai nối. Màn mẫu `#/p/resume?case=archived` có nút.
- **Cách thấy lại** Đặt `edResumeGet` trả `point_source: "main_pane"`, `reason.code: "notfound.archived"`, mở lại app.
- **Đề xuất** Truyền `onarchive`, mở Lưu trữ với `focus` là mục vừa nêu.
- **Phiếu đã dựng** P-E26, P-E20. Tìm `onarchive`, `ResumeNotice` trong `docs/phieu` không thấy phiếu mở nào nhận.

### HD-70 · 🟠 · Tên Chương dài đẩy số tiếng, đoạn, phiên bản vào ⋯

- **Thiết kế** A0 dòng 4480, 4482: Quyền sửa dùng tên ngắn của tài liệu (`docShort`); Số tiếng, Vị trí đoạn, Phiên bản bật sẵn và thấy ngay trên thanh.
- **App** Mục Quyền sửa ghi đủ tên Chương **hai lần** khi tab chưa đổi tên: «✎ Quyền sửa: Đêm nước rút trên bến phà cũ · Đêm nước rút trên bến phà cũ». Không mục nào co hay cắt chữ, và mục đứng trước giữ chỗ trước (`StatusItem.svelte` `white-space: nowrap`, `status.ts` `fitCount`). Số đo khi có hai khung, hai tab:

  | Tên Chương | Quyền sửa | Bản chính | 1440 px | 1100 px |
  |---|---|---|---|---|
  | «Cầu Bến Gió» | 256 px | 170 px | đủ mục | đủ mục |
  | «Đêm nước rút trên bến phà cũ» | 460 px | 272 px | đủ mục | chỉ còn Quyền sửa |
  | 63 chữ cái | 854 px | 470 px | chỉ còn Quyền sửa | mọi mục vào ⋯ |

- **Cách thấy lại** Hai Chương, bố cục Hai cột, thêm một tab, thu cửa sổ còn 1100 px.
- **Đề xuất** Tên tab trùng tên tài liệu thì chỉ ghi một lần; tên dài cắt bằng dấu ba chấm, tên đủ ở chú giải; Số tiếng vào ⋯ sau cùng.
- **Phiếu đã dựng** P-B76, P-E26.

### HD-71 · 🟠 · Thanh trạng thái chỉ có ở Soạn thảo

- **Thiết kế** A0 dòng 2301 đặt thanh ở vỏ app, dòng 4476 và 4494–4497 có nội dung riêng cho từng trang. A1.1 mục 3 (dòng 74, 78): trang khác ghi «Mọi thay đổi đã lưu», kèm ngữ cảnh trang (Thư viện: số Truyện, bản thảo; Tìm kiếm: giờ chỉ mục; Cài đặt: số mục khác mặc định). A1.2 #54: thanh luôn đứng yên.
- **App** Thư viện, trang Truyện, Tìm kiếm, Cài đặt: không có thanh (0 phần tử `[data-status-bar]`). `StudioStatus` chỉ gắn ở `StudioPage.svelte:1369`. `StatusBar` đã có sẵn trạng thái «không viết» nhưng app thật không dùng.
- **Cách thấy lại** Mở `#/library`, `#/search`, `#/settings`.
- **Đề xuất** TL chọn. P-E26 chỉ nhận thanh cho Soạn thảo, P-E94 báo lỗi sao lưu ở Thư viện bằng dòng nhắc. Nếu coi vậy là đủ thì nên sửa thiết kế A0, A1.1; nếu không, cần một phiếu đưa thanh ra vỏ app.
- **Phiếu đã dựng** P-E26.

### HD-72 · 🟡 · Mục trên thanh không dẫn tới đâu; trong ⋯ thì trông như bấm được

- **Thiết kế** A1.1 dòng 66: mỗi ô là nút dẫn tới nơi xử lý. A0 dòng 4482, 4484, 4485: Số tiếng mở Kiểm tra, Vị trí đoạn mở Mục lục, Phiên bản mở cột Phiên bản.
- **App** Chỉ Cần xử lý và Lần sao lưu là nút (`StudioStatus.svelte:216`). P-E26 đã ghi lý do: chưa có nơi mở tới. Phần chưa ai nhận: P-E25 (cột Phiên bản) và P-E27 (Kiểm tra) không nhắc tới việc nối từ thanh. Ngoài ra, khi bị dồn vào ⋯, chính các mục chữ đó thành dòng menu bấm được; bấm «Đoạn 1 / 1» thì menu đóng, không có gì xảy ra (`StatusBar.svelte:223–225`).
- **Cách thấy lại** Làm như HD-70 rồi bấm một dòng trong ⋯.
- **Đề xuất** Thêm một dòng vào P-E25 và P-E27: cột có rồi thì nối mục trên thanh. Trong ⋯, mục không có việc để làm thì để mờ hoặc chỉ là chữ.
- **Phiếu đã dựng** P-E26.

### HD-73 · 🟡 · Đang chờ, lỗi và ổn chỉ khác nhau ở màu chấm

- **Thiết kế** A1.1 dòng 81 và A0 dòng 54–57: chấm tròn đặc là ổn, vòng rỗng viền 2 px là đang chờ, ô vuông bo 2 px kèm chữ đậm 600 là lỗi.
- **App** Cả ba là chấm tròn đặc 8 px, bo 999 px; lưu lỗi và sao lưu lỗi đều chữ 400 (riêng nút «Thử lại» 600). `StatusItem.svelte:67`, `StatusBar.svelte:304`. Chữ vẫn nói đúng trạng thái nên không gây hiểu sai.
- **Cách thấy lại** `#/p/status-bar?save=saving`, `?save=error`, `?backup=error`.
- **Đề xuất** Làm đúng ba hình của A1.1.
- **Phiếu đã dựng** P-B76.

### HD-74 · 🟡 · Thanh không chạy hết bề ngang, hở 16 px với khung viết

- **Thiết kế** A0 dòng 38, 46, 2301: thanh là phần cuối của vùng bên cạnh thanh điều hướng, sát hai mép và sát trang.
- **App** Ở 1440 px vùng trang rộng 1287 px nhưng thanh rộng 1223 px, hở 32 px mỗi bên; phía trên hở 16 px. Do lề của `.content` và khe của `.studio`. Màn mẫu `#/p/status-bar` thì sát mép.
- **Cách thấy lại** Mở một Chương, nhìn hai đầu thanh.
- **Đề xuất** Kéo thanh ra hết vùng trang; làm cùng lúc với P-F01 (tờ giấy và nền bàn) vì cùng chỗ bố cục.
- **Phiếu đã dựng** P-E26.

### HD-75 · 🟡 · Thẻ Viết tiếp lỗi đọc: bấm «Thử lại» xong focus về `body`

- **Thiết kế** cùng quy tắc với HD-33, HD-55 mà TL đã nhận: phần tử giữ focus mất đi thì focus tới chỗ thay nó.
- **App** Thẻ hiện lại đúng, nhưng focus rơi về `body`, cả khi bấm chuột lẫn Enter (`app/src/app/LiveResumeCard.svelte:120–121`).
- **Cách thấy lại** Cho `edResumeGet` trả `db.busy` một lần khi về Thư viện, bấm «Thử lại».
- **Đề xuất** Đưa focus tới nút «Viết tiếp» của thẻ. P-E70 và P-E73 đều sửa tệp này, gộp vào một trong hai.
- **Phiếu đã dựng** P-E26.

### HD-76 · 🟡 · Không đổi được cỡ và chỗ đứng của thanh; chưa phiếu nào nhận

- **Thiết kế** A0 dòng 4591, 4592: Cài đặt › Giao diện có «Thanh trạng thái» (Dưới, Trên, Ẩn, hiện khi có lỗi) và «Cỡ thanh trạng thái» (Gọn 26 px, Vừa 34 px).
- **App** Cài đặt › Giao diện chỉ có bốn dòng: Chủ đề, Thanh cuộn, Số mục mỗi trang, Mục trên thanh trạng thái. `StatusBar` đã nhận `size` và `hidden`, `StudioStatus` không truyền. P-E03 để phần này ngoài miền vì danh mục chưa có khóa thiết lập, từ đó chưa có phiếu.
- **Cách thấy lại** Mở `#/settings`.
- **Đề xuất** Một phiếu nhỏ thêm khóa cho cỡ và «Ẩn, hiện khi có lỗi», hoặc ghi rõ để sau V0.
- **Phiếu đã dựng** P-B76, P-B77, P-E03.

## Đã khớp

- **Thẻ:** nhãn, tên Truyện › Chương, bản, một nút chính; Enter mở đúng Chương và con trỏ ở vùng viết; hai chủ đề, hai cỡ không tràn. Phần đã có phiếu, không ghi lại: đưa «Viết tiếp» lên đầu trang (P-E73), câu khi máy chưa có điểm và tên bản thảo (P-E70), trang nhảy khi thẻ về (P-E79; đo được «Truyện» tụt 114 px).
- **Dải báo:** bảy ca đúng câu của P-B76 và P-E26; nền, viền và biểu tượng đúng A24 `.ban.info`. Chữ 12,5 px (A24 13 px), bo 8 px (A24 10 px) theo token có sẵn.
- **Thanh:** cao 34 px, chữ 12,5 px (Vừa); 26 px ở màn mẫu cỡ Gọn; thứ tự mục, chữ, mục bật sẵn đúng A0; Thử lại và Sao lưu lỗi luôn thấy; Enter ở Sao lưu lỗi mở Cài đặt › Dữ liệu.
- **Menu chọn mục:** mười mục, dấu ✓ đúng; Esc trả focus về nút; kho chỉ đọc vẫn xem được.
- **Mở nhanh:** dòng đầu là «Viết tiếp · Chương 4 · Hai», đúng A1.2 #105.
- **Nợ hình đã xem:** P-E26: thanh một khung, nhiều khung, lưu lỗi, sao lưu lỗi, thẻ ở Sáng, Tối; dải báo ở Sáng, Tối, chỉ 1440 px (lệch HD-68 đến HD-70, HD-73, HD-74). P-B76: thẻ, thanh hai cỡ ở Sáng. Còn chưa xem: bốn chủ đề kia, Tương phản cao, Windows.

## Ngoài màn này

- Chân trang giấy của Chương vừa tạo ghi «3 / 2 chương», «4 / 3 chương» (`StudioPage.svelte:543–549`), mở lại app vẫn vậy. Mới thấy trên dữ liệu mẫu, chưa rõ do app hay do bộ mẫu; để lượt sau của màn «Soạn thảo: vùng viết» xem.

## Mục cũ của màn này

Không có. Đây là lần soát đầu.
