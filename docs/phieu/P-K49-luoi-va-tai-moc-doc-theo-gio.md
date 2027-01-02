# P-K49 · Lưới và khung Tại mốc nói đúng khi đọc theo giờ xảy ra

- **Tạo lúc** 2027-01-02 08:39 (UTC+07:00)
- **Ảnh hưởng đến** Lưới Wiki × Timeline, khung Tại mốc, hồ sơ ở khung bên.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 8:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0816-du-kien-theo-moc.md), MD-414. TL sửa 2/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0930.md).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K01](P-K01-du-kien-theo-moc-the-gioi.md), [P-E44](P-E44-noi-wiki-x-timeline.md), [P-F36](P-F36-ho-so-hien-gia-tri-tai-chuong-dang-viet.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K49`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/facts-timeline/labels.ts` | dòng 1–110 | 1–110 | 389 |
| 2 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | dòng 120–145 | 120–145 | 315 |

## Mục tiêu

Chương 4 là hồi tưởng, «nhà ngoại» ghi từ Chương 4. Xem tại Chương 5: giá trị đúng là «Bến Gió». Nay dòng dưới sẽ ghi «Hiệu lực từ Chương 1, đến trước Chương 4», trái với chính giá trị đang hiện; tác giả sửa theo câu đó là hỏng dữ liệu đang đúng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, ở khung Tại mốc | «Từ Chương 1 · đọc theo giờ xảy ra»; không ghi «đến trước Chương 4». Câu này chỉ hiện khi có bản ghi nhường chỗ vì so theo giờ |
| 2 | Cột của Chương hồi tưởng; của Chương trộn | dấu riêng theo `is_flashback`, `has_flashback` của [P-K01](P-K01-du-kien-theo-moc-the-gioi.md), chú giải «hồi tưởng, đọc theo giờ» |
| 2b | Truyện đủ giờ, không có hồi tưởng | không dấu nào |
| 3 | Hộp Sửa của bản ghi có chỗ hết do app tự đặt | nói rõ «chỗ hết này do Lilikan đặt khi bạn ghi điều kế tiếp; đọc theo giờ thì không dùng tới» |
| 4 | Trường đọc theo số Chương vì thiếu giờ | dấu «chưa có giờ, đọc theo thứ tự Chương», cùng câu với [P-F36](P-F36-ho-so-hien-gia-tri-tai-chuong-dang-viet.md) |
| 5 | Truyện chưa cảnh nào có giờ; tắt Thời gian thế giới | y như trước phiếu này, không dấu nào |
| 6 | Hồ sơ ở khung bên khi đang viết | cùng câu với khung Tại mốc |

## Phạm vi sửa

`app/src/lib/features/facts-timeline/`, `features/wiki-browse/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Dùng cách đã so và chỗ nhường theo giờ mà [P-K01](P-K01-du-kien-theo-moc-the-gioi.md) Phần 2 trả; màn **không** tự so giờ.
- Nên gộp cùng đợt với P-K01: P-K01 vào một mình là màn nói sai ngay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** đổi trục của lưới sang giờ; quan hệ đọc theo giờ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc ngoài các hàng trên.

## Bàn giao

Điền trước khi mở PR.
