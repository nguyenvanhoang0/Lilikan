# P-K44 · Nhập gói: hai máy cùng chữ thì không báo khác, nhập lại thì không báo «đã lấy» (lõi)

- **Tạo lúc** 2027-01-02 03:33 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói.
- **Bản sửa của** Không có. Không có. Câu hỏi của người làm ở [#1914](https://github.com/nguyenvanhoang0/Lilikan/pull/1914) (câu 4) và [#1903](https://github.com/nguyenvanhoang0/Lilikan/pull/1903) (câu 2).

- **Làn** A · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md), [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md); **Mở khóa** —

## Mục lục đọc

**1 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K44`; không mở cả tệp. Đọc đủ 1/1 mục trước khi sửa, ghi "Đã đọc 1/1" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 1–80 | 1–80 | 414 |

## Mục tiêu

Hai máy có cùng Chương 12, cùng chữ, cùng tên đã nối. Nhập gói của máy kia: Chương ghi «giống nhau», không hỏi gì. Nhập lại đúng gói đó lần nữa: biên nhận ghi mọi thứ đã có sẵn.

## Bất biến

1. Chỉ so điều tác giả thấy: chữ, chỗ nối, hồ sơ, ghi chú. Số thứ tự trong máy (lần gắn của neo) khác nhau không phải là khác.
2. Nhập lại cùng gói không đổi kho và biên nhận nói đúng như vậy.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: cùng chữ, gói là lượt xuất khác nên neo khác số lần gắn | — | «giống nhau». Đọc mã thì nay báo «trường khác» và không lấy được; **dựng ca đỏ trước**, không đỏ thì ghi bằng chứng rồi bỏ ca này |
| 2 | Cùng chữ nhưng một tên nối hồ sơ khác | — | vẫn là khác, hỏi như nay |
| 3 | Loại cảnh của Timeline (`tl_scene_type`), nhập lần hai | — | «đã có sẵn»; nay lần nào cũng ghi «đã lấy» |
| 4 | Loại cảnh cùng mã mà khác tên | — | theo luật mã có sẵn, ID, tên của [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) |
| 5 | Ngắt sau một lô rồi chạy tiếp; gói cũ trước phiếu này | giữa hai lô | biên nhận đúng như lượt chạy liền; nhập được |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (phép so), `crates/lilikan-core/src/modules/m04_tl/exchange/`, và bộ thử. Không migration, không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Dùng `RestoreCodec::already_stored` của P-G46 cho ca 3, không viết luật thứ hai.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-13; gói 2 GB.
- **Ngoài miền:** so hai kho khi không nhập.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn nhập gói.

## Bàn giao

Điền trước khi mở PR.
