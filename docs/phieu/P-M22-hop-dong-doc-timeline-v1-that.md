# P-M22 · Hợp đồng đọc Timeline v1 chạy trên dữ liệu thật thay bản giả

- **Tạo lúc** 2026-12-20 20:35 (UTC+07:00)
- **Ảnh hưởng đến** [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md) (chờ phiếu này), bước 8B Lịch (M5), 8C Mệnh đề (M6), 9 Dữ kiện theo mốc (M7) (đọc cảnh theo thứ tự kể), P-M28 (Timeline × Wiki, dự kiến), P-B43 (lệnh Timeline, dự kiến).
- **Bản sửa của** Không có. Bước 7C, phần «hợp đồng đọc cảnh của 7C» mà 15 §4 hàng 8B cần; P-M20, P-M21 đều ghi P-M22 ở Mở khóa. Viết 20/12 theo lệnh «viết các phiếu đủ điều kiện tiếp theo» của chủ dự án (20:16). Sửa 21/12 theo báo cáo định kì 00:30: so vị trí trên revision đầu làm việc và theo Doc của Chương, lọc Chương như N2, Chương chỉ còn cảnh `cut`. Sửa 21/12 theo mô phỏng #489: `presence` điền Chương của cảnh, bên đọc nhận nhánh `branch`. Sửa 21/12 theo mô phỏng #489 (nhóm 2): ngoại lệ một hàm đọc thứ tự đoạn ở `n3_editor/anchor.rs`. Sửa 21/12 theo báo cáo định kì 08:30, 09:30: không so `start_offset` khác revision; thứ tự và lọc của `presence`.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-M21](P-M21-timeline-phan-canh-co-neo.md) đã gộp); **Mở khóa** [P-M44](P-M44-timeline-v1-thu-tu-cung-doan-va-presence.md), [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md), phiếu đọc Timeline của 8B, 8C, 9

## Mục lục đọc

**8 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M22`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/timeline.v1.toml` | toàn tệp | 1–29 | 220 |
| 2 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 1–165 | 1–165 | 781 |
| 3 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 169–194 | 169–194 | 54 |
| 4 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 38–118 | 38–118 | 455 |
| 5 | `docs/phieu/P-M19-hop-dong-doc-wiki-v1-that.md` | Hợp đồng | 35–44 | 213 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 110–190 | 110–190 | 345 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 155–230 | 155–230 | 212 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 425–452 | 425–452 | 198 |

## Mục tiêu

Bên đọc Timeline (8B, 8C, 9, P-T07) gọi `TimelineProvider` trên kho thật và nhận đúng kết quả như bản giả `gia/timeline.v1.json`: dãy đơn vị kể theo nhánh, thông tin cảnh theo lô, nơi một hồ sơ có mặt. Kiểm bằng: dựng lại dữ liệu của bản giả bằng ca dùng thật của M4 (P-M20, P-M21; `tl_mentions` chèn bằng SQL vì chưa có ca dùng ghi), chạy cùng bộ ca của bản giả, kết quả trùng.

## Điểm nối

