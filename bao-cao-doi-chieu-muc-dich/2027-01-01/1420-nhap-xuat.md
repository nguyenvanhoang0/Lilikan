# Đối chiếu mục đích · Đưa truyện vào, mang truyện ra, đổi máy · 2027-01-01 14:20

- **Tạo lúc** 2027-01-01 14:20 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 13:18](../2026-12-31/1318-nhap-xuat.md).
- **Main** 35bc264f29b36363d8cfdbc40786519b2434557d · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nhập gói nay chạy thật, nhưng không nói bản nào mới hơn: Chương chỉ sửa ở nhà cũng hỏi như Chương vừa viết ở máy kia, hai mốc sửa cùng ngày trông y nhau. Bấm nhận tất cả thì bản mới ở nhà bị bản cũ thay. 0 🔴, 2 🟠, 0 🟡, 1 câu hỏi.

**Cách kiểm.** Lượt này soát kỹ phần mới gộp từ lượt trước: nhập gói (P-E28, P-G28, P-A89).

- Lõi thật trên `main` (Linux): sáu ca tạm dựng «máy xách tay» và «máy ở nhà» từ cùng một gói, sửa mỗi máy một phần rồi nhập. Đã xóa, không vào repo.
- Màn Nhập gói thật, Chromium 1440x900, bộ lệnh mẫu với gói do tôi đặt, giờ máy 07:30 ngày 1/1.
- Bộ thử sẵn có của lõi: nhập gói 93 đạt; đọc bản thảo và xuất 149 đạt, 1 bỏ qua.

