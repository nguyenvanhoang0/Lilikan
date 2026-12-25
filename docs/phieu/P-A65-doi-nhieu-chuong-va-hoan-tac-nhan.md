# P-A65 · Dời nhiều Chương trong một lượt, hoàn tác được; hoàn tác nhãn Chương

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** `n2_library`; màn dời, gom Chương và nhãn của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md); mô-đun nhận `NarrativeChange` ([P-M69](P-M69-doi-moc-anh-huong-du-kien.md), [P-M70](P-M70-luot-menh-de-mat-canh.md)).
- **Bản sửa của** Không có. Hai việc lõi còn thiếu ở Bàn giao của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md), câu 2 TL đã chốt 24/12 14:18. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #789, chủ dự án đồng ý 08:26: tách dấu của lượt dời khỏi lượt xóa Quyển, kiểm cả cảnh dự kiến và ý tưởng khi bỏ Quyển mới, thứ tự ghi khi trùng mili-giây, chốt kiểu trả về.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N2) · **Mô phỏng** #789 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đã gộp #684, [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) đã gộp #717); **Mở khóa** phiếu nối màn dời, gom Chương (dự kiến)

## Mục lục đọc

**13 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A65`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 279–400 | 279–400 | 458 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/structure.rs` | dòng 24–100 | 24–100 | 223 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 84–140 | 84–140 | 180 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 36–137 | 36–137 | 353 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 34–66 | 34–66 | 135 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 38–85 | 38–85 | 194 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 180–212 | 180–212 | 132 |
| 8 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 104–125 | 104–125 | 133 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–99 | 1–99 | 447 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 52–73 | 52–73 | 131 |
| 11 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 39–53 | 39–53 | 83 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/volume_lifecycle.rs` | dòng 18–60 | 18–60 | 141 |
| 13 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 88–125 | 88–125 | 169 |


## Mục tiêu

**Dời.** Truyện có Chương 32, 33 ngoài Quyển. Tác giả gom cả hai vào «Quyển mới»: một lượt ghi, một Quyển mới, một mục lịch sử. Hoàn tác: hai Chương về đúng chỗ cũ và Quyển mới biến mất.

**Nhãn.** Chương 12 mang Xong nháp ở bản 5, xác nhận ngày 01/12. Tác giả bấm Xong nháp lần nữa ở bản 7 rồi Hoàn tác: nhãn trở lại bản 5 với ngày 01/12.

Hiện mỗi Chương là một lệnh dời riêng, đứt giữa chừng thì còn lại một nửa; hoàn tác nhãn phải xác nhận lại bản cũ nên mất ngày gốc.

## Bất biến

1. **Tất cả hoặc không gì.** Tạo Quyển, mọi bước dời, lịch sử, sự kiện và điểm nối ở một giao dịch.
2. **Các bước chạy lần lượt** như chuỗi `lib_chapter_move`: bước sau thấy kết quả bước trước. Kết quả cuối bằng đúng chuỗi lệnh lẻ.
3. **Không ghi trên bản xem trước đã cũ.** Bên gọi gửi dấu thứ tự kể đọc lúc mở hộp; khác hiện trạng thì `conflict.stale`, không ghi gì. Dấu đổi khi Chương nào của nhánh đổi Quyển, đổi chỗ, thêm, bớt; không đổi khi sửa tên hay nội dung.
4. **Hoàn tác trả đúng hàng.** Mọi Chương đã dời về `volume_id`, `sort_key` cũ. Có Chương nào trong lượt đó đã bị dời tiếp, Lưu trữ hay xóa thì `conflict.state`, không đổi gì. Chương khác được thêm hay dời sau đó không cản.
5. **Quyển mới chỉ bị bỏ khi còn trống.** Sau hoàn tác, Quyển đã có Chương khác, bản thảo, cảnh dự kiến, ý tưởng, tên hay bìa thì giữ lại. N2 không đọc bảng của mô-đun: hỏi qua điểm nối (Hợp đồng).
6. **Dùng lại Quyển trống.** Truyện đã có Quyển trống thì «Quyển mới» dùng Quyển đó như `lib_volume_create`, và hoàn tác không bỏ nó.
7. **Một lời báo cho mô-đun**, sau khi mọi bước đã ghi, nêu đủ các Chương đã dời. Thứ tự kể không đổi thì không báo. Hoàn tác cũng báo một lần.
8. **Hoàn tác nhãn** thu hồi đúng lần xác nhận đó và trả lại đúng hàng mà nó đã thay, giữ `progress_id`, bản và giờ cũ. Không tạo hàng mới. Không có hàng bị thay thì chỉ thu hồi.
9. **Chỉ hoàn tác lần xác nhận còn hiệu lực.** Đã có lần xác nhận mới hơn cùng loại, hoặc đã thu hồi: `conflict.state`.
10. **Gửi lại cùng `op_id`** ở lượt dời và lượt hoàn tác dời cho cùng kết quả, không ghi thêm; nhận ra lượt gửi lại **trước** khi so dấu thứ tự. `undo_progress` không có `op_id`: gọi lần hai trả `conflict.state`.
11. **Không nhận nhầm lượt.** Hoàn tác xóa Quyển, và phép đánh dấu «mục đã dời tiếp» của nó, chỉ xét lượt xóa Quyển; hoàn tác dời chỉ xét lượt dời.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Gom ở Mục tiêu, hoàn tác, mở lại kho giữa các bước | như Mục tiêu; một hàng `structure_ops` mỗi lượt |
| 2 | Năm Chương xen kẽ dời vào giữa Quyển 1 | bằng năm lệnh lẻ, kể cả số Chương |
| 3 | Bước 3 trong 5 có Chương không thuộc nhánh | `notfound.object`; hai bước đầu không ghi, không có Quyển mới |
| 4 | Dấu cũ vì có Chương vừa thêm; dấu cũ vì chỉ đổi tên | `conflict.stale`; ghi được |
| 5 | Dời xong, dời tiếp một Chương trong nhóm, hoàn tác lượt đầu | `conflict.state` |
| 6 | Dời xong, thêm một Chương khác vào Quyển mới, hoàn tác | hai Chương về chỗ cũ, Quyển mới ở lại |
| 7 | Quyển mới đã được đặt tên, hoàn tác | như ca 6 |
| 8 | Truyện có sẵn Quyển trống | dùng Quyển đó; hoàn tác thì nó còn |
| 9 | Đổi Quyển mà không đổi thứ tự kể | không báo mô-đun; lịch sử vẫn có |
| 10 | Điểm nối trả lỗi | không gì được ghi |
| 11 | Dời Chương đang Lưu trữ; hai lần cùng một Chương trong một lượt; `moves` trống | lỗi như `lib_chapter_move`; `input.invalid` cho hai ca sau |
| 12 | Hoàn tác chính lượt hoàn tác | `conflict.state` |
| 13 | Hoàn tác xóa Quyển (đã có) trước đó còn chờ, rồi dời Chương của nó theo nhóm | giống dời lẻ: hoàn tác xóa Quyển không kéo Chương về |
| 14 | Nhãn ở Mục tiêu | hàng 01/12 hiện hành, đúng ID cũ |
| 15 | Xác nhận lần đầu rồi hoàn tác | không còn mốc loại đó |
| 16 | Xác nhận hai lần, hoàn tác lần đầu | `conflict.state` |
| 17 | Đang có Đã biên tập, bấm Xong nháp ở bản mới, hoàn tác | Đã biên tập không bị đụng tới, vẫn là mốc xác nhận gần nhất |
| 18 | Gửi lại lượt dời, lượt hoàn tác cùng `op_id`, kể cả khi dấu nay đã khác; cùng `op_id` khác nội dung | kết quả cũ; `conflict.state` |
| 19 | Dời xong, thêm cảnh dự kiến hoặc ý tưởng vào Quyển mới, hoàn tác | hai Chương về chỗ cũ, Quyển mới và mục đó ở lại |
| 20 | Hoàn tác dời làm Quyển mới biến mất, rồi gọi `undo_volume_delete` với mã lượt đó; xóa Quyển rồi gọi `undo_move_chapters` với mã lượt xóa | cả hai `conflict.state`, không ghi |
| 21 | Hai lượt hoàn tác khác `op_id` cho cùng một lượt dời | lượt sau `conflict.state` |
| 22 | Ba lần xác nhận nhãn cùng một mili-giây, hoàn tác lần thứ ba | hàng thứ hai hiện hành, không phải hàng thứ nhất |
| 23 | `undo_progress` với ID lạ; với hàng đã thu hồi | `notfound.object`; `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử của nó; `m04_tl/volume_lifecycle.rs`, `m01_idea/placement.rs`: **chỉ** hiện thực hàm mới của điểm nối Quyển (ngoài làn A, phiếu cho phép, ghi lý do trong PR). Không migration, không lệnh Tauri, không đổi Res đang có.

