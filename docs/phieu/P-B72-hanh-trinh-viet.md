# P-B72 · Hành trình viết

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (tab Hành trình viết)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): hàng mục lớn thay ô Xem, hộp mục tiêu theo A27. Sửa 23/12 (TL) theo mô phỏng #641, chủ dự án đồng ý 14:01: ngày mẫu 23/11, lọc theo Quyển, màn mẫu của hộp mục tiêu, câu từng tình huống. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: P-B49 là phiếu nối lệnh. Sửa 24/12 (TL) theo mô phỏng #776, chủ dự án đồng ý 24/12 22:13: chỗ đặt 500 phiên, mục nào theo Phạm vi và Kỳ, lối hiện lại cột mốc đã ẩn, cách đếm mục tiêu và lần hẹn. Sửa 25/12 (TL) theo mô phỏng #810, chủ dự án đồng ý 08:26: ghi rõ các chỗ cố ý khác bản sao ở hộp Mục tiêu viết, số tiếng của phiên qua nửa đêm.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #810 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B72`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 210–256 | 210–256 | 314 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 266–279 | 266–279 | 40 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 321–339 | 321–339 | 317 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tình huống của màn này | 353–379 | 393 |
| 6 | `docs/phieu/P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md` | Hợp đồng | 32–41 | 258 |
| 7 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 406–440 | 406–440 | 644 |

## Mục tiêu

Tác giả mở Hành trình viết của «Mùa gió chướng», xem các phiên trong bảy ngày; ngày 19–20/11 ghi «Chưa đo», không phải 0. Tạo cột mốc «Xong Quyển 1», đổi tên, ghim ra Thư viện. Sang Sản lượng thấy số tổng ghi rõ chỉ gồm phần đã đo.

## Phạm vi sửa

