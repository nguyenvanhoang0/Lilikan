# P-U14 · Mệnh đề lượt hai: mở cột bên vẫn đọc được bảng, Esc không mất chữ, câu đúng khi Chương ở Lưu trữ

- **Tạo lúc** 2027-01-02 14:35 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 14:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1413-menh-de.md), HD-560 đến HD-567; [kiểm định mã nguồn 2/1 13:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/1348.md), mục 1, 2. TL sửa 2/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1530.md), mục 6, 7. TL sửa 2/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1730.md), mục 8.

- **Làn** B · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U14`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/propositions/AnswerBoard.svelte` | dòng 400–470 | 400–470 | 129 |
| 2 | `app/src/lib/features/propositions/labels.ts` | dòng 30–60 | 30–60 | 144 |
| 3 | `app/src/lib/features/propositions/live-map.ts` | dòng 225–270 | 225–270 | 126 |
| 4 | `app/src/lib/features/propositions/NewPropositionDialog.svelte` | dòng 130–190 | 130–190 | 235 |
| 5 | `app/src/lib/features/propositions/PropositionsTab.svelte` | dòng 125–240 | 125–240 | 411 |
| 6 | `app/src/lib/features/propositions/propositions.ts` | dòng 240–275 | 240–275 | 210 |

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

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca; hàng 1 đo ở bốn cách mở.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hàng 1, 2 trên Windows.

## Không làm

Thêm việc, thêm người, sửa câu hỏi ([P-F34](P-F34-menh-de-sua-sau-khi-tao.md)).

## Bàn giao

Điền trước khi mở PR.