## Hợp đồng

- `narrative_stamp(conn, context) -> Result<String, AppError>`: dấu của Bất biến 3, SHA-256 (thư viện `sha2` đã có) của dãy `(chapter_id, volume_id, sort_key)` theo thứ tự kể; ghi độ dài trước mỗi trường để hai dãy khác nhau không ra cùng chuỗi.
- `move_chapters(vault, MoveChapters { op_id, story_id, context_id, stamp, volume: Existing(id) | New | None, moves: [(chapter, before)] }, now, hooks) -> { volume_id, volume_created }`; `undo_move_chapters(vault, op_id, move_op_id, now, hooks, volume_hooks) -> Result<(), AppError>`.
- **Quyển mới còn trống không:** `VolumeLifecycleHook` thêm hàm có mặc định `fn holds_items(&self, tx, volume_id) -> Result<bool, AppError>` trả `false`; M4 trả `true` khi còn cảnh trỏ Quyển, M1 khi còn ý tưởng. Chỉ hoàn tác dùng hàm này; dùng lại Quyển trống (Bất biến 6) giữ đúng cách của `lib_volume_create`.
- **«Đã dời tiếp»** (Bất biến 4): so `volume_id`, `sort_key` và trạng thái hiện tại với `after` của lượt dời. Chương dời đi rồi dời về đúng khóa cũ coi như chưa dời.
- `op_kind`: `gather` khi có Quyển mới, `group_move` khi không; hoàn tác ghi `group_move` kèm `undo_of_op_id`. `undo_volume_delete` nhận lượt xóa Quyển cũng bằng `group_move`: để hai bên không nhận nhầm lượt của nhau, hàng đầu (`item_no = 0`) của lượt dời là Chương, của lượt xóa là Quyển; `volume_undo.rs` và `invalidate_volume_undo_placement` thêm điều kiện này và `undo_of_op_id IS NULL`. Hàng ghi việc bỏ Quyển mới đứng sau các Chương.
- `NarrativeKind::Moved(ChapterId)` đổi thành `Moved(Vec<ChapterId>)`; theo thứ tự kể **sau** khi dời; hiện chỉ bộ thử của N2 dùng. `lib_chapter_move` báo danh sách một phần tử.
- `undo_progress(tx, progress_id, now)` ở `progress.rs`. Hàng bị thay nhận ra bằng `revoked_utc_ms` trùng `confirmed_utc_ms` của lần xác nhận, cùng Chương, nhánh, ngôn ngữ, loại; có nhiều hàng như vậy thì lấy hàng ghi ngay trước lần xác nhận (`rowid` lớn nhất còn nhỏ hơn). Với `ready`, `published`, lệnh gọi hàm này sau phép kiểm của M9 như `lib_progress_revoke`; phiếu này không chạm M9.
- Lệnh `lib_chapters_move`, `lib_chapters_move_undo`, `lib_progress_undo` do TL thêm vào danh mục khi viết phiếu nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương, tới 500 Chương một lượt.
- **Ngoài miền:** dời sang Truyện hay nhánh khác; hoàn tác nhiều cấp; hai cửa sổ cùng dời; thu hồi tay và xác nhận lại trong cùng một mili-giây.

