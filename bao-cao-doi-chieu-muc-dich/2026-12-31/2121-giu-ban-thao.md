# Đối chiếu mục đích · Không mất chữ: tự lưu, sự cố, sao lưu, phục hồi · 2026-12-31 21:21

- **Tạo lúc** 2026-12-31 21:21 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [30/12 20:18](../2026-12-30/2018-giu-ban-thao.md).
- **Main** 5dbef206b9dc51aaa25bd75e4c85f46c79042ea8 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Hai lỗi phục hồi của lượt trước (MD-190, MD-191) đã sửa. Chỗ lệch nặng nhất: máy hỏng thì phục hồi có thể thiếu trọn buổi viết cuối, dù bản sao lưu của buổi đó nằm ngay trong cùng thư mục và app không nói. 1 🔴, 2 🟠, 0 🟡, không có câu hỏi.

**Cách kiểm.** Sao lưu, hỏng máy, phục hồi và nhập gói chạy qua lệnh thật (IPC của adapter, Linux) bằng hai ca thử tạm ngoài repo. Màn chạy trên `main`, Chromium 1440x900, cầu mẫu. Chạy lại bộ thử sẵn có: 52 ca adapter (kho thứ hai, nhận ra bản sao lưu, gói Toàn Thư viện, lần đầu mở app) và 35 ca màn (`vault-list`, `first-run`, `vault-recovery`); đều đạt. MD-300 chỉ đọc mã và phiếu.

