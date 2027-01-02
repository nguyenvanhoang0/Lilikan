# P-K44 · Nhập gói: hai máy cùng chữ thì không báo khác, nhập lại thì không báo «đã lấy» (lõi)

- **Tạo lúc** 2027-01-02 03:33 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói.
- **Bản sửa của** Không có. Câu hỏi của người làm ở [#1914](https://github.com/nguyenvanhoang0/Lilikan/pull/1914) (câu 4) và [#1903](https://github.com/nguyenvanhoang0/Lilikan/pull/1903) (câu 2). TL sửa 1/1 theo mô phỏng [#1950](https://github.com/nguyenvanhoang0/Lilikan/pull/1950). TL sửa 1/1 theo mô phỏng [#1956](https://github.com/nguyenvanhoang0/Lilikan/pull/1956). TL sửa 2/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0430.md). TL sửa 31/12 theo mô phỏng [#1956](https://github.com/nguyenvanhoang0/Lilikan/pull/1956). TL sửa 2/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0630.md). Hàng 8i của P-F77, câu cho TL ở [#2005](https://github.com/nguyenvanhoang0/Lilikan/pull/2005).

- **Làn** A · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1956 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) đã gộp #1903) ([P-A86](P-A86-lay-ban-goi-mang-neo-theo.md) đã gộp #1914); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K44`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 264–377 | 264–377 | 364 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 849–878 | 849–878 | 127 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 155–175 | 155–175 | 48 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 120–309 | 120–309 | 544 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 265–290 | 265–290 | 108 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/exchange/matching.rs` | dòng 60–259 | 60–259 | 674 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 335–360 | 335–360 | 54 |

## Mục tiêu

Hai máy có cùng Chương 12, cùng chữ, cùng tên đã nối. Nhập gói của máy kia: Chương ghi «giống nhau», không hỏi gì. Nhập lại đúng gói đó lần nữa: biên nhận ghi mọi thứ đã có sẵn.

## Bất biến

1. Chỉ so điều tác giả thấy: chữ, chỗ nối, hồ sơ, ghi chú. Số thứ tự trong máy (lần gắn của neo) khác nhau không phải là khác.
2. Nhập lại cùng gói không đổi kho và biên nhận nói đúng như vậy.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: hai máy cùng chữ, cùng chỗ nối, cùng hồ sơ, nhưng neo khác số lần gắn (`current_binding_no`), khác giờ gắn hay khác mã mốc; gồm tên đã nối ở Wiki và cảnh ở Timeline | — | «giống nhau»; nay báo `field_conflict` |
| 2 | Cùng chữ nhưng một tên nối hồ sơ khác | — | là khác, hỏi, và **Nhận được** qua đường mang neo của [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md); nay Chương bị khóa «trường khác» nên không lấy được |
| 2b | Cùng chữ, gói có thêm ba tên đã nối ở máy kia | — | nhận được; chữ không đổi, không thêm mốc lịch sử trùng |
| 2c | Gói có đủ chỗ nối của máy và thêm ba tên; hai bên khác nhau ở cùng một chỗ | — | chọn sẵn «Nhận»; chọn sẵn «Giữ» ([P-G94](P-G94-nhap-goi-biet-ben-nao-moi-hon.md): chữ giống nhau thì không có hướng) |
| 3 | Loại cảnh của Timeline (`tl_scene_type`) khi Truyện hay Thư viện chứa nó được **Lấy**, nhập lần hai | — | «đã có sẵn»; nay lần nào cũng ghi «đã lấy» |
| 4 | Loại cảnh cùng mã mà khác tên hay màu, kể cả loại có sẵn | — | như nay: báo khác để tác giả chọn, không âm thầm đè tên đã đổi. Loại cảnh chỉ có khóa (phạm vi, mã), không có luật ba bậc |
| 5 | Ngắt sau một lô rồi chạy tiếp; gói cũ trước phiếu này | giữa hai lô | biên nhận đúng như lượt chạy liền; nhập được |
| 6 | Lượt duyệt của một Chương trỏ tới mốc không có trong gói nên đã bị bỏ lúc nhập; nhập lại gói đó | — | «giống nhau»: mốc không có ở cả hai nơi và máy chưa có lượt duyệt của Chương đó. N1 đưa danh sách mốc của gói vào `ImportCompareContext` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (`mod.rs`, `reconcile.rs`, `items.rs`, `records.rs`, `apply.rs`, `apply/modules.rs`), `n1_vault/package/codecs.rs` (chú thích của `already_stored`), `crates/lilikan-core/src/foundation/n3_editor/` (một hàm so neo), `crates/lilikan-core/src/modules/m04_tl/exchange/`, `crates/lilikan-core/src/modules/m02_wiki/package/` (phép so của chỗ nối tên, trích dẫn), và bộ thử. Không migration, không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Một** hàm so neo đặt ở `n3_editor/` (chủ bảng, như `same_dismissal`): so `doc_id`, `context_id`, `anchor_role`, `owner_part`, khoảng chữ, `boundary_excerpt`, `attachment_code`; bỏ qua `current_binding_no`, `binding_no`, `revision_id`, `bound_utc_ms`, `created_utc_ms`.
- N1 tính sẵn bảng (neo, số lần gắn trong gói) → tương đương hay không, đưa vào `ImportCompareContext`; M2 thêm `matches_existing_import`, M4 dùng chỗ sẵn có, cả hai chỉ **tra** bảng đó.
- `anchor_revision` khác số lần gắn nay ra `Match::New`: `CompareRows::compare` trả `Match::Same` khi tương đương, nếu không thì lượt ghi vỡ khóa ngoại.
- `relation_evidence` và `Adoption` (ý đưa vào hồ sơ) ngoài phiếu này.
- **Ca 3:** `already_stored` của P-G46 nay chỉ được gọi cho bản ghi độc lập, còn loại cảnh là bản ghi **con** của Truyện: cho nhánh con ở `apply/modules.rs` gọi cùng hàm, `true` thì ghi «đã có sẵn» và không nạp; không viết luật thứ hai.
- **Ca 2, 2b:** hai bên cùng chữ thì không có mốc mới, nên neo của gói gắn vào mốc đang dùng ở máy; không dò lại neo của máy.
- Giờ tạo, giờ sửa của ghi chú không thuộc phiếu này.
- #1932 (P-G44), #1931 (P-G90) cũng sửa `import/`: lấy `main` sau khi hai PR đó gộp.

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
