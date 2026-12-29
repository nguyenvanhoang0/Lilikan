# Đối chiếu mục đích · Mở lại đúng chỗ, viết liền mạch, nhiều tab và khung · 2026-12-29 18:11

- **Tạo lúc** 2026-12-29 18:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 096de4cd4e7b252d4530a3a4b4d86b7401749f51 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Mở lại app thì về đúng Chương, đúng con trỏ và gõ được ngay; chỗ lệch nặng nhất là lúc rời ra tra rồi quay lại: mở một kết quả Tìm kiếm xong, «Trở lại vùng viết» đưa về Chương vừa tra, không về Chương đang viết. 0 🔴, 5 🟠, 1 🟡, 2 câu hỏi.

**Cách kiểm.** App chạy thật trên Chromium, 1440x900, có thêm 1100x900 và 1920x1080 cho chỗ đứng của con trỏ, với cầu mẫu và Truyện tự tạo 3 đến 8 Chương. Đường Tìm kiếm chạy với cầu Tauri giả của `app/tests/search-b29.spec.js`, vì cầu mẫu không rời trang khi mở kết quả. **Chưa kiểm:** app đóng gói trên Windows, Telex/VNI thật, tốc độ mở và gõ trên kho lớn, bản thảo có nhiều phiên bản (chỉ đọc phiếu P-A61).

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, `:97`) và người sửa trong lúc viết, cần tài liệu bên cạnh (cùng tệp, `:98`). Người dựng thế giới trước (`:94`) mới xem tới cột công cụ: nay chỉ có Timeline.

| Đường đi | Số lần bấm | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Mở lại app → gõ tiếp | 0 | Không; dòng đang viết bị cắt ở mép dưới (MD-10) |
| Đang viết → trang Truyện → đọc Chương 1 → về Chương 3 | 4 | Không; con trỏ về đúng chỗ. Chỉ đọc Chương 1 rồi mở lại app vẫn vào Chương 3 |
| Đang viết → Tìm kiếm → mở kết quả ở Chương khác → về chỗ viết | 2, qua Thư viện › thẻ Viết tiếp | Có: hai nút «Trở lại vùng viết» đều đưa về Chương vừa tra (MD-05) |
| Đang viết Chương 8, đặt Chương 2 bên cạnh | 7 | Có: không có lối chọn Chương 2 (MD-07) |
| Mở lại app, viết xong Chương 3 → tạo Chương 4 | 3 | Nút quay lại ghi «← Thư viện», không về Truyện (MD-09) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và app.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần vào đúng Chương, đúng bản, đúng đoạn để gõ ngay | `Lilikan-00:9`, `Lilikan-03:70`, `Lilikan-16:53`, `:88` | **Đạt**; chỗ hiện hơi lệch | Đi thử: 0 lần bấm, con trỏ đúng tới từng chữ. MD-10 |
| 2 | Tác giả truyện dài, giữa lúc viết, cần tìm một chi tiết cũ rồi trở lại đúng chỗ để không mất mạch | `Lilikan-00:9`, `Lilikan-16:91`; Lilikan-doc `nghien-cuu/Lilikan-06:9`, `:11`, `Lilikan-01:32` | **Đạt một phần** | Xem nhanh trong Tìm kiếm rồi quay lại: đúng chỗ. Mở kết quả thì không (MD-05). Từ màn khác: nút tắt (MD-06) |
| 3 | Tác giả sửa trong lúc viết cần mở Chương khác, hồ sơ, ghi chú cạnh bản văn, khóa sửa, để đối chiếu mà không rời trang | `Lilikan-09:368-384`, `Lilikan-Ho-so…:98` | **Đạt một phần** | Khung phụ chỉ đọc, chuyển quyền sửa: có. Chương bất kỳ: MD-07. Wiki, Ý tưởng, Timeline ở khung: **Chưa tới**, P-E49 |
| 4 | Tác giả viết theo mạch cần một khung viết ít thứ xung quanh, đổi chế độ mà giữ con trỏ và chỗ cuộn | `Lilikan-03:11`, `:31` (P0), `Lilikan-Ho-so…:97` | **Thiếu** | Mặc định một khung: đạt. Chế độ viết: MD-08 |
| 5 | Tác giả dùng nhiều khung cần mở lại bản thảo thì có lại bố cục và khung phụ đi cùng | `Lilikan-Tong-hop…:278`, `Lilikan-09:294` | **Chưa tới** | Qua Thư viện rồi về: P-B95 ca 16. Mở lại app: P-E68 |
| 6 | Tác giả xong một Chương hoặc đang rà cần sang Chương trước, sau ngay trong Soạn thảo để giữ nhịp | `Lilikan-16:151`, `Lilikan-Tong-hop…:279`; Lilikan-doc `nghien-cuu/Lilikan-06:130` | **Thiếu** | MD-09. Mở nhanh (P-B96) đỡ được một phần |
| 7 | Tác giả quay lại sau nhiều tuần cần đoạn dở, ghi chú tự để lại để lấy lại bối cảnh | `Lilikan-09:1093`, `:1106`; Lilikan-doc `nghien-cuu/Lilikan-01:55`, `:69` | **Đạt một phần** | Đoạn dở: có, ở thẻ Viết tiếp. Ghi chú đã ghim: thẻ chưa có, để lượt `muc-tieu-hanh-trinh` soát |

