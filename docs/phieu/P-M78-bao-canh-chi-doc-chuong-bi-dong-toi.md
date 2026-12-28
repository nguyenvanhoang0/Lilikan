# P-M78 · Lời báo cảnh chỉ đọc chữ của Chương bị động tới

- **Tạo lúc** 2026-12-25 15:02 (UTC+07:00)
- **Ảnh hưởng đến** `m04_tl`, `contracts/scene_change.rs`; bên nhận [P-M69](P-M69-doi-moc-anh-huong-du-kien.md), [P-M70](P-M70-luot-menh-de-mat-canh.md); các phiếu nối 8C-7, 9-7.
- **Bản sửa của** Không có. Câu của lượt duyệt #836 ([P-M66](P-M66-timeline-bao-canh-doi-cho.md)): bản dựng phát hành, 600 Chương, Lưu trữ một cảnh từ 0,8 ms lên 225 ms khi có một điểm nối, suy ra khoảng 1,1 giây ở 3.000 Chương; một Doc hỏng ở Chương khác cản cả thao tác. Chủ dự án đồng ý 25/12 14:56. Phiếu này thay phần «mạch kể đầy đủ» ở Hợp đồng của [P-M66](P-M66-timeline-bao-canh-doi-cho.md). Sửa 25/12 (TL) theo mô phỏng #872, chủ dự án đồng ý 21:22: ca 6 vẫn đọc một Doc, sửa cả kỳ vọng ca của P-M72, chỗ đặt điểm đếm, đo bằng ca tạm.

- **Làn** D · **Bước** Đợt 4 (4-S) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N10) · **Mô phỏng** #872 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-M66](P-M66-timeline-bao-canh-doi-cho.md) đã gộp #836); **Mở khóa** 8C-7, 9-7 (Kế hoạch đợt 4)

## Mục lục đọc

