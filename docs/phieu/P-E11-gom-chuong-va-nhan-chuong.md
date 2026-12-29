# P-E11 · Gom Chương vào Quyển và nhãn Chương trên kho thật

- **Tạo lúc** 2026-12-28 14:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển của app thật; [P-E09](P-E09-noi-trang-tien-do.md) (cùng đọc mốc tiến độ, không cùng thư mục).
- **Bản sửa của** Không có. Phần [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md) để lại; lõi ở [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md), [P-A69](P-A69-doc-nhan-moi-chuong-mot-luot.md), [P-A70](P-A70-khoa-trung-sau-hoan-tac-doi.md), màn ở [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md). Viết theo lệnh chủ dự án 28/12 14:26. Sửa 28/12 (TL) theo mô phỏng #997, chủ dự án đồng ý 16:34: giờ lưu của bản cũ do lõi trả, `lib_progress_undo` ở M9, điểm nối mạch kể, các hộp dùng chung cờ mốc.

- **Làn** B · **Bước** Đợt 3 (bước 4) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #997 đã duyệt 28/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E02](P-E02-tao-quyen-va-doi-chuong-that.md), [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md), [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md), [P-A69](P-A69-doc-nhan-moi-chuong-mot-luot.md), [P-A70](P-A70-khoa-trung-sau-hoan-tac-doi.md), [P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md), [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**22 mục · khoảng 5.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E11`; không mở cả tệp. Đọc đủ 22/22 mục trước khi sửa, ghi "Đã đọc 22/22" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 34–140 | 34–140 | 337 |
| 2 | `app/src/lib/features/structure/live-moves.ts` | dòng 1–60 | 1–60 | 274 |
| 3 | `app/src/lib/features/structure/live-moves.ts` | dòng 78–160 | 78–160 | 397 |
| 4 | `app/src/lib/features/structure/ChapterPanel.svelte` | dòng 36–70 | 36–70 | 158 |
| 5 | `app/src/lib/features/structure/GatherDialog.svelte` | dòng 15–75 | 15–75 | 208 |
| 6 | `app/src/lib/features/structure/stages.ts` | dòng 1–122 | 1–122 | 555 |
| 7 | `app/src/lib/features/structure/structure.ts` | dòng 8–95 | 8–95 | 474 |
| 8 | `app/src/lib/features/structure/StageButton.svelte` | dòng 9–60 | 9–60 | 161 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 36–152 | 36–152 | 478 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 152–178 | 152–178 | 178 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 28–75 | 28–75 | 217 |
| 12 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 86–130 | 86–130 | 264 |
| 13 | `src-tauri/src/library.rs` | dòng 60–100 | 60–100 | 86 |
| 14 | `src-tauri/src/library.rs` | dòng 412–441 | 412–441 | 75 |
| 15 | `docs/phieu/P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md` | dòng 38–52 | 38–52 | 373 |
| 16 | `app/src/lib/features/library/StoryPage.svelte` | dòng 98–140 | 98–140 | 220 |
| 17 | `crates/lilikan-core/src/modules/m09_pub/progress.rs` | dòng 42–130 | 42–130 | 293 |
| 18 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 84–92 | 84–92 | 42 |
| 19 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 254–288 | 254–288 | 135 |
| 20 | `app/src/lib/features/structure/ChapterRows.svelte` | dòng 280–300 | 280–300 | 40 |
| 21 | `app/src/lib/features/structure/ChapterPanel.svelte` | dòng 155–205 | 155–205 | 147 |
| 22 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 141–220 | 141–220 | 263 |

## Mục tiêu

Trong app thật, «Mùa gió chướng» có ba Chương ngoài Quyển. Tác giả bấm «Gom vào Quyển…», chọn cả ba, chọn «+ Quyển mới…», xem trước rồi bấm Gom: một Quyển mới có đủ ba Chương, thông báo có Hoàn tác. Bấm Hoàn tác thì ba Chương về chỗ cũ và Quyển mới mất. Ở trang Quyển 1, bấm nhãn của Chương 3, chọn «Xong nháp»: nhãn đổi ngay, Hoàn tác trả nhãn và ngày cũ. Đóng mở app, mọi thứ ở đúng chỗ.

