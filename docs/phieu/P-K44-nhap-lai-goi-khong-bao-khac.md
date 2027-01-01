# P-K44 · Nhập gói: hai máy cùng chữ thì không báo khác, nhập lại thì không báo «đã lấy» (lõi)

- **Tạo lúc** 2027-01-02 03:33 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói.
- **Bản sửa của** Không có. Câu hỏi của người làm ở [#1914](https://github.com/nguyenvanhoang0/Lilikan/pull/1914) (câu 4) và [#1903](https://github.com/nguyenvanhoang0/Lilikan/pull/1903) (câu 2). TL sửa 1/1 theo mô phỏng [#1950](https://github.com/nguyenvanhoang0/Lilikan/pull/1950).

- **Làn** A · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1950 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md), [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K44`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 264–377 | 264–377 | 342 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 120–210 | 120–210 | 247 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 849–878 | 849–878 | 95 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/exchange/matching.rs` | dòng 60–122 | 60–122 | 210 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 155–175 | 155–175 | 74 |

## Mục tiêu

Hai máy có cùng Chương 12, cùng chữ, cùng tên đã nối. Nhập gói của máy kia: Chương ghi «giống nhau», không hỏi gì. Nhập lại đúng gói đó lần nữa: biên nhận ghi mọi thứ đã có sẵn.

## Bất biến

1. Chỉ so điều tác giả thấy: chữ, chỗ nối, hồ sơ, ghi chú. Số thứ tự trong máy (lần gắn của neo) khác nhau không phải là khác.
2. Nhập lại cùng gói không đổi kho và biên nhận nói đúng như vậy.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: hai máy cùng chữ, cùng chỗ nối, cùng hồ sơ, nhưng neo khác số lần gắn (`current_binding_no`), khác giờ gắn hay khác mã mốc; gồm tên đã nối ở Wiki và cảnh ở Timeline | — | «giống nhau»; nay báo `field_conflict` |
| 2 | Cùng chữ nhưng một tên nối hồ sơ khác | — | vẫn là khác, hỏi như nay |
| 3 | Loại cảnh của Timeline (`tl_scene_type`) khi Truyện chứa nó được **Lấy**, nhập lần hai | — | «đã có sẵn»; nay lần nào cũng ghi «đã lấy» |
| 4 | Loại cảnh cùng mã mà khác tên hay màu, kể cả loại có sẵn | — | như nay: báo khác để tác giả chọn, không âm thầm đè tên đã đổi. Loại cảnh chỉ có khóa (phạm vi, mã), không có luật ba bậc |
| 5 | Ngắt sau một lô rồi chạy tiếp; gói cũ trước phiếu này | giữa hai lô | biên nhận đúng như lượt chạy liền; nhập được |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (`items.rs`, `records.rs`, `apply.rs`, `apply/modules.rs`), `crates/lilikan-core/src/modules/m04_tl/exchange/`, `crates/lilikan-core/src/modules/m02_wiki/package/` (phép so của chỗ nối tên, trích dẫn), và bộ thử. Không migration, không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Một** hàm so neo dùng chung cho N1, M2, M4: so bài, vai, khoảng chữ, chữ trích, trạng thái gắn; bỏ qua số lần gắn, mã mốc và giờ gắn.
- **Ca 3:** `already_stored` của P-G46 nay chỉ được gọi cho bản ghi độc lập, còn loại cảnh là bản ghi **con** của Truyện: cho nhánh con ở `apply/modules.rs` gọi cùng hàm, `true` thì ghi «đã có sẵn» và không nạp; không viết luật thứ hai.
- Giờ tạo, giờ sửa của ghi chú không thuộc phiếu này.
- #1932 (P-G44) cũng sửa `import/`: lấy `main` sau khi PR đó gộp.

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
