# P-U14 · Mệnh đề lượt hai: mở cột bên vẫn đọc được bảng, Esc không mất chữ, câu đúng khi Chương ở Lưu trữ

- **Tạo lúc** 2027-01-02 14:35 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 14:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1413-menh-de.md), HD-560 đến HD-567; [kiểm định mã nguồn 2/1 13:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/1348.md), mục 1, 2. TL sửa 2/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1530.md), mục 6, 7. TL sửa 2/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1730.md), mục 8.

- **Làn** B · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U14`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/propositions/AnswerBoard.svelte` | dòng 400–470 | 400–470 | 155 |
| 2 | `app/src/lib/features/propositions/labels.ts` | dòng 30–60 | 30–60 | 155 |
| 3 | `app/src/lib/features/propositions/live-map.ts` | dòng 225–270 | 225–270 | 153 |
| 4 | `app/src/lib/features/propositions/NewPropositionDialog.svelte` | dòng 130–190 | 130–190 | 224 |
| 5 | `app/src/lib/features/propositions/PropositionsTab.svelte` | dòng 125–240 | 125–240 | 445 |
| 6 | `app/src/lib/features/propositions/propositions.ts` | dòng 240–275 | 240–275 | 230 |

## Mục tiêu

Mở cột Ý tưởng bên cạnh để ghi, tác giả vẫn đọc được bảng «ai biết gì» ở cửa sổ 1.100 px. Nay hai cột ghim che hết mọi lượt, chỉ còn tên người.

Gõ xong câu hỏi và hai đáp án, lỡ bấm Esc: mở lại hộp, chữ còn nguyên. Nay mất hết.

## Bảng ca

| # | Nay | Sửa |
|---|---|---|
| 1 | Bảy lượt, mở cột công cụ: ở 1.440 px không thấy trọn lượt nào, ở 1.100 px cột tên đè lên cột «Tại …» (HD-560) | xét theo bề rộng của **khung**: hẹp thì khung Lượt xuống dưới bảng; vẫn hẹp thì thôi ghim cột «Tại …». Ở cả hai cỡ cửa sổ, cột bên đóng hay mở, luôn đọc được tên, câu trả lời hiện tại và ít nhất một lượt |
| 2 | Hộp Thêm mệnh đề, Thêm lượt: Esc hoặc × mất hết chữ (HD-562) | Esc và × giữ nháp; nút «Hủy» bỏ nháp, kèm Hoàn tác. Mở lại thì còn nguyên, kèm một dòng «Nháp còn dở · Bắt đầu lại». Nháp theo từng mệnh đề với hộp Thêm lượt |
| 2b | Esc rồi sang tab khác; Esc rồi đóng app | còn nháp thì vẫn hỏi trước khi rời, kể cả khi hộp đã đóng (`pending-form.svelte.ts` nay chỉ hỏi lúc hộp mở) |
| 2c | Gõ dở lượt, Esc, về danh sách hay mở mệnh đề khác rồi quay lại | nháp còn: giữ ở tab, không ở trang chi tiết; không hỏi. Chọn bỏ ở hộp hỏi thì xóa mọi nháp của tab |
| 3 | Cất Chương bắt đầu: hàng và trang chi tiết ghi «Bắt đầu ở Ngụ ý từ mệnh đề khác» (HD-561) | «Chương bắt đầu đang ở Lưu trữ»; câu «Ngụ ý từ…» chỉ dùng cho lượt suy ra |
| 4 | Đóng ở cả Chương 22, sau đó Chương được chia cảnh hoặc Timeline bật lại: ghi «Đã đóng ở Chương 0», có khi «Đã đóng ở Nền» (`closingOf`) | tìm số và tên từ danh sách **Chương**; Chương đã chia cảnh thì ghi «Cả Chương 22». Hai ca: chia cảnh sau khi đóng; đóng lúc Timeline tắt rồi bật lại |
| 5 | «Tính tới» Chương 1 mà mệnh đề đóng ở Chương 4 vẫn ghi «Đã đóng»; mệnh đề bắt đầu ở Chương 6 ghi «Đang mở» (HD-564) | «Đang mở · đóng ở Chương 4»; «Chưa bắt đầu». Xét theo thứ tự: «Cần mở lại», «Chưa bắt đầu», rồi «Đang mở · đóng ở…». Bộ lọc theo cùng trạng thái. `prop_list` trả thêm chỗ đóng, để nhãn không đổi dần sau khi mở |
| 6 | Mệnh đề có đúng một lượt, Chương của lượt bị cất: danh sách ghi «Chưa có lượt» (HD-565) | «1 lượt mất cảnh»; `prop_list` trả thêm số này |
| 7 | Dùng phím: «Thử lại», đóng, «Mở lại», bỏ hay thêm đáp án, «Ẩn» lượt, Hoàn tác tạo xong thì con trỏ về `body` (HD-566) | dùng `returnFocus` sẵn có: đóng, mở lại về khung Điểm kết thúc; đáp án về hàng đáp án; Thử lại, Hoàn tác tạo về danh sách |
| 8 | Esc trong ô ghi chú, ô đáp án mới: con trỏ nhảy lên tab, ô vẫn mở (HD-567) | ô trống thì đóng ô, về nút đã mở; có chữ thì ở lại ô |
| 9 | «Chép thành bản riêng» hồ sơ có gắn kỹ năng: hộp hỏi đếm thiếu, hoặc không hỏi (`copyProfile`) | một hàm chung cộng đủ số chỗ trong bài, trong trường và `skill_nodes`; cầu mẫu có ca lớn hơn 0 |

