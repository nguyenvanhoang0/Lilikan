# P-M49 · Lưu trữ và khôi phục Arc, đọc Arc theo Quyển

- **Tạo lúc** 2026-12-23 09:40 (UTC+07:00)
- **Ảnh hưởng đến** `[kind]` của `danh_muc_ma.toml`, codec `m04_tl` của [P-M35](P-M35-codec-goi-timeline.md), màn [P-B70](P-B70-tab-timeline-va-cot-arc.md), lệnh `tl_arc_*` ở [P-B43](P-B43-lenh-tauri-timeline.md).
- **Bản sửa của** Không có. Thiết kế nói xóa là đưa vào Lưu trữ, lõi chưa có cách bỏ Arc. Chủ dự án đồng ý mở phiếu 23/12 09:08. Sửa 23/12 (TL) theo báo cáo định kì 09:30, chủ dự án đồng ý 14:01: cảnh nào thuộc Quyển. Sửa 24/12 (TL) theo mô phỏng #713, chủ dự án đồng ý 08:26: và báo cáo định kì 06:30: Arc thành đối tượng của Lưu trữ chung thay cho cột riêng, nên cỡ M; kiểu trả về và thành viên đang Lưu trữ khi đọc theo Quyển.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #713 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** [P-M35](P-M35-codec-goi-timeline.md) (codec phải coi Arc là đối tượng; [P-M20](P-M20-timeline-canh-du-kien-arc.md) đã gộp); **Mở khóa** phiếu nối tab Timeline và Arc (dự kiến)

## Mục lục đọc