## Phạm vi sửa

`app/src/lib/features/structure/`, `app/src/lib/features/library/` (`StoryPage.svelte`, `VolumePage.svelte`, `library-adapter.ts`), `app/src/app/App.svelte` (chỗ ghép), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `crates/lilikan-core/src/foundation/n2_library/` (kiểu yêu cầu, trả lời cho lệnh, trường `stamp`, giờ lưu của mốc) và bộ thử, `crates/lilikan-core/src/modules/m09_pub/progress.rs` và bộ thử (`lib_progress_undo`), `app/src/lib/i18n/vi.json`, `src-tauri/src/library.rs`, `main.rs`, bộ thử adapter; kiểu và lệnh TS sinh lại; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** bốn dòng lệnh ở Hợp đồng và mô tả của `lib_chapter_list` thêm `stamp` (phiếu cho phép). Không migration, không đổi luật dời hay luật xác nhận của lõi.

[P-E09](P-E09-noi-trang-tien-do.md), [P-E10](P-E10-noi-man-can-xu-ly.md), [P-E12](P-E12-thuat-ngu-ban-dich.md) cũng sửa trang Truyện: bên gộp sau lấy `main`.

## Hợp đồng

**Bốn lệnh mới**, gọi thẳng ca dùng lõi:

- `lib_chapters_move` (`mutation`) → `move_chapters`: `Req { op_id, story_id, context_id, stamp, volume, moves }`, `volume` là `{ kind: "existing", volume_id }`, `{ kind: "new" }` hoặc `{ kind: "none" }`; `Res { volume_id | null, volume_created }`.
- `lib_chapters_move_undo` (`mutation`) → `undo_move_chapters`: `Req { op_id, move_op_id }`. Truyền **cùng** danh sách điểm nối Quyển với `lib_volume_delete`: gom thành một hằng dùng chung. Điểm nối mạch kể (`NarrativeChangeHook`) của cả hai lệnh dời: truyền đúng như `lib_chapter_move` hiện nay.
- `lib_chapter_stages_get` (`query`) → `story_chapter_stages`. `ProgressRow` thêm `revision_saved_utc_ms`: giờ lưu của bản mà nhãn gắn vào, trống khi bản đó không còn. `lib_progress_get` cũng có trường này, vì hai lệnh phải trả cùng nội dung.
- `lib_progress_undo` (`mutation`) → `undo_progress`: `Req { progress_id }`. Không có `op_id`: `progress_id` chỉ đúng một lượt (ngoại lệ có chủ ý). Mốc của lần đăng đang có dữ liệu thì áp cùng phép kiểm, cùng thứ tự với `lib_progress_revoke`; `check_untargeted` là hàm riêng của M9 nên ca dùng của lệnh đặt ở `m09_pub/progress.rs`.
- `lib_chapter_list` trả thêm `stamp` khi hỏi cả Truyện, đọc cùng giao dịch với danh sách; hỏi một Quyển hoặc Chương ngoài Quyển thì trống.

**Gom**

- Nút «Gom vào Quyển…» ở khối Chương ngoài Quyển của trang Truyện, chỉ hiện khi có Chương ngoài Quyển. Dùng `GatherDialog` có sẵn. Kho chỉ đọc thì mờ.
- Ghi bằng **một** lượt `lib_chapters_move`, kể cả «+ Quyển mới…»; không ghép từ `lib_volume_create`. `stamp` là dấu của danh sách mà hộp đang cho xem.
- `conflict.stale`: không ghi, hộp hiện «Xem trước lại» với danh sách mới. Lỗi khác: hộp ở lại, giữ lựa chọn, nút bấm lại được.
- Hết hạn chờ: bấm lại gửi cùng `op_id` và cùng nội dung. Đổi lựa chọn thì `op_id` mới, sau khi đọc lại để biết lượt trước đã ghi chưa.
- Hoàn tác gọi `lib_chapters_move_undo` với một `op_id` giữ nguyên qua các lần gửi lại. `conflict.state` thì báo «Vị trí kể đã đổi, không hoàn tác được».
- Lõi mở lại Quyển trống có sẵn (`volume_created = false` khi chọn Quyển mới): thông báo nêu tên hay số của Quyển đó, không nói đã tạo.

