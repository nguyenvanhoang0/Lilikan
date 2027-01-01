# Đối chiếu mục đích · Mục tiêu, phiên viết, sản lượng: giúp viết đều, không gây áp lực sai · 2027-01-01 09:14

- **Tạo lúc** 2027-01-01 09:14 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 8:13](../2026-12-31/0813-muc-tieu-hanh-trinh.md).
- **Main** 6b3e87f7928f3bb2ccc64c098b4c6a72bfb17e81 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** P-F51 mời người đang sửa bản thảo đặt «10 giờ mỗi tuần», nhưng hai giờ sửa bài theo kiểu đọc hai phút, sửa mười giây chỉ được ghi 9 phút, và không màn nào nói vì sao. 0 🔴, 2 🟠, 1 🟡, 1 câu hỏi mới.

**Cách kiểm.** App chạy trên Chromium 1440x900 với bộ lệnh mẫu: `main`, và mã của PR [#1714](https://github.com/nguyenvanhoang0/Lilikan/pull/1714) (P-F51, nháp, `1c20e07c`) để không báo điều PR đó đã sửa. Số phút và chỉ tiêu tuần thử trên lõi thật (Linux) bằng hai ca tạm, viết trong bản sao ngoài repo của #1714. Cầu mẫu luôn trả số 0 và chỉ tiêu nguyên tuần, nên ảnh của MD-347 dùng đúng số lõi trả ra, gắn vào cầu mẫu.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; bộ gõ thật; người thật sửa bài (nhịp sửa ở MD-346 là giả lập); chữ gõ ở bản dịch có vào mục tiêu của Truyện không; cửa sổ hẹp hơn 1440 px. Danh sách Mục tiêu theo A27 chưa có mã.

**Hai kiểu tác giả đã đi thử** (Lilikan-doc `01:50`, `01:52`): người đang sửa bản thảo, đọc nhiều hơn gõ; và người viết lúc rảnh, đặt chỉ tiêu cả tuần.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| #1714: đang viết Chương, Bảng lệnh gõ «muc tieu», Enter, chọn «Tuần», gõ 3000, Enter, bấm «Hiện khi viết» | hộp mở thẳng, số hiện ở thanh trạng thái | Không; MD-114 đã sửa ở đó |
| Nhìn số vừa đặt, hôm đó là thứ Sáu | báo «Đã đặt mục tiêu 3.000 tiếng mỗi tuần.», dòng trên ghi «Tuần này 300 trên 1.286 tiếng» | Có (MD-347) |
| Sửa bài hai giờ, mục tiêu theo phút (lõi) | 9 phút | Có (MD-346) |
| Viết 600 tiếng trên điện thoại, dán vào Chương | mục tiêu không tăng; lời giải thích ở Sản lượng nói 0 là «không viết thêm» | Có (MD-348) |
| `main`: nghỉ ba tuần, mở Hành trình viết | vẫn «Chưa có phiên được ghi.» | Có (MD-107, chờ P-F49) |
| `main`: ở trang Thư viện tìm Hành trình viết | vẫn không có lối | Có (MD-247, chờ P-F61) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng; mong muốn 4 thêm vế viết ở máy khác. «LD» là Lilikan-doc `nghien-cuu/`; «05», «09», «16» ở `docs/hien-hanh/`; «17» là `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo chỉ tiêu cần tự chọn cách đo, kỳ và phạm vi, để mục tiêu hợp nhịp của mình | 09 `:1096`, `:1122`, `:1140` | **Chưa tới** trên `main`; **đạt một phần** ở #1714 | Đặt được tiếng hay phút, ngày hay tuần. Số hiện ra khó hiểu: MD-346, MD-347 |
| 2 | Tác giả quay lại sau khi nghỉ cần chỗ viết dở và ghi chú mình để lại, để vào mạch nhanh | LD `01:55`, `01:69`; 09 `:1093` | **Đạt một phần** | Thẻ Viết tiếp có. Lõi đã trả ngày của phiên gần nhất (P-G20). Màn: P-F49 |
| 3 | Tác giả đang sửa, thêm ít chữ, cần thấy phần việc đó vẫn được ghi, để không tưởng mình không làm gì | 09 `:1154` | **Đạt một phần** | Phiên đang mở nay có phút (P-G20). Số phút thấp hơn nhiều so với lúc ngồi sửa: MD-346 |
| 4 | Tác giả có dán, nhập, hoàn tác, hay viết một phần ở máy khác, cần số chữ chỉ tính phần viết mới và biết phần nào không tính, để tin con số | 05 `:21`, `:22`; 09 `:1153`; LD `01:58` | **Đạt một phần** | Chỉ tính chữ gõ, đúng chốt 29/12. Màn không nói ra: MD-348. Chữ gõ ở nháp: P-C44 Phần 2 |
| 5 | Tác giả thiếu thời gian hay sức khỏe cần theo dõi mà không bị trách, và dừng ghi được khi muốn | LD `01:69`; 05 `:181`; 09 `:1140-1142` | **Chưa tới** trên `main`; có ở #1714 | Công tắc tắt ghi, «Tạm dừng», «Tiếp tục» đã có mã ở #1714 |
| 6 | Tác giả viết trên giấy, lập dàn ý cần ghi thêm việc ngoài Soạn thảo, để nhật ký phản ánh đúng | 09 `:1119`; 05 `:63` | **Chưa tới** | P-G21 |
| 7 | Tác giả muốn nhìn lại cần mở được nhật ký theo cả Thư viện, theo Truyện hoặc theo nháp độc lập | 09 `:1110`; 16 `:70`, `:187`, `:220` | **Đạt một phần** | P-F61 ca 10 |

## Phát hiện

### MD-346 · 🟠 · Hai giờ sửa bản thảo chỉ được ghi 9 phút, mà mục tiêu theo phút lại dành cho người đang sửa

- **Tài liệu muốn:** «Một phiên sửa nhiều đoạn có thể thêm ít chữ. Số phiên, cột mốc và tiến độ biên tập giúp tác giả nhìn thấy phần việc đó» (09 `:1154`). P-F51 `:36` nêu đúng người này: «Đang sửa bản thảo: đặt "10 giờ mỗi tuần"».
- **Hiện đang:** phút chỉ cộng khoảng giữa hai lần gõ hay xóa cách nhau tối đa 60 giây (`session_recorder/mod.rs:29`; 09 `:1134`, `:1349`; 17 `:414`), và đọc lại không tính. Ca tạm trên lõi, mỗi dòng là hai giờ liền trong một Chương:

  | Nhịp làm việc | Ngưỡng nay, 60 giây | Thử ngưỡng 3 phút |
  |---|---|---|
  | Đọc hai phút, sửa mười giây | **9 phút** | 119 phút |
  | Gõ hai mươi giây, nghĩ hơn một phút | **25 phút** | 119 phút |
  | Đọc năm mươi giây, sửa mười giây | 119 phút | 119 phút |

  Đặc tả ghi 60 giây là «ngưỡng thử» (09 `:1138`). Hộp ở #1714 chỉ ghi «Phút», «Số phút mỗi tuần» và «Buổi đang viết được cộng sau khi kết thúc.» Danh sách Phiên có chữ «Thời gian viết tích cực» (`vi.json:113` trên `main`) nhưng không nói nghĩa.
- **Tác giả gặp gì:** đang sửa bản thảo lần hai, đặt 600 phút mỗi tuần. Ngồi từ 19:00 đến 21:00, app ghi 9 phút. Theo nhịp đó, mười giờ cần gần 130 giờ ngồi sửa. Tác giả tưởng app đếm hỏng, hoặc tưởng mình lười. Đây đúng là áp lực sai mà cách đo theo phút định tránh.
- **Đề xuất nhỏ nhất:** hộp, khi chọn «Phút», thêm một câu: «Tính lúc gõ và sửa. Ngừng tay quá một phút thì khoảng đó không tính.» Cùng câu đó ở «Chi tiết cách đọc» của Sản lượng. Ngưỡng có nên nới hay không là câu hỏi 1 bên dưới; đổi ngưỡng thì sửa số phút trong câu.
- **Phiếu hoặc bảng phải đổi:** P-F51, ca 2b (câu chữ), trước khi #1714 nộp duyệt. Nếu nới ngưỡng: `cap_thao_tac_tich_cuc` ở `tham_so_mac_dinh.toml`, 09 `:1349`, 17 `:414`, và một phiếu lõi cỡ S.
- **Ai quyết:** TL về câu chữ; chủ dự án về ngưỡng.

### MD-347 · 🟠 · Đặt 3.000 tiếng mỗi tuần vào thứ Sáu thì app ghi «300 trên 1.286», không nói vì sao

- **Tài liệu muốn:** «Mục tiêu đo theo kỳ bạn chọn»; «Luôn ghi kỳ và đơn vị» (A27, đầu bảng và mục 4). «Trên kỳ đã tạm dừng, hiển thị **Tạm dừng**» (09 `:1140`). Tuần đầu tính theo số ngày còn lại là chốt 25/12 (P-T21 `:112`), không phải lỗi; chỗ thiếu là màn không nói.
- **Hiện đang:** ca tạm trên lõi: thứ Hai viết 1.800 tiếng, thứ Sáu 18/12 đặt 3.000 mỗi tuần rồi viết 300. Lõi trả chỉ tiêu **1.286** và chỉ có ba ngày 18 đến 20/12; 1.800 tiếng hôm thứ Hai không có trong tuần. Từ 21/12 mới là 3.000. #1714 in thẳng hai số đó: «Tuần này 300 trên 1.286 tiếng» (`labels.ts:163-196`) và «300 / 1.286 tiếng tuần này» ở thanh trạng thái (`today-goal.ts:39`), ngay khi thông báo còn ghi «Đã đặt mục tiêu 3.000 tiếng mỗi tuần.» Dòng này có chữ cho ngày tắt ghi («đã trừ 2 ngày tắt ghi») nhưng không có cho tuần đầu, cũng không cho tuần có ngày tạm dừng, dù lõi chia cả hai như nhau (`goal_progress.rs:231` trên `main`). Bộ thử không bắt được, vì cầu mẫu luôn trả chỉ tiêu nguyên tuần.
  Thêm một chỗ lệch: «Tuần này» tính từ thứ Hai, còn ô Kỳ ngay trên đó là bảy ngày gần nhất («12–18/12», `journey.ts:132`). Cùng một tab, Sản lượng của kỳ đó sẽ là 2.100 mà «Tuần này» ghi 300.
- **Tác giả gặp gì:** cả tuần theo chỉ tiêu 800 mỗi ngày, thứ Sáu đổi sang 3.000 mỗi tuần cho hợp nhịp. App nói 300 trên 1.286. Hai số đều lạ: số đầu như mất bốn ngày đã viết, số sau không phải số vừa gõ. Sửa lại thành 3.000 thì vẫn vậy.
- **Đề xuất nhỏ nhất:** (1) dòng mục tiêu ghi «Tuần này 300 trên 1.286 tiếng · tuần đầu, tính từ 18/12»; tuần có ngày tạm dừng thì «đã trừ 3 ngày tạm dừng», cùng cách với ngày tắt ghi. (2) Hộp, khi chọn «Tuần» mà hôm nay không phải thứ Hai: «Tuần này tính từ hôm nay, 1.286 tiếng cho 3 ngày. Từ 21/12 là 3.000.» (3) Cầu mẫu chia chỉ tiêu như lõi, để ca thử thấy.
- **Phiếu hoặc bảng phải đổi:** P-F51, thêm ca cạnh ca 5; A27 mục 7 bỏ dòng «Cần chốt» đã chốt. Ô Kỳ theo tuần lịch hay bảy ngày gần nhất: P-F49 ca 2 nên nêu rõ.
- **Ai quyết:** TL.

### MD-348 · 🟡 · Chữ viết ở điện thoại rồi dán vào không được tính, và app giải thích số 0 là «không viết thêm»

- **Tài liệu muốn:** «Giữ số liệu nhập trực tiếp, dán, xóa và độ dài hiện tại riêng nhau» (05 `:21`); «Từng lần dán ghi số lượt, lượng từ» (09 `:1153`). Viết ở điện thoại rồi quay về máy tính là một luồng có thật (LD `01:58`).
- **Hiện đang:** mục tiêu và Sản lượng chỉ tính chữ gõ, đúng chốt 29/12 07:07 (P-C31). Nhưng không câu nào trong Hành trình viết nói điều đó: cả `vi.json` của màn, trên `main` và ở #1714, không có chữ «dán». Câu giải thích lại ghi «0 là đã đo mà không viết thêm» (`vi.json:84`).
- **Tác giả gặp gì:** viết 600 tiếng trên xe buýt, tối dán vào Chương 9. Mục tiêu vẫn «0 trên 800», Sản lượng 0 tiếng, kèm lời giải thích rằng hôm nay không viết thêm gì.
- **Đề xuất nhỏ nhất:** sửa câu ở Sản lượng thành «0 là đã đo mà không gõ thêm; chữ dán hay nhập từ tệp không tính». Hộp «Mục tiêu viết…» thêm «Chỉ tính chữ gõ trong app». Chưa cần hiện số chữ đã dán.
- **Phiếu hoặc bảng phải đổi:** P-F51 (hai câu, cùng tệp đang sửa).
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Ngừng tay bao lâu thì thôi tính là đang viết?** Nay là một phút, nên người sửa bài đọc hai phút rồi sửa một câu gần như không được ghi phút nào (MD-346). **Đề xuất:** ba phút. Ba nhịp đã thử đều ra 119 trên 120 phút; đi pha trà mười phút vẫn không được tính. Số này chưa thử với người thật. Nên chốt trước bản beta, vì đổi sau thì phút của các tháng cũ và mới không còn cùng nghĩa.

Hai câu của lượt trước đã có trả lời 31/12 08:53: Cơ bản đặt được theo tuần và theo phút (P-F51); bản đầu có xóa toàn bộ nhật ký (P-G60).

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-107, MD-109, MD-110 | Còn, đã thử lại MD-107 trên `main`. Lõi xong (P-G20); màn chờ P-F49, sẵn sàng, chưa ai nhận |
| MD-108 | Phần lõi đã sửa 31/12 (P-G20, #1474). Màn mới hiện giờ bắt đầu, chưa có chữ «Đang viết»: P-F49 ca 7 |
| MD-111 | Còn. Ghi chú: P-F49; việc ngoài Soạn thảo: P-G21 |
| MD-112 | Một phần ở #1714. Còn đo theo phiên, Chương, tháng, Mọi Truyện |
| MD-113 | Công tắc tắt ghi có ở #1714 (P-F51 Phần 2); xóa: P-G60; xuất: Kế hoạch đợt 6 |
| MD-114, MD-249 | Có mã ở #1714, chưa gộp. Đã thử MD-114 |
| MD-115 | Còn. Kế hoạch đợt 6, hàng «M8 bước 2» |
| MD-247 | Còn, đã thử lại trang Thư viện. P-F61 ca 10 |
| MD-248 | Còn. P-G58 đã gộp vào P-C44 Phần 2 |
