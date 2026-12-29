# P-G18 · So sánh hiểu được bản dán về: đoạn giống nhau thì ghép với nhau (lõi)

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** So sánh phiên bản.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-99. TL đã đọc `compare.rs`: ghép theo ID, theo vị trí chỉ khi một bên không có ID.

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N7) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G18`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/compare.rs` | dòng 64–262 | 64–262 | 672 |
| 2 | `docs/phieu/P-A76-so-sanh-hai-moc-bo-qua-id-doan.md` | dòng 24–75 | 24–75 | 713 |

## Mục tiêu

Chị Lam sửa 8 câu trong Chương 12 dài 90 đoạn bằng Word rồi gửi lại. Tác giả tạo v2, dán vào, bấm So sánh: đúng 8 chỗ «Sửa». Nay ra 180 chỗ, vì đoạn dán vào nào cũng có ID mới.

## Bất biến

1. Hai bản cùng gốc trong app cho **đúng kết quả như nay**: đoạn có ID chung luôn ghép theo ID trước.
2. Mỗi đoạn của mỗi bên nằm ở đúng một nhóm; không đoạn nào mất hay đếm hai lần.
3. Đoạn ghép mà không giống hệt thì là «Sửa», không bao giờ là «không đổi».
4. Cùng hai nội dung luôn cho cùng kết quả.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | 8 «Sửa», 82 không đổi |
| 2 | Dán về, thêm hai đoạn, bỏ một đoạn | 2 thêm, 1 bớt |
| 3 | Dán về, đảo hai đoạn | hai đoạn «dời», hoặc một thêm một bớt mỗi đoạn; chọn một và ghi rõ, không báo cả bài |
| 4 | Một đoạn tách làm hai; hai đoạn nhập một | không kéo lệch các đoạn sau |
| 5 | Nhiều đoạn giống hệt nhau («—», «Im lặng.») | ghép theo thứ tự, không chéo |
| 6 | Viết lại hoàn toàn | thêm và bớt, không ghép gượng |
| 7 | Dán từ Word: khoảng trắng, dấu nháy cong, chữ tổ hợp khác NFC | không vì vậy mà cả đoạn thành khác nhau khi ghép; «Sửa» vẫn báo nếu chữ khác thật |
| 8 | Chương 20.000 tiếng, 600 đoạn, không đoạn nào chung ID | dưới 200 ms ở bản phát hành |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/compare.rs` và bộ thử. Không đổi `VerCompareRes`, không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** nêu phép đo «giống phần lớn», ngưỡng, và độ phức tạp ở ca 8.
- Sau bước ghép ID: ghép đoạn có chữ giống hệt theo thứ tự, rồi đoạn giống phần lớn nằm giữa hai đoạn đã ghép.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; văn bản một tầng.
- **Ngoài miền:** tô chữ khác trong đoạn (P-F46); bảng, danh sách lồng.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đến 5 đỏ trước khi sửa.
- [ ] Bộ thử của P-A76, P-B82 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