## Phát hiện

### MD-05 · 🟠 · Tra xong, «Trở lại vùng viết» đưa về Chương vừa tra, không về Chương đang viết

- **Tài liệu muốn:** «tình huống tìm một chi tiết cũ rồi trở lại bản thảo» là lời hứa cần chứng minh (Lilikan-doc `nghien-cuu/Lilikan-06:9`). «Mở từ Chương 12 lúc đang viết. Esc hoặc “Trở lại vùng viết” đưa bạn về đúng con trỏ» (`docs/thiet-ke/van-ban/M06-Tim-kiem.md:27`).
- **Hiện đang:** `searchReturn` và nút ở thanh điều hướng đều lấy `lastStudio`, tức tài liệu mở sau cùng, kể cả khi chỉ mở để đọc (`app/src/app/App.svelte:361`, `:850`, `:865`). Kết quả mở thay luôn khung Chính. Chạy thử: gõ ở Chương 2 → Tìm kiếm → «Mở ở đoạn này» ra Chương 1 (một tab, một khung, không còn Chương 2) → Tìm kiếm → «← Trở lại vùng viết»: về **Chương 1**. Nút trên thanh điều hướng cũng vậy. Bộ thử chỉ có ca chưa mở kết quả nào (`app/tests/search.spec.js`, «returns to Studio and keeps the query»).
- **Tác giả gặp gì:** đang viết Chương 80, tra màu mắt một nhân vật, mở đoạn khớp ở Chương 12. Bấm quay lại vẫn đứng ở Chương 12. Chương 12 lại đang sửa được: gõ nhầm một chữ là điểm Viết tiếp dời sang đó, mất nốt lối về qua thẻ ở Thư viện.
- **Đề xuất nhỏ nhất:** nhớ riêng tài liệu có lần sửa gần nhất; «Trở lại vùng viết» và Esc về đó. Soạn thảo mở từ Tìm kiếm có thêm lối «← Về Chương 80 đang viết». Thêm ca thử: viết ở A, mở kết quả ở B, quay lại phải là A.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S, làm cùng MD-06; liên quan P-B27 và P-B95 ca 12.
- **Ai quyết:** TL. Mở kết quả ở khung nào: Câu hỏi 1.

### MD-06 · 🟠 · «Trở lại vùng viết» tắt ở mọi trang trừ Tìm kiếm, và báo «Chưa mở tài liệu nào»

- **Tài liệu muốn:** bốn mục điều hướng cố định, có «Trở lại vùng viết» (`Lilikan-16:198`). «Nhãn ghi tài liệu đang mở; tắt khi chưa mở gì» (`docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md:62`).
- **Hiện đang:** đích chỉ có khi đang ở Tìm kiếm (`app/src/app/App.svelte:360-362`). Chạy thử: vừa viết Chương 3, sang Thư viện, trang Truyện, Cài đặt: cả ba nút mờ, chú giải «Chưa mở tài liệu nào» (`app/src/lib/i18n/vi.json:20`). P-B10 để việc này cho «phiếu sau» (dòng 181), chưa phiếu nào nhận.
- **Tác giả gặp gì:** đang viết, ra trang Truyện xem số Chương, muốn quay lại. Nút đúng tên việc đó thì mờ và nói chưa mở gì, trong khi Chương 3 vẫn mở với đủ tab, khung. Phải vòng qua Thư viện, và dễ tưởng Chương vừa viết đã bị đóng.
- **Đề xuất nhỏ nhất:** bỏ điều kiện `inSearch`; nhãn hoặc chú giải ghi tên tài liệu; chỉ tắt khi lần mở app này chưa mở tài liệu nào.
- **Phiếu hoặc bảng phải đổi:** cùng phiếu với MD-05. Thiết kế đã đúng.
- **Ai quyết:** TL.