**11 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M78`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 177–300 | 177–300 | 523 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene_change.rs` | dòng 1–67 | 1–67 | 284 |
| 3 | `crates/lilikan-core/src/contracts/scene_change.rs` | dòng 1–64 | 1–64 | 294 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/tests/scene_change.rs` | dòng 18–160 | 18–160 | 381 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/tests/scene_change.rs` | dòng 528–600 | 528–600 | 272 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 350–369 | 350–369 | 78 |
| 7 | `docs/phieu/P-M66-timeline-bao-canh-doi-cho.md` | dòng 30–38 | 30–38 | 185 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 1–16 | 1–16 | 44 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/tests/scene_change.rs` | dòng 161–305 | 161–305 | 464 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/tests/scene_change.rs` | dòng 355–405 | 355–405 | 124 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/tests/scene_change.rs` | dòng 620–659 | 620–659 | 99 |

[P-M72](P-M72-canh-cua-chuong-va-canh-tu-vung-chon.md) đã gộp #842: `create_scene_from_text_with_hooks` cũng đi qua hàm bọc này, giữ ca của nó.


## Mục tiêu

Truyện 3.000 Chương, mỗi Chương ba cảnh. Tác giả Lưu trữ cảnh 20.3 khi Mệnh đề đã nối điểm báo: lõi chỉ đọc chữ của Chương 20, không đọc 2.999 Chương kia. Chương 150 có Doc hỏng thì cảnh 20.3 vẫn Lưu trữ được.

Hiện nay mỗi thao tác đọc và giải nén chữ của mọi Chương có cảnh, hai lần, trong lúc giữ hàng ghi của kho.

## Bất biến

1. **Chỉ đọc chữ của Chương bị động tới.** Chương bị động tới là Chương có tập cảnh hay vị trí neo khác nhau giữa trước và sau, và Chương có cảnh trong `scenes` ở trước hoặc sau. Mỗi Doc đọc nhiều nhất **một** lần cho cả lượt báo.
2. **Lời báo chỉ mang Chương bị động tới**, và nhóm cảnh chưa có vị trí khi nhóm này đổi hoặc có cảnh trong `scenes`. Chương không có trong `before` lẫn `after` là Chương không đổi. Không trả Chương kèm thứ tự cảnh chưa chắc đúng.
3. **Phần được mang phải đúng như mạch kể đầy đủ**: cùng đơn vị, cùng thứ tự, cùng `index` như khi đọc cả mạch. `index` đếm được mà không cần chữ, vì chỉ cần số cảnh của mỗi Chương.
4. **Quyết định báo hay không báo giữ như P-M66.** Báo khi và chỉ khi dãy cặp (`chapter_id`, `scene_id`) của cả mạch đổi.
5. **Không gì đổi thì không đọc chữ.** Dữ liệu cảnh và neo trước, sau giống hệt thì không báo, không đọc Doc nào.
6. **Doc hỏng ở Chương bị động tới** vẫn trả lỗi và quay lui cả lượt. Doc hỏng ở Chương khác không ảnh hưởng.
7. Danh sách điểm nối rỗng: như hiện nay, chỉ chạy thân. `timeline.v1` và mọi chỗ đọc mạch kể khác không đổi kết quả.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ba Chương, mỗi Chương ba cảnh; Lưu trữ cảnh 20.3 rồi khôi phục | mỗi lượt một lời gọi, chỉ có Chương 20; mỗi lượt đếm được một Doc (mỗi Chương một Doc riêng) |
| 2 | Doc của Chương 19 và 21 hỏng, Lưu trữ cảnh 20.3 | thành công, lời báo đúng |
| 3 | Doc của Chương 20 hỏng, Lưu trữ cảnh 20.3 | lỗi như hiện nay, không gì được ghi |
| 4 | Gỡ neo cảnh 20.3; gắn vào giữa Chương 21 đang có cảnh | lượt một: Chương 20 và nhóm chưa có vị trí; lượt hai: nhóm chưa có vị trí và Chương 21, đúng thứ tự theo chữ |
| 5 | Dời cảnh dự kiến trong nhóm chưa có vị trí | chỉ nhóm chưa có vị trí, không Doc nào |
| 6 | Dời cảnh đã có chữ mà khóa dàn ý đổi, thứ tự kể không đổi; ba Chương, mỗi Chương một Doc | không lời gọi; đếm được đúng **một** Doc, của Chương đó (mã cũ đọc sáu lượt) |
| 7 | Hai cảnh cùng vị trí neo, đổi khóa dàn ý làm hai cảnh đổi chỗ | một lời gọi |
| 8 | Đổi thứ tự phần làm cảnh đổi sang Chương khác | hai Chương, `relocated()` đúng |
| 9 | Tách phần thành cảnh mới trong cùng Chương | cả hai cảnh có trong `after` |
| 10 | Chương 20 đang có một cảnh, Lưu trữ cảnh đó | `after` có đơn vị Chương 20, đúng `index` |
| 11 | Ngẫu nhiên: 200 thao tác trên 12 Chương, 30 cảnh | phần được mang trùng với mạch kể đầy đủ đọc riêng trước và sau; Chương không được mang thì giống nhau ở hai bản đầy đủ |
| 12 | Hai điểm nối, điểm sau lỗi; gọi không điểm nối | như ca 10 và 12 của P-M66 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/reader.rs`, `scene_change.rs` và bộ thử; `crates/lilikan-core/src/contracts/scene_change.rs` (chú thích của `before`, `after`; ngoại lệ làn TL, phiếu cho phép). Không migration, không lệnh Tauri.

## Hợp đồng