**Số Chương**

- `kinds` nay có từ `lib_chapter_stages_get`, nên bỏ giới hạn «chỉ dời khi mọi Chương cùng loại» trong `LiveChapters.svelte`. Số tính trước phải khớp `chapter_no` lõi trả sau khi ghi, cho cả ba cách đánh số.
- Dòng «Giữ · Chương đã đăng…» hiện khi có mốc Đã đăng. Dòng «Cần xem» vẫn ẩn, vì chưa đọc mốc «độc giả biết»: tách cờ `marks_read` làm hai, sửa ở cả ba hộp cùng dùng `MovePreview` (Gom, Dời, Thứ tự).

**Nhãn**

- Truyền `onstage` cho danh sách ở cả hai trang. Chương đọc `stages`, `latest_revision_id` theo `chapter_id`; trường thiếu thì coi là chưa có bản lưu.
- **Không có số bản** ở kho: chỗ màn mẫu ghi «r5», «r7» thì ghi giờ lưu: bản mới nhất theo `latest_saved_utc_ms`, bản cũ theo `revision_saved_utc_ms`; bản cũ không còn thì ghi «Xong nháp ở bản cũ hơn», không lấy ngày đặt nhãn thay giờ lưu. Kiểu `SavedRevision` đổi theo, bản mẫu đổi cùng (ghi Chỗ lệch).
- Đặt nhãn: `lib_progress_confirm`, `op_id` là ID mốc. Hai nhãn đăng theo `lib.pub` đọc bằng `scope-features.ts`, ở trang Quyển thì theo phạm vi Quyển như lõi: bật thì mờ như màn mẫu, tắt thì đặt được.
- **Hoàn tác** gọi `lib_progress_undo`; thôi dùng `undoStage` ghép hai lượt xác nhận ở app thật. Chờ quá hạn thì đọc lại nhãn: đã về như trước là xong. Đã có lần xác nhận mới hơn (`conflict.state`) thì báo «Nhãn đã đổi, không hoàn tác được» và đọc lại.
- Chữ đang gõ chưa lưu không tính: nhãn gắn vào bản lưu mới nhất lõi biết. Trả về từ Soạn thảo thì trang đọc lại.
- Đọc lại sau mỗi lượt ghi, giữ cuộn và focus như P-E02. Lỗi đọc nhãn không làm mất danh sách Chương: hiện danh sách không có nút nhãn, kèm dòng lỗi có Thử lại.

## Thiết kế

`docs/thiet-ke/bang/A21-Cau-truc-Truyen.dc.html` mục 1 và 2, đã dựng ở [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md). Không vẽ mới.

## Miền hỗ trợ

- Trong miền: Truyện 3.000 Chương, 100 Quyển, gom tới 500 Chương một lượt; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: nhánh phụ; nhãn cho bản dịch; gom Chương đang nằm trong Quyển khác (dùng Dời).

## Tiến độ

- [x] Bốn lệnh, `stamp`, bộ thử lõi và adapter
- [ ] Ca đỏ của giao diện trên cầu mẫu
- [ ] Gom, Hoàn tác, số Chương
- [ ] Nhãn, Hoàn tác nhãn
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, kiểm cả thân yêu cầu gửi đi, tải lại trang giữa các bước.
- [ ] Gom vào Quyển đã có Chương, Quyển trống, Quyển mới; Truyện có Ngoại truyện và loại không đánh số: số trên màn khớp `chapter_no` đọc lại.
- [ ] Hộp đang mở, nơi khác thêm một Chương: không ghi, hiện «Xem trước lại». Nơi khác chỉ đổi tên Chương: ghi được.
- [ ] Hết hạn chờ khi lõi **đã** gom xong: bấm lại không tạo Quyển thứ hai.
- [ ] Gom xong, dời tiếp một Chương, bấm Hoàn tác: không ghi, có câu báo. Gom xong, đặt tên cho Quyển mới, bấm Hoàn tác: Chương về chỗ cũ, Quyển ở lại.
- [ ] Hoàn tác khi Quyển mới đã có ý tưởng hoặc cảnh dự kiến: Quyển ở lại (bắt chỗ quên truyền điểm nối, kiểm ở bộ thử adapter).
- [ ] Xong nháp ở bản cũ, viết thêm, chọn lại Xong nháp, Hoàn tác: đúng hàng cũ, đúng ngày cũ.
- [ ] Chương chưa có bản lưu; `lib.pub` bật và tắt; kho chỉ đọc; đọc nhãn lỗi.
- [ ] 3.000 Chương: mở trang gọi đúng một lượt đọc nhãn; ghi số đo mở hộp Gom.
- [ ] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter. Ca của P-B79, P-E02, P-E08, P-A65, P-A69 đạt; chỉ đổi kỳ vọng ở chỗ «r5», «r7».
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** gom ba Chương, đặt nhãn, Hoàn tác trên Windows.

