# P-M72 · Cảnh của Chương đang viết, và tạo cảnh từ đoạn đang chọn

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** `m04_tl`; cột Timeline ở Soạn thảo ([P-B48](P-B48-noi-timeline-canh.md)); [P-M66](P-M66-timeline-bao-canh-doi-cho.md) (cùng tệp).
- **Bản sửa của** Không có. Lệnh Timeline hiện chỉ đọc cảnh dự kiến theo Quyển; cột Timeline của [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md) cần cảnh theo Chương kèm đoạn. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #800, chủ dự án đồng ý 08:26: gửi lại được nhận ra trước khi so bản, vị trí là ID đoạn, biên cuối ở đầu đoạn kế, khi chỉ mất đoạn cuối.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #800 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232 (tự động II)
- **Cần có trước** — ([P-M21](P-M21-timeline-phan-canh-co-neo.md), [P-B43](P-B43-lenh-tauri-timeline.md) đã gộp); **Mở khóa** [P-B48](P-B48-noi-timeline-canh.md)

## Mục lục đọc

**10 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M72`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 163–293 | 163–293 | 588 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 84–192 | 84–192 | 264 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 52–110 | 52–110 | 197 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 196–270 | 196–270 | 225 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 56–86 | 56–86 | 109 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 23–72 | 23–72 | 179 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 350–372 | 350–372 | 93 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 312–348 | 312–348 | 115 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 350–402 | 350–402 | 180 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 114–150 | 114–150 | 134 |


## Mục tiêu

Chương 12 có năm đoạn. Cảnh «Gặp ông lái đò» neo ở đoạn 1, «Nước dâng dưới cầu» ở đoạn 5; Quyển 2 còn cảnh dự kiến «Lời hẹn ở bến». Đọc Chương 12 được hai cảnh theo thứ tự đoạn, mỗi cảnh kèm ID đoạn đầu và cuối, rồi cảnh dự kiến của Quyển 2. Tác giả bôi đoạn 2 đến 3, đặt tên «Hạnh lên cầu»: một lượt ghi tạo cảnh và neo, đọc lại thấy cảnh mới nằm giữa. Chèn một đoạn lên đầu Chương rồi đọc lại: vẫn đúng đoạn cũ.

## Bất biến

1. **Cùng luật thứ tự với `timeline.v1`.** Cảnh thuộc Chương theo phần bản văn đầu tiên, xếp như dãy đơn vị kể; không viết luật thứ hai.
2. **Vị trí theo đầu làm việc.** Đoạn trả về là đoạn của neo trên bản đang làm việc. Neo mất, hoặc đoạn đầu hay đoạn cuối không còn: cảnh vẫn trả, vị trí «mất», không đoán vùng còn lại; thứ tự vẫn theo Bất biến 1. Biên cuối nằm ở đầu một đoạn (offset 0) thì đoạn cuối là đoạn **trước** đó.
3. **Cảnh dự kiến của Chương** là cảnh `planned` chưa có phần bản văn nào ở nhóm Quyển của Chương; Chương ngoài Quyển thì nhóm Chưa phân bổ. Lõi không gắn cảnh dự kiến với Chương, nên hai Chương cùng Quyển thấy cùng nhóm này.
4. **Tạo từ vùng chọn là một lượt:** Timeline nếu chưa có, cảnh, phần, neo. Lỗi ở bước nào cũng không để lại gì.
5. **Gửi lại cùng `op_id`** trả cùng cảnh, không thêm phần hay neo. Kiểm **trước** `revision_id`: giữa hai lần gửi, tự lưu có thể đã sinh bản mới. Lượt gửi lại là khi cảnh mang `op_id` đã có phần bản văn đầu ở đúng Doc đó; cảnh khác (như cảnh dự kiến): `conflict.state`. Không gọi thẳng `insert_scene`, vì hàm này coi mọi cảnh cùng ID là đã tạo xong.
6. **Vùng chọn thuộc bản đã lưu.** `revision_id` phải là đầu làm việc của Doc; khác thì `conflict.stale`, để giao diện lưu rồi gửi lại. Vùng rỗng hoặc chỉ có khoảng trắng: `input.invalid` (`range`). Đoạn không có: `input.invalid` (`start` hoặc `end`) như N3. `revision_id` không thuộc Doc: `input.invalid` (`revision_id`). N3 nhận mọi bản còn đọc được, nên M4 tự so với đầu làm việc, đọc `doc_heads` như M1, M2.
7. **Doc phải là bản văn của Chương** trong nhánh (vai `main` hoặc `part`). Bản thảo độc lập và Doc vai `translation`: `input.invalid` (`doc_id`).
8. **Tắt Timeline:** đọc vẫn trả, kèm cờ `enabled = false`; ghi trả `module.off`. Xét ở Quyển của Chương; Chương ngoài Quyển xét ở Truyện.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Cảnh có ba phần: 12, 12, 13 | chỉ ở Chương 12, đủ hai đoạn của Chương 12 |
| 3 | Hai cảnh cùng đoạn; vùng bắt đầu giữa đoạn, có emoji đứng trước | thứ tự như `narrative_units`; offset đúng theo Unicode scalar |
| 4 | Xóa đoạn có neo rồi lưu | vị trí mất, thứ tự như `narrative_units`; chỉ xóa đoạn cuối của vùng cũng vậy |
| 5 | Chương chưa có cảnh; Truyện chưa có Timeline | danh sách trống, `timeline` trống, không ghi gì |
| 6 | Tạo từ vùng chọn khi chưa có Timeline | có Timeline chính, một cảnh, một phần |
| 7 | Gửi lại cùng `op_id`; cùng `op_id` đã dùng cho cảnh dự kiến | một cảnh, kể cả khi Doc đã có bản mới; `conflict.state` |
| 8 | `revision_id` cũ; vùng rỗng; vùng chỉ có dấu cách; đoạn không có | `conflict.stale`; `input.invalid` ba ca sau |
| 9 | Loại cảnh lạ | `input.invalid`, không còn neo mồ côi |
| 10 | Bản thảo độc lập; Doc của nhánh khác | `input.invalid`; `notfound.object` |
| 11 | Chương Lưu trữ | `notfound.archived` cho cả đọc và ghi |
| 12 | Timeline tắt | như Bất biến 8 |
| 13 | Tạo rồi `archive_scene`, rồi `restore_scene` | cảnh mất rồi có lại đúng đoạn |
| 14 | Bôi trọn đoạn 2 và 3, biên cuối là đầu đoạn 4 | `last_paragraph` là đoạn 3 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` và bộ thử của nó. Không migration, không lệnh Tauri, không đổi `timeline.v1`.

