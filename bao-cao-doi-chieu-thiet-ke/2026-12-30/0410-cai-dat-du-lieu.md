# Đối chiếu giao diện · Cài đặt › Dữ liệu · 30/12/2026 04:10 (UTC+07:00)

- **Main** 7516190dccf65a7f0afc7cf5d1f4bed4fcd7959d
- **Chuẩn dùng** theo bản sao: B4 toàn bảng (trừ mục 3 đến 6), A1.1, A1.2, A22; P10b cho nguyên tắc chung. Lượt này không mở canvas gốc.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, bộ dữ liệu mẫu có 25 Truyện:
  - 1440 × 900 và 1100 × 900; đo thêm 1300 × 900. Ảnh ở Sáng, Tối, Ngà; đo màu thẻ lỗi ở Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối.
  - Sao lưu: chờ, đang chạy, xong, lỗi, chưa có gói nào. Kho rỗng, đang tải, lỗi đọc, kho chỉ đọc, mất thư mục kho.
  - Đổi nơi lưu (được và bị từ chối vì OneDrive). Phục hồi ba bước với 3 gói, bước chọn với 5 gói, gói hỏng, chưa có gói. Thẻ việc nền: thu gọn, mở lại, đóng.
  - Tab hết một vòng, Enter, Esc, chỗ con trỏ về khi đóng hộp và đóng thẻ.
- **Chưa xem** Windows/WebView2 và lệnh thật của lõi; Tương phản cao; nút Hủy; lưu công tắc nhật ký bị lỗi; hộp nối lại, dựng lại thư mục kho (B4 mục 3, thuộc màn Chưa mở kho); màn Xuất Markdown bên trong (B4 mục 6); Nhập gói (B4 mục 4, 5: P-E28).
- **Tóm tắt** Lệch đáng sửa nhất: thu gọn thẻ việc nền thì app ghi «Đang sao lưu» mãi, kể cả khi lượt đó đã lỗi. 🔴 1 · 🟠 6 · 🟡 3.

## Sai lệch

«B4», «A1.1», «A22» là bản chữ ở `docs/thiet-ke/van-ban/`; «B4 HTML» là `docs/thiet-ke/bang/B4-Cai-dat.dc.html`. Tệp app là `app/src/lib/features/settings/SettingsPage.svelte` nếu không ghi khác. Mọi mục đều thấy ở hai lần mở màn.

### HD-112 · 🔴 · Thu gọn thẻ việc nền thì trạng thái đứng yên: lượt sao lưu đã lỗi vẫn ghi «Đang sao lưu»

- **Thiết kế** B4 mục 7: thẻ «thu gọn được thành một ô trên thanh trạng thái». B4 HTML dòng 377, 405–409: ô đó đổi theo trạng thái, kể cả «Sao lưu lỗi · ổ đích đầy».
- **App** Dòng 400: thu gọn là ngừng hỏi tiến độ, nên không gì trên màn đổi nữa.
  - Lượt xong sau khoảng 1 giây. Chín giây sau, thẻ và dòng «Mùa gió chướng» vẫn ghi «Đang sao lưu», giờ gói vẫn là giờ cũ, mọi nút «Sao lưu ngay» vẫn mờ.
  - Lượt **lỗi**: sáu giây sau vẫn ghi «Đang sao lưu». Sang Thư viện, ô góc dưới chỉ ghi «Sao lưu · <tên Truyện>», không báo lỗi. Phải quay lại Cài đặt hoặc mở lại thẻ mới thấy.
- **Hại** Tác giả thu gọn thẻ để viết tiếp, tin là đang sao lưu, trong khi không có bản nào.
- **Cách thấy lại** `?backup-failure=1&backup-picker=local-other`, bấm «Sao lưu ngay» ở Truyện thứ hai, bấm «–» ngay, chờ sáu giây.
- **Đề xuất** Thu gọn thì vẫn hỏi, có thể thưa hơn. Xong hoặc lỗi thì ô đổi chữ và dấu; lỗi thì tự mở lại thẻ hoặc ghi chữ đỏ.
- **Phiếu đã dựng** P-B26 mục (e) chốt chỉ hỏi khi thẻ đang hiện, và hai ca thử đang giữ điều đó (`backup-settings.spec.js:266`, `backup-b28.spec.js:415`). Chốt đó nhằm bớt lượt gọi, không nói tới hậu quả này, nên TL cần xem lại. P-E94 báo lượt nền vừa xong cho Soạn thảo, chưa kể thẻ thu gọn.

### HD-113 · 🟠 · Thẻ sao lưu không nói đang nói về Truyện nào