### MD-07 · 🟠 · Hai cột, Ba cột chỉ đặt được Chương liền kề bên cạnh; Chương ở xa không có lối mở

- **Tài liệu muốn:** khung phụ nhận «Bản thảo khác» (`Lilikan-09:374`). Việc cần thử là «tra một chi tiết cách 50–100 chương» (Lilikan-doc `nghien-cuu/Lilikan-01:158`). Thiết kế có mục «Tài liệu» trên cột công cụ, liệt kê Quyển, Chương, Nháp, kèm «⊟ mở ở khung phụ» (`docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md:58`).
- **Hiện đang:** ô trống chỉ gợi ý Chương liền trước, liền sau và bản thảo (`app/src/app/StudioPage.svelte:441-466`), và là nơi duy nhất trong app thật gọi `requestFrame` (`app/src/lib/features/studio-tabs/StudioTabs.svelte:536`). Chạy thử: đang viết Chương 8, chọn Hai cột thì chỉ có «Mở Chương 7». Mở Chương 2 từ trang Truyện thì nó **thay** Chương 8. Lối duy nhất: mở Chương 3, đặt Chương 2 cạnh nó, rồi mở lại Chương 8 vào khung Chính: 7 lần bấm.
- **Phiếu đang chờ không phủ:** P-E49 chỉ có Wiki, Ý tưởng, Timeline; Mở nhanh ở P-B96 mở vào khung Chính (dòng 50). Mục tiêu của P-E68 là «Chương 12 cạnh Chương 3», đúng bố cục mà app chưa có lối thẳng để dựng.
- **Tác giả gặp gì:** viết cảnh tái ngộ ở Chương 80, muốn để cảnh chia tay ở Chương 12 bên cạnh cho khớp lời thoại. App cho chia khung nhưng chỉ mời Chương 79 và 81, nên tác giả kết luận tính năng không dùng được cho việc này.
- **Đề xuất nhỏ nhất:** ô trống thêm «Chọn Chương khác…» dùng danh sách của Mở nhanh; Mở nhanh thêm Ctrl+Enter để mở ở khung phụ (đã có ở bảng cũ `T4:40`). Bảng «Tài liệu» trên cột công cụ làm sau.
- **Phiếu hoặc bảng phải đổi:** thêm vào P-B96 (đang `san_sang`) hoặc phiếu mới ngay sau nó; nêu ở «Cần có trước» của P-E68.
- **Ai quyết:** TL.

### MD-08 · 🟠 · Chưa có chế độ Đơn giản, Tập trung, và không phiếu nào nhận

- **Tài liệu muốn:** đổi Bình thường / Đơn giản / Tập trung 1 / Tập trung 2 mà giữ con trỏ, chỗ cuộn, mức P0 (`Lilikan-03:31`). «Viết rồi sửa» cần «Chế độ tập trung» (`Lilikan-Ho-so…:97`).
- **Hiện đang:** Soạn thảo không có nút đổi chế độ, F11 không làm gì trong app. P-B23 hỏi «Để phiếu Tập trung làm?» (Bàn giao, câu 2) nhưng phiếu đó chưa có; P-E57 chỉ làm phông, cỡ chữ, độ dài. Ở 1440x900, vùng chữ cao 606 trong 900 px; phần còn lại là dải khung, đầu trang, thanh tab, thanh định dạng, chân giấy và thanh trạng thái.
- **Tác giả gặp gì:** người viết theo mạch ngồi một giờ chỉ để ra chữ, luôn thấy tab, định dạng, cột Timeline, số tiếng, và không có cách tạm cất đi. Đây là điều iA Writer làm tốt (Lilikan-doc `nghien-cuu/Lilikan-06:45`).
- **Đề xuất nhỏ nhất:** một phiếu cỡ S cho Tập trung 1 (F11, Esc để thoát): ẩn thanh điều hướng và đầu trang, vẫn hiện trạng thái lưu và lỗi. Hai chế độ kia làm sau.
- **Phiếu hoặc bảng phải đổi:** phiếu mới. Thiết kế đã có (A24 dòng 152, đặc tả màn 23/11 dòng 115–118).
- **Ai quyết:** chủ dự án chọn có vào bản đầu không (Câu hỏi 2).