- Tách `narrative` thành hai bước dùng chung: (a) đọc hàng Chương và hàng cảnh kèm neo, chỉ SQL; (b) xếp cảnh trong Chương, bước duy nhất cần `paragraph_order`. `narrative` ghép hai bước nên chỉ có một luật xếp.
- Hàm bọc: chạy (a) trước thân, chạy thân, chạy (a) lần nữa, so hàng của từng Chương, rồi chạy (b) cho Chương bị động tới ở cả hai phía với **chung** một bảng Doc đã đọc. Đọc chữ sau thân là đúng vì thao tác trên cảnh không sửa bản văn.
- Hàng đem so gồm mọi cột mà bước (b) dùng để xếp: Chương, `position` của Doc, `doc_id`, trạng thái neo, đoạn, offset, khóa dàn ý, `scene_id`. Xếp hàng theo thứ tự cố định rồi mới so, vì câu SQL hiện không có `ORDER BY`. Danh sách Chương đang kể trước và sau thân khác nhau (ngoài miền) thì coi mọi Chương là bị động tới. Chỉ gọi `scenes` khi thứ tự kể đã đổi.
- Chữ ký `with_scene_hooks`, `SceneChange`, `SceneChangeHook`, `relocated()` không đổi. Chú thích ghi rõ Bất biến 2. Bên nhận cần thứ tự cả mạch thì tự đọc cổng Timeline.
- Thêm một điểm đếm `breakpoint!` ở `reader.rs`, ngay trước lời gọi `paragraph_order`, để kiểm Bất biến 1, 5; không đặt ở `n3_editor/anchor.rs`. Giữ `m4.narrative.read` ở bước (a).
- Bộ thử ở `tests/scene_change.rs`, gồm ca của P-M66 và ca `scene_from_selection_reports_once_and_rolls_back_with_the_hook` của P-M72, được đổi kỳ vọng **chỉ** ở chỗ so `before`, `after` với mạch kể đầy đủ (gồm phép so trong `Log::apply`), không đổi số lần gọi, `scenes`, `relocated`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương, 9.000 cảnh.
- Ngoài miền: thân sửa bản văn, thêm hay Lưu trữ Chương; lượt lưu chữ của Doc (như P-M66).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Tách hai bước đọc, so theo Chương
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt; ca 1, 2, 5, 6 đỏ trước khi sửa (6 đỏ ở số Doc đã đọc).
- [x] Bộ thử của `timeline.v1` ở `m04_tl` đạt, không sửa kỳ vọng.
- [x] Đo và ghi ở Bàn giao: Lưu trữ một cảnh khi có một điểm nối rỗng, 600 Chương như lượt duyệt #836 (bản `--release`, mỗi Chương khoảng 12 KB chữ và một cảnh có neo), trước và sau. Đo bằng ca `#[ignore]` tạm, gỡ trước khi bàn giao.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #926, duyệt vòng 1 Đạt, gộp `a888fcc` 26/12)

## Không làm

Nối điểm báo vào lệnh Tauri; điểm nhận ở M6, M7; đổi `timeline.v1`; lưu sẵn thứ tự đoạn.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 tiếp tục, 11/11 mục phiếu, 1/1 Rust. Đọc thêm P-M78 từ Mục tiêu đến Không làm, mẫu PR và SO_HUU để xác định phạm vi. Tra tests/reader.rs, tests.rs, n4_versions/tests/continue_writing.rs để dựng dữ liệu và làm hỏng đúng Doc, 0003_n3_soan_thao.sql để kiểm cột neo, chữ ký thao tác và điểm đếm để viết thử.
- **Đã xong** So hàng SQL ổn định trước và sau thân, xếp theo chữ với bảng thứ tự đoạn dùng chung. Lời báo giữ chỉ số toàn mạch. Chỉ gọi `scenes` sau khi dãy cặp đổi. Giữ chữ ký và kết quả Timeline.
- **Điều kiện vòng 1** Ca 9 giữ hàng gốc, tách cùng hoặc khác Chương đều báo một lần, đủ hai cảnh, đọc lần lượt 1 và 2 Doc. Ca 11 so 200 lượt trên 12 Chương, 30 cảnh với hai mạch đầy đủ, gồm chỉ số ở phần mang và cặp có thứ tự ở phần lược. Gửi lại đọc 0 Doc, ca 6 đọc 1, cả hai không báo.
- **Kiểm** 12/12 ca đạt. Trước sửa ca 1, 5, 6 đọc 6 lượt, ca 2 lỗi `db.integrity`. Ca 3, 12 hồi quy. Timeline giữ kỳ vọng. Lưu trữ với một điểm nối rỗng trên Linux `--release`, 600 Chương × 12.000 byte chữ, mỗi Chương một cảnh có neo, trung vị 5 lượt 381,3 → 25,0 ms. Đã gỡ ca đo tạm. fmt, clippy, Python và ba lệnh pnpm đạt. Kiểm nhanh quá 900 giây khi chạy cargo test, chạy trực tiếp đạt 2.728, bỏ qua 7.
- **Còn mở** Không có trong phạm vi phiếu.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo. 2 phiên.
- **Câu hỏi cho chủ dự án** Không có.
