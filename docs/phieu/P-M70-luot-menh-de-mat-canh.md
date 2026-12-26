# P-M70 · Lượt mệnh đề mất cảnh: nổi lên, ẩn được, tự về khi khôi phục

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** `prop_turns`, `prop_propositions`; việc Cần xử lý `turn_orphaned`; [P-M64](P-M64-loc-menh-de-theo-chuong-dang-chua-canh.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md); màn Mệnh đề (8C-8).
- **Bản sửa của** Không có. Hàng 8C-4 (MD-04) của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 24/12 21:31. Sửa 25/12 (TL) theo mô phỏng #806, chủ dự án đồng ý 08:26: cảnh chưa có vị trí không bị coi là đứng trước, hàm tính lại cả mệnh đề, cổng Timeline và giờ trong Hợp đồng, đọc thiết lập ở N6. Sửa 25/12 (TL) theo mô phỏng #869, chủ dự án đồng ý 21:22: thêm hợp đồng báo cảnh vào Mục lục, nghĩa của «qua `none`», Timeline tắt, điểm bắt đầu theo Chương.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Schema, Cơ chế (N8, N10) · **Mô phỏng** #869 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** [P-M66](P-M66-timeline-bao-canh-doi-cho.md) (điểm báo của cảnh) đã gộp #836; danh mục `[m06.prop] orphan_code` đã có (24/12); [P-M41](P-M41-menh-de-luot.md) đã gộp #605, [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đã gộp #684; **Mở khóa** 8C-6 (Kế hoạch đợt 4)

## Mục lục đọc

**15 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M70`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m06_prop/0002_luot_va_nguoi.sql` | dòng 33–109 | 33–109 | 490 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 115–214 | 115–214 | 347 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 459–509 | 459–509 | 223 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 5–62 | 5–62 | 214 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 155–228 | 155–228 | 251 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 34–66 | 34–66 | 135 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–147 | 1–147 | 523 |
| 8 | `docs/phieu/P-M41-menh-de-luot.md` | dòng 47–49 | 47–49 | 339 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 216–240 | 216–240 | 125 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 174–262 | 174–262 | 435 |
| 11 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 414–433 | 414–433 | 83 |
| 12 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 240–278 | 240–278 | 154 |
| 13 | `crates/lilikan-core/src/contracts/scene_change.rs` | dòng 1–64 | 1–64 | 294 |
| 14 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 62–75 | 62–75 | 64 |
| 15 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 117–134 | 117–134 | 85 |



## Mục tiêu

Mệnh đề «Ai làm vỡ chậu cây?» bắt đầu ở cảnh 20.1, có lượt ở 20.3 và 22.2. Tác giả Lưu trữ cảnh 20.3: lượt đó nổi lên ở trang Mệnh đề là «mất cảnh», và Cần xử lý có một việc. Tác giả gắn lượt sang cảnh 20.5 thì việc đóng; hoặc ẩn lượt; hoặc khôi phục cảnh thì lượt về như cũ, không phải sửa gì.

Dời cảnh 20.3 sang Chương 21 rồi tắt Timeline: lượt hiện ở Chương 21.

## Bất biến

1. **Trạng thái tính từ hiện trạng.** Với mỗi lượt bị động tới, xét theo thứ tự:
   - Chương đã lưu của lượt không còn «đang kể» theo đúng điều kiện của `read_chapters` (Lưu trữ, Quyển ở Lưu trữ, tách rời) → `chapter_archived`.
   - Lượt có cảnh mà cảnh không còn trong mạch (Lưu trữ, `cut`) → `scene_deleted`. Cảnh chưa có vị trí vẫn là còn trong mạch.
   - Lượt đứng trước điểm bắt đầu của mệnh đề theo thứ tự kể của P-M41 → `scene_moved`. Lượt gắn cảnh **chưa có vị trí** thì không xét: chưa biết chỗ thì chưa thể nói đứng trước.
   - Còn lại → `none`.
   Vì tính từ hiện trạng nên khôi phục, dời về, hoàn tác đều tự trả `none`.