## Tiến độ

- [x] Kế hoạch: không nộp riêng, theo lam-tu-dong.md mục 4 điểm 2
- [x] Ca đỏ theo Bảng ca
- [x] Dời nhóm và hoàn tác
- [x] Hoàn tác nhãn, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai mươi ba ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (trừ ca 13). (đủ bộ thử ở thân PR #855, người duyệt đối chiếu từng dòng)
- [x] Ca ngẫu nhiên: 200 lượt dời nhóm bằng chuỗi lệnh lẻ, rồi hoàn tác ngược về trạng thái đầu. (`random_groups_equal_single_moves_and_undo_to_the_start`)
- [x] 500 Chương trong Truyện 3.000 Chương: người làm đo và ghi thời gian ở Bàn giao. (0,84 giây dời, 0,41 giây hoàn tác, bản debug)
- [x] Bộ thử cũ của `n2_library` đạt; chỉ đổi kỳ vọng `Moved`. (người duyệt chạy lại, đạt)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #855, duyệt vòng 1 Đạt, CI xanh ở `737dde6`, gộp `99c02bf` 25/12)

## Không làm

Lệnh Tauri và giao diện; gỡ dần `lib_chapter_move`; đổi cách đánh số.

## Bàn giao

- **Đã đọc:** 13/13. Đọc thêm `n1_vault/archive.rs` (bỏ Quyển trống), `n2_library/storage.rs` (khóa thứ tự, kiểm Quyển), `progress_commands.rs`, vì phải gọi hoặc giữ khớp các hàm đó.
- **Đã xong:** `move_chapters`, `undo_move_chapters`, `narrative_stamp` ở `n2_library/chapter_moves.rs`; `undo_progress` ở `progress.rs`; `holds_items` ở điểm nối Quyển, M1 và M4 hiện thực. `lib_chapter_move` dùng chung phần đặt Chương và ghi lịch sử với lượt nhóm, nên kết quả hai đường bằng nhau.
- **Cách ghi:** các Chương được dời đứng đầu lượt và là hàng duy nhất có `neighbors`; hàng đầu có thêm `request`, mã băm nội dung lượt (không gồm dấu) để nhận ra gửi lại. Quyển mới mang ID bằng `op_id`, như `lib_volume_create`. `gather` chỉ khi tạo Quyển thật; dùng lại Quyển trống ghi `group_move`.
- **Sửa kề bên:** `lib_volume_delete` gửi với mã của lượt hoàn tác dời nay trả `conflict.state`; không có điều kiện này thì nó báo đã xóa xong (Bất biến 11).
- **Đo:** dời 500 trong 3.000 Chương 0,84 giây, hoàn tác 0,41 giây (bản debug, Linux; ca `moves_500_of_3000_chapters`, chạy bằng `--ignored --nocapture`).
- **Kiểm:** kết quả ở thân PR.
- **Còn mở:** phiếu nối màn (ba lệnh `lib_chapters_move`, `lib_chapters_move_undo`, `lib_progress_undo`). Bên gọi phải truyền điểm nối Quyển của M1 và M4 vào `undo_move_chapters`. PR #825 cũng sửa `volume.rs`, `volume_undo.rs`: PR gộp sau lấy `main`.
- **Tiêu hao:** một phiên; phiên tự động không đọc được % hạn mức.

**Câu hỏi cho chủ dự án:**

1. Quyển cũ của Chương đã bị xóa hay Lưu trữ sau lượt dời thì hoàn tác làm gì? Phiếu chưa nói. Đã chọn `conflict.state`, không đổi gì; người dùng hoàn tác việc xóa Quyển trước rồi hoàn tác dời.
2. Sau lượt dời, một Chương khác chen vào đúng khe cũ có thể nhận đúng khóa cũ của Chương đã dời. Hoàn tác vẫn trả đúng khóa cũ như Bất biến 4, nên hai Chương trùng khóa và thứ tự giữa chúng theo ID. Có cần tách khóa của hai Chương trong ca này không?

**Trả lời (chủ dự án 25/12 14:56).** Câu 1: giữ `conflict.state`; tác giả hoàn tác việc xóa hay Lưu trữ Quyển trước. Câu 2: cấp khóa mới khi khóa cũ đã có Chương khác giữ, làm ở [P-A70](P-A70-khoa-trung-sau-hoan-tac-doi.md).
