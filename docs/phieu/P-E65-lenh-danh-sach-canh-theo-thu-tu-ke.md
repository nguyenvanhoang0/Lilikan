# P-E65 · Lệnh đọc mọi cảnh của Truyện theo thứ tự kể

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-E42](P-E42-noi-man-menh-de.md), [P-E38](P-E38-noi-man-quan-he.md), [P-E44](P-E44-noi-wiki-x-timeline.md): ô chọn mốc theo cảnh.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1172](https://github.com/nguyenvanhoang0/Lilikan/pull/1172). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 7 (TL 29/12). TL sửa 30/12 theo mô phỏng [#1293](https://github.com/nguyenvanhoang0/Lilikan/pull/1293). Vòng 2 [#1304](https://github.com/nguyenvanhoang0/Lilikan/pull/1304): TL chốt nốt. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 2, 3.

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #1304 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp #1226); **Mở khóa** [P-E42](P-E42-noi-man-menh-de.md), [P-E38](P-E38-noi-man-quan-he.md), [P-F26](P-F26-timeline-canh-nam-dung-chuong.md)

## Mục lục đọc

**12 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E65`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/timeline.rs` | dòng 1–142 | 1–142 | 327 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 128–146 | 128–146 | 606 |
| 3 | `docs/phat-trien/hop-dong/doc/timeline.v1.toml` | dòng 1–29 | 1–29 | 220 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 22–41 | 22–41 | 50 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 226–449 | 226–449 | 747 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 495–537 | 495–537 | 231 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 84–180 | 84–180 | 360 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 239–258 | 239–258 | 62 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/commands/chapter_scenes.rs` | dòng 117–131 | 117–131 | 50 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/commands/chapter_scenes.rs` | dòng 183–210 | 183–210 | 54 |
| 11 | `src-tauri/src/tests/module_hooks.rs` | dòng 95–99 | 95–99 | 21 |
| 12 | `src-tauri/src/tests/module_hooks.rs` | dòng 210–219 | 210–219 | 21 |

## Mục tiêu

Cửa sổ thật gọi một lệnh và nhận mọi Chương, mọi cảnh của «Mùa gió chướng» theo thứ tự kể, có số «20.4», tên cảnh, tên Chương. Nay phải gọi `tl_chapter_scenes_get` từng Chương: 3.000 lượt ở Truyện dài.

## Phạm vi sửa

`src-tauri/src/timeline.rs`, `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m04_tl/commands.rs`, `commands/chapter_scenes.rs`, `reader.rs` (phép xếp chung bỏ lượt đọc bản văn ở Chương chỉ có một cảnh), kiểu Req, Res và bộ thử; `src-tauri/src/tests/module_hooks.rs`; cầu mẫu ở `app/src/lib/bridge/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- `tl_narrative_list { story_id }` (loại `query`): `enabled`, `chapters[] { chapter_id, kind_id, number, title, volume_id, scenes[] { scene_id, number, title, summary, type_code, arc_ids, needs_reattach } }` (`number` của Chương là số hoặc trống, của cảnh là chuỗi) theo thứ tự kể. Dùng lại phép xếp của `narrative_units`, không viết phép thứ hai.
- Chương chưa chia cảnh vẫn có, `scenes` trống. Mọi cảnh có `chapter_id` trống trong `narrative_units` trả ở `planned[] { scene_id, title, volume_id, summary, type_code, arc_ids }` riêng, không đánh số, xếp theo Quyển rồi theo thứ tự dự kiến, nhóm chưa phân bổ đứng cuối. Cảnh **đã có** bản văn mà mất neo thì đứng cuối Chương của nó.
- Timeline tắt: `enabled` sai mà **vẫn trả đủ** `scenes`, `planned`, như `tl_chapter_scenes_get` (trang Timeline đọc được khi tắt); gọi phép xếp bên trong, không qua cổng `narrative_units` vì cổng đó trả lỗi khi tắt. Màn ẩn cảnh theo `enabled`, không theo danh sách trống. Cảnh của Chương ở Lưu trữ thì không trả. `enabled` tính ở **Truyện**, khác `tl_chapter_scenes_get` tính ở Quyển: ghi vào mô tả lệnh. Truyện chưa có Timeline: `enabled` đúng, mọi `scenes` trống, không tự tạo.
- **Số cảnh do lệnh này đặt luật:** số Chương, dấu chấm, thứ tự cảnh trong Chương. Chương không có số thì `number` của cảnh chỉ là thứ tự, màn ghi kèm tên Chương. Chương ngoại truyện có dãy số riêng nên trùng «1.1» với Chương 1: màn đọc `kind_id`, ghi «Ngoại truyện 1.1» bằng hàm nhãn chung của [P-F13](P-F13-ngoai-truyen-so-rieng.md).
- Thêm một việc nhỏ cùng tệp: `tl_scene_create_from_text` báo mô-đun qua danh sách `SCENE` ở `module_hooks.rs` như ba lệnh cảnh kia, để cảnh mới có việc «thiếu giờ» (câu 2 của [#1226](https://github.com/nguyenvanhoang0/Lilikan/pull/1226)). Kèm một ca.

## Miền hỗ trợ

- Trong miền: MHT-02; 3.000 Chương, 10.000 cảnh.
- **Ngoài miền:** nhánh phụ; lọc, phân trang.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ngoại truyện 1 cạnh Chương 1; cảnh mất neo; cảnh dự kiến ở hai Quyển.
- [x] Chương không có số; Chương chưa chia cảnh khi Timeline bật và khi tắt.
- [x] Thứ tự khớp `narrative_units` ở mọi Chương; khớp cả `tl_chapter_scenes_get`; trên kho mẫu; sau khi dời Chương, Lưu trữ cảnh.
- [x] 3.000 Chương, 10.000 cảnh: phép xếp chung đọc bản văn mỗi Chương **có từ hai cảnh** một lần, ngoài ra số câu cố định (mô phỏng đo phép xếp: 339 ms ở 3.000 Chương, 9.000 cảnh); được đổi số lượt đọc ở `split_includes_unchanged_source_group`; ghi thời gian ở bản phát hành và cỡ JSON. Chậm thì nêu ở Bàn giao để mở phiếu đọc theo lô ở N3.
- [x] Kho chỉ đọc; Timeline tắt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1334 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm: `view.rs` (Arc của cảnh), `scene_change.rs` (bên dùng khác của phép xếp), `sample-timelines.ts`, `sample-commands.ts` (cầu mẫu).
- **Đã làm:** `tl_narrative_list` ở `commands/narrative_list.rs`. Phép xếp vẫn một bản ở `reader.rs`: `placed` trả cảnh của một Chương, `narrative_units` và lệnh mới cùng gọi; Chương một cảnh không đọc bản văn. `tl_scene_create_from_text` báo danh sách `SCENE`.
- **Số đo** (bản phát hành, Linux, 3.000 Chương, mỗi Chương 40 đoạn, 2.000 tiếng, 10.000 cảnh, trung vị năm lượt): **613 ms**, JSON **2,34 MB**, đọc bản văn đúng 3.000 lượt, 6.015 câu SQL: hai câu mỗi bản văn, ngoài ra 15 câu cố định. Lõi đo, chưa gồm IPC. Chạy lại: `narrative_list_at_scale`.
- **Ca đỏ:** 10 ca lõi, 2 ca adapter đỏ trước khi có lệnh. Khi đã có lệnh, phá riêng năm luật (nhóm theo Quyển, mất neo, số Chương, tắt vẫn trả, Chương một cảnh) thì đúng ca của luật đó đỏ.
- **Kỳ vọng cũ đã đổi:** số lượt đọc ở `split_includes_unchanged_source_group` (2 thành 0), như phiếu cho phép. `a_failing_hook_undoes_the_whole_command` nay so danh sách việc thay vì số việc: cảnh mới có sẵn việc «thiếu giờ», nên lượt dời mở một việc và đóng một việc, tổng không đổi.
- **`needs_reattach`** xét phần bản văn đầu tiên, phần quyết định chỗ của cảnh. Chương một cảnh chỉ dựa vào dấu «mất» của neo; hai chỗ dựng Soạn thảo ở `src-tauri` đều gắn điểm nối cập nhật dấu này khi lưu.
- **Chạm PR đang mở** ở tệp đăng ký lệnh: xem thân PR. Bên gộp sau lấy `main` rồi chạy `gen_ts.py`.
- **Bộ kiểm:** xem thân PR #1334.
- **Tiêu hao:** một phiên, không đo được hạn mức; ngữ cảnh có thể đã quá mốc 150k.

**Câu hỏi cho TL**

1. 613 ms có cần phiếu đọc bản văn theo lô ở N3 không? Màn chỉ gọi lúc mở, nhưng ở Truyện dài sẽ thấy chờ.
2. Cầu mẫu của `tl_chapter_scenes_get` trả cảnh theo thứ tự tạo, không theo đoạn như lõi. Tôi để nguyên vì màn đang dùng; giao [P-F26](P-F26-timeline-canh-nam-dung-chuong.md) sửa cùng lúc nhé?

**Đóng phiếu (TL, 30/12):** PR #1334 đã gộp vào `main` qua PR ghép #1377. (1) chưa cần phiếu đọc theo lô: màn chỉ gọi lúc mở và có trạng thái đang tải; [P-F26](P-F26-timeline-canh-nam-dung-chuong.md) đo lại ở Truyện dài, quá 1 giây thì viết phiếu; (2) đúng, P-F26 sửa cầu mẫu cho cùng thứ tự với lõi.