2. **Lượt bị động tới** là lượt gắn cảnh hay Chương trong lượt báo, và mọi lượt của mệnh đề có điểm bắt đầu trong lượt báo. Điểm bắt đầu không còn vị trí (cảnh bắt đầu Lưu trữ, `cut` hoặc chưa có vị trí; hoặc chỉ có Chương mà Chương không còn «đang kể») thì không xét `scene_moved`; kiểm riêng điều này, không dựa vào `position`, vì hàm đó lùi về Chương đã lưu.
3. **Chương đã lưu đi theo cảnh.** Cảnh đổi Chương thì cập nhật `prop_turns.chapter_id` và `prop_propositions.start_chapter_id` của hàng gắn cảnh đó. Cảnh về chưa có vị trí thì giữ Chương cũ.
4. **Không đụng cờ của tác giả.** `hidden` giữ nguyên trong mọi trường hợp. Ẩn lượt mất cảnh dùng cột riêng `orphan_hidden`; về `none` thì cột này về 0.
5. **Ẩn ngay** khi thiết lập `prop.hide_orphans_on_delete` bật và lượt vừa thành `chapter_archived` hoặc `scene_deleted`. `scene_moved` không tự ẩn. Bên gọi truyền lựa chọn của hộp xóa thì lựa chọn đó thắng thiết lập.
6. **Việc Cần xử lý.** Lượt khác `none` và không mang cờ nào trong `hidden`, `orphan_hidden`: một việc `turn_orphaned`; bật lại lượt đang mất cảnh thì mở việc. Về `none`, bị ẩn, hoặc được gắn chỗ khác: việc đóng (`done`). Tác giả đã bỏ qua việc (`dismissed`) thì chỉ mở lại khi mã đổi, kể cả đổi qua `none` rồi trở lại: về `none` là việc đã đóng, nên lần sau mất chỗ thì mở việc như mới.
7. **Lượt mất cảnh không tính.** `list_turns` vẫn trả kèm mã để giao diện làm nổi. Bảng câu trả lời của P-M67 bỏ qua mọi lượt khác `none`, dù có ẩn hay không.
8. **Gắn chỗ khác** là sửa lượt như P-M41, với mọi phép kiểm cũ; ghi xong tính lại theo Bất biến 1.
9. **Công tắc.** `wiki.prop` tắt vẫn cập nhật, để bật lại không sai; không mở việc mới. Timeline tắt: chỉ xét `chapter_archived` (khôi phục Chương thì về `none`), không đổi mã khác; bỏ qua mọi `SceneChange` (P-M66 vẫn báo khi Timeline tắt), nên hàm tính lại ở Bất biến 10 phải cập nhật cả Chương đã lưu theo Bất biến 3.
10. **Tính lại khi không có lời báo.** Một hàm tính lại mọi lượt của một mệnh đề, hoặc của cả ngữ cảnh. Khôi phục mệnh đề khỏi Lưu trữ gọi hàm này; phiếu nối 8C-7 gọi khi bật lại Timeline. Lưu trữ mệnh đề thì đóng mọi việc đang mở của nó.
11. **Không liên quan thì không tốn gì.** Không lượt, không điểm bắt đầu nào bị động tới thì không đọc mạch kể; có thì đọc **một** lần cho cả lượt báo. Doc hỏng ở Truyện không dùng Mệnh đề không được cản việc Lưu trữ Chương.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, gồm khôi phục cảnh; mở lại kho giữa các bước | như Mục tiêu |
| 2 | Dời cảnh 20.3 sang Chương 21, tắt Timeline, bật lại | Chương 21 khi tắt, đúng cảnh khi bật |
| 3 | Lưu trữ Chương 20 (có lượt gắn cảnh và lượt gắn Chương), rồi khôi phục | cả hai `chapter_archived`, rồi `none` |
| 4 | Lưu trữ cảnh 20.3, rồi Lưu trữ Chương 20, rồi chỉ khôi phục Chương | `scene_deleted`, `chapter_archived`, `scene_deleted` |
| 5 | Dời cảnh bắt đầu 20.1 sang Chương 25 | lượt 20.3, 22.2 thành `scene_moved`; `start_chapter_id` là Chương 25; dời về thì `none` |
| 6 | Dời Chương 22 lên trước Chương 20 | lượt 22.2 `scene_moved` |
| 7 | Thiết lập ẩn ngay bật, Lưu trữ cảnh; khôi phục | `orphan_hidden` 1, không có việc; rồi 0 |
| 8 | Lượt đang tắt (`hidden`), Lưu trữ rồi khôi phục cảnh | `hidden` vẫn 1 |
| 9 | Hộp xóa chọn không ẩn khi thiết lập bật | nổi lên, có việc |
| 10 | Lượt mất cảnh, gắn sang cảnh đang có lượt khác của mệnh đề | lỗi như P-M41, việc vẫn mở |
| 11 | Tác giả ẩn, rồi hiện lại lượt mất cảnh | việc đóng, rồi mở |
| 12 | Tác giả bỏ qua việc `scene_moved` của lượt 22.2, dời Chương 22 lên cao hơn nữa | việc vẫn ở trạng thái bỏ qua |
| 13 | Mệnh đề Lưu trữ hoặc đã đóng có lượt mất cảnh | mã và `orphan_hidden` cập nhật như thường; mệnh đề Lưu trữ không mở việc |
| 14 | Bắt đầu ở 20.1, gỡ neo cảnh 20.3 cùng Chương | `none`, dù thứ tự của P-M41 xếp cảnh chưa có vị trí ở đầu Chương |
| 15 | `wiki.prop` tắt khi Lưu trữ cảnh, rồi bật | mã đúng, không có việc |
| 16 | N2 trả lỗi khi mở việc (bộ thử giả) | cảnh không vào Lưu trữ |
| 17 | Migration trên kho có lượt, người trong lượt, điểm kết thúc | mọi hàng nguyên, `orphan_hidden` 0, khóa ngoại và chỉ mục đủ |
| 18 | Dời cảnh bắt đầu 20.1 sang Chương 25 rồi Lưu trữ nó | lượt 20.3 về `none` |
| 19 | Lưu trữ mệnh đề có việc đang mở; trong lúc đó Lưu trữ cảnh 22.2; khôi phục mệnh đề | việc đóng; khôi phục thì mã và việc đúng hiện trạng |
| 20 | Tắt Timeline, Lưu trữ rồi khôi phục Chương 20, dời cảnh 20.3, bật Timeline và gọi hàm tính lại | mã đúng hiện trạng |
| 21 | Một Doc hỏng ở Truyện không có mệnh đề, Lưu trữ Chương khác | Lưu trữ được; đếm thấy không đọc mạch kể |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m06_prop/` (một migration mới, số kế tiếp), `crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs`: hàm mở, đóng việc `turn_orphaned` (ngoài làn D, vì N2 là chủ ghi `review_queue`, phiếu cho phép, ghi lý do trong PR); `foundation/n6_framework/configuration/`: chỉ mở `read_scope_setting` thành `pub(crate)` ở cả `scope.rs` lẫn `mod.rs`, cùng cách với `read_scope_features`. Không lệnh Tauri.

## Hợp đồng

- **Migration:** dựng lại `prop_turns` và các bảng trỏ tới nó (`prop_turn_people`, `prop_endpoints`) theo cách của `0002`: bỏ `CHECK` liệt kê ở `orphan_code` (tập còn tăng, app kiểm theo danh mục), thêm `orphan_hidden INTEGER NOT NULL DEFAULT 0 CHECK (orphan_hidden IN (0, 1))`. Chép hàng theo `ORDER BY rowid`, vì số thứ tự tự gán của lượt suy từ `rowid`; tạo chỉ mục sau khi bỏ bảng cũ. Người làm nộp DDL trong kế hoạch.
- Một kiểu, ví dụ `PropositionPlaces<'a, T> { timeline: &'a T, hide: Option<bool> }`, hiện thực cả `NarrativeChangeHook` của N2 và `SceneChangeHook` của P-M66. `hide` trống thì đọc thiết lập. Cần thứ tự cả mạch thì đọc cổng Timeline, không lấy từ `SceneChange`: từ [P-M78](P-M78-bao-canh-chi-doc-chuong-bi-dong-toi.md) lời báo chỉ mang Chương bị động tới.
- `update_turn` và `set_turn_hidden` thêm `now` để ghi giờ của việc.
- `set_orphan_hidden(vault, ctx, turn, hidden, now)`: chỉ nhận lượt khác `none`, lượt `none` trả `input.invalid`.
- `Turn` thêm `orphan` và `orphan_hidden`.
- Việc: `dedupe_key = 'turn:<turn_id>'`; lượt không phải đối tượng N1 nên `target` là mệnh đề (`prop_proposition`), `payload = {"turn_id", "orphan_code"}`.
- P-M67 gộp trước thì phiếu này thêm phép bỏ qua ở Bất biến 7 vào bảng của nó; gộp sau thì P-M67 làm.
- P-M64 vẫn đúng: Chương hiện hành và Chương đã lưu nay trùng nhau khi điểm báo đã nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương, 2.000 lượt.
- **Ngoài miền:** xóa vĩnh viễn Chương, cảnh; cảnh đổi thứ tự trong cùng Chương do sửa chữ (P-M66 không báo).

## Tiến độ

- [x] Kế hoạch kèm DDL (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Migration, điểm nối, việc Cần xử lý
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai mươi mốt ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (trừ ca 14).
- [x] Các ca của P-M40, P-M41 vẫn đạt; chỉ đổi chỗ dựng `Turn` và thêm `now` ở lời gọi `update_turn`, `set_turn_hidden`.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - 26/12: duyệt vòng 2 Đạt, 7/8 job xanh; Tauri (windows-latest) đỏ `b17_an_external_vault_holder_still_produces_vault_locked`, chạy lại một lần thì đỏ `b37_reports_missing_b_task_after_c_runs_first`. Theo quy tắc tạm ở [duyet-pr.md](../quy-trinh/duyet-pr.md), không tính là lỗi Chặn. Chủ dự án cho gộp 21:47, PR #922, gộp `669df30`.

## Không làm

Tự chuyển lượt gắn Chương sang cảnh khi Chương được chia cảnh: app không biết cảnh nào có sự việc, nên lượt giữ gắn Chương và tác giả đổi bằng tay; lệnh Tauri (8C-7); giao diện và ô chọn ở hộp xóa (8C-8).

## Bàn giao

- **Đã đọc** 6/6 mục bước sửa góp ý + 15/15 mục phiếu. Đã đọc báo cáo mới nhất, quyết định chủ dự án và thông báo TL. Ngoài mục lục xem phần đồng bộ việc N2 để sửa R1, đường ghi lượt M6 để dùng lại mạch kể, bộ thử liên quan để tái hiện.
- **Đã xong** Migration 0003 giữ thứ tự tạo, người và điểm kết thúc. Hai hook tính lại từ hiện trạng, đồng bộ Chương của lượt và mốc. N2 giữ một việc mỗi lượt. Khi M6 tắt, việc mở theo mã hiện tại, giữ ID và không tạo việc mới. Bỏ qua cùng mã vẫn có hiệu lực. Sửa lượt dùng chung mạch kể với bước kiểm vị trí. Giữ nguyên phần ShiftReview của P-M69.
- **Điều kiện 1 đạt** `direct_transition` giữ cờ tự ẩn từ `scene_deleted` sang `scene_moved`, không mở việc, xóa cờ ở `none`. Lượt hiện vẫn hiện và có việc. Giữ cờ tác giả.
- **Điều kiện 2 đạt** `reads_once` kiểm Doc hỏng không cản Lưu trữ. Cùng hook N2 đọc 0 lần khi không liên quan, 1 lần cho hai lượt cùng mất Chương. Ngắt hook thì đối chứng đỏ.
- **Kiểm** `cargo test -p lilikan-core --lib orphans::review_` trước sửa có 2 đỏ (R1 còn `dismissed` do lý do cũ, sửa lượt đọc 2 lần), 1 xanh hồi quy. Sau sửa 3/3 xanh. Toàn workspace trước khi ghép P-M69 đạt 2.806 ca, 7 bỏ qua. Sau rebase 97/97 ca M6 đạt. Rust fmt, Clippy, SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt.
- **Còn mở** Nối công tắc ở 8C-7, giao diện ở 8C-8. P-M67 phụ trách lọc lượt mất cảnh.
- **Tiêu hao** 3 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn.