`app/src/lib/features/journey/` (mới), `app/tests/journey.spec.js` (mới), `docs/phat-trien/no-hinh/P-B72.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 2, màn Hành trình viết, và mục 4). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Dữ liệu và hành vi của bản thử ở dòng 869–969 (tính lại 24/12 tối); cây khối màn Hành trình viết ở dòng 598–625, nhánh Cơ bản của hộp mục tiêu ở dòng 633–638. Phần chữ dòng 266–279 của A26 là nhánh **Nâng cao**, không dựng «Đo theo», «Mỗi», «Phạm vi» ở phiếu này. Khuôn hàng mục lớn: `features/progress/ProgressPage.svelte` (chép cách dùng `Tabs`, không import chéo).

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `journey` (`tab`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `journey.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Ngày mẫu** cố định: hôm nay là 23/11/2026. `sample.ts` dựng phiên, số tiếng và khoảng tắt ghi theo bản sao (kỳ 17–23/11: 1.652 tiếng), chỉ mượn ID Truyện, Quyển, Doc của `SAMPLE_WORKSPACE`; phiên tháng 12 của bộ mẫu không dùng. Phiên qua nửa đêm thuộc Truyện, đặt ở kỳ 10–16/11 (14/11 23:48 tới 15/11 00:13; 120 tiếng ngày 14/11, 130 tiếng ngày 15/11) để không đổi số của bản sao và để `no_match` vẫn trống. Phiên bản thảo 17/11 có 150 tiếng.
- **Bốn mục** Phiên, Cột mốc, Tiến độ, Sản lượng là **hàng mục lớn** ngay dưới tiêu đề (A1.2 #111, ngoại lệ có chốt cho nhóm 4 mục); Phiên là mặc định. **Phạm vi** là dropdown bốn mục như bản sao, gồm «Quyển 2 · Gió chướng»: lõi chưa lọc theo Quyển (`JourSessionFilter`), nên giao diện lấy phiên của Truyện rồi lọc theo Doc, Chương, Quyển bằng hàm thuần, ghi vào Bàn giao cho P-B49 (dự kiến, phiếu nối lệnh Hành trình viết); **Kỳ** là nút đoạn hai lựa chọn.
- **Mục nào theo bộ lọc nào** (bản sao chỉ lọc Phiên):

  | Mục | Phạm vi | Kỳ | Chọn «Bản thảo độc lập» |
  |---|---|---|---|
  | Phiên | có | có | phiên của bản thảo, không hiện khoảng tắt ghi của Truyện |
  | Sản lượng | có | có | 150 tiếng ở kỳ 17–23/11; «Tất cả» là 1.802, «Mùa gió chướng» là 1.652 |
  | Cột mốc | có; mốc Cá nhân chỉ ở «Tất cả» | không, ẩn ô Kỳ | câu trống |
  | Tiến độ | có | không, ẩn ô Kỳ | câu trống |

- **Ba nghĩa tách nhau:** «0» là đã đo mà không viết thêm; «Chưa đo» là lúc tắt ghi; «Chưa có dữ liệu» là nguồn chưa đủ. Không cộng, không vẽ ba thứ như nhau.
- **Phiên:** nạp thêm khi cuộn, mỗi lần 24 phiên (bằng mặc định của `lib.page_size`, ghi nguồn trong mã; P-B49 chốt tham số riêng); phiên còn mốc thì có nút mở bản đã ghi (gọi hàm truyền vào), mất mốc thì ghi «Không còn mốc để mở lại» và cho về Chương.
- **Cột mốc:** form ngay dưới tiêu đề; ⋯ có Đổi tên…, Ghim hoặc Bỏ ghim, Ẩn cột mốc, đều có Hoàn tác. Ẩn giữ nguyên ghim. Cuối danh sách có dòng «Đã ẩn N cột mốc», bấm để mở, mỗi hàng có «Hiện lại» (bản sao không có, ghi Chỗ lệch). Cột ngày lấy ngày đạt, chưa có thì ngày tạo.
- **Mục tiêu viết…:** hộp `GoalDialog` tiêu đề «Mục tiêu viết», một ô «Số tiếng mỗi ngày» cho cả Truyện (mức Cơ bản; Nâng cao thêm Đo theo, Mỗi, Phạm vi vào **cùng** hộp này ở phiếu Mục tiêu theo kỳ, A1.2 #118), mở ở màn mẫu thứ hai `journey-goal` (`page`) với `?goals=0|1|2`; màn Hành trình viết không thêm nút. Ô nhận `800` hoặc `1.000` (nhóm nghìn bằng dấu chấm), lớn hơn 0; dạng khác, kể cả `1.00` và `1 000`, báo «Nhập số tiếng lớn hơn 0.» tại ô. Ở `?goals=1` có sẵn một mục tiêu 800 tiếng mỗi ngày và một mục tiêu theo phút; lần hẹn 1.000 tạo bằng cách lưu trong hộp rồi mở lại, không thêm tham số. **Mục tiêu ngày** là mục tiêu đo **tiếng**, theo **ngày**, của **đúng Truyện này**, chưa Lưu trữ, kể cả đang tạm dừng; mục tiêu theo phút, tuần, cả kho không đếm. Đang có lần hẹn thì ô điền số đã hẹn, dưới ô ghi «Hôm nay vẫn 800. Đã hẹn 1.000 từ 24/11.»; lưu thì thay lần hẹn. Chưa có mục tiêu ngày thì tạo và ghim; có một thì **Đổi chỉ tiêu**, áp từ kỳ kế tiếp; «Bỏ mục tiêu» là Lưu trữ, có Hoàn tác; có từ hai trở lên thì hộp chỉ có nút «Mở Hành trình viết › Mục tiêu», gọi hàm truyền vào. Không có lựa chọn «Chương này» dù bản sao còn vẽ (quyết định 22/12, P-T21; ghi Chỗ lệch). Cố ý khác bản sao, ghi Chỗ lệch: câu báo lỗi (bản sao «Nhập số lớn hơn 0.»), cách nhận số chặt hơn, câu nêu lần hẹn, và cách của hai mục tiêu.
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `busy`, `locked`, `off`, `many` (500 phiên, dồn cả vào kỳ 17–23/11 để ca đo có nghĩa, ghi rõ trong `sample.ts`), `no_match` (Bản thảo độc lập, kỳ 10–16/11). Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`, `busy`, `locked`: câu của `ViewStateNotice`, không vẽ khối trống riêng của bản sao (ghi Chỗ lệch). `loading`: `LoadingState`. `first`, `off`, `no_match`: câu của bản sao ở dòng 601, 609, 610.

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Hàng 19–20/11 hiện «Chưa đo», không phải «0 tiếng»; hàng 18/11 hiện «0 tiếng»; có dòng «Số tổng chỉ gồm phần đã đo».
- [x] Phiên qua nửa đêm tính một phiên ở ngày bắt đầu, số tiếng chia theo ngày.
- [x] Hộp mục tiêu với 0, 1 và 2 mục tiêu ngày: đúng ba cách ở Hợp đồng.
- [x] Mục tiêu nhập 0, −5, 12a, 1,5 hoặc để trống: báo tại ô, không lưu.
- [x] Mở lại hộp khi đã hẹn 1.000: ô điền 1.000 và có câu nêu lần hẹn; mục tiêu theo phút không làm hộp sang cách của hai mục tiêu.
- [x] Ẩn cột mốc đang ghim rồi Hoàn tác, và «Hiện lại» sau khi thông báo đã tắt: vẫn còn ghim.
- [x] Đổi Phạm vi sang «Bản thảo độc lập» rồi sang Sản lượng, Cột mốc, Tiến độ: đúng bảng ở Hợp đồng.
- [x] Tắt Hành trình viết: dải nêu chỗ bật lại, lịch sử không bị nói là đã mất.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: 500 phiên cuộn không mất hàng đang focus; số căn phải thẳng cột; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp, cả ở form cột mốc trong trang.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #831, duyệt vòng 1 Đạt, CI xanh ở `b316fed`, gộp `f3ae3b0` 25/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Mục Mục tiêu theo kỳ (A27, mức Nâng cao, phiếu riêng); xuất nhật ký; chuỗi ngày viết; thẻ tóm tắt ở Thư viện. Nối lệnh thật (P-B49, dự kiến); «Bỏ mục tiêu» và «tạo và ghim» cần [P-M75](P-M75-luu-tru-va-ghim-muc-tieu.md) trước.

## Bàn giao

- **Trạng thái:** đã gộp 25/12, PR #831. Đã đọc 7/7. Đọc thêm: phần Hành trình viết của A26 (HTML), màn `progress` (khuôn), props của `Tabs`, `Dialog`, `Dropdown`, `MenuButton`, `TextField`, `Toast`.
- **Đã làm:** `#/p/journey` và `#/p/journey-goal` trên dữ liệu mẫu. Quy tắc lọc, sản lượng, cột mốc, mục tiêu là hàm thuần (`journey.ts`, `goals.ts`); màn chỉ nhận dữ liệu và hàm qua props.
- **Kiểm:** `journey.spec.js` 26 ca, `journey.test.js` 11 ca. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Cách hẹp nhất đã chọn:** chọn Quyển 2 thì mục Cột mốc vẫn hiện cột mốc của cả Truyện, vì lõi không gắn cột mốc với Quyển. Tạo cột mốc ngoài Phạm vi đang chọn thì Phạm vi đổi sang nơi thấy được nó. Lưu lại đúng chỉ tiêu hôm nay khi đang có lần hẹn thì bỏ lần hẹn.
- **Số mẫu tự đặt** (bản sao không ghi): phiên 14/11 08:20 có 860 tiếng; phiên qua nửa đêm ở Chương 9, 21 phút, mất mốc; cách chia số Chương theo Quyển. Ở `many` số tổng khác 1.652.
- **Còn mở cho P-B49 (dự kiến):** thay `sample.ts`, giữ props của `JourneyPage` và `GoalDialog`. Lõi còn thiếu: lọc theo Quyển (đang lọc ở giao diện qua Doc đầu phiên), số tiếng theo ngày và mốc của phiên, khoảng tắt ghi, gỡ cột mốc vừa tạo để Hoàn tác, tham số riêng cho lô 24 phiên.
- **Câu mới cần TL xem:** «Chưa có cột mốc trong phạm vi này.», «Bản thảo độc lập không có tiến độ Chương.», «Đã đổi tên cột mốc thành «…».», «Đã hiện lại cột mốc «…».», «Đã hẹn … tiếng mỗi ngày từ ….», «Đã bỏ lần hẹn, giữ … tiếng mỗi ngày.», «Còn bản đã ghi», «Tài liệu không còn trong kho», «Về tài liệu».
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Phạm vi | Nhãn đứng ngoài nút | Nhãn trong nút | `Dropdown` chung |
| Hàng mục lớn | Cao 44 px | 32 px | `Tabs` chung |
| Kỳ ở Cột mốc, Tiến độ | Luôn hiện | Ẩn | Hợp đồng |
| Cột mốc Cá nhân | Hiện khi chọn Truyện | Chỉ ở «Tất cả» | Hợp đồng |
| Cột mốc đã ẩn | Không có | «Đã ẩn N cột mốc», «Hiện lại» | Hợp đồng |
| Phiên mất mốc, phiên qua nửa đêm | Không có | Câu và nút «Về Chương 9» | Hợp đồng |
| Hộp Mục tiêu | «Nhập số lớn hơn 0.», nhận `1.00` và `1 000` | «Nhập số tiếng lớn hơn 0.», chỉ nhận `800`, `1.000` | Hợp đồng |
| Lần hẹn; hai mục tiêu; «Chương này» | Không có; không có; có vẽ | Câu dưới ô; chỉ một nút; không có | Hợp đồng |
| Hai hộp | Đường dẫn trên tiêu đề | Dưới tiêu đề | Đầu hộp của `Dialog` chung |
| Ô số tiếng | `inputmode` số | Không | `TextField` chung chưa có |
| Kho chỉ đọc, bận, bị giữ, đang tải | Câu riêng, thẻ trống, khung xương | `ViewStateNotice`, `LoadingState` | Hợp đồng |
| Dải «Ghi hoạt động đang tắt từ 19/11» | Có | Không dựng | Không có trong danh sách tình huống của phiếu |
| ⋯ khi chỉ đọc | Nút mờ | Mở được, ba mục mờ | `MenuButton` chung chưa có trạng thái mờ |
| «Quay lại vùng viết», «Tùy chọn nhật ký…» | Nút chìm | Nút thường | `Button` chung chưa có kiểu chìm |
| «Bản thảo độc lập» ở Cột mốc, Tiến độ | Vẫn hiện dữ liệu của Truyện | Câu trống | Hợp đồng |

**Câu hỏi cho TL**

1. Chọn một Quyển ở mục Cột mốc: hiện cột mốc của cả Truyện (đang làm) hay để trống?
2. `first` hiện câu «Chưa có phiên được ghi.» ở cả bốn mục như bản sao, nên Truyện mới chưa tạo được cột mốc cho tới khi có phiên. Giữ vậy không?

**Trả lời (chủ dự án 25/12 14:56).** Câu 1: chọn Quyển vẫn hiện cột mốc của cả Truyện. Câu 2: Truyện chưa có phiên vẫn tạo được cột mốc. Câu «Chưa có phiên được ghi.» chỉ hiện ở Phiên và Sản lượng; P-B49 sửa.
