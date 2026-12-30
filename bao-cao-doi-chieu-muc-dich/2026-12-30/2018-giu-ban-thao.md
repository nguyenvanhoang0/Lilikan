# Đối chiếu mục đích · Không mất chữ: tự lưu, sự cố, sao lưu, phục hồi · 2026-12-30 20:18

- **Tạo lúc** 2026-12-30 20:18 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [29/12 19:18](../2026-12-29/1918-giu-ban-thao.md).
- **Main** b7f677cf99aed8b561b095fe629ed2007aa9e32c · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Phần giữ chữ khi lưu lỗi và phần tự sao lưu nay chạy đúng (MD-11, MD-12, MD-14 đã sửa). Chỗ lệch nặng nhất là lúc cần lấy lại: nút «Phục hồi toàn Thư viện…» ở Cài đặt lần nào cũng bị lõi từ chối trên chính máy đang viết. 1 🔴, 1 🟠, 0 🟡, 1 câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, cầu mẫu. Phục hồi chạy qua lệnh thật (IPC của adapter, Linux) bằng hai ca thử tạm ngoài repo. Chạy lại bộ thử sẵn có: 50 ca sao lưu tự động của adapter, 52 ca trình duyệt về lưu lỗi, báo lỗi sao lưu, cột Phiên bản; đều đạt.

**Chưa kiểm:** app đóng gói trên Windows, tắt nguồn thật, đầy ổ thật, rút ổ USB thật, so ổ trên Windows, kho lớn. Câu lỗi của MD-190 trên màn suy từ mã, vì cầu mẫu không dựng được lỗi đó.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (Hồ sơ `:90`): viết, gặp lỗi lưu, mở lại app. Người đã có truyện và hồ sơ ở máy cũ rồi đổi máy, gần với người dựng thế giới trước (Hồ sơ `:94`): chỉ đi phần sao lưu và phục hồi.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Ổ đầy trong lúc viết, rồi hết đầy, viết tiếp, tải lại app | Tự lưu lại, đủ tới chữ cuối | Không; thanh ghi «Chưa lưu được từ 13:13. Lilikan đang thử lại.» |
| Đang lỗi lưu → ⋯ → «Sao chép văn bản thuần» | Chép đủ, gồm chữ chưa lưu | Không |
| Viết xong, rời trang viết, chưa từng chọn nơi lưu | Có gói của Truyện và của cả Thư viện trong thư mục kho | Không |
| Cài đặt › Dữ liệu › «Phục hồi toàn Thư viện…», chọn bản sáng nay, trên máy đang viết | Lõi từ chối, hai lần như nhau | Có: tưởng bản sao lưu hỏng (MD-190) |
| Máy mới, đã tạo kho và có một Truyện, muốn lấy bản sao lưu của máy cũ | Không có nút nào dẫn tới | Có: không có lối (MD-191) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «09», «10», «16» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun, lưu trữ và sao lưu.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang gõ mà app hoặc máy tắt đột ngột cần mở lại đúng bản đã lưu, để chỉ mất vài câu cuối | 03 `:30`; 09 `:188` | **Đạt** ở phần đã kiểm | Như lượt trước; chưa thử tắt nguồn |
| 2 | Tác giả gặp lỗi lưu cần thấy rõ, giữ được chữ và app tự thử lại, để không mất phần đang viết | 03 `:78`; 17 `:247`, `:254` | **Đạt** | Đi thử lại từ đầu tới cuối; P-E93 |
| 3 | Tác giả lỡ xóa hoặc sửa hỏng cần lấy lại một đoạn hay bản trước đó, để dám sửa mạnh tay | LD `01:103`, `:163`; 09 `:405` | **Đạt một phần** | Mốc cuối phiên: có cột Phiên bản (P-E25). Trong ngày: **Chưa tới**, P-E95. Mốc hay thiếu: P-F44 |
| 4 | Tác giả không nhớ việc sao lưu cần app tự làm cuối phiên và làm bù lần mở sau, kể cả nháp rời và dữ liệu Thư viện | 10 `:50-51`; 17 `:632` | **Đạt** | P-A92, P-E75, P-G15 đã gộp. Ngồi mãi ở trang viết: **Chưa tới**, P-E97 |
| 5 | Tác giả cần biết sao lưu phủ tới đâu và khi nào hỏng, để kịp sửa trước khi cần tới | 10 `:46`, `:53` | **Đạt**; còn Câu hỏi 1 | Thanh trạng thái và Thư viện báo lỗi của từng Truyện (P-E94) |
| 6 | Tác giả đổi máy hoặc hỏng ổ cần dựng lại cả Thư viện từ bản sao lưu, để viết tiếp | 03 `:37` (P0), `:81`; 10 `:29` | **Đạt một phần** | Máy chưa có kho nào: đạt (P-E71). Máy đã có kho: MD-191. Bản đang viết hỏng: **Chưa tới**, P-G11 |
| 7 | Tác giả cần dựng bản sao lưu thành kho mới cạnh kho đang mở, để xem hay lấy lại thứ đã mất mà không đè bản đang viết | 09 `:192`; 17 `:658`; 10 `:29`; thiết kế B4 `:49`, `:89` | **Sai** | MD-190 |

