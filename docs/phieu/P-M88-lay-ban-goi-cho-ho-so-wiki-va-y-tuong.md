# P-M88 · Nhập gói: «Lấy bản gói» chạy được với hồ sơ Wiki và ý tưởng

- **Tạo lúc** 2026-12-28 14:06 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói của mọi Truyện có Wiki, Ý tưởng; màn nhập gói thật (dự kiến); [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) (cho phép chọn), [P-M87](P-M87-ho-so-wiki-theo-quyen.md) (thêm trường chỗ xếp).
- **Bản sửa của** Không có. [P-M48](P-M48-codec-wiki-ho-so-khong-nhan.md) và [P-M76](P-M76-nhap-goi-lay-ban-goi-timeline.md) đã ghi thiếu, chưa phiếu nào nhận; mô phỏng #985 gặp lại. Chủ dự án đồng ý 28/12 14:00. Sửa 28/12 (TL) theo báo cáo định kì 14:30, chủ dự án đồng ý 16:34: chỗ xếp Quyển của ý Thư viện ngoài phạm vi gói, bỏ một bảng không bao giờ bị trỏ. Sửa 28/12 (TL) theo mô phỏng #1005, chủ dự án đồng ý 28/12 21:11: bỏ ca 21 cũ vì ý Thư viện không xếp Quyển được, kiểm gộp hai chiều, phép kiểm riêng cho đường nhập, dọn hàng tham chiếu; nhận mục còn lại của P-M79 (ca 21 mới); xếp sau P-A75. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 2. Kiểm trước lô đầu: TL thêm 29/12 theo mô phỏng [#1087](https://github.com/nguyenvanhoang0/Lilikan/pull/1087), câu 2.

- **Làn** D · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1005 đã duyệt 28/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md) đã gộp #953; [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md), [P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md), [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md), [P-M76](P-M76-nhap-goi-lay-ban-goi-timeline.md) đã gộp) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082); **Mở khóa** màn nhập gói thật (dự kiến)

## Mục lục đọc

