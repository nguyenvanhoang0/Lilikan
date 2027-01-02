# P-F77 · Dọn lỗi nhỏ sau đợt gộp #1500: Bảng lệnh khi đọc hồ sơ lỗi, việc «Cần gắn lại» sót, chỗ cũ của cảnh nhập từ gói

- **Tạo lúc** 2026-12-31 00:25 (UTC+07:00)
- **Ảnh hưởng đến** Bảng lệnh, khung hồ sơ Wiki, Cần xử lý, Quyển, bộ thử.
- **Bản sửa của** Không có. Không có. Các mục Nên sửa và câu ở Bàn giao của [#1401](https://github.com/nguyenvanhoang0/Lilikan/pull/1401), [#1433](https://github.com/nguyenvanhoang0/Lilikan/pull/1433), [#1434](https://github.com/nguyenvanhoang0/Lilikan/pull/1434), [#1458](https://github.com/nguyenvanhoang0/Lilikan/pull/1458), [#1475](https://github.com/nguyenvanhoang0/Lilikan/pull/1475), [#1476](https://github.com/nguyenvanhoang0/Lilikan/pull/1476), [#1473](https://github.com/nguyenvanhoang0/Lilikan/pull/1473). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md). TL sửa 31/12 theo [kiểm định mã 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0148.md). TL sửa 31/12 theo [kiểm định mã 3:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0348.md). Hàng 8i từ duyệt [#1535](https://github.com/nguyenvanhoang0/Lilikan/pull/1535), [#1547](https://github.com/nguyenvanhoang0/Lilikan/pull/1547); làm sau khi đợt #1578 gộp. TL sửa 31/12 theo [kiểm định mã 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0548.md). TL sửa 31/12 theo [kiểm định mã nguồn 31/12 11:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1148.md), mục 2. TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). Duyệt [#1474](https://github.com/nguyenvanhoang0/Lilikan/pull/1474) và lượt CI của #1605. TL sửa 31/12 theo [kiểm định mã nguồn 31/12 21:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/2148.md), mục 2. TL sửa 1/1 theo [kiểm định mã nguồn 1/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0148.md), mục 1. TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). Hàng 8c3 từ [kiểm định mã nguồn 1/1 13:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/1348.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md). Hàng 8c3 theo [kiểm định mã nguồn 1/1 21:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2148.md), mục 3. TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md). [kiểm định mã nguồn 2/1 9:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0948.md), mục 3. TL trả lời 2/1 ở [#2005](https://github.com/nguyenvanhoang0/Lilikan/pull/2005).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F77`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 92–132 | 92–132 | 214 |
| 2 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 395–440 | 395–440 | 116 |
| 3 | `app/src/lib/features/wiki-browse/WikiProfileView.svelte` | dòng 51–134 | 51–134 | 456 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 175–290 | 175–290 | 384 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 1–160 | 1–160 | 469 |
| 6 | `crates/lilikan-core/src/foundation/n4_versions/tests/compare_pasted.rs` | dòng 335–350 | 335–350 | 78 |

## Mục tiêu

Mở Bảng lệnh, gõ tên một nhân vật đúng lúc đọc hồ sơ hỏng: chỉ thấy lỗi và nút thử lại, không kèm câu «Không có kết quả khớp». Khôi phục lại Chương làm mốc của một dữ kiện thì việc «Cần gắn lại» của nó tự hết.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Bảng lệnh: đọc hồ sơ Wiki lỗi, đã có hàng từ danh sách khác hay chưa đều có thể hiện «Không có kết quả khớp» cạnh lỗi | có lỗi thì chỉ hiện lỗi và «Thử lại»; hàng đã đọc được vẫn còn |
| 2 | Khung hồ sơ: hai lượt `readFeatures` chạy chồng, câu trả lời của Truyện trước về sau thì thắng | chỉ lượt hỏi cuối được ghi; ca thử giữ lượt đầu chậm hơn lượt sau |
| 3 | Dữ kiện mất Chương mốc khi Timeline tắt, có một biên là cảnh: Chương trở lại mà việc «Cần gắn lại» vẫn mở | `payload` thêm **danh sách mốc đang mất**, mỗi mốc gồm loại (`chapter`, `scene`) và mã. Chỉ có Chương thì xét riêng phần Chương và đóng; có cảnh thì chờ Timeline bật. `reason` giữ nguyên, trường mới chưa vào phép so «lý do như cũ» ([P-K32](P-K32-bo-qua-nho-dung-can-cu.md) thêm phép so đó). Việc cũ chưa có trường: chờ Timeline bật |
| 4 | Việc `shared_ref_missing` (Truyện đang dùng hồ sơ hay ý Dùng chung mà mục đó không còn) ghi không có lý do | `payload` ghi lý do «thiếu» hay «đã dọn»; tác giả đã đóng mà lý do như cũ thì không mở lại, từ «thiếu» sang «đã dọn» thì mở lại; hàng cũ chưa có lý do thì xét theo trạng thái đích trong kho trước lượt nhập. Ca 4, 4b của P-A37 sửa theo |
| 5 | Nhập gói dời cảnh sang Quyển khác, rồi «Lấy lại cả Quyển»: chỗ cũ ghi trước lượt nhập vẫn được dùng | gọi `invalidate_volume_undo_placement` **chỉ khi** Quyển của cảnh thật sự khác trước lượt nhập, như Ý tưởng đang làm; nhập lại gói không đổi gì thì lấy lại Quyển vẫn đủ cảnh |
| 6 | `wiki_idea_adoption_list` trả hồ sơ, không trả mục đã nhận ý | trả thêm mục nhận (`null` khi mục đã bỏ), để màn mở đúng chỗ **Chuyển sang [P-K54](P-K54-hoan-tac-dung-nhu-cu-o-loi.md) ca 7** (cần migration); phiếu này bỏ qua |
| 7 | Dữ liệu mẫu của So sánh (`compare.sample.ts`) còn ghép đoạn theo thứ tự | khớp cách ghép theo chữ của lõi sau P-G18 |
| 8 | Ca «row 3» thứ nhất của `studio-tab-states.spec.js` đỏ chập chờn trên Windows: khung «Hai» cuộn xuống 1.471 thay vì đứng ở 0 | tìm vì sao khung cuộn. Lỗi thật thì sửa mã; do bộ thử thì chờ đúng dấu hiệu. Chạy 40 lượt không đỏ |
| 8b | Tìm ở ô Ý tưởng là lượt đầu gặp chỉ mục hỏng: trả `io.unreadable` | trả trống như khi thiếu chỉ mục, chỉ mục tự dựng lại (`m01_idea/search.rs`, duyệt #1513) |
| 8c | Trang soạn, trang đọc hồ sơ Wiki (`profile-writer.ts`) và Dùng chung của Ý tưởng (`VaultSharing.svelte`): lượt ghi xếp hàng không có hạn chờ; lõi im lặng thì các ô sau không lưu, không rời trang, không đóng được cửa sổ | (hai lớp `PendingOp` đã về một ở P-C43) đặt hạn chờ **một chỗ** trong `PendingOp.run` ở `bridge/pending-op.ts` (lớp này đã coi `op.timeout` là chưa rõ và gửi lại cùng `op_id`), `withDeadline` trả dấu `TIMED_OUT` thì phải đổi thành lỗi `op.timeout`, nếu không lượt quá hạn bị coi là đã ghi xong; lượt đọc lại bọc bằng `withDeadline`; ca giữ câu trả lời rồi tua đồng hồ như `pending-saves.spec.js` |
| 8c2 | Áp và Hoàn tác bộ công cụ (`toolset/change.svelte.ts`, `ToolsetScreen.svelte`) gọi thẳng, không có hạn chờ: lõi im lặng thì hộp kẹt ở «đang áp», không Hủy được | đặt hạn chờ cho cả hai; quá hạn thì báo lỗi, gửi lại đúng `op_id`; ca giữ câu trả lời rồi tua đồng hồ |
| 8c3 | Tạo, đổi tên Truyện, Quyển, Chương, dời Chương, lưu trữ, khôi phục, sửa thuật ngữ (`library-adapter.ts`, `live-archive.ts`, `vault-restore.ts`, `TermsPage.svelte`, `AddTerm.svelte`, `term-writer.ts`) gọi thẳng, không có hạn chờ: lõi im lặng thì hộp khóa cả Hủy và Esc | bọc bằng `answered` (dời xuống `bridge/`, nhận tên lệnh để ghi vào chẩn đoán: nay mục tiêu viết quá hạn lại ghi «idea write»; bỏ ba bản cùng việc ở `writing-checks/send.ts`, `versions/version-writer.ts`, `scene-forms/live.ts`); phần gửi của hộp Thêm thuật ngữ nay chép hai bản: đưa vào `TermWriter`, hai nơi cùng gọi; `importImage` được miễn vì chờ tác giả chọn tệp. Ca **im lặng thật** rồi tua đồng hồ cho dời Chương và lưu trữ; nay 17 chỗ giả `op.timeout` đều trả lỗi ngay. Thêm phép kiểm ở `tools/`: lệnh có `op_id` gọi thẳng thì phải nằm trong danh sách miễn có lý do |
| 8d | `bridge/sample-wiki-fields.ts` chép tay 14 mục, 6 trường và luật tóm tắt, không ca nào so lại; tóm tắt đếm khác lõi | một ca Node so với `danh_muc_ma.toml`; tóm tắt đếm chữ nhìn thấy như lõi, dùng chung một bộ ca JSON với bộ thử Rust |
| 8e | `playwright.config.ts` chưa bật `forbidOnly`: sót một `test.only` thì CI chỉ chạy ca đó mà vẫn xanh | bật khi chạy ở CI |
| 8i | Nhập lại gói có Chương mà lượt duyệt đã bị bỏ vì mốc không có trong gói: lần nào cũng báo khác | coi là giống khi mốc không có ở cả hai nơi và máy chưa có lượt duyệt của Chương đó **Chuyển sang [P-K44](P-K44-nhap-lai-goi-khong-bao-khac.md) ca 6**; phiếu này bỏ qua |
| 8k | Bản đại diện của mốc Đã đăng chọn theo ba luật khác nhau (`m09_pub`: `insert_publication`, `bind_publication`, `latest_bound`) | một hàm dùng chung: Doc chính, không có thì bản đầu; ca «Doc phần đứng trước Doc chính, sửa liên kết: mốc giữ nguyên» |
| 8l | Muốn ghi «Chương 80» phải đọc cả danh sách Chương mỗi lần đổi trang (`writing-place.svelte.ts`, thẻ Viết tiếp); mở một Chương đã có tên cũng dựng nhãn của mọi Chương (`export/mod.rs`, `chapter_markdown`) | `lib_doc_place_get` trả thêm số Chương (phiếu cho phép); chỉ dựng nhãn khi tên Chương trống; ghi số đo ở Truyện 20.000 Chương |
| 8m | Ca gửi lại của `cfg_scope_set` chỉ thử khi giá trị chưa đổi (duyệt #1575) | thêm chuỗi: `en` (lượt A), `fr` (lượt B), gửi lại A: không ghi, trả `fr` |
| 8n | Không ca gộp hồ sơ nào có bài **đã ẩn sẵn** ở hồ sơ nguồn vào mục đang ẩn của hồ sơ đích (duyệt #1488) | thêm một mục như vậy vào `the_preview_counts_what_the_hidden_parent_covers` |
| 8o | Ca 7 của P-G41 chưa dùng bộ ghi hỏng thật (duyệt #1546) | mở tệp chẩn đoán bị từ chối ghi: lưu Chương vẫn chạy, không chờ |
| 8q | Hộp Sao chép hồ sơ nêu tên trường bị bỏ mà không ca nào vẽ danh sách đó; ba lệnh Dùng chung chưa có ca so cầu mẫu với lõi thật (duyệt #1581) | bộ mẫu bỏ một trường khác kiểu; một chuỗi lệnh chạy ở cả hai bên; thêm ca «Hồ sơ đã xóa» |
| 8r | `require_exit_checkpoint` trong `finish` (`tests/incident.rs`) bỏ đi thì mọi ca vẫn xanh; chú thích của `report` chưa nói phải đọc `marks` khi thiếu bộ nghe (duyệt #1275) | tách phần quyết định thành hàm có ca; thêm một câu chú thích |
| 8s | `save_outages::the_fallback_exit_reports_a_hung_save` đỏ chập chờn trên Linux ở `value_ms >= 150` (#1474, #1605) | tìm vì sao trước: nghi móc chặn bắt nhầm một lượt ghi khác của kho, nên lượt lưu bắt đầu muộn hơn lúc bộ thử tưởng. Chờ đúng lượt lưu của Doc bắt đầu; không chỉ hạ số 150 |
| 8p | Hai tệp ca đếm tiếng chép tay có thể lệch nhau (duyệt #1511) | bỏ khi P-G35 đọc thẳng một tệp; chưa gộp thì thêm phép so ở `tools/` |

**Chỉ thêm ca thử, mã đang đúng:**

| # | Ca |
|---|---|
| 9 | Hoàn tác v3: điểm Viết tiếp đang ở v3 trở về v2 (`rename_undo.rs`) |
| 10 | So sánh `["Đi."]` với `["Đi!", "Đi."]`: «Đi.» đứng nguyên, «Đi!» là đoạn thêm; một cặp gần ngưỡng 0,5 chỉ khác chữ hoa |
| 11 | Câu của ý dời chỗ trong cùng một đoạn vẫn nối đúng hồ sơ (`src-tauri/src/tests/wiki/adoption.rs`) |
| 12 | Xem trước gộp hồ sơ khi có quan hệ đang ở Lưu trữ: `archived_relations` lớn hơn 0 |
| 13 | Xuất Markdown cả hai Quyển thật: ca `g29_01` nay tạo Quyển hai lần liền nên ra cùng một Quyển. Đặt Chương vào Quyển 1 trước khi tạo Quyển 2, kiểm hai ID khác nhau (duyệt #1523, làm sau khi PR đó gộp) |

## Phạm vi sửa

`app/src/lib/features/toolset/` (hàng 8c2), `app/src/lib/features/library/`, `archive/`, `translation-terms/`, `app/src/lib/workspace/`, `tools/` (hàng 8c3), `app/src/lib/features/` (`command-palette/`, `wiki-browse/`, `versions/compare.sample.ts`, `wiki-edit/`), `app/src/lib/bridge/` (`sample-wiki-fields.ts`, `pending-op.ts`), `app/src/lib/features/ideas/` (`VaultSharing.svelte`, `VaultUses.svelte`, `VaultTagManager.svelte`, `undo.ts`), `writing-place.svelte.ts`, `app/playwright.config.ts`, `app/src/app/App.svelte`, `app/tests/`; `crates/lilikan-core/src/modules/` (`m07_facts/`, `m04_tl/exchange/`, `m02_wiki/commands/adoption.rs`, `m01_idea/search.rs`, `m09_pub/`, `m02_wiki/package/`), `foundation/n2_library/review.rs`, `foundation/n4_versions/tests/`; `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs`, `crates/lilikan-core/src/foundation/n2_library/update.rs`; `src-tauri/src/tests/`; dòng `lib_doc_place_get`, dòng `wiki_idea_adoption_list` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` và kiểu TS sinh lại.

## Hợp đồng

- Mỗi hàng một ca thử. Hàng nào vướng thì để lại, ghi ở Bàn giao, không giữ các hàng khác.
- Hàng 6 chỉ thêm trường, không đổi trường cũ.
- Hàng 5: gọi hàm của N2 trong cùng giao dịch, Timeline không tự ghi bảng của N2.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-10; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** đổi cách tìm của Bảng lệnh; đổi định dạng gói.

## Tiến độ

- [x] Ca đỏ theo Bảng ca, hàng 1 đến 8
- [x] Lõi và lệnh: hàng 3, 4, 5, 6 (hàng 6 để lại, xem Bàn giao)
- [x] Màn và bộ thử: hàng 1, 2, 7, 8
- [x] Ca thêm: hàng 9 đến 12
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca; hàng 1 đến 5 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của Bảng lệnh, khung hồ sơ, Cần xử lý.

## Bàn giao

- **Đã đọc** 6/6. Đọc thêm mã của từng hàng, vì mục lục chỉ dẫn sáu đoạn.
- **Đã xong:** hàng 1 đến 5, 7, 8, 8c, 8c2, 8c3, 8d, 8e, 8k, 8l, 8m, 8n, 8o, 8q, 8r, 8s, 9 đến 13. Hàng 8b đã hết trên `main` từ khi tìm ý đi qua `search_objects`; chỉ thêm ca hồi quy.
- **Để lại** (TL chuyển hai hàng đầu sang phiếu khác, 2/1):
  - Hàng 6: sang [P-K54](P-K54-hoan-tac-dung-nhu-cu-o-loi.md) ca 7, vì cần thêm cột ở `wiki_adoptions`.
  - Hàng 8i: sang [P-K44](P-K44-nhap-lai-goi-khong-bao-khac.md) ca 6, vì N1 phải đưa danh sách mốc của gói vào phép so.
  - Hàng 8p: P-C44 (#1923) bỏ tệp chép ở lõi, gộp xong thì không cần phép so.
- **Lỗi gặp thêm, đã sửa ở hàng 4:** nhập lại đúng gói thiếu mục Dùng chung bị từ chối `db.integrity`, vì báo «lấy từ gói» mà không ghi gì.
- **Hàng 8:** khung kéo ngược lượt cuộn khi khung đổi cỡ trước lượt vẽ kế. Chưa tái hiện được đúng lượt đỏ trên Windows; nối hai việc là suy từ cơ chế.
- **Hàng 8s:** móc chặn bắt lượt ghi đầu tiên của kho, không riêng lượt lưu, khớp nghi vấn của phiếu. Nay chỉ giữ lượt ghi trên luồng lưu. Chưa tái hiện được lượt đỏ trên CI.
- **Sửa sau duyệt vòng 1:** mười ca `shift::` ở `tests/profile_merge/` theo hàng 3: so cả danh sách mốc đang mất, và Chương trở lại thì đóng cả việc đã bỏ qua (P-M69, bất biến 4). Ca 8d đọc được tệp xuống dòng kiểu CRLF. Đã lấy `main`.
- **Ngoài phạm vi:** `crates/lilikan-core/tests/profile_merge/shift.rs` (hàng 3 đổi điều ca này kiểm), `tool-rail/reading-place.ts` (hàng 8), `workspace/compare.sample.ts` (chỗ thật của tệp mẫu ở hàng 7), `LiveResumeCard.svelte` (hàng 8l), các màn đang gọi `answered`, `tools/ci_scope.sh`, số dòng ở P-F39.
- **Kiểm** (sau khi lấy `main`): lõi 5.173 ca và 509 ca tích hợp đạt; ba ca `p_c13_round…` đỏ khi chạy bằng root, bằng người dùng thường thì đạt. Tauri 966, Node 897 ca đạt. Playwright chạy trước vòng 1 (592 ca, rồi 444 ca), vòng này không chạy lại vì mã app không đổi. Ca giao diện mới lặp 10/10, hàng 8 lặp 40/40. Hàng 8l ở 20.000 Chương, bản gỡ lỗi: `lib_doc_place_get` 55 ms, cả danh sách 189 ms.
- **Còn mở:** 46 chỗ miễn ở `tools/check_deadlines.py`, trong đó các chỗ `NOT_YET` chưa có hạn chờ (đổi tên từ trang soạn, màn Ý tưởng, Cài đặt, nút Hủy việc nền). PR đang mở mà gọi thẳng lệnh ghi sẽ đỏ HC-01 sau khi lấy `main`.
- **Chỗ lệch bản sao:** không đổi hình.

**Câu hỏi cho TL:** mở phiếu nào cho các chỗ `NOT_YET` ở `tools/check_deadlines.py`? Có mã thì ghi vào lý do miễn.
