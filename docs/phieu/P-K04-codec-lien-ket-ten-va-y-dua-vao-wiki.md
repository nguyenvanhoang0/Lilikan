# P-K04 · Gói sao lưu mang liên kết tên trong bản văn và ý đã đưa vào Wiki

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 theo mô phỏng [#1075](https://github.com/nguyenvanhoang0/Lilikan/pull/1075). Vòng 2 [#1086](https://github.com/nguyenvanhoang0/Lilikan/pull/1086): TL chốt nốt. Chủ dự án chốt 29/12 09:48: làm như phiếu, thêm báo số tên phải xác nhận lại; giữ đủ các tên thì [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md) làm sau. TL sửa 30/12 theo câu 6 của mô phỏng [#1347](https://github.com/nguyenvanhoang0/Lilikan/pull/1347).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1086 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-M94](P-M94-dua-y-tuong-vao-wiki.md) đã gộp #1114) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082) ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) đã gộp #1182) ([P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) đã gộp #1184); **Mở khóa** [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md), [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md)

## Mục lục đọc

**15 mục · khoảng 5.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K04`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–64 | 32–64 | 881 |
| 2 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 34–71 | 34–71 | 835 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 1–139 | 1–139 | 370 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 114–329 | 114–329 | 1.209 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 13–166 | 13–166 | 558 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 22–81 | 22–81 | 146 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 693–707 | 693–707 | 52 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 209–235 | 209–235 | 96 |
| 9 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 188–195 | 188–195 | 32 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1198–1231 | 1198–1231 | 105 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 211–216 | 211–216 | 38 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 413–431 | 413–431 | 54 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/parents.rs` | dòng 35–56 | 35–56 | 77 |
| 14 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 79–88 | 79–88 | 259 |
| 15 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 74–86 | 74–86 | 355 |

## Mục tiêu

Chương 12 có ba tên đã xác nhận, một tên từ chối, và một ý đã đưa vào hồ sơ. Phục hồi vào kho trống: ba tên vẫn trỏ đúng hồ sơ, tên từ chối không hỏi lại, ý vẫn ghi «Đã đưa vào Wiki».

## Bất biến

1. Phục hồi rồi chụp lại ra giống từng byte.
2. Sau khi Sao chép cả Truyện, liên kết trỏ hồ sơ, ý của **bản sao**; hồ sơ Dùng chung giữ nguyên ID, kể cả khi Truyện **chỉ** dùng hồ sơ Dùng chung. Không bao giờ trỏ hồ sơ hay ý của Truyện khác.
3. Thiếu ý hoặc hồ sơ ở gói chọn phần: bỏ đúng hàng đó, báo số ý, số hồ sơ thiếu ở xem trước qua `external_endpoints` sẵn có. Hàng **từ chối** vốn không có hồ sơ thì giữ, không tính là thiếu.
4. **Liên kết đi theo Doc.** Mỗi liên kết là bản ghi con của Doc chứa nó; giữ Doc của máy thì giữ luôn liên kết của máy, không nạp liên kết của gói, đúng như N1 làm với neo và ghi chú. **Lấy bản gói** cho Doc đã đổi thì N1 không đưa neo của gói vào kho, nên chỉ nạp liên kết có đúng cặp (neo, lần gắn) ở máy, bỏ phần còn lại; liên kết của máy giữ nguyên. Tác giả xác nhận lại các tên đó, và được báo **bao nhiêu tên**: codec đánh dấu ID bản ghi không nạp bằng `skip_record` đã có ở `ImportLoadContext`, N1 ghi `keep_local` vào biên nhận từng mục. Hàm đó nay từ chối bản ghi có cha (`import/apply/modules.rs`, `internal.bug`): phiếu này nới cho bản ghi con khi cha đang được **Lấy**. Lượt đưa ý là bản ghi con của ý.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Sao chép cả Truyện có hồ sơ riêng và hồ sơ Dùng chung | liên kết trỏ hồ sơ của bản sao; hồ sơ Dùng chung giữ ID; `name_id` là tên của bản sao |
| 3 | Giữ bản máy cho Doc, lấy bản gói cho hồ sơ | liên kết của máy nguyên; không nạp liên kết của gói; không lỗi khóa ngoại |
| 4 | Xuất một Truyện: ý Thư viện đã dùng ở Truyện và hồ sơ Dùng chung cùng có trong gói; rồi thiếu một trong hai | hàng đưa ý còn; bỏ hàng, xem trước nêu số ý, số hồ sơ thiếu |
| 5 | Gói cũ không có hai bảng | nhập như trước |
| 6 | Hồ sơ đích đã gộp | theo chuyển hướng |
| 7 | Giữ rồi Lấy Doc nội dung của ý, kèm lượt đưa ý | hàng còn; phần nguồn, neo không có ở máy thì trống |
| 8 | Giữ hồ sơ của máy, máy đã gỡ bí danh mà liên kết đang ghi | liên kết còn, `name_id` trống |
| 9 | Hồ sơ Dùng chung đã gộp vào hồ sơ mà Truyện chưa dùng; xuất một Truyện | nhập được, liên kết theo chuyển hướng |
| 10 | Máy đã sửa Chương 12, gói có ba liên kết ở Chương 12, một liên kết có neo ở máy; Lấy cho Chương 12 | nhập được, không vỡ khóa ngoại; nạp một liên kết, hai liên kết kia có `keep_local` ở biên nhận |
| 11 | Cùng Chương, cùng revision, gói đổi đích một liên kết; Lấy | hàng ở máy đổi đích, không thêm hàng |
| 12 | Sao chép Truyện chỉ dùng hồ sơ Dùng chung, có một lượt đưa ý | được, `operation_id` mới |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (codec) và bộ thử. Không migration, không lệnh mới, không sửa N3 hay adapter; N1 chỉ được nới phép chặn nói ở Bất biến 4, kèm một ca ở bộ thử N1.

[P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) cũng sửa `m02_wiki/package/`: không làm song song.

## Hợp đồng

- Mở rộng `WikiPackageCodec` sẵn có (đã đăng ký ở adapter), không cài codec mới. Hai loại bản ghi mới cho `wiki_text_links`, `wiki_adoptions`; giữ `codec_version = 1`, bản cũ đọc như trước.
- Cha và tham chiếu: liên kết có cha `("doc_id", "doc")` theo khuôn `m10_tr/codec.rs`, tham chiếu hồ sơ; lượt đưa ý có cha là ý (khai cả `capture_parent`), tham chiếu hồ sơ, Doc nguồn. Neo kiểm bằng `anchor_bindings`. **Không** khai tên làm tham chiếu: tên nằm trong bản ghi hồ sơ, khai thì gói có `name_id` bị từ chối.
- **Khi Sao chép:** N1 đã đổi `link_id`, `adoption_id` vì chúng là `id` của bản ghi; đổi thêm lần nữa thì lệch biên nhận. Codec lo hai khóa còn lại:
  - `name_id`: theo `copy_origin` của hồ sơ, như `package/copies.rs`.
  - `operation_id` (duy nhất): `copy_origin` luôn trống với bản ghi con, nên bản ghi mang thêm một trường chép lại `adoption_id`, không khai làm tham chiếu. Trường đó khác `id` nghĩa là bản sao; khi ấy suy `operation_id` cố định từ ID mới và ID cũ.
- Khi Lấy (`takes_incoming`) mà hai bên cùng revision: thay hàng cùng khóa `(anchor_id, binding_no)`, không chèn thêm.
- Nạp sau hồ sơ và tên, vì có khóa ngoại tới `wiki_profiles`, `wiki_names`. Hai phương thức xem trước theo [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- `name_id` trỏ tên không còn ở máy: để trống, liên kết còn.
- Lượt đưa ý, cả khi Giữ lẫn Lấy Doc nội dung của ý: cặp (Doc, revision nguồn) không có ở máy thì để trống phần nguồn, neo không có thì để trống neo, tức «đưa vào từ cả ý».
- Gỡ phép chặn `wiki_text_links` của P-M88 (Bất biến 3 của phiếu đó), vì bảng này nay đã đi theo gói.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20.000 liên kết.
- **Ngoài miền:** dò lại neo ở máy sau khi Lấy chữ mới ([P-A80](P-A80-luu-y-tuong-bao-cho-neo.md) chỉ sang đây, [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md) nhận); mang neo của gói khi Lấy ([P-A86](P-A86-lay-ban-goi-mang-neo-theo.md)); ý Thư viện đã gỡ khỏi Truyện mà còn lượt dùng (bỏ hàng, báo thiếu ý); gói từ bản app mới hơn.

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
