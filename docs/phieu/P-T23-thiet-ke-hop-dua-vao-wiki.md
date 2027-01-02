# P-T23 · Thiết kế hộp «Đưa vào Wiki» trên canvas

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** canvas; `docs/thiet-ke/`.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 7: theo 09 M2 §2, bản đầu không hoàn tác (TL 29/12). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md).

- **Làn** TL · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** TL · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M94](P-M94-dua-y-tuong-vao-wiki.md) đã gộp #1114); **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md)

## Mục lục đọc

**4 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T23`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 741–753 | 741–753 | 586 |
| 2 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 32–71 | 32–71 | 838 |
| 3 | `docs/thiet-ke/van-ban/A11-Cac-dang-cua-so.md` | dòng 1–60 | 1–60 | 652 |
| 4 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 1–60 | 1–60 | 386 |

## Mục tiêu

Có bảng thiết kế cho việc đưa một ý, hoặc một câu trong ý, vào hồ sơ mới hay có sẵn: chọn hồ sơ, chọn trường, xử lý trường đã có giá trị, xem trước. Xong thì có thông báo kèm «Mở hồ sơ».

## Phạm vi sửa

Canvas gốc và bản sao ở `docs/thiet-ke/`. Không mã.

## Hợp đồng

- Trong một hộp: nguồn (câu đã chọn), đích, trường nhận, bí danh. **Hồ sơ mới** thì thêm tên, nhãn, tóm tắt, và Truyện hay Dùng chung; ý của Thư viện thì khóa ở Dùng chung kèm lý do. Không chọn Quyển ở đây: đặt vào Quyển bằng «Đổi Quyển…» ở trang hồ sơ ([P-F41](P-F41-tab-wiki-y-tuong-o-trang-truyen.md)).
- **Trường đang có giá trị khác:** giữ, thay hoặc bổ sung, theo kiểu trường. Trỏ hồ sơ khác: cả ba. **Trường chữ:** «Bổ sung» chọn sẵn, màn ghép chữ cũ và câu mới, cho sửa trong ô xem trước rồi gửi như «Thay» kèm giá trị đã xem (lõi từ chối bổ sung ở trường chữ, [P-M94](P-M94-dua-y-tuong-vao-wiki.md) ca 7). Số, ngày, lựa chọn: chỉ giữ hoặc thay. Chọn «Thay» thì hộp hiện trọn chữ sắp mất, có nút sao chép.
- **Gỡ nhầm:** nút «Gỡ nguồn» ở danh sách nguồn của hồ sơ, không ở Ý tưởng ([P-K50](P-K50-go-luot-dua-y-vao-wiki.md)).
- **Không có Hoàn tác** (09, M2 §2: bản đầu không hoàn tác việc đưa vào Wiki). Hộp nói trước điều đó cạnh nút xác nhận; sửa lại thì vào hồ sơ.
- Gợi ý hồ sơ trùng tên trước khi tạo mới.
- Lối vào từ trang đọc của trang Ý tưởng và ý cạnh bản văn (màn Duyệt nhanh riêng đã bỏ); sau khi xong thấy ở cả ý lẫn hồ sơ.
- Tình huống: Wiki tắt, kho chỉ đọc, hồ sơ vừa đổi, ý thuộc Thư viện.
- Cần tài khoản mở được canvas.

## Miền hỗ trợ

- Trong miền: 1.440 × 900 và 1.100 px; sáu chủ đề.
- **Ngoài miền:** hoàn tác lượt đưa vào; tách một ý thành nhiều hồ sơ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi nhánh của [P-M94](P-M94-dua-y-tuong-vao-wiki.md) có chỗ trên thiết kế.
- [ ] **Người kiểm:** chủ dự án duyệt hình.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã giao diện ([P-E46](P-E46-dua-y-vao-wiki-tren-man.md)).

## Bàn giao

Điền trước khi mở PR.
