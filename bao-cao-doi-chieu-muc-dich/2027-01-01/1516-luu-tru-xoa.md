# Đối chiếu mục đích · Lưu trữ, xóa, khôi phục: dọn được mà không sợ · 2027-01-01 15:16

- **Tạo lúc** 2027-01-01 15:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; hai lượt trước là [30/12 13:11](../2026-12-30/1311-luu-tru-xoa.md) và [31/12 14:14](../2026-12-31/1414-luu-tru-xoa.md).
- **Main** 05a5dea128648b68aa59a3370a5b5b219946a92d · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: dời một Quyển (P-G80) thì Chương đã cất của Quyển đó không đi theo, lấy lại nó đứng cuối mạch kể, sau cả Quyển khác. 0 🔴, 1 🟠, 2 🟡, không có câu hỏi mới. Chín mục cũ đều có phiếu; trên màn vẫn chưa mục nào đổi.

**Cách kiểm.** Lõi thật trên Linux: hai ca thử tạm ở bản sao ngoài repo, không đưa lên, cho Chương đã cất khi Quyển của nó dời chỗ và cho Quyển đã cất khi Quyển bên cạnh dời chỗ. Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu: cất rồi lấy lại một Chương từ trang Quyển.

**Chưa kiểm:** cửa sổ Tauri; Windows; 1.100 px và chủ đề khác (việc của prompt A). «Đưa lên trước» của Quyển chưa có nút (P-E91) và lệnh của P-G80 chưa viết, nên ca thử ghép hai lệnh đang có, `lib_chapters_move` và `lib_volume_move`, theo đúng cách P-G80 tả. Phần quan hệ, lịch, hệ bậc ở MD-367 mới đọc mã và phiếu, chưa bấm. PR #1769 (P-G31) mới đọc thân PR.

**Kiểu tác giả đã đi thử:** người viết dài theo mạch, cắt Chương rồi sắp lại Quyển; người dựng thế giới trước khi viết, thử rồi bỏ lịch, hệ bậc, quan hệ.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Trang Quyển › ⋯ của Chương 4 › Lưu trữ | 2 lần bấm, có Hoàn tác và «Xem trong Lưu trữ» | Không |
| Thư viện › tab Lưu trữ › Khôi phục | Chương về đúng chỗ, «vị trí 4» | Không |
| Cất một Chương của Quyển 2, đưa Quyển 2 lên trước Quyển 1, lấy lại Chương (ở lõi) | Chương đứng sau mọi Chương của Quyển 1 | Có (MD-365) |
| Cất Quyển 2, đưa Quyển 1 xuống sau Quyển 3, lấy lại Quyển 2 (ở lõi) | Quyển đứng đầu Truyện, không hỏi | Có (MD-366) |
| Bỏ lịch, hệ bậc, quan hệ rồi tìm ở Lưu trữ (đọc phiếu) | không có ở đó, mỗi thứ nằm một nơi | Có (MD-367) |

## Mong muốn và hiện trạng