## Hợp đồng

- `read_chapter_scenes(vault, context, chapter) -> ChapterScenes { enabled, timeline, scene_types, scenes: [ChapterScene], planned: [PlannedScene] }`; `ChapterScene { scene_id, title, summary, type_code, parts: [{ part_id, doc_id, place: Some({ first_paragraph, last_paragraph }) | None }] }`, chỉ gồm phần nằm trong Chương này; `first_paragraph`, `last_paragraph` là **ID đoạn**, giao diện tự đổi ra số. Nhánh phụ trả `input.invalid` (`context_id`) như các hàm khác của M4.
- Cảnh tạo ở đây vẫn mang `planned`, nên `read_planned` của bảng Timeline hiện có còn liệt kê nó ở nhóm dự kiến; không đổi ở phiếu này, để phiếu nối tab Timeline quyết.
- `create_scene_from_text(vault, context, op_id, timeline_name, fields, target, range, now) -> scene_id`. Cảnh vào cuối nhóm Quyển của Chương. `range` là `AnchorRange` của N3.
- [P-M66](P-M66-timeline-bao-canh-doi-cho.md) đang chờ người làm và chạm cùng `scene.rs`, `parts.rs`. Phiếu gộp sau thêm lời báo `SceneChange` cho `create_scene_from_text`, có ca kiểm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12; Chương tới 2.000 đoạn, 200 cảnh.
- Ngoài miền: vùng chọn qua nhiều Doc; giờ của cảnh; phần không liền nhau tạo một lần; cảnh có phần bản văn ở Doc không thuộc Chương nào (chỉ `timeline.v1` trả).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Đọc theo Chương
- [x] Tạo từ vùng chọn
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
  Ca 5 xanh ngay trên bản rỗng (chỉ trả danh sách trống), tính là ca hồi quy.
- [x] Các ca của P-M20, P-M21, P-M22 vẫn đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #842, duyệt vòng 1 Đạt ở `c2f56fc`; TL gỡ xung đột và thêm lời báo cảnh ở `c484b53`, chủ dự án cho gộp 25/12 15:09 không chờ xác nhận lại; CI xanh, gộp `e4097ec` 25/12)

## Không làm

Gắn cảnh dự kiến có sẵn vào đoạn; sửa, tách phần từ giao diện; lệnh và giao diện ([P-B48](P-B48-noi-timeline-canh.md)).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 10/10 mục phiếu, báo cáo mô phỏng #800. Ngoài mục lục: `timeline.rs`, `anchor_save.rs`, `find_visible_revision` của N4, DDL của `doc_heads`, `chapter_docs`, `chapter_placements` (viết câu đọc), bộ thử `reader.rs`, `parts.rs` của M4 (dựng dữ liệu), diff của #836.
- **Đã xong** `read_chapter_scenes` và `create_scene_from_text` ở tệp mới `m04_tl/chapter_scenes.rs`. Thứ tự cảnh lấy thẳng từ `narrative` của `timeline.v1`. Lượt gửi lại được nhận ra ngay sau khi kiểm ngữ cảnh, trước Doc, Chương, công tắc và bản. Không đổi DDL, lệnh, kiểu TS hay hợp đồng `timeline.v1`.
- **Chọn hẹp** Hai biên đổi chỗ sau khi dời đoạn: vị trí «mất» (`swapped_boundaries_are_not_a_range`). Chương trong Quyển đã Lưu trữ: `notfound.archived`, vì mạch kể cũng bỏ Chương đó.
- **Kiểm** Bản rỗng (đọc trả trống, ghi gọi `create_story_scene`): 13/14 bộ thử mới đỏ. Mã thật: 14/14 đạt, `m04_tl` 191/191. `cargo test`: 2.051 ca của lõi đạt, 3 ca `p_c13_round_*` đỏ vì máy phiên chạy bằng root, chạy lại dưới `nobody` thì đạt; bộ thử tích hợp và `src-tauri` đạt. fmt, Clippy, kiểm SQLite, hợp đồng, `tools/check_*.py` đạt.
- **Còn mở** CI trên PR. #836 (P-M66) cùng chạm `mod.rs`, `scene.rs`: bên gộp sau lấy `main` và thêm lời báo `SceneChange` cho `create_scene_from_text`, có ca kiểm. P-B48 nối lệnh.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
