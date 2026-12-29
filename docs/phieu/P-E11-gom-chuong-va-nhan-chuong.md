# P-E11 · Gom Chương vào Quyển và nhãn Chương trên kho thật

- **Tạo lúc** 2026-12-28 14:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển của app thật; [P-E09](P-E09-noi-trang-tien-do.md) (cùng đọc mốc tiến độ, không cùng thư mục).
- **Bản sửa của** Không có. Phần [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md) để lại; lõi ở [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md), [P-A69](P-A69-doc-nhan-moi-chuong-mot-luot.md), [P-A70](P-A70-khoa-trung-sau-hoan-tac-doi.md), màn ở [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md). Viết theo lệnh chủ dự án 28/12 14:26. Sửa 28/12 (TL) theo mô phỏng #997, chủ dự án đồng ý 16:34: giờ lưu của bản cũ do lõi trả, `lib_progress_undo` ở M9, điểm nối mạch kể, các hộp dùng chung cờ mốc.

- **Làn** B · **Bước** Đợt 3 (bước 4) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #997 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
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
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Gom, Hoàn tác, số Chương
- [x] Nhãn, Hoàn tác nhãn
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, kiểm cả thân yêu cầu gửi đi, tải lại trang giữa các bước.
- [x] Gom vào Quyển đã có Chương, Quyển trống, Quyển mới; Truyện có Ngoại truyện và loại không đánh số: số trên màn khớp `chapter_no` đọc lại.
- [x] Hộp đang mở, nơi khác thêm một Chương: không ghi, hiện «Xem trước lại». Nơi khác chỉ đổi tên Chương: ghi được.
- [x] Hết hạn chờ khi lõi **đã** gom xong: bấm lại không tạo Quyển thứ hai.
- [x] Gom xong, dời tiếp một Chương, bấm Hoàn tác: không ghi, có câu báo. Gom xong, đặt tên cho Quyển mới, bấm Hoàn tác: Chương về chỗ cũ, Quyển ở lại.
- [x] Hoàn tác khi Quyển mới đã có ý tưởng hoặc cảnh dự kiến: Quyển ở lại (bắt chỗ quên truyền điểm nối, kiểm ở bộ thử adapter).
- [x] Xong nháp ở bản cũ, viết thêm, chọn lại Xong nháp, Hoàn tác: đúng hàng cũ, đúng ngày cũ.
- [x] Chương chưa có bản lưu; `lib.pub` bật và tắt; kho chỉ đọc; đọc nhãn lỗi.
- [x] 3.000 Chương: mở trang gọi đúng một lượt đọc nhãn; ghi số đo mở hộp Gom.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter. Ca của P-B79, P-E02, P-E08, P-A65, P-A69 đạt; chỉ đổi kỳ vọng ở chỗ «r5», «r7».
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1095 đã duyệt Đạt.
- [ ] **Người kiểm:** gom ba Chương, đặt nhãn, Hoàn tác trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi hộp Dời sang lệnh mới; Lưu trữ, xóa; đích đăng và tab Tiến độ; số chữ và ngày sửa trên dòng Chương; đặt nhãn cho nhiều Chương một lượt.

## Bàn giao

- **Đã đọc:** 22/22. Đọc thêm phần nối ở `structure/`, `library/`, `scope-features.ts`, `sample-commands.ts`.
- **Đã xong:** trang Truyện gom Chương bằng một lượt `lib_chapters_move`, Hoàn tác bằng `lib_chapters_move_undo`. Hai trang có nhãn Chương; Hoàn tác nhãn bằng `lib_progress_undo`. Số xem trước tính theo cách đánh số lõi trả, nên Truyện nhiều loại Chương dời được. Mất phản hồi thì gửi lại nguyên lượt, hoặc đọc lại để biết đã ghi chưa.
- **Ca mới:** `app/tests/live-gather.spec.js`; lõi và adapter ở `src-tauri/src/tests/gather.rs`, `b88.rs`, `chapter_moves.rs`, `chapter_stages.rs`. Không chạy riêng lượt đỏ trên mã cũ vì chưa có nút Gom, nút nhãn; thay vào đó làm hỏng mã mới năm chỗ (gửi lại, so dấu, đọc lại nhãn, đọc lại Hoàn tác, cách đánh số), mỗi chỗ đỏ đúng ca. Cầu mẫu chỉ có một nguồn dữ liệu, nên «nơi khác vừa đổi» giả bằng lỗi và kết quả đọc; luật thật kiểm ở bộ thử lõi.
- **Đổi kỳ vọng ca cũ:** `structure.spec.js` ở «r5», «r7». `live-structure.spec.js`: ca loại đánh số khác nay Dời được, còn mờ khi đọc nhãn lỗi; ca «không có nút nhãn» nay có một nút. `rename.spec.js`: khoảng cách từ bút đo tới nút nhãn.
- **Kiểm:** `cargo fmt`, `clippy`; `cargo test` đạt, trừ ba ca `p_c13_*` chỉ đỏ khi chạy bằng root, chạy bằng người dùng thường đạt. SQLite, hợp đồng, `tools/check_*.py`, ba lệnh `pnpm`, 474 ca Node đạt. Playwright 1.621 ca: 1.612 đạt; tám ca thanh cuộn đạt khi chỉ đúng Chromium có sẵn; ca `rename` đạt sau khi đổi kỳ vọng.
- **Số đo:** 3.000 Chương, 500 ngoài Quyển, cầu mẫu, Chromium: mở hộp Gom 0,65–0,67 giây; mở trang gọi một lượt đọc nhãn.
- **Chỗ lệch bản sao** A21 `1798123671-83e7`: «r5», «r7» thành giờ lưu vì kho không có số bản; dòng «Giữ» chỉ hiện khi có Chương đã đăng đổi số, dòng «Cần xem» ẩn, vì chưa đọc mốc «độc giả biết»; thêm dòng lỗi đọc nhãn. [Ảnh](../../app/tests/screenshots/P-E11) · [Nợ hình](../phat-trien/no-hinh/P-E11.md).
- **Còn mở:** Người kiểm trên Windows.
- **Tiêu hao:** 2 phiên, mỗi phiên quá mốc 150k token; không đo được % hạn mức.

**Câu hỏi cho TL:** Chưa đọc được `lib.pub` thì hai nhãn đăng mờ kèm câu «Đăng và tiến độ ở tab Tiến độ», dù có thể tính năng đang tắt. Có cần câu riêng không?

**Đóng phiếu (TL, 29/12):** PR #1095 đã gộp vào `main` qua PR ghép #1177. TL trả lời: giữ một câu chung khi chưa đọc được tính năng Đăng.