## Phạm vi sửa

`app/src/lib/features/propositions/`, `app/src/lib/workspace/` (hàm chung ở hàng 9), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `crates/lilikan-core/src/modules/m06_prop/` và bộ thử (chỉ hàng 5, 6: `prop_list`), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `prop_list`, phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) thêm việc mới ở cùng màn: bên gộp sau lấy `main`. Ca 2 áp cho mọi hộp của màn có lúc đó.
- Dải báo khi Mệnh đề tắt (HD-563) là của [P-F62](P-F62-bo-cong-cu-noi-that.md) hàng 12f.
- Cột «Tại …» ghim là đề xuất cũ (HD-197): thôi ghim khi hẹp, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px, cột bên đóng và mở; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** đổi luật tính «ai biết gì».

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi hàng của Bảng ca; hàng 1 đo ở bốn cách mở.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hàng 1, 2 trên Windows.

## Không làm

Thêm việc, thêm người, sửa câu hỏi ([P-F34](P-F34-menh-de-sua-sau-khi-tao.md)).

## Bàn giao

- **Đã đọc** 6/6, hai báo cáo nguồn, và mã còn lại của màn Mệnh đề (phiếu sửa chính mã đó). Đọc thêm `take_over.rs` (M2), `places.rs` (M6) để cầu mẫu đếm như lõi.
- **Đã xong** mười một hàng (2, 2b, 2c, 5 làm theo Quyết định TL 2/1 16:40):
  1. Ngưỡng theo bề rộng trang mệnh đề: dưới 900 px khung Lượt xuống dưới bảng; khung bảng dưới 560 px (chế độ Gọn 400 px) thì cột «Tại …» thôi ghim. Đổi bề rộng thì bảng cuộn lại tới cột đang xem.
  2. Ba hộp (Thêm mệnh đề, Thêm lượt, Chọn lại chỗ) dùng chung `drafts.svelte.ts`: Esc, × giữ nháp, «Hủy» bỏ nháp kèm Hoàn tác, mở lại có dòng «Nháp còn dở · Bắt đầu lại». Mở hộp kế thì thôi cho Hoàn tác, để nháp cũ không đè nháp mới.
  2b. Còn nháp ở hộp đã đóng thì rời Soạn thảo, đổi kho, đóng app đều hỏi. Sang tab khác của Soạn thảo thì màn còn sống, nháp còn, nên không hỏi.
  2c. Nháp giữ ở tab nên về danh sách, sang mệnh đề khác vẫn còn; chọn bỏ ở hộp hỏi thì xóa mọi nháp của tab.
  3. 4. 6. Như Bảng ca. `prop_list` có `lost_turn_count`.
  5. `prop_list` trả `closing`: chỗ đóng **và** lý do cần mở lại, vì nhãn «Cần mở lại» cũng đổi dần. Bỏ hẳn lượt đọc điểm đóng từng mệnh đề (`readClosings`).
  7. `returnFocus` có thêm hàng đáp án, dải lượt mất cảnh, danh sách.
  8. Như Bảng ca.
  9. `workspace/moved-uses.ts` cộng đủ ba số, cầu mẫu dùng chung hàm này.
- **Kiểm** trên mã cũ 16 ca giao diện đỏ đúng lỗi; ba ca hồi quy xanh (cột bên đóng ở hai cỡ, «leaves another one open»). Ca mới 190/190 khi lặp 10 lần. Lượt sửa: năm ca mới và một ca viết lại đỏ trên mã cũ, một ca hồi quy; lõi đối chiếu danh sách với `closing_state` ở mọi ca đóng của `answers/closings.rs`. Kết quả bộ kiểm đầy đủ ở thân PR.
- **Ca đổi kỳ vọng** `propositions.spec.js` «a new one shows everyone…»: Hoàn tác tạo về danh sách, không còn đứng ở «Không có mệnh đề này» (hàng 7). «geometry» bấm «Hủy» thay Esc, vì còn nháp thì màn hỏi. `live-propositions` «places already linked…» đóng hộp bằng Esc (câu hỏi 2).
- **Chỗ lệch bản sao** A8 đặt khung Lượt cạnh bảng; trang hẹp thì đặt dưới. Cột «Tại …» thôi ghim khi hẹp (ghim là đề xuất HD-197). Phần hình: [nợ hình](../phat-trien/no-hinh/P-U14.md).
- **Chạm** #2005 cùng sửa `LivePropositions.svelte`: bên gộp sau lấy `main`.
- **Tiêu hao** hai phiên; không đọc được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Bấm × **đóng hẳn tab** Mệnh đề trong Soạn thảo thì nháp vẫn mất mà không hỏi: đóng tab không đi qua cổng lưu chung, với mọi ô nhập của mọi màn (ví dụ ô ghi chú của mệnh đề). Sửa phải chạm `StudioPage.svelte`, `StudioTabs.svelte`, `App.svelte` và cần biết ô nào thuộc tab nào. Đề xuất một phiếu riêng cho mọi màn.
2. Trong hộp vừa «Sao chép để chỉnh riêng» rồi bấm «Hủy» ngay: thông báo «Đã bỏ nháp» thay thông báo Hoàn tác của lượt sao chép, theo luật «thông báo sau thay thông báo trước». Giữ vậy được không?
3. «… lượt mất cảnh» ở danh sách không đếm lượt tác giả đã bấm «Ẩn», bằng số nổi ở trang mệnh đề. Mệnh đề chỉ còn lượt đã ẩn vẫn ghi «Chưa có lượt».