## Không làm

Đổi hộp Dời sang lệnh mới; Lưu trữ, xóa; đích đăng và tab Tiến độ; số chữ và ngày sửa trên dòng Chương; đặt nhãn cho nhiều Chương một lượt.

## Bàn giao

**Dừng giữa chừng (29/12), phần giao diện chưa viết.** Phiên đầu chạm mốc 150k token sau phần lõi; phiếu giữ `dang_lam`, PR nháp.

- **Đã đọc:** 22/22. Đọc thêm trong `structure/`: `MoveSteps`, `MovePreview`, `labels`, `sample`, `StoryStructure`, `undo-toast`; `library/`: `story-reader`, `chapter-block`, `library-adapter`; `scope-features.ts`, `sample-commands.ts` (nơi sẽ nối).
- **Đã xong:** `lib_chapters_move`, `lib_chapters_move_undo`, `lib_chapter_stages_get`, `lib_progress_undo` (ở M9, chung phép kiểm với `lib_progress_revoke`); `lib_chapter_list` có `stamp` khi hỏi cả Truyện; `ProgressRow` có `revision_saved_utc_ms`; điểm nối Quyển gom thành `VOLUME_HOOKS`; kiểu và lệnh TS sinh lại. Lệnh mẫu mới chỉ thêm `stamp`; bốn lệnh mới chưa có ở `WritingCommands` và cầu mẫu.
- **Ca mới:** `src-tauri/src/tests/gather.rs` (mỗi lệnh một ca được, một ca lỗi; Hoàn tác giữ Quyển đã có ý tưởng hoặc cảnh: đỏ khi truyền danh sách điểm nối trống), `b88.rs` của M9, `chapter_moves.rs`, `chapter_stages.rs`.
- **Kiểm:** `cargo fmt`, `clippy`, `cargo test` xanh, trừ ba ca `p_c13_round_*` chỉ đỏ khi chạy bằng root (root bỏ qua quyền tệp), chạy bằng người dùng thường thì đạt; SQLite, hợp đồng, `tools/check_*.py`; ba lệnh `pnpm`, 373 ca Node, 174 ca Playwright của cấu trúc, Thư viện, bản thảo. Chưa chạy các ca Playwright khác.
- **Còn mở:** ba ô Tiến độ còn lại, ảnh chụp, tệp nợ hình, số đo mở hộp Gom. Cách nối đã tính sẵn ở bình luận PR #1095.
- **Môi trường:** mạng của phiên chặn `cdn.playwright.dev` nên `setup_env.sh` dừng ở bước tải Chromium; chạy Playwright bằng Chromium có sẵn `/opt/pw-browsers/chromium`.
- **Tiêu hao:** 1 phiên; ngữ cảnh ước quá 150k token, không đo được % hạn mức.

**Câu hỏi cho TL:** Ca P-E02 «chapters the core numbers in another way…» đòi Dời bị mờ khi có loại đánh số khác. Phiếu bỏ giới hạn đó nhưng cũng ghi chỉ đổi kỳ vọng ở «r5», «r7». Đề xuất: đổi ca này thành Dời được, và giữ mờ khi đọc nhãn lỗi vì lúc đó không biết cách đánh số.
