# P-E48 · Duyệt Wiki sau khi viết xong một Chương

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, nhãn Chương.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Ca duyệt lại lấy từ nghiệm thu bước 10 của [15 §4](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) (mục PK-03, TL 29/12). [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 7, 8 (TL 29/12). TL sửa 29/12 23:55 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-37, MD-38, MD-42 đến MD-45. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 4, 5.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G04](P-G04-goi-y-ten-chua-co-ho-so.md), [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md), [P-E47](P-E47-ten-wiki-trong-vung-viet.md), [P-E31](P-E31-noi-trang-soan-ho-so.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E48`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A7-Duyet-Wiki-sau-chuong.md` | dòng 1–80 | 1–80 | 1.103 |
| 2 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 9–48 | 9–48 | 366 |
| 3 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 164–172 | 164–172 | 116 |

## Mục tiêu

Tác giả đánh dấu xong Chương 20. Cột Duyệt Wiki có 7 mục nhận ra; nhận năm, bỏ qua một, để sau một, tạo hồ sơ cho anh thợ, rồi bấm Ghi vào Wiki. Trước nút đó chưa có gì được ghi.

## Phạm vi sửa

`app/src/lib/features/wiki-review/` (mới), chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Hai bước đầu của A7: tên nhận ra, hồ sơ mới. Bước mệnh đề, giá trị theo mốc, vai trò trong cảnh chỉ hiện khi mô-đun đó bật **và** đã có lệnh; chưa có thì không vẽ, ghi vào «Chỗ lệch bản sao».
- Chọn giữ trong màn tới lúc ghi; đóng cột thì hỏi nếu đã chọn. Ghi qua `wiki_candidate_decide` một lượt, gồm cả để sau và hồ sơ mới. Ở bước hồ sơ mới, tác giả bôi chữ trong bài rồi đặt tên, nhãn; hoặc nhận cụm mà [P-G04](P-G04-goi-y-ten-chua-co-ho-so.md) gợi ý. Không có gì để duyệt và Truyện chưa có hồ sơ nào: «Chưa thấy tên nào của hồ sơ đã có. Bôi một tên trong bài để tạo hồ sơ.»
- Vẽ gạch chấm cho ứng viên trong vùng viết, trên lớp của P-E47, từ `wiki_candidate_list`; chỗ `lowercase` không gạch.
- **Gom chỗ mơ hồ:** trong thẻ của hồ sơ có một dòng «6 chỗ ở đầu câu», đề xuất Nhận, mở ra xem từng câu; và một dòng gập «12 chỗ viết thường, có thể không phải tên», không cần trả lời.
- **Nhận một lần cho một hồ sơ:** nút «Nhận 8 chỗ» gồm chỗ chắc và chỗ đầu câu của đúng Chương đang mở, xem được từng câu trước khi ghi. 17 §6.9 ghi «v0 không có xác nhận hàng loạt»: **chờ chủ dự án**; chưa có trả lời thì để từng chỗ. Tên trùng hai hồ sơ luôn hỏi riêng.
- **Đầu cột** ghi «Chưa duyệt», «Đã duyệt 29/12» hoặc «Đã sửa sau khi duyệt», và nút «Chương chưa duyệt kế tiếp» (`wiki_review_next`).
- **Hoàn tác cả lượt:** thông báo sau khi ghi có «Hoàn tác», gửi một lượt đưa mọi chỗ về quyết định trước, kèm dấu «để sau» và trạng thái duyệt cũ; màn giữ quyết định cũ từ danh sách đã đọc; hồ sơ vừa tạo trong lượt đó vào Lưu trữ, không xóa, cùng một lượt ghi.
- Đưa con trỏ vào tên gạch chấm khớp chắc với một hồ sơ: thẻ tóm tắt như tên đã xác nhận, kèm «Đúng là người này».
- Bước Hồ sơ mới: mỗi cụm gợi ý có «Bỏ qua»; cuối bước có dòng gập «Đã bỏ qua 3 cụm» để lấy lại.
- «Để sau» áp cho cả hồ sơ trong Chương đó ([P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)); mục để sau nằm ở phần riêng của cột, không biến mất.
- Chương đổi khi đang duyệt: đối chiếu lại, giữ lựa chọn còn đúng chỗ.
- Mở tự động khi đánh dấu xong là tùy chọn, tắt được.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 200 ứng viên.
- **Ngoài miền:** đề xuất bằng AI; duyệt nhiều Chương.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Duyệt lại một Chương đã duyệt, và gửi lại một thao tác duyệt cũ: kết quả như lần đầu, không có liên kết hay hồ sơ trùng.
- [ ] Đi hết Mục tiêu bằng chuột và bàn phím.
- [ ] Ghi 14 chỗ rồi Hoàn tác: về như trước khi ghi. Bật Wiki ở Chương 80: «Chương chưa duyệt kế tiếp» đi đúng thứ tự.
- [ ] Ghi lỗi giữa chừng: không có chỗ nào được ghi dở.
- [ ] Không có gì để duyệt: câu theo A23.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tạo mệnh đề từ lời thoại.

## Bàn giao

Điền trước khi mở PR.