**10 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M49`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 72–97 | 72–97 | 129 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 1–185 | 1–185 | 610 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 40–112 | 40–112 | 267 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 285–352 | 285–352 | 203 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 112–198 | 112–198 | 356 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 217–260 | 217–260 | 255 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/mod.rs` | dòng 40–113 | 40–113 | 188 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/object_registry.rs` | dòng 20–48 | 20–48 | 94 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/exchange/wire.rs` | dòng 64–110 | 64–110 | 82 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/exchange/wire.rs` | dòng 255–290 | 255–290 | 100 |

P-M35 đã gộp 24/12 (#528); hai hàng cuối là chỗ codec mô tả Arc và thành viên.

## Mục tiêu

Arc «Lá thư cha để lại» gồm Chương 12, 13, 14. Tác giả xóa Arc: Timeline không còn Arc này, ba Chương giữ nguyên, Arc nằm ở trang Lưu trữ chung cùng cảnh, Chương, hồ sơ. Khôi phục từ đó: Arc trở lại, đủ ba thành viên, đúng tên và màu.

## Bất biến

1. **Arc là đối tượng của N1** (`tl_arc`, chủ `m04_tl`), như cảnh. Tạo Arc đăng ký đối tượng trong cùng giao dịch, phạm vi là phạm vi của ngữ cảnh.
2. **Lưu trữ không gỡ thành viên.** Lưu trữ và khôi phục đi qua `archive::archive`, `archive::restore` với `op_id`, chỉ gồm một mục là Arc; `tl_arc_members` không đổi. Không thêm cột trạng thái ở `tl_arcs`.
3. **Đang Lưu trữ thì không sửa được.** Mọi lượt ghi lên Arc (đổi tên, **đổi màu**, thêm, gỡ thành viên, kể cả thêm lại cặp đã có) trả `notfound.archived`, không ghi. Arc không có thật vẫn là `notfound.object`. Kiểm `tl.lin` trước, trạng thái Arc sau.
4. **Đọc Timeline không thấy Arc đang Lưu trữ**, cả trong danh sách Arc lẫn `arc_ids` của Chương và cảnh (hai câu lệnh riêng ở `view.rs`).
5. **Gửi lại cùng `op_id`** trả kết quả cũ, không ghi. `op_id` mới cho Arc đã ở đúng trạng thái thì theo quy tắc sẵn có của `archive`, `restore`, như cảnh.
6. **Arc có từ trước phiếu này** chưa có dòng `objects`: đọc như đang dùng, và được đăng ký ở lượt Lưu trữ đầu tiên. Không migration: mô-đun không được ghi bảng `objects` trong migration, và chưa có lệnh nào trong app tạo Arc nên kho thật chưa có hàng nào.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu; `objects.lifecycle` đổi theo, một sự kiện `object.archived`, một `object.restored` |
| 2 | Chương 13 vào Lưu trữ khi Arc đang Lưu trữ, rồi khôi phục Arc | Arc trở lại; Chương 13 vẫn ở Lưu trữ |
| 3 | Arc đang Lưu trữ: thêm thành viên mới, thêm lại cặp đã có, gỡ, đổi tên, đổi màu | `notfound.archived` ở cả năm |
| 4 | Gửi lại cùng `op_id` của lượt Lưu trữ và của lượt khôi phục | thành công, không ghi lần hai |
| 5 | `tl.lin` tắt, Arc đang Lưu trữ | `module.off` cho hai hàm ghi; hàm đọc vẫn chạy |
| 6 | Arc có Chương ở Quyển 1 và Quyển 2, đọc theo Quyển 2 | có Arc, chỉ kèm thành viên của Quyển 2 |
| 7 | Arc chỉ có một cảnh đã viết ở Chương của Quyển 2, dự kiến ở Quyển 1; thêm một cảnh `cut` | có khi đọc theo Quyển 2, không có ở Quyển 1; không kèm cảnh `cut` |
| 8 | Sao lưu rồi phục hồi Truyện có một Arc đang Lưu trữ và một Arc đang dùng | đúng trạng thái từng Arc, đủ thành viên; khôi phục được sau khi phục hồi |
| 9 | Đọc gói tạo trước phiếu này: Arc không có dòng `objects` | nhập được, Arc đang dùng, Lưu trữ được |
| 10 | Cảnh có hai phần ở hai Quyển | Arc có ở cả hai Quyển |
| 11 | Arc chỉ có Chương 13 ở Quyển 2, Chương 13 vào Lưu trữ; đọc theo Quyển 2 và Cả Truyện | Quyển 2 không có Arc; Cả Truyện vẫn có |
| 12 | Phần cảnh chỉ có neo Dàn ý ở một Chương của Quyển 2, `volume_id` là Quyển 1 | thuộc Quyển 1 |
| 13 | Đọc theo Quyển của Truyện khác; Quyển đang Lưu trữ | `notfound.object`; `notfound.archived` |
| 14 | Arc tạo trước phiếu (chèn thẳng hàng `tl_arcs`): đọc, Lưu trữ, khôi phục | như Arc thường |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (Arc, đọc, codec, bộ thử). Không migration, không lệnh Tauri, không sửa `n1_vault/`. Loại đối tượng `tl_arc` do TL thêm vào `[kind]` của `danh_muc_ma.toml` (PR danh mục 24/12).

## Hợp đồng

- `archive_arc(vault, context_id, arc_id, op_id, now)`, `restore_arc(vault, context_id, arc_id, op_id, now)`: khuôn `archive_scene`, `restore_scene` ở `scene.rs`. `create_arc` thêm `now` để đăng ký đối tượng; gửi lại cùng `op_id` không đăng ký lần hai.
- `list_volume_arcs(vault, context_id, volume_id) -> Vec<VolumeArc>` với `VolumeArc { arc: Arc, members: Vec<ArcTarget> }`: Arc đang dùng có ít nhất một thành viên đang dùng thuộc Quyển, kèm đúng các thành viên đó. Arc xếp theo `arc_id`, thành viên theo ID đích.
- **Cảnh thuộc Quyển** khi có phần (`tl_scene_parts`) mà neo **Bản văn** nằm trong một Chương của Quyển, xét mọi phần chứ không chỉ phần đầu; không có phần nào như vậy thì theo `volume_id`. Neo đã mất chỗ vẫn tính theo Doc của nó, như `reader.rs`. Cảnh `cut`, Chương và cảnh đang Lưu trữ không tính và không kèm.
- Trang Lưu trữ chung đọc `objects` nên thấy Arc mà không cần hàm riêng; không thêm `list_archived_arcs`.
- Codec: `tl_arc` thành bản ghi có dòng `objects` như `tl_scene`; gói cũ thiếu dòng này đọc như ca 9. Làm trước hoặc cùng lúc [P-B43](P-B43-lenh-tauri-timeline.md) nối codec vào app, để không có gói thật nào mang hình dạng cũ.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06, MHT-13. Ngoài miền: Arc trùng ID ở hai ngữ cảnh khác Truyện.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Đăng ký đối tượng, hàm ghi và đọc
- [x] Codec, Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt, đỏ trước khi sửa.
- [x] Các ca Arc đã có của P-M20 vẫn đạt.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #818, duyệt vòng 1 Đạt, CI xanh ở `8a62746`, gộp `a135fc4` 25/12) (PR #818, duyệt vòng 1 Đạt, CI xanh ở `8a62746`, gộp `a135fc4` 25/12)

## Không làm

Lệnh Tauri (TL thêm tên lệnh khi viết phiếu nối tab Timeline và Arc; [P-B48](P-B48-noi-timeline-canh.md) không nhận phần Arc); xóa vĩnh viễn (N1 có `purge`, Timeline chưa có bộ dọn cho cả cảnh lẫn Arc: phiếu sau, theo KHO-06); thứ tự Arc; Arc tự nhận Chương chèn vào giữa.

## Bàn giao

- Đã đọc: 10/10. Đọc thêm: `m04_tl/exchange/` (sửa codec), `n1_vault/archive.rs`, `package/`, `import/`, `rebuild/payload.rs` (N1 nhận dòng `objects` của mô-đun thế nào), các bộ thử `m04_tl`.
- Đã xong: `archive_arc`, `restore_arc`, `list_volume_arcs`; `create_arc` đăng ký `tl_arc`; đọc Timeline ẩn Arc ở Lưu trữ; bản ghi `tl_arc` trong gói thêm `owner_scope_id`, `created_utc_ms`. Arc cũ chưa có dòng `objects` và gói cũ thiếu hai trường này vẫn dùng được.
- Đổi hành vi nhập: N1 cấm đối tượng trong sổ nhận quyết định của cha, nên khi nhập, Arc khác bản máy hỏi riêng theo ID Arc, như cảnh, thay vì hỏi theo Truyện. Hai ca của P-M35 (`arc_title`, `local_arc`) sửa theo.
- Ngoài phạm vi thư mục: `src-tauri/src/timeline.rs` và bộ thử `src-tauri/src/library.rs`, chỉ truyền thêm `now` vì chữ ký `create_arc` đổi. Không lệnh mới.
- Kiểm: 19 ca mới (11 ở `tests/arc_archive.rs`, 8 ở `tests/exchange/arcs.rs`); fmt, clippy, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `check_*.py` đạt. `cargo test`: Tauri đạt hết; lõi có 3 ca `n5_search::rebuild_faults` về tệp chỉ đọc đỏ vì máy chạy bằng root, chạy lại bằng người dùng thường thì đạt.
- Còn mở: câu hỏi 1 dưới đây. Phiếu kế: nối tab Timeline và Arc (dự kiến).
- Tiêu hao: 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:**

1. **Nhập gói có Arc đang Lưu trữ thì bị từ chối** (`io.unreadable`, «Invalid reference from objects to archive_ops»), không ghi gì vào kho. Lỗi có sẵn ở N1, gói có cảnh đang Lưu trữ cũng vậy: dòng `objects` được ghi ở lô đầu, còn `archive_ops` bị hoãn tới sau lô mô-đun. Sao lưu rồi phục hồi (ca 8) không bị. Phiếu cấm sửa `n1_vault/` nên để lại; đề nghị một phiếu N1. **TL 25/12:** đã viết [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md).
2. **Cảnh đã viết trong Chương đang Lưu trữ**: phiếu chưa nói có quay về Quyển dự kiến không. Đã chọn: không thuộc Quyển nào, cùng quy tắc với thứ tự kể ở `reader.rs`. **TL 25/12:** giữ.
3. **Khi nhập, chỉ Sao chép riêng một Arc**: bản sao không có thành viên, vì thành viên đi theo quyết định của Truyện. Sao chép cả Truyện thì đủ thành viên. Giữ như vậy? **TL 25/12:** giữ; màn nhập gói ghi rõ «Arc sẽ không có thành viên» khi tác giả chọn cách này.