- **Thiết kế** B4 HTML dòng 406–407: «**Mùa gió chướng** có thay đổi sau gói gần nhất», «Đang tạo gói mới cho **Mùa gió chướng**».
- **App** Dòng 122–127 lấy phạm vi đầu tiên đang chạy, lỗi hoặc chờ, nhưng câu chỉ ghi «phạm vi này». Nút «Sao lưu ngay» và «Thử lại» trên thẻ cũng chạy cho phạm vi ẩn đó.
- **Hại** Ổ đầy, bấm «Thử lại», sao lưu xong. Thẻ đổi ngay thành «Chờ sao lưu · Chưa có gói hoàn chỉnh cho phạm vi này» vì đã nhảy sang Truyện kế, nên trông như lần thử lại không được.
- **Đề xuất** Thêm tên phạm vi vào cả bốn câu. Nhiều Truyện cùng chờ thì ghi số, ví dụ «24 Truyện chờ sao lưu».
- **Phiếu đã dựng** P-B26, P-E16. P-E94 trả thêm tên phạm vi lỗi nhưng không đổi câu của thẻ.

### HD-114 · 🟠 · Kho chỉ đọc: không có dải báo, mọi nút vẫn bấm được

- **Thiết kế** A1.1 dòng 169: có dải «Kho đang mở chỉ đọc…», nút ghi mờ đi. A22 dòng 312 cũng vậy cho Cài đặt.
- **App** `?vault=read-only`: không có chữ «chỉ đọc» nào, 0 nút mờ trên 32. Nhóm Giao diện của cùng trang thì có dải. `SettingsPage` không nhận trạng thái này từ `App.svelte:1354`.
- **Hại** Lõi từ chối «Sao lưu ngay» bằng `vault.read_only` (`src-tauri/src/backup/manual.rs:77`, đọc mã), nên tác giả chỉ biết sau khi bấm. Cầu mẫu lại cho sao lưu xong, nên bộ thử không thấy lỗi.
- **Đề xuất** Thêm dải, làm mờ «Sao lưu ngay», «Đổi nơi lưu…» và công tắc nhật ký. TL chốt riêng «Phục hồi», vì việc đó tạo kho mới. Cho cầu mẫu từ chối như lõi.
- **Phiếu đã dựng** P-B26, P-B28. P-F33 để nhóm Dữ liệu ngoài miền. Chưa thấy phiếu nào nhận.

### HD-115 · 🟠 · Đọc trạng thái sao lưu lỗi: đóng hộp xong thì mất cả thẻ và bảng, không có «Thử lại»

- **Thiết kế** B4 mục 1: thẻ luôn có, lỗi thì nêu lý do và có «Thử lại». A1.1 dòng 170: đọc chưa được vì kho bận thì có «Thử lại» ngay tại chỗ.
- **App** Dòng 226, 610: lỗi chỉ hiện trong hộp. Esc xong thì khối Sao lưu không còn thẻ, bảng hay câu lỗi; thanh dưới chỉ ghi «Mọi thay đổi đã lưu».
- **Ghi chú** Lỗi `io.permission` khi **đọc** thì hộp chỉ có «Chọn thư mục khác…», không có cách đọc lại nơi cũ.
- **Hại** Ổ sao lưu rút ra một lúc thì màn trông như app không có phần theo dõi sao lưu.
- **Cách thấy lại** Cho `vaultBackupList` lỗi bằng móc `lilikanSample.faults`, nhấn Esc.
- **Đề xuất** Giữ thẻ ở chỗ cũ, ghi «Chưa đọc được trạng thái sao lưu», lý do và «Thử lại»; bỏ hộp lúc mới mở trang.
- **Phiếu đã dựng** P-B26, P-B28. P-E75 cho lõi trả trạng thái lỗi khi nơi lưu không đọc được, tức sửa một phần nguyên nhân; chưa nói tới các lỗi còn lại.

### HD-116 · 🟠 · Đang đọc: không có dấu đang tải, rồi cả trang nhảy xuống 1.273 px

- **Thiết kế** A1.1 dòng 166: đang tải thì có 3–5 hàng chờ, giữ tiêu đề cột, có `aria-busy`. B4 HTML dòng 361–364: thẻ và bảng đứng trước «Nơi lưu gói».
- **App** Khi `vaultBackupList` chưa trả, chỗ của thẻ và bảng trống, không có `aria-busy`, thanh dưới ghi «Mọi thay đổi đã lưu». Đọc xong thì «Nơi lưu gói» nhảy từ y 388 xuống y 1661.
- **Hại** Màn gọi một lệnh cho mỗi phạm vi (26 lượt ở bộ mẫu) và chờ đủ mới hiện. Tác giả đang nhắm «Đổi nơi lưu…» thì nút chạy khỏi tay.
- **Đề xuất** Hiện sẵn khung thẻ và vài hàng chờ, có `aria-busy`. Cách ở HD-117 làm hết phần nhảy trang.
- **Phiếu đã dựng** P-B26. P-E79 sửa dấu đang tải ở nơi khác, không kể Cài đặt.

