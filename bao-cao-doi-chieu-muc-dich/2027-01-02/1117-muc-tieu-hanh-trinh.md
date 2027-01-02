# Đối chiếu mục đích · Mục tiêu, phiên viết, sản lượng: giúp viết đều, không gây áp lực sai · 2027-01-02 11:17

- **Tạo lúc** 2027-01-02 11:17 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 9:14](../2027-01-01/0914-muc-tieu-hanh-trinh.md).
- **Main** 1bff68e5f81830feb4925fb167ada3c0322855b3 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Đặt mục tiêu 60 phút mỗi ngày, viết liền 55 phút thì thanh trạng thái vẫn ghi «0 / 60 phút», trong khi Sản lượng đã ghi 55. 0 🔴, 3 🟠, 1 🟡, 1 câu hỏi mới.

**Cách kiểm.** Màn: app trên Chromium 1.440 x 900 với bộ lệnh mẫu, ở `main` sau khi P-F51 gộp, và ở mã của PR [#1876](https://github.com/nguyenvanhoang0/Lilikan/pull/1876) (P-F49, đang xin duyệt, `95c5e5c19`) để không báo điều PR đó đã sửa. Lõi: hai ca tạm trong bản sao ngoài repo (Linux). Cầu mẫu luôn trả số 0 cho mục tiêu, nên số phút ở MD-424 lấy từ lõi.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; bộ gõ thật; người thật dùng nhiều tuần; hai dòng ở Thư viện của #1876; cửa sổ hẹp hơn 1.440 px. Chữ gõ ở bản dịch: mã ghi theo Truyện chứa bài (`src-tauri/src/journal.rs`), chưa chạy thử.

**Ba kiểu tác giả đã đi thử** (Lilikan-doc `01:52`; Hồ sơ sáng tác `:94`): người viết theo chỉ tiêu tuần; người đang sửa bản thảo, tính theo phút; người dựng thế giới trước khi viết.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đặt 60 phút mỗi ngày, «Hiện khi viết», về Chương | số hiện ở thanh trạng thái, không phải tìm chỗ bật | Không |
| Viết liền 55 phút, nhìn thanh trạng thái | «0 / 60 phút» | Có (MD-424) |
| Gõ nhầm 30.000 mỗi tuần, mở lại hộp sửa thành 3.000 | «Đã hẹn 3.000 tiếng mỗi tuần từ 14/12.»; tuần này vẫn 30.000 | Có (MD-425) |
| Sáng thứ Hai, muốn biết tuần trước có đạt không | không màn nào nói, ở cả `main` và #1876 | Có (MD-426) |
| Đặt mục tiêu rồi viết hồ sơ Wiki | hộp không nói phần đó không tính | Có (MD-427) |
| Tạm dừng | «Mục tiêu đang tạm dừng»; không trách | Không |
| #1876: nghỉ ba tuần, mở Hành trình viết | «Lần viết gần nhất: 05/12», nút «Xem 29/11–05/12»; thêm được ghi chú ngay ở hàng phiên | Không |

## Mong muốn và hiện trạng

Ghi lại từ nguồn trước khi xem màn. «LD» là Lilikan-doc `nghien-cuu/`; «05», «09», «16» ở `docs/hien-hanh/`; «HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo chỉ tiêu cần tự chọn cách đo, kỳ, và đổi được khi nhịp đổi, để mục tiêu hợp với mình | LD `01:52`; 09 `:1096`, `:1122`, `:1140` | **Đạt một phần** | Tiếng hay phút, ngày hay tuần: đạt. Sửa số của kỳ này: MD-425. Phiên, Chương, tháng: P-G93 |
| 2 | Tác giả đang sửa, thêm ít chữ, cần thấy phần việc đó được ghi, để không tưởng mình không làm gì | 09 `:1154`, `:1168` | **Đạt một phần** | Hộp đã nói cách tính phút. Ngưỡng 3 phút: P-G98. Số đứng ở 0 trong buổi: MD-424 |
| 3 | Tác giả muốn nhìn lại cần xem được mục tiêu của các kỳ đã qua, để biết nhịp nào hợp | 09 `:1096`, `:1097`, `:1165`; 16 `:189` | **Thiếu** | MD-426 |
| 4 | Tác giả quay lại sau khi nghỉ cần chỗ viết dở và ghi chú để lại, để vào mạch nhanh | LD `01:55`, `01:69`; 09 `:1093` | **Chưa tới** trên `main`; có ở #1876 | P-F49 |
| 5 | Tác giả có dán, nhập, hoàn tác cần số chỉ tính phần viết mới và biết phần nào không tính, để tin con số | 05 `:21`; 09 `:1153` | **Đạt một phần** | Chữ dán: đã nói ở hộp và Sản lượng. Chữ ở Wiki: MD-427 |
| 6 | Tác giả thiếu thời gian hay sức khỏe cần theo dõi mà không bị trách, và dừng ghi được | LD `01:69`; 05 `:181`; 09 `:1140`, `:1142` | **Đạt** | Tạm dừng, tắt ghi, «đã trừ … ngày»; không màu đỏ, không câu chê |
| 7 | Tác giả lập dàn ý, viết trên giấy, dựng thế giới cần phần việc đó có chỗ trong nhật ký | 09 `:1098`, `:1119`; 05 `:63`; HS `:94` | **Đạt một phần** | Sản lượng «Truyện và Wiki»: đạt. Việc ngoài Soạn thảo: P-G21 |

## Phát hiện

### MD-424 · 🟠 · Mục tiêu theo phút đứng ở 0 suốt buổi viết

- **Tài liệu muốn:** «Số phiên, cột mốc và tiến độ biên tập giúp tác giả nhìn thấy phần việc đó» (09 `:1154`). Người đang sửa bản thảo là người P-F51 mời đặt «10 giờ mỗi tuần».
- **Hiện đang:** mục tiêu theo phút chỉ cộng phiên đã khép (`goal_progress.rs:372`), còn Sản lượng cộng cả phiên đang mở (`output.rs:112-113`). Thử ở lõi, viết liền 55 phút trong một Chương:

  | Lúc đọc | Mục tiêu theo phút | Sản lượng cùng ngày |
  |---|---|---|
  | Đang viết | **0** | 55 phút, 840 tiếng |
  | Sau khi phiên khép | 55 | 55 phút, 840 tiếng |

  Phiên khép khi đóng app, tắt ghi, hoặc rảnh 15 phút. Thanh trạng thái ghi «0 / 60 phút» (`resume/vi.json:38`), chú thích khi rê chuột cũng không nói vì sao. Câu «Buổi đang viết được cộng sau khi kết thúc.» chỉ có trong hộp, lúc đặt.
- **Đã biết tới đâu:** [báo cáo 30/12 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md) mục 7 đã thấy trước và đề xuất một phần lõi; P-F51 ca 2b chọn cách ghi câu ở hộp. Phần lõi đó chưa phiếu nào nhận: P-G20 `:65` để ngoài miền, P-G93 ghi «Không Rust», P-G98 ca 9 chỉ nói số «tăng đúng». Nay thông báo sau khi đặt mời bật số này lên thanh trạng thái, nên người dùng gặp nó cả buổi.
- **Tác giả gặp gì:** bật «Hiện khi viết» để biết khi nào đủ một tiếng thì nghỉ. Viết 55 phút, thanh vẫn «0 / 60 phút». Mở Hành trình viết: mục Phiên ghi «Hôm nay 0 trên 60 phút», mục Sản lượng bên cạnh ghi 55 phút. Tác giả tưởng app không đếm.
- **Đề xuất nhỏ nhất:** lõi cho mục tiêu theo phút đọc cả phiên đang mở, cùng hàm Sản lượng đang dùng, rồi bỏ câu «Buổi đang viết…» ở hộp. Ca thử: lúc phiên còn mở, hai nơi cùng số; khép phiên thì không nhảy, không lùi. Mục tiêu theo phiên vẫn đợi khép.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-G98 (cùng bộ ghi, làm trước beta), sửa kỳ vọng ở ca `an_open_session_reads_the_same_once_it_is_closed`; A27 mục 2, dòng «Phút viết tích cực».
- **Ai quyết:** TL.

### MD-425 · 🟠 · Gõ nhầm hay muốn hạ chỉ tiêu: kỳ này không sửa được, và hộp không nói trước

- **Tài liệu muốn:** «Thay đổi mục tiêu có hiệu lực từ kỳ hoặc mốc **được chọn**» (09 `:1140`). A27 (dòng 52, 191) và A1.2 #110 cho chọn «Áp từ»: đầu kỳ kế tiếp, hôm nay, hoặc một ngày.
- **Hiện đang:** hộp «Mục tiêu viết…» luôn gửi `effective_day: null` (`DailyGoal.svelte:205`), nên số mới chờ kỳ sau. Thử thứ Hai 07/12: đặt 30.000 mỗi tuần, mở lại, sửa thành 3.000, Lưu. Hộp không báo gì trước khi lưu; lưu xong mới hiện «Đã hẹn 3.000 tiếng mỗi tuần từ 14/12.» Dòng mục tiêu vẫn «Tuần này 0 trên 30.000 tiếng». Lõi đã có sẵn: gửi ngày hôm nay thì cả tuần thành 3.000.

  Lối vòng là bỏ rồi đặt lại. Làm vậy vào thứ Tư thì ra «0 trên 2.143 tiếng · tuần đầu, tính từ 09/12»: chữ viết thứ Hai, thứ Ba không còn trong tuần.
- **Tác giả gặp gì:** thừa một số 0 là cả tuần thanh trạng thái ghi trên 30.000. Hoặc thứ Ba bị ốm, muốn hạ từ 5.000 xuống 2.000 cho vừa sức: app giữ 5.000 tới hết tuần. Đó là áp lực mà mục tiêu tự chọn định tránh.
- **Đề xuất nhỏ nhất:** khi sửa số của mục tiêu đang có, hộp thêm hai lựa chọn «Áp từ: hôm nay · tuần sau» (kỳ ngày: «hôm nay · ngày mai»), kèm dòng nói trước kết quả. Mục tiêu đặt trong chính hôm nay thì chọn sẵn «hôm nay».
- **Phiếu hoặc bảng phải đổi:** P-G93. Ca 5 đã ghi «theo A27» cho danh sách, nhưng Hợp đồng lại giữ nguyên hộp đặt nhanh; thêm một ca cho hộp đó. Không cần sửa lõi.
- **Ai quyết:** TL.

### MD-426 · 🟠 · Sang tuần mới là không còn chỗ nào xem tuần trước có đạt không

- **Tài liệu muốn:** «Thiết lập và **xem lịch sử mục tiêu** trong Hành trình viết» (09 `:1096`); ca đạt «xem hai kỳ có đơn vị khác nhau hiển thị rõ» (09 `:1165`); 16 `:189`. A27 mục 2 vẽ sẵn ô cho từng ngày, từng kỳ: «912 / 800», «410 / 800», tạm dừng, chưa đo.
- **Hiện đang:** dòng mục tiêu luôn đọc kỳ chứa hôm nay (`DailyGoal.svelte:98`). Lùi về 01–07/12 ở #1876, dòng đó vẫn ghi «Hôm nay 0 trên 800 tiếng». Ô Kỳ là bảy ngày tính lùi từ hôm nay (`journey.ts:132`), nên thứ Hai 14/12 chỉ xem được 08–14/12 và 01–07/12. Tuần của mục tiêu là 07–13/12, nằm vắt qua hai kỳ. Lõi trả được tiến độ của bất cứ ngày nào (`jour_goal_progress_get`).
  P-G93 đưa danh sách của A27 vào, nhưng không ca nào nhắc ô ngày, kỳ trước hay lịch sử chỉ tiêu; kỳ đã qua chỉ có ở Bất biến 2 (giữ chỉ tiêu cũ), không nói hiện ở đâu. Kế hoạch đợt 6 chỉ có Sản lượng theo tháng, năm.
- **Tác giả gặp gì:** đặt 3.000 mỗi tuần, tối Chủ nhật viết tới 3.100. Sáng thứ Hai mở app: «Tuần này 0 trên 3.000». Không dòng nào ghi tuần trước đã đạt. Muốn biết phải sang Sản lượng, cộng tay bảy ngày ở hai kỳ. Việc đã làm biến mất, chỉ còn phần chưa làm.
- **Đề xuất nhỏ nhất:** P-G93 thêm một ca: mỗi mục tiêu có hàng ô của A27 cho các kỳ gần đây (tám tuần, hoặc mười bốn ngày), đúng bảy cách hiện, chỉ tiêu của lúc đó. Nếu phải làm nhỏ hơn: một dòng «Tuần trước 3.100 trên 3.000 tiếng» dưới dòng «Tuần này».
- **Phiếu hoặc bảng phải đổi:** P-G93.
- **Ai quyết:** TL.

### MD-427 · 🟡 · Hộp nói «tính cho cả Truyện» nhưng chữ và phút ở hồ sơ Wiki không tính

- **Tài liệu muốn:** số liệu chỉ rõ phần nào tính, phần nào không (05 `:21`; 09 `:1153`). Người dựng thế giới trước «có thể chưa có một chương nào» (HS `:94`).
- **Hiện đang:** mục tiêu chỉ đọc bản văn của Truyện, đúng P-C32 Bất biến 3. Hộp ghi «Chỉ tính chữ gõ trong app.» và «Tính cho cả Truyện.» (`journey/vi.json:144`, `:28`); không câu nào nhắc Wiki. Cùng tab đó, Sản lượng lại có cách xem «Truyện và Wiki».
- **Tác giả gặp gì:** ba tuần đầu viết luật phép thuật và gia tộc, mỗi tối hơn nghìn tiếng, gõ trong app, đúng Truyện. Mục tiêu tối nào cũng «Hôm nay 0 trên 800 tiếng».
- **Đề xuất nhỏ nhất:** sửa câu ở hộp thành «Chỉ tính chữ gõ ở bản thảo và Chương. Chữ ở hồ sơ Wiki xem ở Sản lượng.»; chọn «Phút» cũng có câu sau.
- **Phiếu hoặc bảng phải đổi:** P-G93, một câu. Có tính Wiki hay không là câu hỏi 1.
- **Ai quyết:** TL về câu chữ; chủ dự án về câu hỏi 1.

## Câu hỏi cho chủ dự án

1. **Có cho chọn để mục tiêu viết tính cả hồ sơ Wiki không?** Nay không (P-C32 để «mục tiêu riêng cho Wiki» ngoài miền), nên người dựng thế giới trước khi viết không đặt được mục tiêu nào chạy. **Đề xuất:** có, sau bản beta: một lựa chọn «Tính cả hồ sơ Wiki» khi tạo mục tiêu, mặc định tắt. Trong beta chỉ sửa câu ở hộp (MD-427).

Câu của lượt trước đã có trả lời 1/1 20:08: ngừng tay ba phút, chỉnh được từ 1 đến 10 (P-G98).

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-107, MD-109, MD-110; MD-108 phần màn; MD-111 phần ghi chú | Có mã ở #1876 (P-F49), đang xin duyệt. Đã thử MD-107 và ghi chú ở đó; `main` vẫn nói «Chưa có phiên được ghi.» |
| MD-111 phần việc ngoài Soạn thảo | Còn: P-G21, chờ P-F49 |
| MD-112 | Phút, tuần, tạm dừng đã có trên `main`. Phiên, Chương, tháng, Mọi Truyện: P-G93 |
| MD-113 | Tắt ghi đã có trên `main`. Xóa: P-G60; xuất: Kế hoạch đợt 6 |
| MD-114 | Đã sửa 02/01 (P-F51), đã thử lại «Hiện khi viết» |
| MD-115 | Còn: Kế hoạch đợt 6 |
| MD-247 | Còn: P-F61 ca 10, P-G93 ca 11 |
| MD-248 | Còn: P-C44 Phần 2 |
| MD-249, MD-347, MD-348 | Đã sửa 02/01 (P-F51). Đã thấy «tuần đầu, tính từ 09/12» và câu về chữ dán; MD-249 đọc ca thử của lõi |
| MD-346 | Câu chữ đã sửa 02/01 (P-F51); ngưỡng ba phút: P-G98 |
