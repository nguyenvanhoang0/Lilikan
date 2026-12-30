# P-G08 · Tìm kiếm đếm đủ số đoạn từng Chương và tải được phần còn lại

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 2:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0210-tim-kiem.md), HD-92 phần về sau; Bàn giao của [P-E13](P-E13-sua-hinh-tim-kiem.md). TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 9. Ca 5b thêm 30/12 từ câu 2, 3 của [#1333](https://github.com/nguyenvanhoang0/Lilikan/pull/1333).

- **Làn** C · **Bước** Đợt 5 (10-8) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N7), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md) đã gộp #1333) ([P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) đã gộp #1365); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G08`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-C35-tim-tu-hay-gap-tren-kho-lon.md` | dòng 28–75 | 28–75 | 947 |
| 2 | `app/src/lib/features/search/results.ts` | dòng 1–270 | 1–270 | 970 |
| 3 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 1–20 | 1–20 | 125 |

## Mục tiêu

Rà mọi chỗ nhắc Hạnh ở Truyện 96 Chương có tên: danh sách đủ 96 Chương, mỗi Chương ghi đúng số đoạn, mở một Chương thì đọc hết các đoạn của nó. Nay chỉ có 100 đoạn đầu theo xếp hạng.

## Bất biến

1. Tổng số đoạn các Chương bằng số ở dòng đếm.
2. Tải thêm không lặp, không sót khi chỉ mục không đổi; chỉ mục đổi giữa chừng thì báo và tìm lại, không ghép hai kết quả.
3. Thứ tự và kết quả của 100 đoạn đầu như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; cấp Quyển; có bản thảo | đủ Chương, đủ số; bản thảo đếm riêng |
| 2 | Mở một Chương có 140 đoạn khớp | đọc theo trang, tới hết |
| 3 | Lưu một Chương giữa hai lượt tải | báo đã đổi, tìm lại, giữ mục đang chọn nếu còn |
| 3b | Lưu ở Truyện khác giữa hai lượt tải | không báo gì, tải tiếp |
| 4 | Lọc theo Quyển, loại Doc, không dấu | đếm trong phạm vi lọc |
| 5 | Quá mức trần 1.000 đoạn của P-C35 | câu của P-C35; danh sách nói rõ phần đang có |
| 5b | Bấm «Mở bản chính hiện tại» ở khung báo mốc cũ; số k / N ở «Theo Chương» và ở cấp Đoạn | focus tới chỗ vừa mở, không về `body`; hai cấp đếm cùng một thứ tự |
| 5b | Từ khớp cả tiêu đề Chương lẫn trong bài | dòng khớp tiêu đề (`segment_key` trống) không tính là đoạn: nay đọc xong thì Chương có một đoạn ghi «2 đoạn», khung xem ghi «Đoạn 1 / 2» |
| 5c | Bấm «Mở bản chính hiện tại» trong khung báo mốc cũ | focus không về `body` |
| 6 | Kho cỡ lớn, từ hay gặp | theo mục tiêu thời gian của P-C35; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `src-tauri/src/` (lệnh Tìm kiếm); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `search_query`, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/search/`, `app/tests/`; tệp sinh. Không đổi DDL.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** đếm theo Chương lấy từ bước xét từng Doc của P-C35, không thêm lượt quét thứ hai; con trỏ trang mang thế hệ chỉ mục **và** số thứ tự sự kiện chỉ mục đã áp tới (lưu một Chương không đổi thế hệ). Số này cũng tăng khi lưu ở Truyện khác: lệch thì tìm lại rồi so, chỉ báo «đã đổi» khi kết quả trong phạm vi khác đi.

## Miền hỗ trợ

- Trong miền: MHT-02; 3.000 Chương.
- **Ngoài miền:** đổi cách xếp hạng.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi bố cục màn ([P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md)).

## Bàn giao

Điền trước khi mở PR.