### HD-117 · 🟠 · Bảng liệt kê mọi Truyện, đẩy «Nơi lưu gói», «Phục hồi», «Xuất Markdown» xuống cuối trang

- **Thiết kế** B4 HTML dòng 413–418 chỉ vẽ 4 dòng, không nói khi có nhiều Truyện. A1.1 dòng 168: nhiều dữ liệu thì 24 mục mỗi trang.
- **App** 25 Truyện là 26 dòng: trang cao 2.132 px trong vùng nhìn 834 px, «Nơi lưu gói» ở y 1661, «Phục hồi» ở y 1862. Từ thẻ sao lưu phải Tab qua 26 nút giống nhau mới tới «Đổi nơi lưu…», và các nút đọc lên đều là «Sao lưu ngay», không kèm tên Truyện.
- **Đề xuất** **Nên sửa thiết kế B4 trước:** 24 mục mỗi trang vẫn đẩy các mục dưới đi xa. Hiện «Toàn Thư viện», các Truyện đang lỗi hoặc chờ (tối đa năm), rồi «Xem cả 25 Truyện». Hoặc đưa «Nơi lưu gói» và «Phục hồi» lên trước bảng. Tên gọi của nút thêm tên Truyện.
- **Phiếu đã dựng** P-B26. Chưa thấy phiếu nào nhận.

### HD-118 · 🟠 · Cửa sổ 1.100 px: tiêu đề cột lệch khỏi dữ liệu

- **Thiết kế** B4 HTML `.brow`: tiêu đề và dòng dùng cùng một lưới cột.
- **App** Dòng 1289–1294: dưới 1.080 px cột cuối là `auto`. Mỗi dòng là một lưới riêng, tiêu đề không có nút nên cột đó rộng 0.

| Cột | Tiêu đề, x | Dữ liệu, x | Lệch |
|---|---|---|---|
| Gói hoàn chỉnh gần nhất | 694 | 649 | 45 px |
| Trạng thái | 875 | 792 | 83 px |

- **Cách thấy lại** Mở ở 1100 × 900. Ở 1.300 và 1.440 px thì khớp.
- **Đề xuất** Cho cột cuối bề rộng cố định như ở cửa sổ rộng (130 px), hoặc dùng `subgrid`.
- **Phiếu đã dựng** P-B26, P-E16.

### HD-119 · 🟡 · Sao lưu, đóng thẻ, phục hồi xong thì con trỏ về `body`

- **Thiết kế** A11 dòng 98: đóng thì trả focus về nút đã mở.
- **App** Đi bằng bàn phím, con trỏ rơi về `body` ở bốn chỗ: bấm «Sao lưu ngay» (nút tự mờ khi chạy), «Đóng» ở thẻ việc nền, «Thử lại» ở thẻ sao lưu, và đóng hộp «Đã phục hồi». Bước «Xem lại trước khi phục hồi» đặt con trỏ vào bảng thông tin với viền đen mặc định của trình duyệt, không phải màu vòng focus của app.
- **Đã đúng** Esc ở hộp chọn gói, hộp lỗi nơi lưu và khi thu gọn thẻ.
- **Đề xuất** Nút đang chạy dùng `aria-disabled` để giữ con trỏ; đóng thẻ, đóng hộp thì về nút đã mở.
- **Phiếu đã dựng** P-B26, P-E17.

### HD-120 · 🟡 · Ba mục của nhóm Dữ liệu chưa phiếu nào nhận, cột trái đã hứa sẵn

- **Thiết kế** B4 HTML dòng 356, A22 dòng 375: tab «Hoạt động trên máy», «Chỉ mục tìm kiếm», «Thống kê sử dụng». B4 HTML dòng 358: nút «Mở thư mục kho».
- **App** Chỉ có một tab «Kho và sao lưu». Dòng phụ ở cột trái ghi «Sao lưu, nhập, xuất, **hoạt động**» (`settings-general/vi.json:39`), trong khi nhóm chưa có «nhập» và «hoạt động».
- **Ghi chú** Nhập gói đã có P-E28, chuyển kho có P-A93. Nhập .docx, .md, .txt đang chờ chủ dự án (Kế hoạch đợt 5 và 6, mục 4). P-B26 ẩn «Mở thư mục kho» ở v0 vì chưa có lệnh. Các phiếu tìm kiếm đều để nút dựng lại chỉ mục ngoài miền.
- **Đề xuất** TL chốt mục nào thuộc bản đầu. Trong lúc chờ, đổi dòng phụ thành «Kho, sao lưu, xuất», và cân nhắc bỏ thanh tab khi chỉ có một tab.
- **Phiếu đã dựng** P-B26, P-E03.

