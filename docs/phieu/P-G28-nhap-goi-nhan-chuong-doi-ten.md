# P-G28 · Nhập gói: nhận được Chương đã viết thêm rồi đổi tên hay đổi chỗ ở máy khác (lõi)

- **Tạo lúc** 2026-12-30 12:45 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-145. TL đã đọc `import/items.rs`: khác `doc_placement`, `chapter_doc` hay tên thì mục bị khóa, dù chữ lấy được. TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G28`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 195–265 | 195–265 | 228 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 1–80 | 1–80 | 243 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 655–785 | 655–785 | 405 |
| 4 | `docs/phieu/P-A64-xem-truoc-goi-du-du-lieu.md` | dòng 30–70 | 30–70 | 927 |

## Mục tiêu

Chương 14 bắt đầu ở nhà, chưa có tên. Tối viết nốt trên máy xách tay rồi đặt tên «Lá thư gấp tư». Về nhà nhập gói, chọn «Nhận từ gói»: có đủ chữ và tên. Nay nút đó mờ đúng ở Chương vừa viết xong, không nói vì sao, và lối còn lại là tạo ra hai Chương 14.

## Bất biến

1. Nhận từ gói lấy **chữ và tên**; vị trí, Quyển, nhãn, **ngôn ngữ**, bản chính giữ như máy này; khác ngôn ngữ không làm mục bị khóa.
2. Bản xem trước cho chọn đúng những gì phép nhập làm được, không chặt hơn, không lỏng hơn.
3. Chữ đang có ở máy trước khi nhận vẫn còn thành mốc, xem lại và khôi phục được, như nay.
4. Mục bị khóa luôn có lý do.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | chữ mới và tên mới |
| 2 | Chỉ đổi tên ở máy kia | nhận được tên |
| 3 | Viết thêm rồi đưa lên đầu, hay sang Quyển khác | nhận chữ và tên; mục có dấu «Vị trí giữ như máy này» |
| 4 | Đổi tên ở **cả hai** máy | là khác nhau, tác giả chọn; giữ thì tên ở máy còn nguyên |
| 5 | Chương chia, nhập, đổi Doc chính ở máy kia | vẫn khóa, trả lý do |
| 6 | Bản thảo đổi tên; bản dịch đổi tên | như ca 1, 2 |
| 7 | Nhập lần hai cùng gói | báo không có gì mới |
| 8 | Áp «Nhận từ gói» cho tất cả, có mục bị khóa | mục khóa giữ nguyên, kể tên |
| 9 | Đổi ngôn ngữ ở một máy, viết thêm ở máy kia | nhận chữ và tên; dấu «Ngôn ngữ giữ như máy này» |
| 10 | Phục hồi kho có nhiều lần đăng và mốc «Đã đăng», rồi bỏ lần đăng cuối | mốc trước đó trở lại đúng thứ tự: gói nay xếp `work_progress` theo ID, không theo thứ tự ghi (người làm #1423 thấy khi đọc mã; dựng ca đỏ trước, không đỏ được thì ghi ở Bàn giao và bỏ ca) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử; hàm đổi tên của N2, N3 (một chủ ghi); trường lý do ở `ImportItem` và tệp sinh; sửa Bất biến 5 của P-A64, ca 3b của P-A25 (ghi một dòng trỏ sang phiếu này). Không migration, không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** kê mọi lý do khóa và mã của chúng.
- [P-G19](P-G19-doi-ten-va-bo-phien-ban-vua-tao.md) sửa cách so tên **phiên bản** ở cùng thư mục: bên gộp sau lấy `main`.
- Màn do [P-E28](P-E28-noi-man-nhap-goi.md) làm.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** nhận thứ tự Chương, cấu trúc Quyển từ gói; trộn hai bản chữ.

## Tiến độ

- [ ] Kế hoạch
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