Nguồn đọc lại trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09» là tệp cùng số ở `docs/hien-hanh/`; «02/12» là `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả cắt một Chương khỏi mạch truyện cần cất nó cùng cảnh, bản thảo, phiên bản, có Hoàn tác, để cắt mà không mất chữ | 02/12 `:113`; 09 `:193` | **Đạt** | Đi thử lại trên màn |
| 2 | Tác giả bỏ cả một Quyển ở giữa cần lấy lại được đúng chỗ, đủ mọi thứ | 02/12 `:64` đến `:73`; 09 `:244` | **Đạt một phần** | Các Chương của Quyển về liền nhau trong cả ba ca; chỗ đặt khi hàng xóm đã đổi: MD-366 |
| 3 | Tác giả đổi ý sau nhiều ngày, khi truyện đã sắp lại, cần Chương về đúng chỗ trong Quyển của nó | 09 `:193`, `:244`; A20 `:293` | **Sai** khi cả Quyển đã dời | MD-365 |
| 4 | Tác giả cần tìm, nhận ra và lấy lại mọi loại mục đã bỏ | 09 `:193`; LD `01:75`, `01:107` | **Đạt một phần** | Đọc chữ, nhận ra mục chưa tên, Arc, cảnh: P-F65. Loại nằm ngoài trang: MD-367 |
| 5 | Tác giả cất một thứ đang được nơi khác dùng cần biết chỗ nào bị ảnh hưởng | 02/12 `:113`; 09 `:739` | **Chưa tới** phần báo trước | P-E42, P-G50, P-G77, P-F67 |
| 6 | Tác giả có quyền xóa hẳn nháp, ghi chú của mình và biết trước mất gì | LD `01:107`; 09 `:193` | **Chưa tới**, chờ chủ dự án | Kế hoạch đợt 5 và 6, mục 4 câu 5 |
| 7 | Tác giả có truyện, nháp, dòng thời gian bỏ dở cần đưa khỏi đường mà vẫn giữ và lấy lại dùng tiếp | LD `01:75`; 09 `:193`, `:630` | **Chưa tới** | Truyện: P-G31 (#1769 đang mở), nút ở P-E82. Nháp: P-F65. Timeline độc lập: P-G68 |

## Phát hiện

### MD-365 · 🟠 · Dời cả Quyển thì Chương đã cất của Quyển đó ở lại chỗ cũ, lấy lại thì đứng cuối mạch kể

- **Tài liệu muốn:** khôi phục «đúng chỗ» (09 `:244`); Chương về «Quyển hoặc Truyện cũ theo thứ tự kể» (A20 `:293`). Chủ dự án chốt 1/1 07:20: dời Quyển thì các Chương bên trong đi theo.
- **Hiện đang:** P-G80 ca 9 (`:48`) ghi Chương của Quyển đang ở Lưu trữ «giữ khóa cũ», và `:69` để việc này ngoài miền. Thử ở lõi: Quyển 1 có A1, A2, A3; Quyển 2 có B1, B2, B3. Cất B2, đưa Quyển 2 lên trước, lấy lại B2:

  | Lúc | Mạch kể |
  |---|---|
  | Sau khi dời | B1 · B3 · A1 · A2 · A3 |
  | Lấy lại B2 | B1 · B3 · A1 · A2 · A3 · **B2** |
  | Đáng lẽ | B1 · **B2** · B3 · A1 · A2 · A3 |

  Cất B1 hay B3 cũng ra cuối như vậy. B2 vẫn ghi thuộc Quyển 2, nên trang Quyển 2 có Chương 1, 2 rồi 6.
- **Tác giả gặp gì:** Quyển 2 có Chương 11 đến 20, tác giả cất Chương 15 vì chưa ưng. Tháng sau đưa Quyển 2 lên đầu làm tiền truyện, rồi sửa xong và lấy lại Chương 15. Nó thành Chương 20, đứng sau cả Quyển 1. Thông báo ghi «về Quyển 1, vị trí 20» nghe như đã xong. Bản xuất theo cùng thứ tự này (`n1_vault/export/naming.rs:79`), nên người đọc thử gặp Chương giữa tiền truyện ở cuối tập. Muốn đúng thì phải tự nhớ nó từng đứng sau Chương nào.
- **Đề xuất nhỏ nhất:** lượt dời Quyển cấp khóa mới cho **cả** Chương đang cất riêng của Quyển đó, giữ thứ tự cũ trong nhóm; chúng vẫn ở Lưu trữ. Không tính vào số Chương ở hộp xem trước. Hoàn tác trả lại cả các khóa này, kể cả khi Chương đã được lấy lại ở giữa; ghi riêng trong lịch sử, vì `undo_move_chapters` hiện từ chối khi một Chương của nhóm không còn đang dùng. Dời lẻ từng Chương (`lib_chapters_move`) giữ như nay.
- **Phiếu hoặc bảng phải đổi:** P-G80 ca 9, bỏ vế cuối ở `:69`, thêm một ca Hoàn tác. Phiếu đang `san_sang`, chưa ai nhận, nên sửa lúc này là rẻ nhất.
- **Ai quyết:** TL.

### MD-366 · 🟡 · Lấy lại Quyển khi Quyển bên cạnh đã đổi: không hỏi, cũng không nói đã đặt ở đâu

- **Tài liệu muốn:** «nếu hai Quyển bên cạnh đã đổi thì hỏi chỗ đặt» (02/12 `:73`; F7 `:87`; A20 `:292`).
- **Hiện đang:** lõi trả Quyển về khóa cũ, không có phép hỏi. Thử ở lõi: Truyện có Quyển 1, 2, 3, 4; cất Quyển 2, đưa Quyển 1 xuống sau Quyển 3, lấy lại Quyển 2 thì thứ tự là 2, 3, 1, 4. Quyển từng đứng thứ hai nay mở đầu Truyện. Thông báo chỉ ghi «Đã khôi phục … về Mùa gió chướng.»; câu có chỗ đặt, `archive.toast.restored_after`, đã có sẵn nhưng không bao giờ hiện, vì `vault-rows.ts` luôn để `after: null`. P-A96 Phần 2 ca 4 chọn «đúng chỗ tương đối» mà không nhắc câu của đặc tả.
- **Tác giả gặp gì:** lấy lại Quyển 2, tin là nó về sau Quyển 1, viết tiếp. Mọi số Chương đã đổi vì Quyển này nay đứng đầu. Ca này chỉ có khi đã đổi thứ tự Quyển, và trang Truyện cho thấy ngay, nên xếp 🟡.
- **Đề xuất nhỏ nhất:** không thêm hộp hỏi. Thông báo nói chỗ: «Đã khôi phục Quyển 2 · Gió chướng, đứng sau Quyển 1 · Đầu mùa», hoặc «đứng đầu Truyện», kèm lối mở trang Truyện. Màn đọc lại danh sách Quyển sau khi khôi phục là đủ, không cần đổi lõi.
- **Phiếu hoặc bảng phải đổi:** P-F65, một ca cạnh 10c. A20 `:292`, F7 `:87`, 02/12 `:73` ghi Chỗ lệch.
- **Ai quyết:** TL.

### MD-367 · 🟡 · Trang Lưu trữ nhận là có đủ mọi thứ đã bỏ, trong khi năm loại nằm ở nơi khác

- **Tài liệu muốn:** «Lưu trữ và khôi phục mọi loại mục» (09 `:193`); «Lịch vào Lưu trữ» (02/12 `:116`, A1.2 #79). P-G30 Bất biến 2 (`:37`): danh sách có đủ mọi loại mà app nói là «đã vào Lưu trữ».
- **Hiện đang:** TL đã chọn để mỗi loại ở cạnh nơi dùng nó, và điều đó hợp lý: quan hệ ở cuối tab Quan hệ (P-E38 `:23`), lịch ở Bộ lịch (P-E40 `:44`), hệ bậc và cây kỹ năng ở phần của chúng (P-F24 ca 7b, P-F30 ca 6a), sự kiện ở màn Sự kiện (P-T24 `:43`). Nhưng không phiếu nào sửa chỗ nói ngược lại:
  - Đầu trang Lưu trữ ghi «Mục đã xóa hoặc đã lưu trữ của mọi Truyện» (`archive/vi.json:69`).
  - P-F24, P-F30 đặt tên lệnh là «Lưu trữ hệ», «Lưu trữ cây», trùng tên với trang không có chúng.
  - Hộp Gộp hồ sơ đang ghi «{count} quan hệ giữa hai hồ sơ thành tự trỏ và vào Lưu trữ.» (`wiki-browse/vi.json:104`, `:105`, `:109`). Các quan hệ này không có ở trang Lưu trữ, và «Quan hệ đã gỡ» cũng cố ý bỏ qua (`m03_rel/direct/lists.rs:240`). Chỉ Hoàn tác gộp trả lại được, mà nút đó đóng khi chỗ dùng đã sửa.
- **Tác giả gặp gì:** người dựng thế giới bấm «Lưu trữ hệ» ở «Cảnh giới tu luyện», hai tuần sau vào Lưu trữ tìm không thấy, ô tìm cũng đáp không có. Trang nói là có đủ, nên dễ tin là đã mất và gõ lại hai mươi bậc.
- **Đề xuất nhỏ nhất:** (1) trạng thái không khớp và cuối trang Lưu trữ có một dòng: «Quan hệ đã gỡ, lịch, hệ bậc và cây kỹ năng đã bỏ được lấy lại ở chính màn của chúng.», chỉ nêu loại đã có màn. (2) P-F24, P-F30 đổi tên lệnh thành «Bỏ hệ…», «Bỏ cây…», khớp với «Hệ đã cất» thành «Hệ đã bỏ». (3) Ba câu ở hộp Gộp thôi nói «vào Lưu trữ»: «… không còn hiện; Hoàn tác gộp thì trở lại.»
- **Phiếu hoặc bảng phải đổi:** (1) P-F65; (2) P-F24, P-F30; (3) P-K22, đang `san_sang` và đã sửa hộp Gộp.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Xóa vĩnh viễn vẫn chờ ở Kế hoạch đợt 5 và 6, mục 4 câu 5; lượt này vẫn thấy bản beta chưa cần.

## Mục cũ của việc này

| Mục | Nay |
|---|---|
| MD-151, MD-152 Đọc chữ, nhận ra mục chưa tên | **Còn trên màn.** Lõi xong từ 31/12; `vault-rows.ts` vẫn chưa dùng dòng đầu. P-F65 `cho` |
| MD-153 Arc | **Còn**: vẫn «Loại khác», không có Khôi phục. P-F65 ca 6; phần đếm ở P-F97 ca 6 |
| MD-154 Nháp rời ở Thư viện | **Còn**, P-F65 ca 8 |
| MD-155 Cất cả Truyện | **Đang làm**: lõi ở #1769 (P-G31), nút ở P-E82 |
| MD-156 Cất Chương có mệnh đề, dữ kiện | **Chưa tới**, P-E42 `san_sang`. Lệnh mệnh đề đã có (P-E41, gộp 31/12) |
| MD-273 Timeline độc lập | **Còn**, P-G68 `san_sang`, mô phỏng #1741 đã duyệt |
| MD-274 Cảnh ở Lưu trữ | Lõi **đang làm** ở #1769 (ca 14, 14b); màn ở P-F65 ca 6b, 6c |
| MD-275 Hồ sơ, ý của Truyện đã cất | Lõi **đang làm** ở #1769 (ca 11b); màn ở P-F65 ca 11b |
| Lấy lại Quyển sau khi đổi thứ tự Quyển (31/12 chưa kiểm) | **Đã kiểm** sau khi P-A96 gộp: các Chương của Quyển luôn về liền nhau; còn MD-365, MD-366 |

**Thứ tự nên làm:** P-G31 gộp là mở khóa P-F65, phiếu đang giữ phần màn của sáu mục ở bảng trên. P-F97 (HD-431, mức đỏ) không phải chờ gì, nên làm trước.

Đã có nơi nhận nên không ghi lại: mục bị ẩn báo «đã được lấy lại» (HD-431, P-F97); «Xem trong Lưu trữ» mở trang không tên (HD-432, P-F97); Hoàn tác khi lấy lại cả Quyển (HD-248, P-F65 ca 10c); việc «Cần gắn lại» còn mở sau khi cất (MD-220, P-F67); cất Chương làm trống dữ kiện cả Truyện (MD-235, P-G71, P-G77).

Cập nhật ở sổ: MD-363, MD-364 ghi `TL nhận: P-G94` theo phiếu trên `main`. Hai câu hỏi 1/1 12:12 và 14:20 đã chốt «có» lúc 15:11, kéo theo MD-357. PR này chưa có bình luận mới nào của TL từ 31/12 2:00.
