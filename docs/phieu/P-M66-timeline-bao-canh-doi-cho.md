# P-M66 · Timeline báo mô-đun khi cảnh đổi chỗ, Lưu trữ hoặc khôi phục

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** lượt mệnh đề ([P-M70](P-M70-luot-menh-de-mat-canh.md)), dữ kiện theo mốc ([P-M69](P-M69-doi-moc-anh-huong-du-kien.md)); phiếu nối lệnh Timeline.
- **Bản sửa của** Không có. TL thấy thiếu khi rà [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md) 24/12: Chương đã có điểm báo ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md)), cảnh thì chưa; chủ dự án đồng ý 24/12 21:31. Sửa 25/12 (TL) theo mô phỏng #791, chủ dự án đồng ý 08:26: giờ của lượt dời cảnh, kiểu trả về của `relocated()`, cách lấy cảnh mới sau khi tách phần.

- **Làn** D · **Bước** Đợt 4 (4-S) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N10) · **Mô phỏng** #791 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đã gộp #684, [P-B43](P-B43-lenh-tauri-timeline.md) đã gộp #765); **Mở khóa** [P-M69](P-M69-doi-moc-anh-huong-du-kien.md), [P-M70](P-M70-luot-menh-de-mat-canh.md)

## Mục lục đọc

**8 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M66`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 34–140 | 34–140 | 301 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 242–350 | 242–350 | 443 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 196–336 | 196–336 | 429 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 62–112 | 62–112 | 168 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/parts/splitting.rs` | dòng 6–53 | 6–53 | 176 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 163–293 | 163–293 | 588 |
| 7 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 48–72 | 48–72 | 122 |
| 8 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–28 | 1–28 | 148 |


## Mục tiêu

Cảnh 20.3 đang neo vào Chương 20. Tác giả gỡ neo rồi gắn cảnh vào Chương 21, hoặc Lưu trữ cảnh đó. Mô-đun đã đăng ký được gọi ngay trong cùng giao dịch, biết cảnh nào vừa bị động tới và mạch kể trước, sau ra sao. Mô-đun báo lỗi thì cả thao tác quay lui.

## Bất biến