**24 mục · khoảng 5.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M88`; không mở cả tệp. Đọc đủ 24/24 mục trước khi sửa, ghi "Đã đọc 24/24" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 190–266 | 190–266 | 383 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 204–310 | 204–310 | 291 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 60–103 | 60–103 | 112 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 113–208 | 113–208 | 525 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 28–148 | 28–148 | 385 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 148–250 | 148–250 | 295 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 268–331 | 268–331 | 179 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 24–107 | 24–107 | 190 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 131–219 | 131–219 | 310 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 89–125 | 89–125 | 104 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 52–165 | 52–165 | 289 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 20–97 | 20–97 | 238 |
| 13 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 167–280 | 167–280 | 369 |
| 14 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 98–143 | 98–143 | 156 |
| 15 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 62–130 | 62–130 | 345 |
| 16 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | dòng 15–70 | 15–70 | 302 |
| 17 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 315–348 | 315–348 | 108 |
| 18 | `docs/phieu/P-M76-nhap-goi-lay-ban-goi-timeline.md` | dòng 51–63 | 51–63 | 383 |
| 19 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 11–45 | 11–45 | 158 |
| 20 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 143–175 | 143–175 | 65 |
| 21 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 308–380 | 308–380 | 197 |
| 22 | `docs/phat-trien/sqlite/workspace/m02_wiki/0002_dinh_nghia_truong.sql` | dòng 32–42 | 32–42 | 51 |
| 23 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 50–139 | 50–139 | 279 |
| 24 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 22–72 | 22–72 | 215 |

## Mục tiêu

Hai máy cùng có «Mùa gió chướng». Ở máy này, tác giả đổi tóm tắt của Hạnh và tên ý tưởng «Lá thư trong mái chèo». Nhập gói từ máy kia, chọn **Lấy bản gói** cho cả hai: tóm tắt, tên theo gói, nhập chạy hết. Chọn **Giữ** thì máy không đổi, cũng chạy hết.

## Nguyên nhân

| Tình huống | Hiện nay |
|---|---|
| Hồ sơ hoặc ý tưởng khác nhau, chọn Lấy bản gói | `conflict.state` «Codec cannot replace existing records», **cả lượt nhập dừng** |
| Khác nhau mà chưa chọn | được coi là khác kiểu cũ, không vào danh sách phải chọn trước khi nhập |

Hai codec chưa cài `load_import_with_replacements` và `matches_existing`, nên dùng bản mặc định của N1.

## Bất biến

1. **Lấy đúng mục đã chọn.** Hồ sơ hay ý được chọn theo gói; mục khác, định nghĩa trường, loại, mục và thẻ dùng chung ở máy không đổi.
2. **Sửa tại chỗ.** Hàng `wiki_profiles`, `ideas` và hàng con cùng ID thì sửa, không xóa rồi chèn, vì bảng khác trỏ tới. Hàng con chỉ có ở máy thì bỏ, trừ Bất biến 5, 6.
3. **Không mất dữ liệu lặng lẽ.** Bảng codec chưa mang (`wiki_citations`, `wiki_text_links`) mà còn trỏ tới hàng con sắp bỏ: `conflict.state` nêu tên bảng, trước câu ghi đầu tiên. `wiki_attribute_refs` là hàng con của trường: xóa theo trường bị bỏ, không chặn.
4. **Lưu trữ không đổi** vì chọn Lấy, như [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md). Mục đã xóa vĩnh viễn ở máy không sống lại.
5. **Lượt dùng của ý không bị xóa.** Gỡ chỉ đánh dấu, nên lượt không có trong gói nghĩa là bên kia chưa từng có. Lượt cùng ID theo gói; lượt chỉ có ở máy ở lại. Gói của một Truyện chỉ mang lượt dùng trong ngữ cảnh của Truyện đó, nên lượt của ý Thư viện ở Truyện khác càng không được đụng. `idea_use_milestones` chỉ trỏ tới lượt dùng nên cũng không bị chạm. Chỗ xếp Quyển chỉ có ở ý của Truyện: `place_idea_in_volume` và đường nạp đều chỉ nhận Quyển của đúng Truyện chủ ý, nên ý Thư viện không có gì để giữ.
6. **Trạng thái gộp hồ sơ do máy giữ.** Gói và máy khác nhau về việc hồ sơ này đã gộp hay chưa thì không lấy được: `conflict.state` trước câu ghi đầu tiên. Gộp chạm cả quan hệ, mệnh đề, dữ kiện, một codec không tự làm được. Xét **cả hai chiều**: hồ sơ khác đã gộp vào nó, và chính nó đã gộp vào hồ sơ khác.
7. **Dừng giữa chừng rồi chạy tiếp** cho cùng kết quả; mọi thay thế ở trong giao dịch của lô.
8. **Đường khác không đổi:** thêm mới (trừ thẻ trùng tên ở ca 11), phục hồi, Sao chép (trừ ca 21).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: Lấy cả hai; Giữ cả hai; mở lại kho | như Mục tiêu; `unresolved_items` trống |
| 2 | Ca 1, không chọn gì | hai mục phải chọn; không ghi hồ sơ, ý nào |
| 3 | Hồ sơ ở máy có hai bí danh, ba trường; gói bỏ một bí danh, thêm một mục con, đổi giá trị một trường, đổi thứ tự; Lấy | đúng bằng gói; ID của hàng còn lại không đổi |
| 4 | Giá trị kiểu lựa chọn mà máy có lựa chọn cùng tên, khác ID | dùng lựa chọn của máy; nhập lại không báo khác |
| 5 | Trường khác kiểu giữa hai bên | chặn như nay ở `check_conflicts` |
| 6 | Trường trỏ hồ sơ ngoài gói, hồ sơ đã xóa vĩnh viễn; gói bỏ một trường đang có việc Cần xử lý ở máy | việc mở như khi thêm mới; việc của trường đã bỏ thì đóng |
| 7 | Hồ sơ ở Lưu trữ ở máy, đang dùng trong gói; Lấy | nội dung theo gói, vẫn ở Lưu trữ |
| 8 | Lão Lục đã gộp vào Hạnh ở gói, còn riêng ở máy; và ngược lại; Lấy cho Hạnh. Lấy cho Lão Lục khi chỉ một bên đã gộp nó | `conflict.state`, kho không đổi |
| 9 | Bộ thử chèn một `wiki_citations` trỏ trường mà gói bỏ; Lấy | `conflict.state` nêu tên bảng, kho không đổi |
| 10 | Ý khác tên, thẻ, vòng đời (`ideas.lifecycle_code`), chỗ xếp Quyển; Lấy | đúng bằng gói; `objects.lifecycle` theo Bất biến 4 |
| 11 | Hai máy cùng tạo thẻ «Lá thư» với hai ID; ý mới; ý đã có, Lấy | dùng thẻ của máy, màu của máy; nhập lại không báo khác |
| 12 | Thẻ cùng ID nhưng máy đã đổi tên; Lấy một ý gắn thẻ đó | gắn đúng thẻ, tên ở máy giữ nguyên |
| 13 | Ý có một lượt dùng chỉ ở máy, một lượt gói đã gỡ; Lấy | lượt ở máy còn; lượt kia thành đã gỡ |
| 14 | Hai máy cùng gắn ý vào Chương 3 với hai ID; Lấy | một lượt đang gắn, ID của máy, trạng thái dùng theo gói; nhập lại không báo khác |
| 15 | Ý của Thư viện dùng ở hai Truyện; gói của một Truyện; Giữ, Lấy | lượt ở Truyện kia nguyên vẹn; không báo khác chỉ vì gói thiếu lượt đó |
| 16 | Ý xếp ở Quyển chỉ có trong gói, chọn Giữ cho Truyện | ý vào, không xếp Quyển |
| 17 | Lấy cho hồ sơ nhưng Giữ cho Doc của nó | thân hồ sơ theo gói, bài viết giữ bản máy |
| 18 | Nhập lại cùng gói sau ca 1 (Lấy), 3, 10, 13 | không mục nào phải chọn |
| 19 | Ngắt sau một lô có thay thế, chạy tiếp cùng `job_id` | như chạy một mạch |
| 20 | Sao chép Truyện, phục hồi, gói cũ | như trước phiếu |
| 21 | Trong gói Ông Sáu đã gộp vào Hạnh. **Sao chép** riêng Hạnh vào: kho có Hạnh nhưng chưa có Ông Sáu; kho trống; kho đã có lượt gộp đó | Ông Sáu vào kho là **đã gộp** vào Hạnh của máy, nhật ký giữ ID của gói; đã gộp vào Hạnh bản sao, một nhật ký; như nay, lượt gộp gốc không đổi. Không trường hợp nào Ông Sáu thành hồ sơ rời |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/`, `modules/m01_idea/package.rs` và `package/`, bộ thử của hai mô-đun; `foundation/n2_library/review.rs`, thêm **một** hàm đóng việc `wiki_ref_outside_package`, `wiki_ref_purged` theo trường đã bỏ, vì hàm sẵn có chỉ đóng theo hồ sơ đích (phiếu cho phép). Không migration, không đổi định dạng gói, không lệnh Tauri. `n1_vault/`: **chỉ** đổi `supports_incoming` theo Hợp đồng và chỗ gọi nó, gồm một lần gọi thêm ở `import/apply.rs` (phiếu cho phép); cần sửa thêm thì dừng, nêu ở kế hoạch.

