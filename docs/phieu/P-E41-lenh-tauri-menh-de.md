# P-E41 · Lệnh Tauri của Mệnh đề

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Mệnh đề.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Điểm nối chuyển sang [P-A84](P-A84-diem-noi-chung-cua-lenh.md) 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 5. Vòng 2 [#1090](https://github.com/nguyenvanhoang0/Lilikan/pull/1090): TL chốt nốt. Mô phỏng [#1172](https://github.com/nguyenvanhoang0/Lilikan/pull/1172), câu 2 đến 5 (TL 29/12). Mô phỏng [#1203](https://github.com/nguyenvanhoang0/Lilikan/pull/1203), câu 2, 3, 5 (TL 29/12). Chủ dự án chốt 29/12 19:11: giữ ghi chú của mệnh đề ([P-K16](P-K16-ghi-chu-cua-menh-de.md)). TL sửa 30/12 theo [đối chiếu mục đích 3:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0314-menh-de.md), MD-73, MD-75, MD-79. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 7.

- **Làn** B · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1090 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M91](P-M91-dong-menh-de-va-goi-y-dong.md), [P-M40](P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md), [P-M41](P-M41-menh-de-luot.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md) đã gộp) ([P-M86](P-M86-codec-goi-menh-de.md) đã gộp #1183) ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp #1226) ([P-G09](P-G09-mot-canh-nhieu-viec-cua-menh-de.md) đã gộp #1498); **Mở khóa** [P-E42](P-E42-noi-man-menh-de.md), [P-E51](P-E51-nen-tren-man-menh-de.md)

## Mục lục đọc

**9 mục · khoảng 4.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E41`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–110 | 1–110 | 257 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 131–479 | 131–479 | 1.243 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 422–600 | 422–600 | 921 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 1–160 | 1–160 | 631 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 391–639 | 391–639 | 1.070 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 324–401 | 324–401 | 192 |
| 7 | `src-tauri/src/library.rs` | dòng 258–323 | 258–323 | 201 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/validation.rs` | dòng 1–75 | 1–75 | 223 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 247–286 | 247–286 | 157 |

## Mục tiêu

Cửa sổ thật tạo «Ai làm vỡ chậu cây?», thêm lượt chứng kiến và lượt nói, đọc bảng câu trả lời, xem gợi ý đóng, đóng rồi mở lại.

## Phạm vi sửa

`src-tauri/src/proposition.rs` (mới), `main.rs`; `library.rs` (chỉ nguồn tên ở Hợp đồng); bộ thử adapter; `crates/lilikan-core/src/modules/m06_prop/` thêm kiểu Req, Res, hàm tạo trọn bộ, hàm xóa lượt, đặt tập đáp án cuối, phần đọc người nói và lượt gần nhất, nguồn tên; sửa `restore_closing` như Hợp đồng; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo** (`prop_create`, `prop_answer_add`, `prop_turn_create`): gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Lệnh **đặt giá trị** (câu hỏi, cờ, vai, đóng, mở): áp lại cùng giá trị là thành công, theo MHT-06; không dựng sổ biên nhận. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Mệnh đề: `prop_list`, `prop_get`, `prop_create` (nhận `note`; lượt đầu nhận `quote`), `prop_question_set`, `prop_note_set` ([P-K16](P-K16-ghi-chu-cua-menh-de.md); `prop_get` trả `note`), `prop_archive`, `prop_restore`.
- Đáp án và người: `prop_answer_add`, `prop_answer_revise`, `prop_answer_final_set`, `prop_answer_remove` (hàm lõi mới: chỉ bỏ khi không lượt nào, kể cả lượt tắt và ngụ ý từ mệnh đề khác, đang dùng; đang dùng thì `conflict.state`; gửi lại là thành công), `prop_participant_add`, `prop_participant_remove`.
- Lượt: `prop_turn_list`, `prop_turn_create`, `prop_turn_update`, `prop_turn_remove` (hàm lõi mới: xóa hẳn lượt và người trong lượt, đóng việc mất cảnh của nó; gửi lại là thành công), `prop_turn_restore` (hàm lõi mới, chỉ để Hoàn tác: `prop_turn_remove` trả **trọn** lượt đã xóa, lệnh này đặt lại nguyên hàng gồm cờ tắt, phiên bản đáp án, mất cảnh và người trong lượt; cùng ID cũ; chỗ đó có việc khác vẫn đặt lại được, theo `sort` cũ), `prop_turn_hidden_set`, `prop_orphan_hidden_set`, `prop_turn_order_set` (thứ tự các việc trong một chỗ, nhận cả danh sách ID). Lệnh tạo, sửa lượt nhận `quote`; mỗi cảnh, Chương nhận nhiều việc ([P-G09](P-G09-mot-canh-nhieu-viec-cua-menh-de.md)).
- Bảng và điểm đóng: `prop_table_get`, `prop_closing_get`, `prop_close`, `prop_reopen`, `prop_closing_keep`, `prop_closing_restore` (Hoàn tác, theo `restore_closing` của P-M91). `prop_close` mang `at`, `kind`, `options`; gợi ý đóng là lệnh đọc riêng `prop_closing_suggest { proposition_id, place, count_reader, count_lucky }`, gọi `suggest_closing`; `prop_closing_get` ở mệnh đề đang mở thì trả trống, để màn đọc được trạng thái **trước** khi đóng.
- **Hoàn tác đóng, mở, giữ đóng:** màn giữ trạng thái đọc được **trước** thao tác làm `previous`; `Res` trả trạng thái **sau** thao tác để làm `seen`. Không dùng «trước đó» của lượt gửi lại: đóng lại y hệt thì lõi trả bản ghi đang có, hoàn tác theo nó báo thành công mà mệnh đề vẫn đóng. Gửi lại chính lượt Hoàn tác: cho sửa `restore_closing`, hiện trạng đã bằng `previous` thì coi là xong, không `conflict.state`.
- Lệnh đọc dùng đường đọc có giao dịch của [P-A84](P-A84-diem-noi-chung-cua-lenh.md), không mượn đường ghi.
- `prop_answer_add` nhận **một trong hai**: chữ, hoặc `profile_id` (gọi `add_profile_answer`); gửi cả hai hoặc không gửi: `input.invalid`.
- `prop_answer_final_set` nhận **cả tập** đáp án cuối, đổi trong một giao dịch: đặt từng cờ thì đổi A sang B là hai lượt ghi rời.
- **`prop_list` nhận chỗ tính** `at` (một cảnh hoặc Chương; trống là cuối truyện): dấu của từng người và phép lọc «biết đúng», «tin sai» tính tại đó bằng `answers_at` (P-M92), theo A1.2 #50 «tính tại cảnh đang xem».
- `prop_list` trả thêm người tham gia, **mọi người có trong lượt** (gồm người nhận), riêng người nói, số lượt, các Chương có lượt và lượt gần nhất của mỗi mệnh đề. Mạch kể đọc một lần cho cả danh sách, không gọi `list_turns` từng mệnh đề. Lọc «biết đúng», «tin sai» ở [P-K10](P-K10-loc-menh-de-theo-nguoi-biet.md); phiếu đó đã gộp thì `Req` của `prop_list` mang luôn `standing`.
- **Tên mệnh đề** ở Cần xử lý và Lưu trữ: thêm một nguồn tên theo khuôn `IdeaReviewNames`.
- **Điểm nối của mô-đun:** [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã nối `PropositionPlaces` vào mọi lệnh dời, Lưu trữ, khôi phục và vào lượt xét lại sau khi nhập. Phiếu này chỉ thêm ca thử qua IPC. Không sửa N2, M4.
- Tạo mệnh đề kèm đáp án, người tham gia và lượt đầu trong **một** lệnh, một giao dịch: lõi có thêm một hàm tạo trọn bộ, tách phần làm việc trong giao dịch của `create_proposition` và `create_turn` (nay mỗi hàm tự mở giao dịch); hai hàm cũ giữ chữ ký và hành vi. Đáp án gửi lên là `{ text hoặc profile_id, is_final }`, người là `{ profile_id, role }`. Lượt đầu trỏ đáp án bằng **số thứ tự** trong danh sách gửi lên, vì ID đáp án do lõi sinh. Hàm tạo trọn bộ suy ID đáp án bằng UUID v5 của `op_id` và số thứ tự, và ghi `created_utc_ms` của đáp án thứ n là `now + n`, để gửi lại vẫn trỏ đúng và đáp án hiện đúng thứ tự tác giả gõ; `create_proposition` cũ giữ nguyên. `Req` mang thêm ID riêng cho lượt, không trùng ID mệnh đề. Trùng câu hỏi: `conflict.state`, ID mệnh đề đã có ở `detail`, để màn mở mệnh đề đó.
- **Thứ tự khi tắt Timeline** (duyệt [#1498](https://github.com/nguyenvanhoang0/Lilikan/pull/1498), TL chốt 31/12): `reorder_turns` gán lại đúng các số mà chỗ đó đang giữ, chỉ cấp số mới khi trùng; `last_sort` lấy số lớn nhất của cả Chương khi không có thứ tự cảnh. Ca: ba việc ở 20.1, ba việc ở 20.2, tắt Timeline, đổi thứ tự ở 20.2 thì 20.1 vẫn đứng trước. Phiếu cho phép sửa `m06_prop/turns.rs` và dòng M6 ở tài liệu 11.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.000 mệnh đề, 200 lượt.
- **Ngoài miền:** nhập hàng loạt.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Đổi đáp án cuối từ A sang B trong một lượt; lỗi thì A vẫn là đáp án cuối. Xóa lượt mất cảnh: việc ở Cần xử lý đóng.
- [x] Gửi lại lượt tạo trọn bộ có ba đáp án và lượt đầu: cùng kết quả, đáp án đúng thứ tự gõ.
- [x] `prop_list` 1.000 mệnh đề: đọc mạch kể một lần, ghi thời gian.
- [x] Đọc danh sách, bảng, điểm đóng ở kho chỉ đọc.
- [x] Đóng, mất kết quả, gửi lại, rồi Hoàn tác: mệnh đề mở lại thật. Gửi lại từng lệnh mở lại, giữ đóng, Hoàn tác: cùng kết quả, không lỗi.
- [x] Việc «mất cảnh» ở Cần xử lý và mệnh đề ở Lưu trữ đều có tên.
- [x] Mỗi lệnh một ca qua IPC thật; gửi lại `op_id`; Wiki tắt, Timeline tắt.
- [x] Tạo hỏng giữa chừng: không có mệnh đề thiếu đáp án. Lượt đầu sai: không có mệnh đề nào.
- [x] Xóa, Lưu trữ cảnh qua IPC thật: lượt của cảnh thành lượt mất cảnh; khôi phục thì về.
- [x] Bảng 100 người, 200 lượt: ghi thời gian và cỡ JSON.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1576 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc:** 9/9, mô phỏng vòng 2, Quyết định TL 31/12, báo cáo duyệt vòng 1.
- **Đã xong:** 28 lệnh `prop_*`, adapter `src-tauri/src/proposition.rs`, ba điểm TL thêm. `restore_closing` nhận lượt gửi lại; `reorder_turns` giữ các số đang có; `last_sort` xét cả Chương khi không có thứ tự cảnh. Mệnh đề có tên ở Lưu trữ; nút Khôi phục ở P-E42.
- **Sửa vòng 1:** `make_room` chỉ chạy khi chính lượt vừa dời chạm số cảnh khác, và không đổi số ở chỗ cũ. Ca `undoing_a_move_survives_turns_added_later_to_earlier_scenes` đỏ trên mã cũ ở `undo scene 0, turn 0, to 1`: mọi việc, mọi chỗ tới, hai chiều.
- **Điểm nối cho P-E42:** `prop_list` trả `marks` tại `at`; mệnh đề bắt đầu sau `at` không có nhãn. `prop_turn_remove` gửi lại trả `turn` trống, màn dùng lượt đã đọc. Ô của bảng chỉ mang `shown` khi khác `held`.
- **Đổi kỳ vọng ca cũ:** `reordering_recounts_the_table`, `1, 2, 3` thành `2, 3, 4`.
- **Đo (debug, Linux):** 1.000 mệnh đề, 2.000 lượt: 320 ms. Bảng 102 cột, 200 lượt: 245 ms, 1,44 MB.
- **Kiểm:** kết quả ở thân PR. Playwright để CI.
- **Còn mở:** CI; màn (P-E42).

**Câu hỏi cho TL:**

1. **Tạo** lượt ở cảnh trước lấy số lớn nhất của cả mệnh đề, nên tắt Timeline thì nó đứng sau cảnh kế. Đánh lại số lúc tạo làm `prop_turn_create` gửi lại báo xung đột oan (P-M41). Cho đổi phép so đó không?
2. Bỏ được cả đáp án cuối cùng còn lại, dù lúc tạo phải có ít nhất một. Giữ vậy không?
3. Gửi lại `prop_create` mà bỏ `first_turn` vẫn thành công, vì không có sổ biên nhận. Giữ vậy không?
4. Số lượt, Chương và lượt gần nhất tính cả truyện, không cắt ở `at`. Đúng ý không?
5. Tắt Timeline, dời việc sang Chương khác rồi Hoàn tác: gửi cảnh cũ bị `module.off`, chỉ gửi Chương thì mất gắn cảnh. Cho nhận lại cảnh cũ, hay P-E42 báo trước khi dời?
6. Sửa chữ một đáp án thì nó xuống cuối danh sách (có từ trước). Mở phiếu riêng không?

**Đóng phiếu (TL, 31/12):** PR #1576 đã gộp vào `main` qua PR ghép #1612. Câu 6 (thứ tự đáp án) sang P-G66.
