# P-M35 · Timeline đi qua sao lưu và phục hồi: codec gói của M4

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có cảnh, lệnh Timeline (P-B43, chờ phiếu này), [P-M21](P-M21-timeline-phan-canh-co-neo.md).
- **Bản sửa của** Không có. Sửa 19/12 theo [mô phỏng #411](https://github.com/nguyenvanhoang0/Lilikan/pull/411) (chủ dự án đồng ý 14:04): kiểm neo ở `load`, bản ghi tự đủ, ca 7 hai tầng mã lỗi, ca 8, `document_ids`, mục lục N1. Mở theo lượt kiểm 20:30 18/12 (🔴 sao lưu thất bại khi Truyện có cảnh: chưa có codec M4), chủ dự án đồng ý 22:23. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#445](https://github.com/nguyenvanhoang0/Lilikan/pull/445), chủ dự án đồng ý 10:55 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–11:30 (#409), chủ dự án đồng ý 18:51 (mục Chốt 20/12 tối). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo mô phỏng #490: hàng Có mặt gắn Chương thành bản ghi riêng; hàng Cần gắn lại đã xử lý không chèn lại. Sửa 21/12 theo mô phỏng #490 (nhóm 4): mục Chốt 21/12 ở Hợp đồng.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md) đã gộp #559, [P-A56](P-A56-kiem-neo-nguon-va-giu-ban-kho-cho-codec.md) đã gộp #583, [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md) đã gộp 21/12 #480, [P-M34](P-M34-codec-goi-wiki.md) đã gộp 20/12 #399, [P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md) đã gộp 20/12 #464, [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) đã gộp, [P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-A32](P-A32-diem-noi-vong-doi-quyen.md) đã gộp); **Mở khóa** P-B43 (dự kiến)

## Mục lục đọc

**11 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M35`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 600 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–162 | 25–162 | 733 |
| 3 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 1–137 | 1–137 | 781 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 1–100 | 1–100 | 337 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 186–208 | 186–208 | 69 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 128–148 | 128–148 | 43 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 46–61 | 46–61 | 65 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 435–465 | 435–465 | 108 |
| 9 | `docs/phat-trien/sqlite/workspace/m04_tl/0002_part_description.sql` | dòng 1–3 | 1–3 | 27 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 1–100 | 1–100 | 353 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 1–58 | 1–58 | 209 |

## Mục tiêu

Truyện A có Timeline chính, Quyển 1 có hai cảnh dự kiến (một có Arc «Trả kiếm»), một cảnh ở «Chưa phân bổ». Sao lưu Truyện A rồi phục hồi vào kho mới: đọc lại đủ ba cảnh cùng ID, thứ tự, Quyển, Arc và thành viên Arc. Hiện sao lưu báo «Missing module exchange record».

## Bất biến

1. M4 cung cấp `PackageCodec` và `RestoreCodec` tên `m04_tl`, phiên bản codec 1, theo khuôn P-M34. Mọi bản ghi có `"id"` UUID và `"kind"`, và nạp theo nhóm sau [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) (cần có trước): nhóm vẫn đến theo thứ tự chuỗi JSON, nên `load` tự xếp phụ thuộc (Timeline, loại cảnh, làn trước cảnh; cảnh trước thành viên Arc), như đường dựng lại.
2. Chụp trong giao dịch đọc của lượt chụp: Timeline, loại cảnh, làn, cảnh, phần cảnh, Arc, thành viên Arc, hàng Cần gắn lại (`tl_anchor_issues`) và nhắc tên (`tl_mentions`) của phạm vi. Neo (`text_anchors`, `anchor_revisions`) đã đi theo gói của N1 (`snapshot/document_records.rs`), chỉ cho Doc có trong gói: codec chỉ ghi ID neo và số lần gắn, và đưa Doc chứa neo vào `ModuleRecords.document_ids`. **`load` kiểm** neo có trong `anchor_revisions` của giao dịch nạp (N1 đã nạp phần tham chiếu trước codec); thiếu thì `io.unreadable`, không nạp phần cảnh mất neo lặng lẽ. Ngoại lệ (sửa 20/12, thay bản 19/12): neo thiếu vì Doc chứa nó là `keep_local` khi nhập. **Giữ Doc trực tiếp hoặc qua Chương (TL 24/12, PR #528).** Phần và hàng Có mặt cùng giữ lần gắn nguồn còn dùng được trên đúng Doc, dù máy có lần mới hơn. Nếu lần nguồn vắng hoặc `lost`, dùng lần cuối còn dùng được. Chỉ khi Phần phải thay lần gắn mới báo việc qua `m04_tl::parts::issues::report(…, Problem::Lost, now)`. Nếu không còn lần nào dùng được, để trống cả cặp ID neo và số lần gắn. Nhập lại chỉ chấp nhận cặp đã thay khi có dấu vết hòa giải đúng cảnh và Phần khớp Doc, neo và lần nguồn. Giữ việc đã đóng. **Neo vắng hoặc chỉ còn lost:** nạp phần cảnh không có neo vai đó (giữ `description`) và ghi một việc `anchor_relink` (danh mục `[review_item]`, chủ `m04_tl`, khóa `anchor:<original_anchor_id>`, đích là cảnh), vì `tl_anchor_issues` cần neo có thật (khóa ngoại `anchor_revisions`). `review_queue` thuộc N2: ghi qua hàm của `n2_library/review.rs`; hiện chỉ có hàm cho Wiki, nên phiếu được thêm một hàm `pub(crate)` cùng khuôn `enqueue_wiki_ref_review` cho `anchor_relink` (ngoại lệ phạm vi có tên, ghi lý do trong PR; sửa 20/12 19:26). Codec tự tra neo trong giao dịch nạp; trường hợp chưa quyết định không tới `load` (P-A25 chặn trước). Chỉ trả `io.unreadable` khi Doc không có trong gói lẫn kho.
2b. Làn góc nhìn và nhắc tên trỏ hồ sơ Wiki ngoài gói: dùng đúng quy tắc ref ngoài gói của P-M34 (Bất biến 2b).
3. Nạp trong giao dịch dựng kho hoặc nhập của N1, giữ ID và thời điểm nguồn, không tự commit, kể cả khi Timeline tắt. Dòng sổ `objects` có sẵn khớp loại và phạm vi thì dùng lại, khác thì `db.integrity` và rollback.
4. Cảnh trỏ Quyển không có trong gói: nạp vào «Chưa phân bổ» của Truyện, như P-A32.
5. `validate` từ chối bản ghi sai hợp đồng bằng `io.unreadable`. Không import mô-đun khác.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | phục hồi đủ, cùng ID, thứ tự, Arc |
| 2 | Timeline tắt ở Truyện A | vẫn chụp và nạp |
| 3 | Cảnh góp vào hai Arc | hai thành viên Arc còn sau phục hồi |
| 4 | Cảnh trỏ Quyển không có trong gói | về «Chưa phân bổ» |
| 5 | Phần cảnh có neo Dàn ý và Bản văn | neo và lần gắn còn sau phục hồi |
| 5b | Gói sửa tay bỏ neo của phần cảnh | `io.unreadable`, không ghi |
| 5c | Có hàng Cần gắn lại và nhắc tên | còn sau phục hồi |
| 5d | Làn góc nhìn trỏ hồ sơ Truyện khác | như ca 12 của P-M34 |
| 6 | Bản ghi cảnh sai trường | `io.unreadable`, không ghi |
| 7 | Dòng sổ cùng ID khác loại | `codec.load` trả `db.integrity`, rollback; qua đường dựng lại thì thấy `io.unreadable` (`rebuild/payload.rs` đổi mã) |
| 8 | Nhập gói Truyện A vào kho khác, bản ghi cảnh đứng trước Timeline theo thứ tự chuỗi | nạp đủ, không lỗi khóa ngoại |
| 15 | Nhập lại vào kho đã có Truyện A, Arc khác tên, giữ bản máy cho Truyện | không lỗi khóa, Arc giữ tên ở máy |
| 16 | Nhập vào kho đã có loại cảnh dựng sẵn | giữ bản kho, không trùng khóa |
| 9 | Nhập gói Truyện A vào kho có Chương 1 sửa khác, chọn «Giữ bản ở máy»; neo có ở kho | cảnh nạp đủ; phần cảnh của Chương 1 trỏ lần gắn của kho, việc `lost` mở |
| 9b | Như ca 9, neo chỉ có trong gói | phần cảnh nạp không neo, giữ mô tả; một việc `anchor_relink` trỏ cảnh; nhập lại lần nữa không thêm việc |
| 9c | Như ca 9, nhập lại cùng gói lần nữa | vẫn một việc `lost`, neo không thêm lần gắn `lost` |
| 9d | Như ca 9c, nhưng tác giả đã xử lý việc `lost` trước khi nhập lại | không lỗi khóa `UNIQUE`; việc giữ trạng thái đã xử lý, không mở việc mới |
| 9e | Truyện có hàng Có mặt gắn Chương 2 (chưa chia cảnh); sao lưu rồi phục hồi | hàng còn, cùng ID, `scene_id` trống |
| 9f | 9f–9j nhập cùng gói hai lần, thử cả giữ Doc trực tiếp và qua Chương. Có mặt và Phần cùng cảnh trỏ (A, 2), máy còn (A, 1) | cả hai lần cùng một hàng (A, 1) |
| 9g | Như 9f, máy thiếu neo A | cùng một hàng (NULL, NULL), một việc gắn lại |
| 9h | Như 9f, máy chỉ còn lost, thử cả lần 1 và lần 2 | như 9g |
| 9i | Như 9g và 9h, đóng việc trước lần hai | vẫn một việc đã đóng, một hàng trống neo |
| 9j | Sau lần một đổi chủ thể, Phần, neo hoặc không còn dấu vết đúng cảnh | lần hai conflict.state, kho không đổi |
| 9k | Giữ Doc trực tiếp và qua Chương. Gói trỏ A2 ở Phần và Có mặt, máy có cả A2 và A3 còn dùng | nhập ba lần, mỗi lượt cùng một hàng Có mặt và một Phần đều giữ A2, không tạo việc lost |
| 9l | Như 9k, sau lượt một đổi Có mặt sang A3, bỏ neo, đổi loại hoặc chuyển Phần sang A3, thử riêng từng thay đổi | lượt hai trả `conflict.state`, kho không đổi |
| 10 | Thành viên Arc hoặc hàng Có mặt trỏ Chương không có trong gói lẫn kho | bỏ hàng đó, không ghi mồ côi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (codec, nạp, bộ thử); `crates/lilikan-core/src/foundation/n2_library/review.rs` (chỉ thêm hàm ghi việc `anchor_relink`, xem Bất biến 2). Đăng ký codec vào registry của adapter thuộc phiếu lệnh Timeline (P-B43) và P-B24; phiếu này kiểm bằng registry dựng trong bộ thử.

## Hợp đồng

Tên codec `m04_tl`, phiên bản codec 1. Không đổi lệnh, không migration. Định dạng bản ghi ghi vào Bàn giao.

**Chốt 20/12** (mô phỏng [#445](https://github.com/nguyenvanhoang0/Lilikan/pull/445), chủ dự án đồng ý 10:55):

- Câu 1, 5: theo ngoại lệ ở Bất biến 2 (báo cáo định kì 00:30), không đổi DDL `tl_anchor_issues`, không cần ngữ cảnh nhập từ N1.
- `tl_arc_members`, `tl_mentions` trỏ Chương không có trong gói lẫn kho: bỏ hàng đó. Neo của hàng Có mặt thuộc Doc `keep_local` mà không có ở kho: `anchor_id`, `binding_no` để `NULL`.
- Bản ghi `tl_scene_type` dùng `"id"` là UUID v5 từ (`scope_id`, `type_code`) để hai lần chụp cùng ID; Doc của `tl_mentions.anchor_id` và `tl_anchor_issues.original_anchor_id` cũng vào `document_ids`.
- Làn góc nhìn, hàng Có mặt trỏ hồ sơ Wiki của Truyện khác: giữ chỗ `outside_package` qua [P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md), giữ (`subject_id`, `subject_kind`), việc «hồ sơ ở ngoài gói» như P-M34 (quyết định TL trên #399).

**Chốt 20/12 tối** (báo cáo định kì 11:30 mục 🔴 1, 10:30 mục 2, chủ dự án đồng ý 18:51):

- Trong M4 chỉ cảnh có dòng `objects` (`scene.rs:139`). **Bản ghi cảnh tự đủ:** phần cảnh, hàng Có mặt (`tl_mentions` của cảnh) và hàng Cần gắn lại nhúng trong bản ghi `tl_scene`, đi theo quyết định nhập của cảnh.
- **Bản ghi không có dòng `objects` khai cha là Truyện** qua [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md): Timeline, loại cảnh, làn, Arc, thành viên Arc, và hàng Có mặt gắn Chương (`tl_mentions` có `scene_id` trống: bản ghi riêng `tl_chapter_mention`, `"id"` là `mention_id`; sửa 21/12, mô phỏng #490). Hàng gắn cảnh vẫn nhúng trong bản ghi `tl_scene`. Loại cảnh dựng sẵn đã có ở kho đích thì giữ bản kho (không ghi đè, không trùng khóa).
- **`reference_targets`:** khai mọi trường tham chiếu, kể cả trường lồng theo [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md) (`parts[].anchor_id`, `mentions[].subject_id`…), để Copy đổi đúng ID.
- P-M21 (cột neo) đã gộp 20/12 (#460); bỏ khỏi Cần có trước.
- **Hàng Cần gắn lại đã có ở kho** (sửa 21/12, mô phỏng #490): trước khi nạp hàng `tl_anchor_issues` hay gọi `issues::report`, tra theo khóa `UNIQUE (context_id, scene_part_id, anchor_role, original_anchor_id, original_binding_no)` **kể cả hàng đã xử lý** (`resolved_utc_ms` có giá trị). Đã có thì giữ hàng ở kho, không mở lại, không chèn, không thêm lần gắn `lost`. Sửa điều kiện tra trong `parts/issues.rs` nếu cần (đã thuộc `m04_tl`).

**Chốt 21/12** (mô phỏng #490, chủ dự án đồng ý 09:03):

- **Cha khi nhập:** bản ghi khai cha là Truyện mang `scope_id` của Truyện (hoặc Thư viện với Timeline độc lập) trong bản ghi; `import_parent` trả `("scope_id", "story")` hoặc `("scope_id", "library")` theo loại.
- **`verify` sau `load_import`:** chỉ kiểm dấu vết bắt buộc (cảnh đúng ID và phạm vi, phần cảnh còn mô tả, việc `lost` hoặc `anchor_relink` đã mở, `volume_id` hợp lệ hoặc trống), không so từng trường với gói ở các ca hòa giải (ca 4, 9, 9b, 10, 16). Không đổi trait `RestoreCodec`.
- **Neo khi Doc giữ bản máy:** hàng Có mặt có neo ở kho mà khác `binding_no` thì dùng lần gắn cuối không `lost` của kho, chỉ còn `lost` thì để trống. Hàng Cần gắn lại trỏ cặp (`anchor_id`, `binding_no`) không có ở kho thì bỏ hàng đó và mở `anchor_relink` nếu chưa có việc mở.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Codec chụp, kiểm, nạp
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười chín ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #528, duyệt vòng 5 Đạt, CI xanh, gộp `0592c4c` 24/12)

## Không làm

Ghi neo (N1 đã mang); lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 12/12 bắt đầu, 5/5 tiếp tục, 6/6 sửa góp ý, 11/11 phiếu, 1/1 Rust. Đọc thêm Bảng ca, Hợp đồng, Phạm vi và quyết định TL #528. Tra N1 `package/{codecs,snapshot,reader}`, `rebuild/payload`, `import/{mod,apply,apply/modules,parents,preview,reconcile,reconcile/children,resume}` để đối chiếu thứ tự ghi, so khớp, quyết định và lỗi. Tra bộ thử N1, P-M34, M4, N2 `review` và N3 `anchor` để dùng điểm nối.
- **Đã xong** `TimelineCodec` v1 chụp và nạp theo nhóm. Mỗi bản ghi có kind, id, codec_version, scope_id, scope_kind. `tl_scene` chứa parts, mentions và issues. `tl_timeline`, `tl_scene_type`, `tl_lane`, `tl_arc`, `tl_arc_member`, `tl_chapter_mention` theo Truyện hoặc Thư viện. ID loại cảnh là UUID v5 theo phạm vi và mã. Chủ dự án cho phép bật uuid/v5.
- **Điều kiện 1** Kiểm hai Doc, gói đúng hash, rollback, hai tầng lỗi, lô đảo thứ tự, Copy lồng và ba loại đích Wiki. P-A55 tách so nội dung trước nhập khỏi hậu kiểm. Khi N1 xác nhận Copy, M4 cấp UUID v5 theo cảnh đích, loại khóa và ID con gốc. Mở lại kho và chạy lại cùng việc giữ ID.
- **Điều kiện 2** Hai codec khai chung bộ neo cho P-A56. Chỉ hòa giải khi N1 xác nhận giữ Doc trực tiếp hoặc qua Chương. Giữ mô tả và việc đã đóng, dùng hàm N2 của P-A47 kể cả khi chỉ còn lost.
- **Nhập lại** Theo TL 24/12, Phần và Có mặt dùng chung `has_pair`. Giữ lần nguồn còn dùng trên đúng Doc. Nếu thiếu hoặc lost, lấy lần cuối còn dùng, hết thì để trống cả cặp. Khi so, cặp khác cần dấu vết đúng cảnh và Phần khớp nguồn.
- **Kiểm** 9k đỏ trên 21a3a148 và sau ghép main. Sau sửa M4 đạt 126/126, gồm 38 ca trao đổi. 9k giữ A2 ba lượt. 9l chặn bốn chỉnh sửa thật. Cả hai thử trực tiếp và qua Chương. fmt, Clippy, tools/check_*.py, SQLite 2370, hợp đồng 506 và ba lệnh pnpm đạt. Kết quả toàn bộ Rust ghi trên PR.
- **Còn mở** Hà duyệt 9k–9l và hồi quy 9f–9j. P-A62 xử lý nhập gói cũ sau khi viết thêm trước vùng neo. P-B43 và P-B24 nối adapter.
- **Tiêu hao** 7 phiên làm việc. Không có số đo % hạn mức 5 giờ hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn.
