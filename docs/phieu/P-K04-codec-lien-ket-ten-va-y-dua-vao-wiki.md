# P-K04 · Gói sao lưu mang liên kết tên trong bản văn và ý đã đưa vào Wiki

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 theo mô phỏng [#1075](https://github.com/nguyenvanhoang0/Lilikan/pull/1075).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1075 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md), [P-M94](P-M94-dua-y-tuong-vao-wiki.md), [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md), [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md); **Mở khóa** [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md)

## Mục lục đọc

**9 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K04`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–64 | 32–64 | 861 |
| 2 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 34–71 | 34–71 | 835 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 1–120 | 1–120 | 295 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 114–261 | 114–261 | 761 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 8–60 | 8–60 | 212 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 22–80 | 22–80 | 145 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 685–699 | 685–699 | 52 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 209–235 | 209–235 | 96 |
| 9 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 188–195 | 188–195 | 32 |

## Mục tiêu

Chương 12 có ba tên đã xác nhận, một tên từ chối, và một ý đã đưa vào hồ sơ. Phục hồi vào kho trống: ba tên vẫn trỏ đúng hồ sơ, tên từ chối không hỏi lại, ý vẫn ghi «Đã đưa vào Wiki».

## Bất biến

1. Phục hồi rồi chụp lại ra giống từng byte.
2. Sau khi Sao chép cả Truyện, liên kết trỏ hồ sơ, ý của **bản sao**; hồ sơ Dùng chung giữ nguyên ID. Không bao giờ trỏ hồ sơ hay ý của Truyện khác.
3. Thiếu ý hoặc hồ sơ ở gói chọn phần: bỏ đúng hàng đó, báo số ý, số hồ sơ thiếu ở xem trước qua `external_endpoints` sẵn có. Hàng **từ chối** vốn không có hồ sơ thì giữ, không tính là thiếu.
4. **Liên kết đi theo Doc.** Mỗi liên kết là bản ghi con của Doc chứa nó; giữ Doc của máy thì giữ luôn liên kết của máy, không nạp liên kết của gói, đúng như N1 làm với neo và ghi chú. Lượt đưa ý là bản ghi con của ý.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Sao chép cả Truyện có hồ sơ riêng và hồ sơ Dùng chung | liên kết trỏ hồ sơ của bản sao; hồ sơ Dùng chung giữ ID; `name_id` là tên của bản sao |
| 3 | Giữ bản máy cho Doc, lấy bản gói cho hồ sơ | liên kết của máy nguyên; không nạp liên kết của gói; không lỗi khóa ngoại |
| 4 | Xuất một Truyện: ý Thư viện đã dùng ở Truyện và hồ sơ Dùng chung cùng có trong gói; rồi thiếu một trong hai | hàng đưa ý còn; bỏ hàng, xem trước nêu số ý, số hồ sơ thiếu |
| 5 | Gói cũ không có hai bảng | nhập như trước |
| 6 | Hồ sơ đích đã gộp | theo chuyển hướng |
| 7 | Giữ Doc nội dung của ý, lấy lượt đưa ý | hàng còn, nguồn và neo trống |
| 8 | Giữ hồ sơ của máy, máy đã gỡ bí danh mà liên kết đang ghi | liên kết còn, `name_id` trống |
| 9 | Hồ sơ Dùng chung đã gộp vào hồ sơ mà Truyện chưa dùng; xuất một Truyện | nhập được, liên kết theo chuyển hướng |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (codec) và bộ thử. Không migration, không lệnh mới, không sửa N1, N3 hay adapter.

[P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) cũng sửa `m02_wiki/package/`: không làm song song.

## Hợp đồng

- Mở rộng `WikiPackageCodec` sẵn có (đã đăng ký ở adapter), không cài codec mới. Hai loại bản ghi mới cho `wiki_text_links`, `wiki_adoptions`; giữ `codec_version = 1`, bản cũ đọc như trước.
- Cha và tham chiếu: liên kết có cha `("doc_id", "doc")` theo khuôn `m10_tr/codec.rs`, tham chiếu hồ sơ, tên, neo; lượt đưa ý có cha là ý, tham chiếu hồ sơ, Doc nguồn, neo.
- Đổi ID con khi Sao chép làm trong `load_import`, so lại ở `verify_import`, dùng `copy_origin` như `package/copies.rs`. Khóa phải đổi: `link_id`, `adoption_id`, `operation_id` (duy nhất), `name_id`.
- Nạp sau hồ sơ và tên, vì có khóa ngoại tới `wiki_profiles`, `wiki_names`. Hai phương thức xem trước theo [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- `name_id` trỏ tên không còn ở máy: để trống, liên kết còn.
- Lượt đưa ý khi giữ Doc nội dung của ý: giữ hàng, để trống phần nguồn và neo không còn căn cứ, tức «đưa vào từ cả ý».
- Gỡ phép chặn `wiki_text_links` của P-M88 (Bất biến 3 của phiếu đó), vì bảng này nay đã đi theo gói.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20.000 liên kết.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử chung của codec (chụp, phục hồi, nhập, Sao chép Truyện) đạt; kho mẫu đợt 4 đi trọn vòng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