**Chưa kiểm:** app đóng gói trên Windows, tắt nguồn thật, đầy ổ, rút USB thật, kho lớn, nâng cấp giữa hai bản app thật. Phần lưu lỗi rồi tự lưu lại không đi thử lại; lượt trước đã đạt. Các PR đang mở (#1636, #1637, #1667, #1679) không chạy.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (Hồ sơ `:90`): viết hai buổi liền rồi máy hỏng. Người sửa trong lúc viết (Hồ sơ `:98`): sửa hỏng một Chương, dựng lại bản cũ cạnh kho đang viết. Người dựng thế giới trước (Hồ sơ `:94`) chỉ xét qua mã, ở MD-298.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Cài đặt › Dữ liệu › «Phục hồi toàn Thư viện…» trên máy đang viết → mở kho mới | Được: 4 lần bấm, có tên gợi ý theo ngày giờ | Không |
| Ở kho bản sao → «Về kho đang viết» | 1 lần bấm | Không |
| Ở kho bản sao, viết tiếp một buổi, đóng app, hôm sau mở lại | App vào kho cũ, không thấy chữ tối qua | Có (MD-299) |
| Viết hai buổi cách nhau dưới 24 giờ, máy hỏng, chép thư mục kho sang máy mới, phục hồi | Báo «Đã phục hồi», thiếu cả buổi thứ hai | Có (MD-298) |
| Tự nhập gói Truyện mới hơn nằm trong thư mục đó | Lấy lại đủ, nhưng phải chỉ đúng thư mục `package` sâu sáu cấp, tên toàn mã | Có (MD-298) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «09», «10», «13» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun, lưu trữ và sao lưu; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang gõ mà app hoặc máy tắt đột ngột, hay lưu bị lỗi, cần giữ được chữ và mở lại đúng bản đã lưu | 03 `:30`, `:78`; 17 `:247`, `:254` | **Đạt** ở phần đã kiểm | Lượt trước đi thử đủ; mốc cũ hỏng không còn chặn mở app (P-G40) |
| 2 | Tác giả lỡ xóa hoặc sửa hỏng cần lấy lại một đoạn hay bản trước đó, để dám sửa mạnh tay | LD `01:103`, `:163`; 09 `:405` | **Đạt một phần** | Trong ngày: **Chưa tới**, P-E95 (PR #1636). Mốc cuối phiên hay thiếu: P-F44 |
| 3 | Tác giả không nhớ việc sao lưu cần app tự làm cuối phiên và làm bù lần mở sau | 10 `:50-51`; 17 `:632` | **Đạt** với từng Truyện | Hai buổi ra hai gói Truyện. Ngồi mãi ở trang viết: **Chưa tới**, P-E97 (PR #1637) |
| 4 | Tác giả cần biết bản sao lưu phủ tới đâu, để kịp sửa trước khi cần tới | 10 `:46`, `:53` | **Đạt một phần** | Cài đặt ghi giờ từng phạm vi, Thư viện nhắc cùng ổ một lần (P-E78). Lúc phục hồi thì không nói phần thiếu: MD-298 |
| 5 | Tác giả đổi máy hoặc hỏng ổ cần dựng lại cả Thư viện từ bản sao lưu, để viết tiếp | 03 `:37` (P0), `:81`; 10 `:29`; LD `07:103` | **Sai** với buổi viết cuối | MD-298. Nhật ký viết: **Chưa tới**, P-G65. Bản đang viết hỏng: **Chưa tới**, P-G11 |
| 6 | Tác giả cần dựng bản sao lưu thành kho mới cạnh kho đang mở, đổi qua lại được, để lấy lại thứ đã mất mà không đè bản đang viết | 09 `:192`; 17 `:658` | **Đạt một phần** | Dựng, mở, về: đạt (P-G43). Viết tiếp ở bản sao: MD-299 |
| 7 | Tác giả đã có truyện trong app, khi lên bản mới, cần quay lui được nếu bước nâng cấp làm hỏng kho | 17 `:656`, `:870`; 13 `:166`, `:231`; LD `07:17` | **Thiếu** | MD-300 |

Tệp sao lưu đọc được bằng công cụ thường (10 `:29`): vẫn **Chưa tới**, P-A94. Chuyển thư mục kho: **Chưa tới**, P-A93.

## Phát hiện

### MD-298 · 🔴 · Phục hồi trên máy mới thiếu buổi viết cuối, dù bản sao lưu của buổi đó nằm ngay bên cạnh

- **Tài liệu muốn:** cuối phiên «cập nhật bộ tệp» tới mốc đã ghi bền (10 `:50`), và bộ tệp dùng để «dựng lại dự án» (10 `:29`). Phục hồi toàn dự án là P0 trước beta (03 `:37`). Tác giả «xem vị trí và độ phủ sao lưu theo phạm vi» (10 `:46`).
- **Hiện đang:** app giữ hai loại gói với hai nhịp. Gói của từng Truyện làm mỗi lần rời trang viết. Gói Toàn Thư viện chỉ làm lại khi gói trước đã quá 24 giờ (`crates/lilikan-core/src/foundation/n1_vault/backup/library.rs:13-26`, P-A92 ca 3). Phục hồi chỉ dùng gói Toàn Thư viện.
  - Chạy qua lệnh thật: buổi một viết Chương 1, rời trang viết. Buổi hai sửa Chương 1, thêm Chương 2, rời trang viết. Thư mục kho có hai gói Truyện, một gói Toàn Thư viện. Trạng thái lúc đó: Truyện đã sao lưu, Toàn Thư viện chờ sao lưu.
  - Chép thư mục sang vùng dữ liệu trống, phục hồi: báo xong. Chỉ có Chương 1 với chữ của buổi một; Chương 2 không có.
  - Câu hỏi lúc nhận ra thư mục chỉ nêu «Bản mới nhất có {count} Truyện, sao lưu lúc {date}» (`vi.json:77`), hộp xong ghi «Đã phục hồi». Không chỗ nào nói trong thư mục còn gói Truyện mới hơn. Lõi có đi qua các gói Truyện nhưng chỉ để biết «có hay không» (`backup/discovery.rs:94-100`).
  - Nhập tiếp gói Truyện mới nhất, chọn «Nhận từ gói», thì chữ về đủ cả hai Chương. Dữ liệu còn nguyên, chỉ thiếu lời báo và lối lấy. Chỉ vào thư mục kho, thư mục `backup` hay thư mục thế hệ thì đều `io.unreadable`.
  - Ý tưởng và hồ sơ ở Thư viện không thuộc Truyện nào thì chỉ có gói Toàn Thư viện, nên phần sửa trong ngày không có ở gói nào khác (đọc mã, chưa chạy).
- **Phiếu đang chờ không phủ:** P-A90 ca 14 cho «Chọn thư mục gói…» nhận thư mục kho, nhưng tác giả phải tự biết là còn thiếu. P-G65 chỉ nói nhật ký tới giờ nào. P-C30 có ca «viết ba ngày rồi dựng lại ở máy khác» nhưng không đòi phải có chữ của buổi cuối.
- **Tác giả gặp gì:** tối thứ Ba viết 2.000 tiếng, app sao lưu Truyện ra USB. Sáng thứ Tư ổ cứng hỏng. Mua máy mới, cắm USB, phục hồi, app báo xong. Tối đó mở Chương 40 thì không thấy cảnh vừa viết, tin là đã mất và viết lại. Tệ hơn: không để ý, viết tiếp từ bản cũ, rồi mới thấy hai bản lệch nhau.
- **Đề xuất nhỏ nhất:** lúc dò thư mục, lõi trả thêm các gói Truyện và bản thảo độc lập của cùng kho công bố sau gói Toàn Thư viện được chọn. Hộp phục hồi nêu «Có 1 Truyện được sao lưu sau bản này, mới nhất 21:04 tối qua.» Dựng kho xong thì nhập tiếp các gói đó bằng đường Nhập gói sẵn có, nhận bản từ gói; kho vừa dựng chưa có chữ mới nên không đè gì. Gói nào nhập lỗi thì kho vẫn mở được, và nêu tên gói. Chưa kịp làm phần nhập thì ít nhất phải có câu báo. Hộp ở Cài đặt cùng một luật.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ M, hạng Cơ chế (N1), chặn P-C30. P-C30 thêm ca: hai buổi cách nhau dưới 24 giờ, phục hồi ở máy khác, có đủ chữ của buổi cuối. Bảng B4 mục 2 thêm dòng về gói mới hơn. Giữ nhịp 24 giờ của P-A92.
- **Ai quyết:** TL.

### MD-299 · 🟠 · Viết tiếp trong kho bản sao thì hôm sau app mở kho cũ mà không nói

- **Tài liệu muốn:** khi mở lại, tác giả vào đúng chỗ đang viết (03 `:30`). Kho thêm từ bản sao lưu là một Thư viện riêng, không trộn (17 `:658`).
- **Hiện đang:** P-G43 ca 8c chọn đúng hướng: mở app thì vào kho chính, trừ khi đã bấm «Dùng kho này làm kho chính» (`src-tauri/src/vault.rs:541-549`). Nhưng app không nói luật đó ở lúc nào.
  - Chạy qua lệnh thật: Chương ở kho chính bị sửa hỏng → phục hồi bản tốt thành kho mới → mở → viết tiếp → mở lại app: vào kho chính, Chương vẫn là bản hỏng. Chữ viết tối qua chỉ có trong kho bản sao.
  - Dải ở bản sao chỉ ghi «Đây là bản sao từ bản sao lưu 04:44, 12/12/2026.» và nút «Về kho đang viết». Gõ xong, dải không đổi (đi thử trên màn). Lệnh giữ kho này nằm trong menu ⋯ (`app/src/app/VaultCopyStrip.svelte:33-66`).
  - Hôm sau ở kho chính không có dòng nào nhắc. Danh sách kho ở Cài đặt có ghi giờ mở, nhưng phải tự nghĩ ra mà vào xem.
- **Tác giả gặp gì:** lỡ dán đè Chương 14, phục hồi bản chiều qua. Thấy Chương 14 đúng rồi thì viết luôn 1.500 tiếng. Sáng sau mở app: Chương 14 lại hỏng, 1.500 tiếng không thấy đâu. Với người vừa suýt mất chữ một lần, đây là điều đáng sợ nhất. Chữ vẫn còn trong kho kia, nên xếp 🟠.
- **Đề xuất nhỏ nhất:** khi kho bản sao có lượt lưu ra chữ mới, dải đổi thành «Bạn đang viết trong bản sao. Lần sau mở app sẽ vào «Kho Lilikan».» với hai nút ngang nhau: «Dùng kho này làm kho chính», «Về kho đang viết». Mở app vào kho chính mà bản sao có chữ viết sau lần mở kho chính trước đó, thì Thư viện có một dòng «Tối qua bạn viết ở kho «Kho phục hồi…»» kèm «Mở kho đó», ẩn được. Không đổi luật ca 8c, không hỏi lúc đang gõ.
- **Phiếu hoặc bảng phải đổi:** thêm một hàng vào P-F88, cạnh hàng 4 và 5 đang sửa đúng phần này. Dòng ở Thư viện cần một dấu «đã viết» ở sổ kho.
- **Ai quyết:** TL.

### MD-300 · 🟠 · Lên bản app mới thì kho đổi định dạng ngay, không giữ bản để quay lui; chưa phiếu nào nhận

- **Tài liệu muốn:** «Trước bước có thể đổi định dạng, kiểm điểm quay lui và dung lượng tạm» (17 `:656`); ca KT-35 đòi «mở lại từ điểm quay lui đã kiểm» (17 `:870`); «Có bản sao an toàn trước migration» cho bản cập nhật đầu tiên (13 `:166`), và cách cứu khi cập nhật làm kho không mở được là «dùng bản sao trước migration» (13 `:231`). LD `07:17` xếp việc này trước bộ cập nhật đầu tiên.
- **Hiện đang:** mở kho là chạy luôn mọi bước nâng cấp còn thiếu trên tệp đang dùng, trong một giao dịch (`crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs:223-261`). Bước nào báo lỗi thì trả lại hết, phần này tốt. Bước chạy xong mà sai thì không còn bản cũ: không chỗ nào chép kho trước khi nâng cấp.
  - Lượt sao lưu bù chạy **sau** khi kho đã nâng cấp. Gói có từ trước chỉ là gói của buổi trước, và gói Toàn Thư viện có thể cũ tới một ngày (MD-298).
  - Cài lại bản app cũ cũng không cứu được: bản cũ gặp kho đã nâng cấp thì từ chối mở (`vault.format_newer`, P-C29 ca 5).
  - Tìm «điểm quay lui», «KT-35», «DL-13», «bản sao trước» ở `docs/phieu/` và Kế hoạch đợt 5 và 6: không có. P-C29 chỉ kiểm bộ cài không đụng vào dữ liệu.
- **Tác giả gặp gì:** người thử đang viết Chương 30 trên bản beta đầu. Giả sử một bước nâng cấp ở bản hai có lỗi: mở lên thấy tag và cảnh dự kiến của nửa Truyện biến mất. Cài lại bản một thì app nói kho do bản mới hơn tạo. Chỉ còn cách phục hồi gói cũ, mất phần viết sau gói đó.
- **Đề xuất nhỏ nhất:** kho đã có dữ liệu mà còn bước nâng cấp chưa chạy thì chép `workspace.sqlite3` và `journal.sqlite3` sang thư mục riêng trong vùng dữ liệu trước, bằng `VACUUM INTO` như `backup/support.rs:327` đang làm; đọc kiểm được rồi mới nâng cấp. Giữ một bản, của lần nâng cấp gần nhất. Thiếu chỗ thì nói rõ và chưa nâng cấp. Lối mở lại bản đó dùng chung với màn kho hỏng của P-G11; bản beta có thể chỉ cần ghi chỗ để vào nhật ký báo lỗi.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S hoặc M (N1). Bản beta đầu chưa cần. Phải có từ bản thứ hai gửi ra ngoài, vì chính bản mới chạy bước nâng cấp.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-11, MD-12, MD-14 | Đã sửa 30/12. Rút ổ USB thật vẫn chờ Người kiểm |
| MD-13 | Còn. P-E95 đang ở PR #1636 |
| MD-15 | Còn. P-A94, làm được ngay, chưa có người nhận |
| MD-190 | **Đã sửa** (P-G43, #1545): phục hồi cạnh kho đang mở ra kho mới có mã mới, kho gốc giữ nguyên |
| MD-191 | **Đã sửa** (P-G43, #1545): Cài đặt › Dữ liệu có danh sách kho và «Mở kho khác…» |
| Câu hỏi 30/12 | Đã trả lời 30/12 22:42 và đã làm (P-E78 ca 9 đến 11); phần kho bản sao còn ở P-F88 hàng 4 |

Đã có nơi nhận nên không ghi lại: bản đang viết hỏng (P-G11), nhật ký viết không về khi phục hồi (P-G65), gói mới nhất hỏng thì chọn gói khác (P-F88 hàng 1), đổi nơi lưu mà ổ mới còn trống (P-F88 hàng 4c), mất thư mục kho thì ghi «Chưa có» gói (P-F42 hàng 5b), lịch sử không được dọn (P-G70).