## Hợp đồng

- Cài `load_import_with_replacements` và `matches_existing` cho hai codec, theo khuôn M9. `matches_existing` trả `Same` hoặc `Different`, lỗi đọc kho thì truyền nguyên lỗi.
- **So bằng đúng luật đã nạp:** lựa chọn so theo nhãn như `fields::equivalent`; thẻ so theo ID, không có thì theo tên; lượt dùng của ý chỉ đòi mọi lượt **trong gói** khớp ở máy, và coi hai lượt đang gắn cùng ngữ cảnh, cùng đích là một. Nạp, so và hậu kiểm dùng chung một hàm cho từng luật.
- **Chiều đi ra** không có trong bản ghi của hồ sơ: ở máy đọc `wiki_redirects.from_profile_id`; ở gói tìm trong `module_records()` hồ sơ có `redirects` hoặc bản ghi gộp mang nó. Phép so trước khi nhập không thấy cả lô, nên chỉ so chiều đi vào; chiều đi ra kiểm ở đầu đường thay, trước câu ghi đầu tiên.
- **Hậu kiểm:** luật hòa giải (thẻ của máy, lượt dùng chỉ ở máy, không xếp Quyển ở ca 16) nằm ở `verify_import`; `verify` dùng cho phục hồi giữ độ chặt như nay.
- **Ca 21:** sửa chỗ lọc nhật ký và chuyển hướng ở `copies.rs`. Chỉ bỏ khi lượt gộp gốc đã có trong kho; nạp và hậu kiểm dùng chung một quyết định.
- **Chuyển hướng gộp** (`redirects`) có trong phép so: khác thì mục vẫn hiện là khác, Giữ được, Lấy thì theo Bất biến 6.
- Thẻ của ý: tìm theo ID, rồi theo (phạm vi, tên), rồi mới thêm. Hiện chỉ tìm theo ID, nên cả ý **mới** cũng hỏng khi trùng tên thẻ (ca 11).
- Bản ghi danh mục và nhật ký gộp của Wiki vẫn nạp như nay: thêm cái thiếu, không sửa cái có.
- `updated_utc_ms` theo gói. Doc thân cũ ở máy mà hồ sơ, ý không còn trỏ tới thì không xóa; ghi vào Còn mở nếu gặp.
- **Xem trước báo đúng mục không lấy được:** `supports_incoming` của [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) nay chỉ biết loại. Cho nhận thêm kết nối đọc, bản ghi và nhóm bản ghi cùng codec trong gói; trả được, hoặc lý do bằng mã. M4, M9 giữ hành vi. Wiki trả lý do ở ca 8, 9 (ca 5 N1 đã tự chặn), để màn mờ nút thay vì để lượt nhập dừng ở `conflict.state`.
- **Kiểm lại trước lô đầu:** N1 ghi Doc và các hàng lõi ở lô đầu, trước khi codec được gọi, nên codec từ chối thì kho đã đổi. `import/apply.rs` gọi phép này cho **mọi** mục chọn Lấy ngay trước lô đầu; có mục không lấy được thì `conflict.state`, kho không đổi. «Kho không đổi» ở ca 8, 9 đo bằng nội dung kho, kể cả bảng Doc.
- **Với [P-M87](P-M87-ho-so-wiki-theo-quyen.md):** đã gộp thì thay và so cả `placements` của hồ sơ, như của ý. Phiếu này gộp trước thì P-M87 thêm trường đó vào đường thay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; gói Truyện và gói Toàn Thư viện; 3.000 hồ sơ, 5.000 ý.
- Ngoài miền: trộn từng trường của một hồ sơ; lấy hay bỏ một lượt gộp; lấy tên, màu của thẻ và định nghĩa trường.