### MD-09 · 🟠 · Viết xong một Chương phải rời Soạn thảo mới sang được Chương kế

- **Tài liệu muốn:** «Duyệt mục trước hoặc sau cùng loại Chương» ngay trong Soạn thảo (`Lilikan-16:151`), chủ dự án chốt có cho Chương (`Lilikan-Tong-hop…:279`). Dấu hiệu tác giả quay lại là «mở Lilikan để làm chương tiếp theo» (Lilikan-doc `nghien-cuu/Lilikan-06:130`).
- **Hiện đang:** Soạn thảo không có Chương trước, sau, cũng không có «Chương mới». Nút quay lại theo đường đã đi, nên sau khi mở lại app nó là «← Thư viện» dù Chương thuộc Truyện (`app/src/app/App.svelte:365-372`). Chạy thử: từ cuối Chương 3 tới Chương 4 trống mất 3 lần bấm, qua hai trang. P-B96 sẽ cho nhảy tới Chương đã có bằng Ctrl+P, chưa cho tạo Chương kế hay đi lần lượt.
- **Tác giả gặp gì:** người đăng kỳ viết liền hai Chương mỗi tối phải ra Thư viện, tìm Truyện, kéo xuống bấm «Chương mới». Người đọc rà từ Chương 1 lặp lại đường đó ở mỗi Chương.
- **Đề xuất nhỏ nhất:** cuối trang có «Chương sau»; ở Chương cuối thì là «Chương mới». Chương thuộc Truyện thì nút quay lại luôn về Truyện.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S; A0 đầu trang Soạn thảo.
- **Ai quyết:** TL.

### MD-10 · 🟡 · Mở lại đúng con trỏ, nhưng dòng đang viết nằm sát mép dưới và bị cắt

- **Tài liệu muốn:** mở lại «đúng Doc, revision và vị trí tương ứng» (`Lilikan-16:91`); lệnh ghi điểm Viết tiếp có chỗ cho vị trí cuộn (`docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md:289`).
- **Hiện đang:** app luôn gửi `scroll_ratio: null` (`app/src/lib/workspace/writing-session.ts:378`) và chỉ cuộn vừa đủ tới con trỏ (`app/src/lib/workspace/caret.ts:54`). Khi viết giữa Chương, dòng có con trỏ bị cắt 9 px ở cả ba cỡ cửa sổ đã thử; ở cuối Chương cắt 3 px. Gõ một chữ thì hiện đủ.
- **Tác giả gặp gì:** sửa giữa Chương rồi mở lại: thấy phần trước, không thấy câu ngay sau chỗ đang sửa, phải cuộn để đọc lại.
- **Đề xuất nhỏ nhất:** lúc mở lại, đặt dòng con trỏ ở khoảng giữa vùng viết; chưa cần lưu vị trí cuộn.
- **Phiếu hoặc bảng phải đổi:** thêm một hàng vào P-E70.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Mở một kết quả Tìm kiếm khi đang viết thì mở ở đâu?** Nay nó thay Chương đang viết ở khung Chính (P-B95 ca 12). **Đề xuất:** đủ chỗ thì mở ở khung phụ, chỉ đọc, Chương đang viết giữ nguyên; không đủ chỗ thì mở như nay, kèm lối về ở MD-05.
2. **Chế độ Tập trung có vào bản đầu không?** **Đề xuất:** có, chỉ Tập trung 1. Lời hứa là «mở là viết ngay», và `Lilikan-03:31` xếp mục này vào P0.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: nhớ tab và khung khi mở lại app (P-E68), Wiki, Ý tưởng, Timeline ở khung (P-E49), Mở nhanh và Bảng lệnh (P-B96), «Viết tiếp» làm nút chính ở Thư viện (P-E74), mất focus sau «Thử lại» (P-E70 hàng 1), phông và cỡ chữ (P-E57).