Tệp sao lưu đọc được bằng công cụ thường (10 `:29`, `:62`): vẫn **Chưa tới**, P-A94.

## Phát hiện

### MD-190 · 🔴 · «Phục hồi toàn Thư viện…» ở Cài đặt luôn bị từ chối trên máy đang viết

- **Tài liệu muốn:** bộ tệp sao lưu «có thể nhập vào thư viện trống để tạo SQLite mới» (10 `:29`); phục hồi toàn dự án là P0 trước beta (03 `:37`). Thiết kế: «Dựng một kho mới từ gói Toàn Thư viện. Kho đang mở giữ nguyên.», «Luôn tạo kho mới» (`docs/thiet-ke/van-ban/B4-Cai-dat.md:49`, `:89`). App ghi đúng câu đó (`app/src/lib/i18n/vi.json:905`).
- **Hiện đang:**
  - Hộp chỉ kê gói của kho đang mở. Gói nào cũng mang mã của chính kho đó, còn lõi từ chối mọi gói có mã kho đã nằm trong sổ của máy (`src-tauri/src/vault/restore.rs:153-168`). Vậy từ một kho đang mở, nút này không có trường hợp nào chạy được.
  - Chạy qua lệnh thật: tạo kho, tạo Truyện, «Sao lưu ngay» Toàn Thư viện, rồi phục hồi vào một thư mục trống. Hai lượt đều `conflict.state`. Cùng gói, cùng thư mục, trên vùng dữ liệu của máy khác: xong.
  - Lõi đọc kiểm cả gói rồi mới từ chối, nên kho lớn phải chờ mới thấy lỗi. Câu hiện ra là «Chưa làm được việc này ở trạng thái hiện tại.» kèm nút «Xem trước lại»; nút này mở lại đúng hộp cũ (`backup-text.ts:156-161`, `SettingsPage.svelte:472-474`), làm lại vẫn lỗi.
  - Bộ thử không bắt được: cầu mẫu cho phục hồi thành công (`app/src/lib/bridge/sample-backup.ts:391-403`), còn ca phục hồi của adapter dùng vùng dữ liệu khác. Hai báo cáo cũ ở #521 (22/12 14:53, 23/12 8:53) ghi mục này là «Khớp» vì chỉ xem màn và đường gọi lệnh.
- **Phiếu đang chờ không phủ:** P-G11 chỉ nhận kho hỏng hoặc mất, và Bất biến 4 ghi kho còn mở được thì vẫn từ chối. Ca 10 của chính phiếu đó lại coi «Phục hồi toàn Thư viện…» sang kho mới là đường đang chạy.
- **Tác giả gặp gì:** tối qua lỡ xóa vĩnh viễn Chương 14 ở trang Lưu trữ. Sáng nay nhớ ra, vào Cài đặt, thấy bản sao lưu chiều qua, bấm «Phục hồi». App báo chưa làm được, làm lại vẫn vậy. Tác giả tin bản sao lưu hỏng, trong khi Chương 14 còn nguyên trong đó. Người cẩn thận muốn thử phục hồi một lần cho yên tâm cũng nhận đúng câu này.
- **Đề xuất nhỏ nhất:** mã kho của gói đã có trong sổ và kho đó mở được thì dựng thành **bản sao mang mã kho mới**, vào thư mục trống tác giả chọn. Lõi vốn đã cấp mã kho mới cho gói không có mã (`restore.rs:252`). ID Truyện, Chương, mốc giữ nguyên; kho đang mở không đổi. Tên thư mục gợi ý kèm giờ của bản sao lưu để không lẫn hai kho. Chưa kịp làm thì tạm ẩn nút khi kho đang mở, đừng để nút hứa điều không làm được. Thêm một ca adapter: sao lưu rồi phục hồi **trên cùng vùng dữ liệu**; cầu mẫu theo đúng luật của lõi.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S hoặc M, hạng Cơ chế (N1), trước P-C30; P-G11 ca 10 dẫn sang phiếu này. 17 `:652` («Dùng cùng ID và mốc theo manifest») thêm câu: phục hồi cạnh kho gốc trên cùng máy thì mã kho là mã mới.
- **Ai quyết:** TL.

### MD-191 · 🟠 · Đã có một kho thì app không còn lối nào sang kho khác hay lấy bản sao lưu của máy cũ