- `P-M20` → `m04_tl/scene.rs`, `view.rs` (`read_planned`, `read_chapters`: thứ tự `plan_sort_key`, `chapter_placements.sort_key`).
- `P-M21` → `m04_tl/parts.rs` (phần cảnh, `part_order`, neo Bản văn).
- `P-A33` → `n3_editor::anchor::read_current`, `read_binding` (đoạn và offset của lần gắn).
- N2 → `n2_library/chapter.rs` (bộ lọc Chương, Quyển đang dùng; `chapter_docs.position` cho thứ tự Doc trong Chương).
- `contracts/fixture.rs` `FixtureProvider` là bản giả cần khớp; giữ cho bộ thử của bên đọc.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (tệp mới cài `TimelineProvider` và bộ thử). Ngoại lệ có tên (sửa 21/12, mô phỏng #489): trong `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` chỉ thêm một hàm đọc công khai trả thứ tự đoạn (`paragraph_id` → số thứ tự) của revision đầu làm việc của một Doc ở một ngữ cảnh, dùng lại `n4_versions::read_content` và `collect_paragraphs` (không mở hai hàm này ra ngoài N3, không đổi hành vi). Phiếu chạm hai phần: ghi lý do trong PR. Không đổi trait, kiểu, JSON Schema hay bản giả; lệch giữa hợp đồng và dữ liệu thật thì dừng và hỏi TL.

## Hợp đồng

- Cài `TimelineProvider<Transaction>` trong M4, chạy trong giao dịch của bên gọi, không mở giao dịch riêng (khuôn P-M19).
- **Nhánh:** bên đọc nhận `context_kind` `main` và `branch`; phạm vi để kiểm `tl.lin` là Truyện của nhánh. `library` (Timeline độc lập) trả `input.invalid` (`context_id`). Thêm hàm đọc phạm vi riêng cho bên đọc trong `m04_tl`; không đổi `context_scope` của các ca dùng ghi (sửa 21/12, mô phỏng #489).
- **Thứ tự kể (`narrative_units`)** trong `context_id`: Chương theo `chapter_placements.sort_key` (rồi `chapter_id`). Trong một Chương, cảnh theo vị trí neo Bản văn của **phần đầu có neo Bản văn** (`part_order` nhỏ nhất có `prose_anchor_id`): Doc theo `chapter_docs.position` (rồi `doc_id`; chỉ Doc `main` và `part`, neo ở Doc `translation` không dùng để xếp); trong một Doc, theo vị trí của đoạn biên đầu trong **revision đầu làm việc** của Doc ở ngữ cảnh đó, rồi `start_offset`; trùng vị trí thì `plan_sort_key`, rồi `scene_id`. Hai cảnh cùng đoạn biên đầu mà lần gắn ở hai revision khác nhau thì không so `start_offset` (hai offset tính trên hai bản chữ khác nhau), xếp theo `plan_sort_key` rồi `scene_id`. Không so theo revision của lần gắn, vì các neo trong một Chương có thể gắn trên những revision khác nhau. Đoạn biên không còn trong đầu làm việc thì cảnh xếp như neo `lost` (dưới đây). Chương thuộc Doc của neo theo N2. Chương không có cảnh nào được tính (kể cả Chương chỉ còn cảnh `cut` hoặc cảnh Lưu trữ) là một đơn vị `chapter`. `index` liên tục từ 1 trên toàn kết quả trả về.
- **Cảnh không có vị trí:** cảnh không có phần nào có neo Bản văn xếp sau mọi Chương, theo `plan_sort_key`, `chapter_id = null`; chỉ trả khi không có `from_chapter_id` lẫn `to_chapter_id`. Cảnh có neo Bản văn mà lần gắn hiện hành `lost`: thuộc Chương của Doc chứa neo (`text_anchors.doc_id`), xếp cuối Chương đó theo `plan_sort_key` (TL chọn 20/12: không để cảnh rời khỏi Chương khi đang chờ gắn lại).
- **Lọc:** Chương và Quyển lọc như N2 (`chapter.rs`): bỏ Chương `detached = 1`, đã Lưu trữ hoặc không `present`, và Chương trong Quyển như vậy; cảnh thuộc Chương bị lọc không vào `narrative_units` (`scene_get` vẫn trả). Bỏ cảnh `planning_code = 'cut'` và cảnh có dòng `objects` không `present` hoặc đã Lưu trữ khỏi `narrative_units`; `scene_get` vẫn trả cảnh `cut` và cảnh Lưu trữ, ID không có trong nhánh hoặc đã xóa vào `missing`. `from_chapter_id`/`to_chapter_id` không thuộc nhánh: `input.invalid` với trường tương ứng; `from` đứng sau `to`: trả `[]`.
- **`scene_get`:** 1–500 ID, ngoài cận `input.invalid` (`ids`); `planning` từ `planning_code`; ID trùng trong yêu cầu trả một lần.
- **`presence`:** hàng gắn cảnh trả `scene_id` của cảnh và `chapter_id` là Chương của cảnh theo `narrative_units` (`null` khi cảnh chưa có vị trí), đúng như bản giả `gia/timeline.v1.json`; hàng gắn Chương trả `chapter_id`, `scene_id = null` (cột của `tl_mentions` chỉ có một trong hai, theo `CHECK`). Hàng gắn Chương đứng trước mọi hàng gắn cảnh của Chương đó, theo `chapter_placements.sort_key`, kể cả khi Chương không là đơn vị `chapter`. Hàng gắn cảnh hay Chương bị lọc khỏi `narrative_units` (cảnh `cut`, cảnh hay Chương Lưu trữ, `detached`) thì không trả. Chỉ `tl_mentions.confirm_code = 'confirmed'` của nhánh, khớp đúng `subject_id` (không tự giải gộp: bên đọc gọi `wiki.v1.resolve` trước); nhiều hàng cùng (`mention_code`, Chương hoặc cảnh) chỉ trả một lần (DDL chưa có khóa duy nhất cho liên kết, báo cáo định kì 05:30 ngày 20/12); xếp theo thứ tự kể của đơn vị (Chương hoặc cảnh), rồi `mention_code`.
- **Timeline tắt** (`tl.lin` tắt ở Truyện của nhánh): ba phương thức trả `contract.provider_off`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện cỡ tiểu thuyết (vài trăm Chương, vài nghìn cảnh), một nhánh chính và nhánh phụ đã tách.
- Ngoài miền: thứ tự trải nghiệm và thời gian thế giới (M5); làn và đa tuyến (`tl.multi`); giới hạn tiết lộ (M7); ghi `tl_mentions` (phiếu Có mặt, được nhắc sau).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Cài ba phương thức
- [x] Bộ ca khớp bản giả
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Dữ liệu của `gia/timeline.v1.json` dựng bằng ca dùng thật: ba phương thức trả kết quả trùng bản giả.
- [x] Chương 1 có hai cảnh, neo Bản văn ở đoạn 5 và đoạn 2; Chương 2 chưa chia cảnh: thứ tự là cảnh (đoạn 2), cảnh (đoạn 5), Chương 2; `index` 1, 2, 3.
- [x] Cảnh có phần 1 chỉ neo Dàn ý và phần 2 neo Bản văn ở Chương 3: cảnh thuộc Chương 3 theo phần 2.
- [x] Cảnh chưa có bản văn: đứng sau mọi Chương khi không có cận; không trả khi có `from_chapter_id`.
- [x] Cảnh có neo Bản văn `lost`: ở cuối Chương của Doc chứa neo.
- [x] Hai revision: cảnh A gắn đoạn p2 ở revision 3; revision 4 dời p2 xuống sau p5 (neo A không đổi); cảnh B gắn p5 ở revision 4. Thứ tự là B rồi A (theo đầu làm việc).
- [x] Chương có hai Doc (`position` 0 và 1): cảnh neo ở Doc `position` 1 đứng sau mọi cảnh neo ở Doc `position` 0.
- [x] Hai cảnh gắn trên hai revision khác nhau, chèn một đoạn ở đầu Chương: thứ tự không đổi.
- [x] Chương Lưu trữ hoặc `detached`: không có đơn vị nào của Chương đó, `index` vẫn liên tục, cảnh của nó vẫn đọc được qua `scene_get`.
- [x] Chương chỉ còn cảnh `cut`: là một đơn vị `chapter`.
- [x] Cảnh `cut`: không có trong `narrative_units`, có trong `scene_get`.
- [x] `scene_get` với 0 hoặc 501 ID: `input.invalid`; ID lạ vào `missing`.
- [x] `presence`: hàng `suggested`, `rejected` không trả; hàng của nhánh khác không trả; hai hàng `present` cùng cảnh (hai căn cứ) trả một lần.
- [x] `presence` trên hàng gắn cảnh 31 của Chương 3: trả `chapter_id` của Chương 3 và `scene_id` 31; hàng gắn Chương 2: `scene_id = null`.
- [x] Nhánh phụ đã tách (`context_kind = 'branch'`): ba phương thức đọc đúng dữ liệu của nhánh; ngữ cảnh `library`: `input.invalid` (`context_id`).
- [ ] Chèn chữ ở đầu đoạn p2 giữa hai lần gắn hai cảnh vào p2: thứ tự theo `plan_sort_key` (để phiếu sau, Quyết định TL 21/12).
  Chuyển sang [P-M44](P-M44-timeline-v1-thu-tu-cung-doan-va-presence.md).
- [ ] Chương 3 có cảnh 31, có hàng gắn Chương 3 và hàng gắn cảnh 31: `presence` ra Chương 3 rồi cảnh 31; hàng gắn cảnh `cut`: không trả (để phiếu sau, Quyết định TL 21/12).
  Chuyển sang [P-M44](P-M44-timeline-v1-thu-tu-cung-doan-va-presence.md).
- [x] `tl.lin` tắt: ba phương thức trả `contract.provider_off`.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #517, Hà Đạt vòng 1, CI 5/5 sau hai lần chạy lại ca chập chờn b17, b33, gộp `85e7e2f` 21/12).

## Không làm

Lệnh Tauri (P-B43); thứ tự theo thời gian thế giới (M5); ghi `tl_mentions`; thay bản giả ở bộ thử của bên khác; đổi hợp đồng `timeline.v1`.

## Bàn giao

- **Đã đọc 12/12 mục bước + 8/8 mục phiếu**, 1/1 mục Rust. Đọc thêm #489 để đối chiếu quyết định, SO_HUU và danh mục để kiểm phạm vi, mã, DDL N1/N2 để dựng nhánh và Doc, N3 `body.rs` và `anchor.rs` để lấy đầu làm việc, P-M21 và bộ thử Wiki để dựng neo và kiểm schema, JSON mẫu và schema để đối chiếu, khung Bàn giao và mẫu PR để nộp.
- **Đã xong** ở `58190f3`. Ba phương thức dùng giao dịch của bên gọi. Cảnh xếp theo phần đầu có neo Bản văn, vị trí đoạn trên đầu làm việc và offset. Mỗi Doc giải nén một lần mỗi lượt. Liên kết cảnh nhận Chương từ cùng thứ tự kể. Ca mẫu thay UUID bằng ID thật. Trạng thái written, cut và liên kết được đặt bằng SQL vì chưa có ca dùng ghi.
- **Kiểm** 12 ca đỏ với bản giả, xanh với kho thật, đối chiếu ba kết quả theo schema. Cận 0 và 501 là hồi quy. `quick_check.py` đạt 5/6, ca Tauri `late_marks_of_the_previous_doc_keep_their_times_after_a_doc_switch` trượt rồi đạt trong bộ đầy đủ. Dùng thư viện có sẵn vì setup thiếu sudo. Bộ đầy đủ đạt fmt, Clippy, cargo test (1.328 đạt, 3 bỏ qua), kiem_tra.py, kiem_hop_dong.py, mọi tools/check_*.py và pnpm check, lint, format:check.
- **Còn mở** P-B43 phụ trách lệnh Tauri. Theo dõi CI trên PR #517.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Khi đã gắn lại, dùng lần gắn hiện hành. Neo ở bản dịch hoặc Doc ngoài Chương được coi là chưa có vị trí. Có giữ cách này không?
- Với Chương đã chia cảnh, liên kết cả Chương đứng trước cảnh đầu. Bỏ liên kết tới đơn vị bị lọc khỏi thứ tự kể. Cận là Chương ẩn vẫn xác định khoảng theo vị trí trong nhánh. Có cần đổi không?
