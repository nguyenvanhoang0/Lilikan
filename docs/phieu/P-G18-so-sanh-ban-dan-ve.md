# P-G18 · So sánh hiểu được bản dán về: đoạn giống nhau thì ghép với nhau (lõi)

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** So sánh phiên bản.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-99. TL đã đọc `compare.rs`: ghép theo ID, theo vị trí chỉ khi một bên không có ID. TL sửa 30/12 theo mô phỏng [#1358](https://github.com/nguyenvanhoang0/Lilikan/pull/1358). TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 3, 10. TL chốt 30/12 theo mô phỏng vòng 2 [#1374](https://github.com/nguyenvanhoang0/Lilikan/pull/1374).

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N7) · **Mô phỏng** #1374 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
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
| 5b | 90 đoạn, cứ ba đoạn có một «—»; bản dán thêm một «—» ở đầu và sửa 8 đoạn | 1 thêm, 8 «Sửa»; ghép chữ giống hệt trước rồi mới tới giống phần lớn thì ra 9 thêm, 8 bớt |
| 6 | Viết lại hoàn toàn | thêm và bớt, không ghép gượng |
| 7 | Dán từ Word: khoảng trắng, dấu nháy cong, chữ tổ hợp khác NFC | vẫn ghép được; nhóm theo Bất biến 3 |
| 8 | Chương 20.000 tiếng, 600 đoạn, không đoạn nào chung ID | dưới 200 ms ở bản phát hành |
| 8b | 3.000 đoạn không đoạn nào chung ID (miền của P-A76) | khoảng quá 1.000.000 cặp thì chỉ ghép chữ giống hệt; không treo (mô phỏng: 3,2 giây khi không có trần) |
| 9 | Cùng gốc, bản sau dán lại nửa Chương | nửa giữ ID như nay, nửa kia ghép theo chữ |
| 10 | Cùng gốc, dời đoạn 5 xuống cuối rồi dán lại đoạn 40 đến 60 | đoạn 5 vẫn «dời»; mốc chia khoảng là cặp **đứng yên**: 1 «dời», 89 không đổi |
| 10b | Bản cũ có đoạn chưa có ID, bản sau đảo đoạn và mang ID mới | không sập, mỗi đoạn đúng một nhóm |
| 11 | Cùng gốc, xóa một đoạn rồi gõ lại gần như cũ | một «Sửa»; nay một thêm, một bớt |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/compare.rs` và bộ thử; trần số cặp ở `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (phiếu cho phép); tệp sinh `app/src/lib/types/gen/params.ts`; một dòng chú thích ở `compare.sample.ts` còn ghi «cùng kết quả với lõi». Không đổi `VerCompareRes`, không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** nêu phép đo «giống phần lớn», ngưỡng, và độ phức tạp ở ca 8.
- Thứ tự: ID, vị trí (chỉ khi một bên chưa có ID, như nay), rồi trong từng khoảng **một lượt chấm điểm chung**: chữ giống hệt được điểm cao nhất, giống phần lớn theo độ giống. Khoảng quá trần chỉ xét chữ giống hệt.
- **Mốc chia khoảng:** cặp đứng yên theo ID và cặp ghép theo vị trí, chỉ giữ dãy **cùng tăng ở cả hai bên**; cặp bị loại khỏi mốc vẫn giữ nhóm như nay.
- Gợi ý từ mô phỏng: hệ số Dice trên tập tiếng (đã về NFC, chữ thường, bỏ dấu câu ở biên), ngưỡng **từ 0,5 trở lên**. Hòa điểm thì lấy cặp đứng trước; không duyệt `HashMap` để chọn cặp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; văn bản một tầng.
- **Ngoài miền:** bản cũ chưa có ID mà bản mới dán về thêm đoạn ở đầu (bước vị trí chạy trước như nay); tô chữ khác trong đoạn (P-F46); bảng, danh sách lồng.

## Tiến độ

- [x] Kế hoạch: không nộp riêng, theo `lam-tu-dong.md` mục 4; điều phiếu yêu cầu nêu nằm ở Bàn giao
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đến 5, 5b, 7, 9, 10, 11 đỏ trước khi sửa; ca 6 xanh từ trước, là ca giữ.
- [x] Bộ thử của P-A76, P-B82 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1433 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc:** 3/3, và báo cáo mô phỏng #1358, #1374.
- **Đã xong:** chị Lam sửa 8 câu trong 90 đoạn rồi dán về thì So sánh ra đúng 8 «Sửa», 82 không đổi. Cặp theo ID và theo vị trí giữ như cũ, kể cả «dời».
- **Cách ghép:** sau ID và vị trí, đoạn còn thừa ở cả hai bên được ghép trong từng khoảng giữa các cặp mốc cùng tăng.
  - Độ giống: hệ số Dice trên tập tiếng (NFC, chữ thường, bỏ dấu câu ở biên), ghép từ 0,5 trở lên. Chữ giống hệt được điểm cao nhất, chấm chung một lượt. Hòa điểm lấy cặp đứng trước.
  - Độ phức tạp: tích số đoạn hai bên của khoảng. Ca 8 là 360.000 cặp.
  - Khoảng quá 1.000.000 cặp chỉ ghép chữ giống hệt: ưu tiên chữ chỉ có một ở mỗi bên, không có thì ghép chữ lặp theo thứ tự.
- **Đo ở bản phát hành** (Linux, qua `ver_compare`, 7 lượt): 600 đoạn, sửa hết 27–29 ms, sửa 8 đoạn 19–22 ms. 3.000 đoạn: 73–101 ms; ba khoảng gần trần: 126–145 ms.
- **Tham số mới:** `so_sanh.cap_doan_toi_da`. #1423, #1409, #1365 cũng sửa `tham_so_mac_dinh.toml`: bên gộp sau sinh lại `params.ts`.
- **Kiểm:** fmt, clippy, bộ kiểm Python, `check`, `lint`, `format:check`, 622 ca Node, 47 ca Playwright `versions` đạt. `cargo test` đạt, trừ ba ca `rebuild_faults::p_c13_*` về tệp chỉ đọc: máy chạy bằng root nên đỏ, chạy bằng tài khoản thường thì xanh.
- **Còn mở:** chưa đo trên Windows, chưa thử chữ Word dán thật qua Tiptap. Bản mẫu `compare.sample.ts` chưa có bước ghép theo chữ, đã ghi ở dòng đầu tệp.
- **Tiêu hao:** một phiên; phiên tự động không đọc được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp, không chặn duyệt):

1. Khoảng quá trần, sau khi ghép chữ giống hệt, tách thành khoảng nhỏ. Khoảng nhỏ dưới trần được chấm điểm như thường, nên 3.000 đoạn sửa 8 vẫn ra 8 «Sửa» như số đo của #1374. Có đúng ý «chỉ xét chữ giống hệt» không?
2. Ngưỡng 0,5 nằm trong mã, vì phiếu chỉ cho thêm tham số trần. Có cần đưa vào `tham_so_mac_dinh.toml` không?

**Đóng phiếu (TL, 30/12):** PR #1433 đã gộp vào `main` qua PR ghép #1500. Không còn câu. Các mục Nên sửa sang P-F77.