- **Tài liệu muốn:** KHO-05 «Mở kho khác chỉ đọc hoặc thêm thành Thư viện mới» (09 `:192`, 17 `:658`). Lối vào đã ghi rõ: «Thư viện › ⋯ › Mở kho khác…» (`docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md:105`, bảng F7).
- **Hiện đang:**
  - «Mở kho…», «Phục hồi từ bản sao lưu…» chỉ có ở màn Chưa mở kho. Màn này chỉ hiện khi máy chưa có kho, hoặc kho đang bị giữ hay mất thư mục. Kho mở bình thường thì app vào thẳng kho đó.
  - Đi thử: Thư viện, Tìm kiếm không có nút nào về kho; Cài đặt › Dữ liệu chỉ có «Phục hồi toàn Thư viện…» với gói của chính kho đang mở. Trỏ «Nơi lưu gói» sang thư mục của máy cũ cũng không thấy gì, vì danh sách chỉ lấy gói của kho đang mở.
  - Hộp phục hồi nói «Kho mới đã thêm vào danh sách chọn kho» (`vi.json:902`), nhưng app không có danh sách đó. Bấm «Đóng» là không còn chỗ mở kho vừa phục hồi; bấm «Mở kho mới» thì không có đường về kho cũ.
  - Lõi đã làm được: qua lệnh thật, máy mới có sẵn một kho và một Truyện vẫn nhận ra bản sao lưu của máy cũ và phục hồi xong. Chỉ thiếu lối vào trên màn.
- **Phiếu đang chờ không phủ:** P-E78 thêm «Đã có truyện ở máy khác?» nhưng chỉ khi kho trống, có một bản nháp là mất. Menu ⋯ của P-E73 chỉ có «Sao lưu, phục hồi…» dẫn về Cài đặt. P-F70 ca 6 hứa mục Trợ giúp «Đổi sang máy khác» có nút mở đúng trang, mà trang đó chưa có. KHO-05 không nằm trong Kế hoạch đợt 5 và 6.
- **Tác giả gặp gì:** mua máy mới, cài Lilikan, viết thử vài câu cho quen tay. Cuối tuần chép thư mục kho từ máy cũ sang, mở app: chỉ thấy bản nháp vừa viết. Tìm trong Cài đặt, Trợ giúp, Bảng lệnh đều không có chỗ chỉ vào thư mục vừa chép. Ba năm bản thảo nằm ngay đó mà không mở được, trừ khi biết tự xóa dữ liệu của app.
- **Đề xuất nhỏ nhất:** ở Cài đặt › Dữ liệu, mục Kho thêm «Mở kho khác…», dùng lại đúng hộp chọn và hộp hỏi của P-E71 (nhận ra bản sao lưu, phục hồi, tạo mới), kèm dòng kê các kho đã có trong sổ của máy để đổi qua lại. Đi qua cổng kết phiên sẵn có. Menu ⋯ của Thư viện và nút của P-F70 cùng dẫn về đó. Mở chỉ đọc kho người khác chia sẻ để sau.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S hoặc M, trước P-C30 vì ca «đổi máy» ở đó chỉ thử trên máy sạch; P-E73 (menu ⋯), P-F70 ca 6 dẫn sang. B4 mục Kho thêm nút. Nên làm cùng hoặc ngay sau MD-190, vì bản sao dựng ra cũng cần lối mở và lối về.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Bản sao lưu nằm cùng ổ với bản đang viết thì có nhắc ngoài Cài đặt không?** Chốt 29/12 18:17: thư mục kho là nơi sao lưu đầu tiên. P-E75 chọn chỉ nhắc «cùng ổ, chưa chống được hỏng ổ» ở Cài đặt. Đi thử với cảnh báo đang bật: Thư viện và thanh trạng thái không nói gì; ở Cài đặt, câu nhắc nằm dưới bảng Truyện, với 25 Truyện thì nằm cách đầu trang gần hai màn. Khi P-E78 tự tạo kho trong Documents, phần lớn người dùng sẽ ở đúng tình trạng này, và thấy «Sao lưu hôm nay 21:04» thì dễ tin là đã an toàn. Tài liệu muốn tác giả «xem vị trí và độ phủ sao lưu» (10 `:46`). **Đề xuất:** nhắc **một lần** ở dòng nhắc sẵn có của Thư viện, sau khi đã viết vài buổi: «Bản sao lưu đang cùng ổ với bản đang viết, hỏng ổ là mất cả hai. Chọn ổ khác…», ẩn được và không hiện lại.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-11 | **Đã sửa** (P-E93, #1324): đi thử, hết lỗi thì tự lưu lại, tải lại app đủ chữ |
| MD-12 | **Đã sửa** (P-E94, #1322): bộ thử qua lõi thật và trên màn đạt; rút ổ USB thật chờ Người kiểm |
| MD-13 | Còn. P-E95, chưa ai nhận |
| MD-14 | **Đã sửa** (P-E93, #1324): «Sao chép văn bản thuần» lấy cả chữ chưa lưu; hộp đóng có «Sao chép phần đang viết» |
| MD-15 | Còn. P-A94, chờ P-G29 |

Đã có nơi nhận nên không ghi lại: bản đang viết hỏng hoặc mất (P-G11), màn lỗi mở kho (P-F28), mốc cũ hỏng chặn mở app (P-G40), nối lại thư mục kho (P-E90), chuyển kho (P-A93), thiết lập mất khi phục hồi (MD-139, P-G11), lấy một Truyện từ gói (P-E28), ngồi mãi ở trang viết (P-E97).
