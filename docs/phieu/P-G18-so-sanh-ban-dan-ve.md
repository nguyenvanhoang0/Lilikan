# P-G18 · So sánh hiểu được bản dán về: đoạn giống nhau thì ghép với nhau (lõi)

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** So sánh phiên bản.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-99. TL đã đọc `compare.rs`: ghép theo ID, theo vị trí chỉ khi một bên không có ID. TL sửa 30/12 theo mô phỏng [#1358](https://github.com/nguyenvanhoang0/Lilikan/pull/1358). TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 3, 10.

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N7) · **Mô phỏng** #1358 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G18`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/compare.rs` | dòng 64–262 | 64–262 | 672 |
| 2 | `docs/phieu/P-A76-so-sanh-hai-moc-bo-qua-id-doan.md` | dòng 24–75 | 24–75 | 713 |
| 3 | `crates/lilikan-core/src/foundation/n4_versions/tests/compare.rs` | dòng 283–763 | 283–763 | 1.471 |

## Mục tiêu

Chị Lam sửa 8 câu trong Chương 12 dài 90 đoạn bằng Word rồi gửi lại. Tác giả tạo v2, dán vào, bấm So sánh: đúng 8 chỗ «Sửa». Nay ra 180 chỗ, vì đoạn dán vào nào cũng có ID mới.

## Bất biến

1. Cặp ghép theo ID, và theo vị trí khi một bên không có ID, giữ **đúng như nay**, kể cả «dời». Bước mới chỉ xét đoạn còn thừa ở **cả hai** bên.
2. Mỗi đoạn của mỗi bên nằm ở đúng một nhóm; không đoạn nào mất hay đếm hai lần.
3. Đoạn ghép mà không giống hệt thì là «Sửa», không bao giờ là «không đổi». Ngoại lệ, chỉ cho cặp ghép theo chữ: khác nhau vì dạng tổ hợp dấu (NFC) hay khoảng trắng cuối đoạn là «không đổi», vì mắt không thấy. Khác dấu nháy, khoảng trắng ở giữa vẫn là «Sửa».
4. Cùng hai nội dung luôn cho cùng kết quả.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | 8 «Sửa», 82 không đổi, khi Word không tự đổi dấu nháy |
| 2 | Dán về, thêm hai đoạn, bỏ một đoạn | 2 thêm, 1 bớt |
| 3 | Dán về, đảo hai đoạn | kề nhau: 1 thêm, 1 bớt; xa nhau: 2 thêm, 2 bớt. Không «dời»: chỉ ghép trong khoảng giữa hai đoạn đã ghép thì không có cặp chéo |
| 4 | Một đoạn tách làm hai; hai đoạn nhập một | không kéo lệch các đoạn sau |
| 5 | Nhiều đoạn giống hệt nhau («—», «Im lặng.») | ghép theo thứ tự, không chéo |
| 6 | Viết lại hoàn toàn | thêm và bớt, không ghép gượng |
| 7 | Dán từ Word: khoảng trắng, dấu nháy cong, chữ tổ hợp khác NFC | vẫn ghép được; nhóm theo Bất biến 3 |
| 8 | Chương 20.000 tiếng, 600 đoạn, không đoạn nào chung ID | dưới 200 ms ở bản phát hành |
| 8b | 3.000 đoạn không đoạn nào chung ID (miền của P-A76) | khoảng quá 1.000.000 cặp thì chỉ ghép chữ giống hệt; không treo (mô phỏng: 3,2 giây khi không có trần) |
| 9 | Cùng gốc, bản sau dán lại nửa Chương | nửa giữ ID như nay, nửa kia ghép theo chữ |
| 10 | Cùng gốc, dời đoạn 5 xuống cuối rồi dán lại đoạn 40 đến 60 | đoạn 5 vẫn «dời»; mốc chia khoảng là cặp **đứng yên** |
| 11 | Cùng gốc, xóa một đoạn rồi gõ lại gần như cũ | một «Sửa»; nay một thêm, một bớt |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/compare.rs` và bộ thử; trần số cặp ở `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (phiếu cho phép); một dòng chú thích ở `compare.sample.ts` hay `compare.ts` của giao diện còn ghi «cùng kết quả với lõi». Không đổi `VerCompareRes`, không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** nêu phép đo «giống phần lớn», ngưỡng, và độ phức tạp ở ca 8.
- Thứ tự: ID, vị trí (chỉ khi một bên chưa có ID, như nay), chữ giống hệt, rồi giống phần lớn trong khoảng còn lại.
- Gợi ý từ mô phỏng: hệ số Dice trên tập tiếng (đã về NFC, chữ thường, bỏ dấu câu ở biên), ngưỡng 0,5. Hòa điểm thì lấy cặp đứng trước; không duyệt `HashMap` để chọn cặp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; văn bản một tầng.
- **Ngoài miền:** bản cũ chưa có ID mà bản mới dán về thêm đoạn ở đầu (bước vị trí chạy trước như nay); tô chữ khác trong đoạn (P-F46); bảng, danh sách lồng.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đến 5, 9, 11 đỏ trước khi sửa; ca 6 xanh từ trước, là ca giữ.
- [ ] Bộ thử của P-A76, P-B82 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
