# P-K20 · Hồ sơ nhớ được lấy từ đoạn nào của Chương nào

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, sao lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-36. Bảng `wiki_citations` có từ đầu, chưa ca dùng nào ghi, codec chưa mang. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 1. TL sửa 30/12 theo [đối chiếu mục đích 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-91. TL sửa 30/12 theo mô phỏng [#1340](https://github.com/nguyenvanhoang0/Lilikan/pull/1340): chờ codec và điểm nối neo của Wiki; bản ghi theo Chương sang P-K02. Ca 6b, 6c do TL chọn, chủ dự án đổi được. TL chốt 30/12 theo mô phỏng vòng 2 [#1347](https://github.com/nguyenvanhoang0/Lilikan/pull/1347). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N10), Hợp đồng · **Mô phỏng** #1347 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) đã gộp #1238) ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314) ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp #1386) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** [P-K23](P-K23-nguon-cua-du-kien.md), [P-F53](P-F53-gan-nguon-cho-ho-so.md)

## Mục lục đọc

**17 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K20`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 88–128 | 88–128 | 203 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/anchor_save.rs` | dòng 1–54 | 1–54 | 213 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 62–207 | 62–207 | 442 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 716–720 | 716–720 | 140 |
| 5 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 10–20 | 10–20 | 250 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 81–198 | 81–198 | 518 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 241–392 | 241–392 | 549 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/text_links/reader.rs` | dòng 92–123 | 92–123 | 190 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 154–166 | 154–166 | 54 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 58–130 | 58–130 | 269 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs` | dòng 198–212 | 198–212 | 69 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/adoption/reader.rs` | dòng 26–91 | 26–91 | 210 |
| 13 | `src-tauri/src/state.rs` | dòng 310–319 | 310–319 | 37 |
| 14 | `crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs` | dòng 284–321 | 284–321 | 124 |
| 15 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 184–204 | 184–204 | 105 |
| 16 | `crates/lilikan-core/src/modules/m02_wiki/commands/fields.rs` | dòng 309–332 | 309–332 | 58 |
| 17 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 193–202 | 193–202 | 34 |

## Mục tiêu

Hồ sơ ghi «mất ngón út bàn tay trái». Đầu hồ sơ có «Nguồn: Chương 12, đoạn 8»; bấm thì mở Chương 12 ở đúng đoạn đó. Sửa chữ quanh đó, nguồn vẫn theo.

## Bất biến

1. Nguồn chỉ ghi khi tác giả làm một việc rõ ràng (tạo hồ sơ từ chữ đang bôi, hoặc «Gắn nguồn»); app không tự đoán.
2. Neo đi theo chữ như liên kết tên; mất chỗ thì giữ chữ trích và nói «đoạn này đã đổi», không xóa nguồn.
3. Xóa nguồn không đổi nội dung hồ sơ hay bản văn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Nguồn cho cả hồ sơ; cho một trường | cả hai ghi được, đọc riêng |
| 2b | Xóa giá trị của trường đang có nguồn; Hoàn tác | xóa được, nguồn của trường đi theo; Hoàn tác thì về đủ cả hai, kể cả nguồn **đang mất chỗ**; lượt gắn lại lỗi thì màn báo, có Thử lại. Mô phỏng: nay lõi trả `db.integrity`, tác giả không xóa được |
| 3 | Nguồn là một ý tưởng | lệnh đọc trả hai loại: từ đoạn văn, và từ lượt đưa ý (`wiki_adoptions`, thêm hàm đọc theo hồ sơ); không ghi `wiki_citations` cho ý |
| 4 | Sửa, xóa đoạn; Hoàn tác | theo neo |
| 5 | Chương dời, Lưu trữ, khôi phục, bản thảo thành Chương | nhãn «Chương N» tính lúc đọc; Lưu trữ thì nói |
| 6 | Gộp A vào B, B vào C, hoàn tác từng lượt | không dời hàng, đọc theo chuyển hướng như liên kết tên; nguồn của một trường ở hồ sơ đã gộp hiện ở cấp hồ sơ |
| 6b | Sao chép hồ sơ sang Truyện khác | chỉ mang nguồn nằm trong Truyện đích; phần bỏ lại ghi ở báo cáo sao chép (`Omissions`); hồ sơ mới vẫn có «Sao chép từ…» |
| 6c | Hồ sơ Dùng chung có nguồn ở Truyện A, mở từ Truyện B | thấy, kèm tên Truyện; gói xuất riêng Truyện B bỏ hàng đó và báo số lượng |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; Lấy bản gói khi gói thiếu trường mà máy đang có nguồn | đủ, neo khớp; không trỏ Doc của Truyện gốc; ca cuối lấy được, nguồn đi theo trường (nay từ chối `in_use`) |
| 8 | Gửi lại cùng `op_id`; cùng hồ sơ hay trường, cùng Doc, cùng **vùng chữ** gắn hai lần | một hàng; hai câu khác nhau trong một đoạn là hai nguồn |
| 7b | Sao chép Truyện có hồ sơ riêng và hồ sơ Dùng chung cùng có nguồn trong Truyện đó | hồ sơ riêng: nguồn trỏ Chương của bản sao; hồ sơ Dùng chung: không thêm, vẫn chỉ trỏ Truyện gốc |
| 7c | Lấy hồ sơ của gói mà Giữ Chương của máy | chỉ nạp nguồn có đúng cặp (neo, lần gắn) ở máy; phần còn lại `keep_local`, báo số lượng |
| 8b | Bản thảo ở Thư viện | từ chối, như liên kết tên |
| 8c | Vùng chữ qua hai đoạn | được, nhãn lấy đoạn đầu; vùng không có chữ thì từ chối |
| 9 | Lưu Chương có 500 nguồn | không chậm hơn 500 liên kết tên |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (ca dùng, `anchor_save`, `package/`, phần gộp và sao chép) và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh `wiki_citation_add`, `wiki_citation_remove`, `wiki_citation_list`; phiếu cho phép); `app/src/lib/bridge/`; `app/src/lib/features/wiki-browse/` (một dòng «Nguồn»); `app/tests/`; tệp sinh.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Theo khuôn liên kết tên của P-M93 (`text_links.rs`): vai neo riêng, `citation_id` là `op_id`.
- `wiki_citation_add` nhận vùng chữ mới **hoặc neo cũ**, như `LinkPlace`, kể cả neo đang mất chỗ. Hoàn tác ca 2b: màn nhớ nguồn đã đọc, đặt lại giá trị cùng `attribute_id`, rồi gắn lại bằng neo cũ; không đổi `wiki_attribute_set`.
- Trong gói, nguồn là bản ghi riêng, **không khai cha**; codec tự nạp theo hồ sơ (`takes_incoming`) và dùng `skip_record` để báo số không nạp. Để trong bản ghi hồ sơ thì hồ sơ Dùng chung bị coi là khác bản ở máy sau mỗi lần Sao chép Truyện.
- Lệnh đọc trả sẵn Doc, đoạn và vị trí **lúc đọc**. Mở Chương kèm đoạn dùng lối mở tới vùng chữ mà [P-F29](P-F29-ho-so-nhac-toi-o-chuong-nao.md) mở rộng từ P-F26 (nay P-F26 chỉ nhận mã cảnh); P-F29 chưa gộp thì bấm mở Chương, ghi ở Bàn giao. Không tự viết lối nhảy thứ hai.
- Neo của Wiki lúc lưu Chương do [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đăng ký; trước đó ca 4 không kiểm được bằng đường thật.
- Kiểu đích để dạng liệt kê (hồ sơ, trường) để sau này thêm loại đích; dữ kiện theo Chương có bảng và vai neo riêng ở [P-K23](P-K23-nguon-cua-du-kien.md).
- **Neo mất rồi trở lại** (ca 4): lưu nay bỏ qua neo đã mất ở `n3_editor/anchor/scan.rs`. [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) thêm phép thử lại theo vai neo; phiếu này đăng ký vai của mình, không viết phép thứ hai. P-G03 chưa gộp thì để ca này làm cuối, sau khi lấy `main`.
- Nối «tạo hồ sơ từ chữ đang bôi» do [P-E47](P-E47-ten-wiki-trong-vung-viet.md) gọi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** sách, trang web ngoài (`wiki_sources`); chân trang trích dẫn trong bài.

## Tiến độ

- [x] Kế hoạch: không nộp ([lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4, điều 5); bảng ca → bộ thử ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 4, 6, 7 qua đường thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1584 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1584 đã duyệt Đạt.

## Không làm

Gạch chân trong bản văn.

## Bàn giao

Đã đọc 17/17. Đọc thêm: `package/placed.rs`, `copies.rs`, `load.rs` (khuôn codec), `n1_vault/import/apply/modules.rs`, `reconcile.rs` (N1 xử lý bản ghi không khai cha), `m01_idea/use_targets.rs` (cách đếm số Chương), `n3_editor/anchor/scan.rs`.

**Xong:** ba lệnh `wiki_citation_add`, `wiki_citation_remove`, `wiki_citation_list`; vai neo `wiki_citation` đi theo chữ và trở lại như liên kết tên; xóa giá trị thì nguồn của trường đi theo; đọc theo chuyển hướng khi gộp; Sao chép hồ sơ; codec gói; dòng «Nguồn:» ở đầu trang hồ sơ.

**Điểm nối**

- `op_id` là ID nguồn. `citation_id` trả về khác `op_id` nghĩa là chỗ đó đã là nguồn, màn không được mời Hoàn tác.
- Hoàn tác (ca 2b): màn giữ danh sách `wiki_citation_list`, đặt lại giá trị cùng `attribute_id`, rồi `wiki_citation_add` với `place.kind = "anchor"`. Gỡ một nguồn cũng Hoàn tác như vậy.
- Gói: bản ghi `wiki_citation`, không khai cha. Nguồn vào kho khi hồ sơ là bản của gói (mới, Lấy, Sao chép) hoặc giống hệt bản ở máy, và neo có ở máy; còn lại `keep_local`. Nhập lại nguồn đã có cũng ghi `keep_local`.
- Nguồn ở Truyện khác bị bỏ khỏi gói thì báo bằng ID của nguồn, không nêu Chương kia.

**Chưa có:** nhảy tới đúng đoạn. P-F29 chưa gộp nên bấm chỉ mở Chương. Nguồn của từng trường và nút gắn, gỡ: P-F53. Ở khung bên của Soạn thảo dòng này chỉ đọc.

**Lượt ghép 31/12** (theo Quyết định TL và duyệt vòng 2)

- Lấy `main` có P-K14, P-K09, P-F16 và đợt #1612. Lượt Lấy không còn lý do `in_use`: P-E28 chuyển mục có bài sang `body_unlinked`, phiếu này cho nguồn đi theo trường, nên `table_in_use` đã bỏ.
- Dòng cũ ở mục Tổng quan đổi thành «Phạm vi»; Chương ở Lưu trữ không có tên ghi «Chương chưa đặt tên».
- Ca so cầu mẫu với lõi: `the_sample_file_is_what_the_core_returns` giữ `citation-list.json` đúng bằng bản trả của lõi, `sample-wiki-sources.test.js` so cầu mẫu với tệp đó. Tệp này đã có ở `tools/ci_scope.sh`.
- Hai nguồn cùng trở lại một chỗ: giữ như cũ. Phần màn của ca 2b: P-F53.

**Câu hỏi cho TL:** lệnh `wiki_profile_copy` (P-F16) báo hồ sơ và trường bị bỏ, chưa báo nguồn bị bỏ (`Omissions::omitted_citations` đã có ở lõi). Đưa vào hộp «Đã sao chép» ở P-F53? Chưa đổi, vì ngoài Phạm vi sửa.

**Tiêu hao:** một phiên; ngữ cảnh vượt mốc 150k token vì đọc phần nhập gói của N1.

**Đóng phiếu (TL, 1/1):** PR #1584 đã gộp vào `main` qua PR ghép #1680. Hồ sơ nhớ được lấy từ đoạn nào của Chương nào.