## Tiến độ

- [x] Kế hoạch: bỏ, theo lam-tu-dong.md mục 4.5
- [x] Ý tưởng: ca 10–16; phần ý của ca 1, 2, 18
- [ ] Wiki: ca 1–9, 17, 18, 21
- [ ] N1: chữ ký `supports_incoming`, mã lý do, kiểm trước lô đầu; ca 19
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Xem trước ca 8, 9: mục không lấy được, có mã lý do; các hồ sơ khác vẫn lấy được.
- [ ] Hai mươi mốt ca của Bảng ca đạt, đi qua đường nhập thật của N1; ca 1–4, 10–15, 21 đỏ trước khi sửa. Ca 5, 20 xanh sẵn.
- [ ] Bộ thử gói của M1, M2 và `n1_vault` đạt. Chỉ đổi kỳ vọng ở ca đang ghi hồ sơ, ý khác nhau là «chưa xử lý», nêu từng ca trong PR.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn nhập gói; quan hệ, dữ kiện, mệnh đề ([P-M84](P-M84-codec-goi-quan-he.md), [P-M85](P-M85-codec-goi-du-kien-theo-moc.md), [P-M86](P-M86-codec-goi-menh-de.md) tự cài); Lấy bản gói cho thẻ.

## Bàn giao