### HD-121 · 🟡 · Chữ và số đo lệch nhỏ

| Chỗ | Thiết kế (B4 HTML) | App |
|---|---|---|
| Ô sao lưu ở thanh dưới, khi đủ gói | «Sao lưu hôm nay 11:44» (dòng 405) | «Đã sao lưu», không có giờ |
| Chưa có gói nào: thanh dưới | «Chưa sao lưu» (dòng 409) | «Chờ sao lưu» |
| Chưa có gói nào: thẻ | nói khi nào có gói đầu, và bản thảo không phụ thuộc sao lưu (dòng 409) | «Chưa có gói hoàn chỉnh cho phạm vi này.» |
| Công tắc nhật ký | có chữ «Bật», «Tắt» (dòng 366, 427) | chỉ có công tắc |
| Tab | cao 38 px, 13,5 px | 32 px, 14 px |
| Chữ trong nút | 13 px | 14 px |
| Câu dưới tiêu đề | `--ink2` `#3A4A42` | `--color-text-muted` `#58655E` |

- **Đề xuất** Làm bốn dòng chữ đầu cùng HD-113. Ba dòng số đo là của thành phần chung (`Tabs`, `Button`), chỉ sửa nếu TL muốn đổi cho mọi màn.
- **Phiếu đã dựng** P-B26, P-E16.

## Đã khớp

- **Khung:** cột nhóm 272 px đứng yên khi cuộn, lề nội dung 40 px, khối Kho, Sao lưu, Nhập và xuất đúng thứ tự.
- **Thẻ sao lưu:** bốn trạng thái khác nhau cả hình lẫn chữ; dấu 34 px, bo góc 12 px, đệm 14 × 16 px; thẻ lỗi nêu lý do, gói còn giữ, «Thử lại» là nút chính, còn nguyên sau khi đóng thẻ việc nền.
- **Bảng độ phủ** ở 1.440 px: cột 200, 170, 130 px, dòng 44 px, tiêu đề 30 px.
- **Phục hồi:** 3 gói là thẻ chọn, 5 gói là danh sách thả xuống; Esc chỉ đóng danh sách, không đóng hộp; luôn nói tạo kho mới; gói hỏng thì không thêm kho.
- **Nơi lưu:** thư mục OneDrive bị từ chối, đúng câu và nút của bảng lỗi.
- **Thẻ việc nền:** rộng 340 px, góc dưới phải, có Hủy khi sao lưu, không ghi phần trăm.
- **Màu thẻ lỗi** ở Sáng, Giấy ấm, Ngà, Đồng cỏ đúng B4: nền `#FBE9E3`, viền `#A83A2A`, chữ `#8A2A1D`.
- **Nợ hình:** P-E16 đã xem thẻ, dấu, dải trạng thái và cột trái trên Chromium, khớp trừ HD-113, HD-118; hộp Dựng lại bộ tệp chưa xem. P-B97 đã xem khối «Nhập và xuất», khớp phần đang có. P-E17 đã xem thẻ việc nền ở màn này, khớp trừ HD-112. Còn 360 và 840 px, WebView2, Tương phản cao.
- **Đã chốt khác thiết kế, không ghi:** tiêu đề «Dữ liệu» 40 px phông giao diện (P-E16); giờ dạng «04:44, 12/12/2026», bỏ số Truyện trong gói, ẩn «Mở thư mục» (P-B26, chốt 18/12); câu mở đầu nói về tự sao lưu (P-B61); thẻ phục hồi không có nút Hủy (P-B26, Bàn giao).
- **Đã có phiếu, không ghi:** nơi lưu mặc định và câu ở mục Kho (P-E75); Chuyển kho (P-A93); Nhập gói (P-E28); xuất một Truyện thành .zip (P-A90); mất thư mục kho (P-E90); lý do của lượt sao lưu tự động (P-E94); số gói giữ của Toàn Thư viện (P-A92, P-E94); chữ và phông của cột trái (HD-110, P-F33, P-E57); tìm ra việc của nhóm này (P-F33).

## Mục cũ của màn này

Không có, đây là lần soát đầu. HD-102 (tìm không ra «sao lưu») chạm nhóm này và đã vào P-F33.
