# P-M72 · Cảnh của Chương đang viết, và tạo cảnh từ đoạn đang chọn

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** `m04_tl`; cột Timeline ở Soạn thảo ([P-B48](P-B48-noi-timeline-canh.md)); [P-M66](P-M66-timeline-bao-canh-doi-cho.md) (cùng tệp).
- **Bản sửa của** Không có. Lệnh Timeline hiện chỉ đọc cảnh dự kiến theo Quyển; cột Timeline của [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md) cần cảnh theo Chương kèm đoạn. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M21](P-M21-timeline-phan-canh-co-neo.md), [P-B43](P-B43-lenh-tauri-timeline.md) đã gộp); **Mở khóa** [P-B48](P-B48-noi-timeline-canh.md)

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M72`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 163–293 | 163–293 | 588 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 84–192 | 84–192 | 264 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 52–110 | 52–110 | 197 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 196–270 | 196–270 | 225 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 56–86 | 56–86 | 107 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 23–72 | 23–72 | 179 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 350–372 | 350–372 | 93 |
| 8 | `app/src/lib/features/scene-forms/scenes.ts` | dòng 1–60 | 1–60 | 266 |


## Mục tiêu

Chương 12 có năm đoạn. Cảnh «Gặp ông lái đò» neo ở đoạn 1, «Nước dâng dưới cầu» ở đoạn 5; Quyển 2 còn cảnh dự kiến «Lời hẹn ở bến». Đọc Chương 12 được hai cảnh theo thứ tự đoạn, mỗi cảnh kèm ID đoạn đầu và cuối, rồi cảnh dự kiến của Quyển 2. Tác giả bôi đoạn 2 đến 3, đặt tên «Hạnh lên cầu»: một lượt ghi tạo cảnh và neo, đọc lại thấy cảnh mới nằm giữa. Chèn một đoạn lên đầu Chương rồi đọc lại: vẫn đúng đoạn cũ.

## Bất biến

1. **Cùng luật thứ tự với `timeline.v1`.** Cảnh thuộc Chương theo phần bản văn đầu tiên, xếp như dãy đơn vị kể; không viết luật thứ hai.
2. **Vị trí theo đầu làm việc.** Đoạn trả về là đoạn của neo trên bản đang làm việc. Neo mất, hoặc đoạn không còn: cảnh vẫn trả, vị trí «mất», xếp cuối.
3. **Cảnh dự kiến của Chương** là cảnh `planned` chưa có phần bản văn nào ở nhóm Quyển của Chương; Chương ngoài Quyển thì nhóm Chưa phân bổ. Lõi không gắn cảnh dự kiến với Chương, nên hai Chương cùng Quyển thấy cùng nhóm này.
4. **Tạo từ vùng chọn là một lượt:** Timeline nếu chưa có, cảnh, phần, neo. Lỗi ở bước nào cũng không để lại gì.
5. **Gửi lại cùng `op_id`** trả cùng cảnh, không thêm phần hay neo. `op_id` đã là cảnh khác: `conflict.state`.
6. **Vùng chọn thuộc bản đã lưu.** `revision_id` phải là đầu làm việc của Doc; khác thì `conflict.stale`, để giao diện lưu rồi gửi lại. Vùng rỗng hoặc chỉ có khoảng trắng: `input.invalid` (`range`).
7. **Doc phải là bản văn của Chương** trong nhánh (vai `main` hoặc `part`). Bản thảo độc lập: `input.invalid` (`doc_id`).
8. **Tắt Timeline:** đọc vẫn trả, kèm cờ `enabled = false`; ghi trả `module.off`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Cảnh có ba phần: 12, 12, 13 | chỉ ở Chương 12, đủ hai đoạn của Chương 12 |
| 3 | Hai cảnh cùng đoạn; vùng bắt đầu giữa đoạn, có emoji đứng trước | thứ tự như `narrative_units`; offset đúng theo Unicode scalar |
| 4 | Xóa đoạn có neo rồi lưu | cảnh ở cuối, vị trí mất |
| 5 | Chương chưa có cảnh; Truyện chưa có Timeline | danh sách trống, `timeline` trống, không ghi gì |
| 6 | Tạo từ vùng chọn khi chưa có Timeline | có Timeline chính, một cảnh, một phần |
| 7 | Gửi lại cùng `op_id`; cùng `op_id` đã dùng cho cảnh dự kiến | một cảnh; `conflict.state` |
| 8 | `revision_id` cũ; vùng rỗng; vùng chỉ có dấu cách; đoạn không có | `conflict.stale`; `input.invalid` ba ca sau |
| 9 | Loại cảnh lạ | `input.invalid`, không còn neo mồ côi |
| 10 | Bản thảo độc lập; Doc của nhánh khác | `input.invalid`; `notfound.object` |
| 11 | Chương Lưu trữ | đọc trả `notfound.archived` hoặc theo quy ước đọc Chương hiện có; ghi bị từ chối |
| 12 | Timeline tắt | như Bất biến 8 |
| 13 | Tạo rồi `archive_scene`, rồi `restore_scene` | cảnh mất rồi có lại đúng đoạn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` và bộ thử của nó. Không migration, không lệnh Tauri, không đổi `timeline.v1`.

## Hợp đồng

- `read_chapter_scenes(vault, context, chapter) -> ChapterScenes { enabled, timeline, scene_types, scenes: [ChapterScene], planned: [PlannedScene] }`; `ChapterScene { scene_id, title, summary, type_code, parts: [{ part_id, doc_id, place: Some({ first_paragraph, last_paragraph }) | None }] }`, chỉ gồm phần nằm trong Chương này.
- `create_scene_from_text(vault, context, op_id, timeline_name, fields, target, range, now) -> scene_id`. Cảnh vào cuối nhóm Quyển của Chương. `range` là `AnchorRange` của N3.
- [P-M66](P-M66-timeline-bao-canh-doi-cho.md) đang chờ người làm và chạm cùng `scene.rs`, `parts.rs`. Phiếu gộp sau thêm lời báo `SceneChange` cho `create_scene_from_text`, có ca kiểm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12; Chương tới 2.000 đoạn, 200 cảnh.
- Ngoài miền: vùng chọn qua nhiều Doc; giờ của cảnh; phần không liền nhau tạo một lần.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Đọc theo Chương
- [ ] Tạo từ vùng chọn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười ba ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Các ca của P-M20, P-M21, P-M22 vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gắn cảnh dự kiến có sẵn vào đoạn; sửa, tách phần từ giao diện; lệnh và giao diện ([P-B48](P-B48-noi-timeline-canh.md)).

## Bàn giao