**Chưa kiểm:** cửa sổ Tauri, Windows, hộp chọn tệp thật; một gói đi trọn từ màn tới lõi; nút xuất gói (P-A90, #1698 chưa gộp); màn nhập bản thảo Word (P-G35 ở #1797, P-F66 chưa có).

**Kiểu tác giả đã đi thử:** người đăng kỳ viết ở hai máy, tối viết máy xách tay, sáng nhập về; người dựng thế giới trước khi viết, sửa hồ sơ Wiki ở cả hai máy.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Chỉ máy xách tay viết Chương 14; nhập, không chọn gì | Chương 14 ở nhà vẫn là bản cũ; khung ghi «Đã nhập 2 mục», không nhắc Chương 14 | Có (MD-363) |
| Ở nhà đã sửa Chương 1, 2; máy kia chỉ viết Chương 4; «Nhận bản trong gói» cho tất cả | Chương 4 mới, nhưng Chương 1, 2 về bản cũ | Có (MD-363) |
| Như trên, chọn Giữ cho Chương 1, 2; tối sau nhập gói mới | Lại hỏi Chương 1, 2. Thử ba tối, cả ba đều hỏi | Có (MD-363) |
| Hồ sơ Hạnh sửa ở nhà, Lão Lục sửa ở máy kia; nhận tất cả | Lão Lục mới; tóm tắt mới của Hạnh không còn ở bảng nào trong kho | Có (MD-363) |
| Hai máy cùng thêm Chương mới | Chương hai bên xen vào nhau, không hỏi, không báo | Có (MD-364) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «10», «13», «16» là các tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dùng Word, đã có nhiều Chương, cần đưa một phần truyện thật vào để viết tiếp ngay | LD `06:44`, `06:50`; 13 `:104` | **Chưa tới**, phần lõi đạt | P-G67 đã gộp; P-G35 (#1797), P-F66 |
| 2 | Tác giả mang truyện giữa hai máy cần xem mốc và chỗ khác để chọn đúng bản | 10 `:42`; 16 `:237`; 17 `:651` | **Đạt một phần** | Nhận đủ chữ và tên (P-G28). Không biết bên nào mới: MD-363 |
| 3 | Tác giả nhập gói vào Truyện đã có cần một kết quả giải thích được | 13 `:54` | **Đạt một phần** | Cùng gói nhập lần hai thì không có gì mới. Chương mới hai bên xen nhau: MD-364 |
| 4 | Tác giả gửi biên tập cần xuất đúng Chương, đúng bản | LD `01:103` | **Đạt một phần** | Số và tên tệp đúng (P-G29). Đúng bản đang hiện: P-G52. Word: đợt 6 |
| 5 | Tác giả đăng web cần chép Chương ra mà chữ nghiêng còn đúng | LD `01:99`; 03 `:32` | **Chưa tới** | P-F05 (MD-147) |
| 6 | Tác giả đổi máy cần dựng lại đủ truyện từ bản sao lưu | 13 `:76`; 10 `:29` | **Chưa tới** | P-G72 (#1734), P-G65 (#1679), P-G11 (#1689), rồi P-C30 |
| 7 | Tác giả luôn cần đọc và xuất được tác phẩm, kể cả khi app không cho sửa | 13 `:233` | **Chưa tới** | P-A90 ca 10, 13 (MD-149) |

## Phát hiện

### MD-363 · 🟠 · Nhập gói không nói bản nào mới hơn: nhận tất cả thì bản mới ở nhà bị bản cũ thay

- **Tài liệu muốn:** cùng ID mà khác đầu nội dung thì «xem trước mốc và khác biệt để tác giả chọn» (10 `:42`); với dự án đã có thì «xem phần chênh lệch» (16 `:237`).
- **Hiện đang:** lõi chỉ hỏi chữ hai bên có giống nhau không (`import/reconcile.rs`, `inspect`), không hỏi bên nào đi tiếp từ bên nào. Ba hệ quả:
  - **Chỉ ở nhà sửa cũng bị hỏi.** Máy xách tay không chạm Chương 1, 2, gói mang đúng bản cũ mà máy nhà đã có trong lịch sử. Hai Chương vẫn vào danh sách «cần bạn chọn», đứng cạnh Chương 4 thật sự mới.
  - **Hai mốc trông như nhau.** Khác ngày hôm nay thì màn bỏ giờ (`labels.ts:31`, `editedAt`). Sửa ở nhà 08:15, ở máy kia 22:40, sáng hôm sau nhập: «Trong kho sửa 31/12/2026 · trong gói sửa 31/12/2026».
  - **Hỏi lại mãi.** Mục đã chọn Giữ thì gói hôm sau hỏi lại, vì máy kia vẫn mang bản cũ. Danh sách dài thêm theo mỗi Chương sửa ở nhà.
- **Tác giả gặp gì:** tối viết nốt Chương 14 trên máy xách tay, ban ngày ở nhà đã sửa 10 Chương cũ. Sáng nhập gói thấy 11 Chương «khác nhau», ngày giống nhau.
  - Bấm «Nhận bản trong gói» cho tất cả: 10 Chương vừa sửa về bản cũ. Chữ còn trong lịch sử, nhưng phải nhớ và lấy lại từng Chương. Hồ sơ Wiki thì mất hẳn phần sửa (HD-435; P-F98, P-G85 đã nhận phần báo và giữ bản).
  - Để nguyên rồi bấm Nhập: Chương 14 không vào, khung chỉ ghi «Đã nhập 2 mục», tác giả viết tiếp trên bản thiếu.
- **Đề xuất nhỏ nhất:**
  1. Màn luôn ghi cả giờ khi hai mốc cùng ngày: «31/12 08:15 · 31/12 22:40».
  2. Lõi trả thêm hướng khác nhau cho Chương, bản thảo: `local_ahead` khi bản trong gói đã có trong lịch sử ở máy, `incoming_ahead` khi ngược lại, `both` khi hai bên cùng sửa. So được bằng mã mốc và khóa nội dung; gói thường mang lịch sử, lịch sử đã dọn thì trả `both`. Hồ sơ, ý tưởng không có lịch sử nên luôn là `both`.
  3. `local_ahead` thì không hỏi, gom thành một dòng «10 Chương ở máy này mới hơn, giữ nguyên». Hai loại kia ghi «Gói mới hơn», «Cả hai máy đều sửa».
  4. Khung kết quả nêu mục đã giữ: «Giữ như máy này: Chương 14 · Lá thư gấp tư».
- **Phiếu hoặc bảng phải đổi:** ý 1, 4 vào P-F98, còn `san_sang`, chưa ai nhận. Ý 2, 3 là phiếu lõi mới cỡ S, cùng thư mục với P-C46, P-G46; nên xong trước P-C30. B4 dòng 196–201.
- **Ai quyết:** TL. Mặc định cho «Gói mới hơn» là Câu hỏi 1.

### MD-364 · 🟠 · Hai máy cùng thêm Chương thì nhập xong các Chương xen vào nhau, không báo

- **Tài liệu muốn:** nhập lại vào dự án đã có phải «có kết quả có thể giải thích» (13 `:54`); «ưu tiên giải quyết rõ các xung đột rồi mới ghi» (10 `:42`).
- **Hiện đang:** Chương mới trong gói giữ nguyên khóa thứ tự của máy kia. Hai máy xuất phát từ cùng một Truyện nên Chương thêm vào cuối nhận đúng cùng khóa, và thứ tự giữa chúng theo mã ngẫu nhiên. Ca thử, nhà thêm Chương 3, 4, máy xách tay thêm 3, 4, 5:
  - Sau khi nhập: 1, 2, 3 (nhà), 3 (xách tay), 4 (xách tay), 4 (nhà), 5 (xách tay). Chạy lần khác thì thứ tự trong từng cặp đổi.
  - Bản xem trước ghi «3 mục mới», 0 mục cần chọn; khung kết quả ghi «3 Chương». Không tên, không chỗ đứng.
  - Dời tiếp cũng lệch: đưa Chương 1 vào ngay trước «3 (xách tay)» thì nó đứng trước cả «3 (nhà)», lõi vẫn báo xong. P-A70 đã sửa đúng lỗi trùng khóa này cho lượt Hoàn tác, đường nhập gói thì chưa.
- **Tác giả gặp gì:** tuần đi xa viết ba Chương trên máy xách tay, quên rằng ở nhà đã có hai Chương nháp mới. Nhập về, mạch kể thành xen kẽ: số Chương đổi, tệp xuất và bản đọc thử gửi đi sai thứ tự, mà app báo xong bình thường.
- **Đề xuất nhỏ nhất:** khi cả hai bên có Chương mới sau cùng một Chương, xếp cả nhóm của gói liền nhau ngay sau nhóm của máy, cấp khóa mới nên không trùng. Xem trước ghi một câu: «3 Chương mới trong gói sẽ đứng sau Chương 4». Không hỏi thêm.
- **Phiếu hoặc bảng phải đổi:** chung phiếu lõi với MD-363; một câu ở P-F98 hoặc màn của phiếu đó. P-G28 đã để «nhận thứ tự Chương» ngoài miền, nhưng đó là Chương có ở cả hai máy, không phải Chương mới.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Chương chỉ sửa ở máy kia, máy này không chạm, thì có chọn sẵn «Nhận từ gói» không?** Nay mọi mục đều chọn sẵn «Giữ trong kho» (B4 dòng 201), nên bấm Nhập luôn thì chữ viết tối qua không vào. *Đề xuất:* có, chỉ cho Chương và bản thảo, vì không có gì ở máy này bị bỏ và bản cũ vẫn trong lịch sử. Cả hai máy cùng sửa, hồ sơ Wiki và ý tưởng thì vẫn chọn sẵn Giữ. Cần ý 2 của MD-363 trước.

## Mục cũ của việc này

| Mục | Nay |
|---|---|
| MD-145 Nhận Chương đã đổi tên, đổi chỗ ở máy kia | **Đã sửa 1/1**, P-G28 (#1652). Ca của lõi đạt; màn có câu «Vị trí giữ như máy này.» |
| MD-147 «Sao chép» ra dấu sao hoặc mất nghiêng | **Còn**, P-F05 `cho` |
| MD-148 Xuất Word | **Còn**, Kế hoạch đợt 6 |
| MD-149 Kho chỉ đọc không xuất Markdown được | **Còn** trên `main`; đã làm ở #1698 (P-A90 ca 13), chờ gộp |
| MD-150 Gói tên `.zip`, không có ngày | Phần nhập **đã sửa** (P-E28 nhận cả hai đuôi); phần xuất ở #1698 |
| MD-269 Tên Chương ở dòng dưới | Lõi **đã sửa 1/1**, P-G67 (#1668); bộ thử đạt. Chưa có màn |
| MD-270 Nhập từ Chương 41 | Lõi trả số gốc (P-G67); câu báo ở P-F66 ca 2c, số khởi đầu ở P-G69 (#1816) |
| MD-271 Nhiều tệp Word, tệp nhiều Chương | Lõi **đã sửa 1/1**, P-G67; hộp chọn nhiều tệp ở P-G35 |
| MD-272 «Chap 1», «[Chương 1]», tách thêm | Lõi **đã sửa 1/1**, P-G67; ô «Dòng bắt đầu bằng…» ở P-F66 ca 2b |

Câu hỏi 1 của lượt trước (số của Chương đầu tiên): đã chốt có, P-G69.

Đã có nơi nhận nên không ghi lại: câu «bản đang có vẫn còn trong lịch sử» sai với hồ sơ (HD-435, P-F98, P-G85); rời màn khi đang nhập thì không báo (HD-436, P-F42); bản thảo đã thành Chương ở máy kia (P-C46 Phần 2); hai hồ sơ đã gộp (P-G46); nhập bản dịch có sẵn (MD-352).