1. **Báo trong giao dịch, sau khi ghi.** Điểm nối đọc kho thấy trạng thái mới. Lỗi của bất kỳ điểm nối nào quay lui cả lượt, trả nguyên lỗi đó.
2. **Chỉ báo khi mạch kể đổi thật.** So dãy cặp (`chapter_id`, `scene_id`) theo thứ tự, bỏ qua `index`, trước và sau thao tác. Giống nhau thì không gọi. Ví dụ dời cảnh về đúng chỗ cũ, sửa mô tả phần, gắn thêm phần thứ hai mà cảnh không đổi chỗ.
3. **Mỗi thao tác một lần gọi** cho mỗi điểm nối, theo thứ tự truyền vào, kể cả khi thao tác chạm hai cảnh (tách phần thành cảnh mới).
4. **Nói rõ cảnh nào.** `scenes` là các cảnh mà thao tác trực tiếp đụng tới, không gồm cảnh bị đẩy chỗ theo.
5. **Không đụng mạch kể thì không tốn gì.** Danh sách điểm nối rỗng thì không đọc mạch kể, mọi hàm chạy như hiện nay.
6. **Công tắc.** Điểm báo không tự xét `tl.lin`; thao tác nào chạy được thì báo. Việc bỏ qua là của bên nhận.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Gỡ neo của phần đầu cảnh 20.3 rồi gắn vào Chương 21 | hai lời gọi: cảnh rời Chương 20 về chưa có vị trí, rồi vào Chương 21; `before`, `after` đúng từng lượt |
| 2 | Lưu trữ cảnh, khôi phục cảnh | mỗi lượt một lời gọi; cảnh mất khỏi `after`, rồi có lại đúng chỗ |
| 3 | Dời cảnh chưa có bản văn trong nhóm; dời về đúng chỗ cũ | một lời gọi; không lời gọi |
| 4 | Gắn cảnh đầu tiên vào Chương chưa chia cảnh | `before` có đơn vị Chương, `after` có đơn vị cảnh |
| 5 | Đổi thứ tự phần làm phần khác thành phần đầu ở Chương khác | một lời gọi, cảnh đổi Chương |
| 6 | Tách phần thành cảnh mới | một lời gọi, `scenes` có cả hai cảnh; `relocated()` có cảnh mới, từ trống tới Chương 20 |
| 7 | Xóa phần duy nhất có neo | cảnh về chưa có vị trí |
| 8 | Đánh dấu cảnh `cut` | nếu lõi đã có ca dùng đổi `planning_code` thì như Lưu trữ; chưa có thì ghi vào Bàn giao, không thêm ca dùng |
| 9 | Sửa tên, tóm tắt, loại cảnh; thêm phần không neo; gắn neo dàn ý (`Role::Outline`) | không lời gọi |
| 10 | Hai điểm nối, điểm thứ hai trả lỗi | không hàng, sự kiện nào được ghi, kể cả phần điểm nối thứ nhất đã ghi; lỗi trả về là lỗi của điểm nối |
| 11 | Gửi lại cùng `op_id` Lưu trữ cảnh | không lời gọi thứ hai |
| 12 | Gọi hàm cũ, không điểm nối | kết quả như trước; đếm thấy không đọc mạch kể |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/` (tệp mới `scene_change.rs`, một dòng `pub mod` ở `mod.rs`; ngoại lệ làn TL, phiếu cho phép), `crates/lilikan-core/src/modules/m04_tl/` và bộ thử của nó. Không migration, không lệnh Tauri.

## Hợp đồng

- `contracts/scene_change.rs`:
  `SceneChange<'a> { context_id: ContextId, scenes: &'a [Uuid], before: &'a [NarrativeUnit], after: &'a [NarrativeUnit], now: UtcMs }`;
  `trait SceneChangeHook { fn apply(&self, tx: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError>; }`.
  Thêm hàm đọc `relocated() -> Vec<RelocatedScene { scene_id, from: Option<ChapterId>, to: Option<ChapterId> }>` trả các cảnh trong `scenes` có Chương khác nhau giữa `before` và `after`, kèm Chương cũ và mới (trống là chưa có vị trí hoặc không có trong mạch); theo thứ tự `scenes`, bỏ ID lặp. Cảnh trống ở cả hai phía không có trong danh sách: bên nhận cần phân biệt Lưu trữ với gỡ neo thì đọc `before`, `after`.
- M4 có **một** hàm bọc dùng chung: chụp mạch kể, chạy thân, chụp lại, so, gọi điểm nối. Mạch kể đọc bằng `narrative` có sẵn trong `reader.rs`, không đi qua phép kiểm `tl.lin`.
- Thêm biến thể `_with_hooks` cho `move_scene`, `archive_scene`, `restore_scene`; hàm cũ giữ chữ ký và gọi với danh sách rỗng. `move_scene` hiện không nhận giờ: biến thể mới thêm `now: UtcMs`, hàm cũ truyền 0 (không điểm nối nào đọc tới). Các hàm phần cảnh nhận `&Transaction` (`append`, `attach`, `reorder`, `remove`, `split`, `relink`, `unlink`) không thêm tham số: bên gọi bọc chúng bằng hàm chung ở trên, nên hàm này `pub`. Danh sách cảnh tính từ **kết quả** của thân, vì `split` chỉ trả `PartKey`: bên gọi đọc `scene_id` mới từ khóa đó trong cùng giao dịch.
- Kiểu mới không derive `TS`.
- `archive_scene`, `restore_scene` chưa phân biệt lượt gửi lại; so mạch kể trước, sau là đủ cho ca 11.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương.
- **Ngoài miền:** lượt lưu chữ của Doc. Lượt lưu không đổi Chương của cảnh, chỉ có thể đổi thứ tự hai cảnh trong cùng Chương; đọc mạch kể hai lần ở mỗi lượt lưu quá tốn.

## Tiến độ

- [x] Kế hoạch (tự động II không nộp kế hoạch, làm luôn: [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4)
- [x] Ca đỏ theo Bảng ca, bằng điểm nối giả ghi lại lời gọi
- [x] Hợp đồng, hàm bọc, ba biến thể
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt; ca 1–7, 10 đỏ trước khi sửa.
- [x] Bộ thử có sẵn của `m04_tl` đạt, không sửa kỳ vọng.
- [x] `tools/check_boundaries.py` đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #836, duyệt vòng 1 Đạt, CI xanh ở `5ae55cb`, gộp `ef7cc9f` 25/12)

## Không làm

Ghi sự kiện `tl.order_changed` (chưa phần nào đọc); nối điểm báo vào lệnh Tauri (8C-7, 9-7); điểm nhận ở M6, M7.

## Bàn giao

- **Đã đọc** 8/8. Đọc thêm: phần còn lại của `parts.rs`, `splitting.rs`, `issues.rs`, `reader.rs` (hàm sẽ bọc, đổi tầm nhìn); `common/breakpoint/registry.rs` (đếm lượt đọc cho ca 12); `n1_vault/storage/writer.rs` (tìm lý do cách đếm đầu tiên không chạy).
- **Đã xong** Gỡ neo, gắn neo, dời, Lưu trữ, khôi phục, đổi thứ tự, tách hay xóa phần: điểm nối được gọi một lần trong cùng giao dịch, nhận mạch kể trước và sau. Mạch kể không đổi thì không gọi. Điểm nối báo lỗi thì cả thao tác quay lui, kể cả khi bên gọi giữ giao dịch.
  - `contracts/scene_change.rs`: `SceneChange`, `SceneChangeHook`, `RelocatedScene`, `relocated()`.
  - `m04_tl::with_scene_hooks(tx, context_id, now, hooks, body, scenes)`: hàm bọc dùng chung, `pub`. `scenes` là hàm nhận kết quả của `body`, chỉ chạy khi cần báo. Với `parts::remove`, bên gọi giữ ID cảnh trước khi xóa.
  - `move_scene_with_hooks`, `archive_scene_with_hooks`, `restore_scene_with_hooks`.
- **Ca 8** Lõi chưa có ca dùng đổi `planning_code`, nên không thêm và không có bộ thử. Ca dùng sau này chỉ cần bọc bằng `with_scene_hooks`: mạch kể đã bỏ cảnh `cut`.
- **Kiểm** 12 bộ thử ở `m04_tl/tests/scene_change.rs`; `m04_tl` 189/189, không sửa kỳ vọng cũ. fmt, Clippy, `kiem_tra.py`, `kiem_hop_dong.py`, ba `tools/check_*.py` đạt. `cargo test`: lõi 2.039 đạt, `src-tauri` 295 đạt; ba ca `p_c13_round_*` đỏ vì máy phiên chạy bằng root, chạy bằng `nobody` thì đạt. Ô bốn lệnh kiểm chờ CI.
- **Còn mở** Chưa lệnh nào truyền điểm nối (8C-7, 9-7). Điểm nhận ở P-M69, P-M70.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức hay ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.

**Trả lời (chủ dự án 25/12 14:56).** Câu của lượt duyệt #836: chỉ đọc chữ của Chương bị động tới, làm ở [P-M78](P-M78-bao-canh-chi-doc-chuong-bi-dong-toi.md). Từ phiếu đó, `before`, `after` không còn là mạch kể đầy đủ.
