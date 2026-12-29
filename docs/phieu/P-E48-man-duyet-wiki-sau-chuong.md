# P-E48 · Duyệt Wiki sau khi viết xong một Chương

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, nhãn Chương.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Ca duyệt lại lấy từ nghiệm thu bước 10 của [15 §4](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) (mục PK-03, TL 29/12). [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 7, 8 (TL 29/12).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md), [P-E47](P-E47-ten-wiki-trong-vung-viet.md), [P-E31](P-E31-noi-trang-soan-ho-so.md); **Mở khóa** —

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
- Chọn giữ trong màn tới lúc ghi; đóng cột thì hỏi nếu đã chọn. Ghi qua `wiki_candidate_decide` một lượt, gồm cả để sau và hồ sơ mới. Ở bước hồ sơ mới, tác giả bôi chữ trong bài rồi đặt tên, nhãn; app không tự đoán tên chưa có hồ sơ.
- Vẽ gạch chấm cho ứng viên trong vùng viết, trên lớp của P-E47, từ `wiki_candidate_list`.
- «Để sau» áp cho cả hồ sơ trong Chương đó ([P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)); mục để sau nằm ở phần riêng của cột, không biến mất.
- Chương đổi khi đang duyệt: đối chiếu lại, giữ lựa chọn còn đúng chỗ.
- Mở tự động khi đánh dấu xong là tùy chọn, tắt được.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 200 ứng viên.
- **Ngoài miền:** hoàn tác cả lượt duyệt (A7 có vẽ: ghi vào «Chỗ lệch bản sao»; gỡ từng liên kết thì được); đề xuất bằng AI; duyệt nhiều Chương.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Duyệt lại một Chương đã duyệt, và gửi lại một thao tác duyệt cũ: kết quả như lần đầu, không có liên kết hay hồ sơ trùng.
- [ ] Đi hết Mục tiêu bằng chuột và bàn phím.
- [ ] Ghi lỗi giữa chừng: không có chỗ nào được ghi dở.
- [ ] Không có gì để duyệt: câu theo A23.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tạo mệnh đề từ lời thoại.

## Bàn giao

Điền trước khi mở PR.