**Dừng giữa chừng vì mốc 150k token** (phien-code.md §3). Đã đọc 24/24. Tiêu hao: một phiên, ngữ cảnh ước khoảng 200k, không đo được chính xác.

**Đã xong: codec Ý tưởng.** `package/settle.rs` giữ luật thẻ, lượt dùng, chỗ xếp; nạp, so và hậu kiểm nhập cùng gọi. Phục hồi giữ độ chặt cũ. Bộ thử `tests/package/incoming.rs`: hai bản sao của một kho, xuất ở máy này, nhập ở máy kia.

**Đỏ trên mã cũ:** cả chín ca. Ca 16 đỏ vì `db.integrity`. Ca 1, 10–15 đỏ ngay ở bước xem trước (chưa cho Lấy, hoặc ca 15 báo khác), nên chưa chứng minh riêng từng luật thẻ, lượt dùng.

**Bộ kiểm:** đạt, trừ ba ca `n5_search` `rebuild_faults` về chỉ mục chỉ đọc: đỏ khi chạy bằng root ở máy đám mây, đạt 8/8 khi chạy cùng bản dựng bằng người dùng thường.

**Đổi kỳ vọng ở bộ thử cũ:** `reconciliation.rs`, `import_shared_idea`: mục khác nay cho Lấy; chưa chọn thì chặn cả lượt, nên bộ thử bật `allow_partial` để vẫn xem được biên nhận `conflict.state`.

**Bước kế**
1. N1: `supports_incoming` nhận thêm kết nối đọc, bản ghi, nhóm bản ghi cùng codec; trả được hoặc mã lý do. Chỗ gọi: `import/items.rs`, `import/reconcile/children.rs`; gọi thêm ở `import/apply.rs`, sau `check_conflicts` và trước `import.core`, bỏ mục đã có biên nhận để ca 19 chạy tiếp được. M1 trả «được» cho loại `idea`.
2. `ImportItem` nay chỉ có `take_incoming_allowed`: cần thêm trường chứa mã lý do, sinh lại kiểu TS.
3. Wiki: tách đường thay khỏi `load_profile`; so bằng `verify_profile(.., false)`; hàm đóng việc theo trường ở `n2_library/review.rs`; ca 21 ở `keep_merge` của `copies.rs`.
4. `import_conflict_receipt_requires_explicit_keep_local` (Wiki) sẽ cần `allow_partial` như trên.

**Đọc ngoài mục lục:** `import/apply.rs`, `items.rs`, `preview.rs`, `package/records.rs`, `copies.rs` của hai mô-đun, để biết chỗ gọi và luật so.

**Câu hỏi cho TL**
1. Ca 16: N1 vẫn nạp Quyển mới dù Truyện chọn Giữ, nên không dựng được đúng ca như phiếu ghi. Bộ thử dùng Quyển máy đã xóa vĩnh viễn. Có đúng ý không?
2. Vẫn ca đó, nhập lại thì ý còn bị hỏi, vì lúc so chưa biết Quyển có vào hay không. Đã chọn hỏi lại thay vì bỏ qua.
3. Máy gỡ một lượt dùng rồi gắn lại bằng ID khác, gói còn lượt cũ đang gắn: đã chọn giữ một lượt đang gắn theo ID mới của máy, lượt cũ vẫn là đã gỡ.
4. Mã lý do cho ca 8, 9 chưa có trong danh mục. Xin TL chốt tên.
