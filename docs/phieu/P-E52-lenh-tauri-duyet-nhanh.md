# P-E52 · Lệnh Tauri của Duyệt nhanh ý tưởng

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Duyệt nhanh ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)).
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 2 (TL 29/12): lõi có từ P-M26, chưa có lệnh. TL sửa theo mô phỏng [#1064](https://github.com/nguyenvanhoang0/Lilikan/pull/1064) và [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 8, 9, 11. Vòng 2 [#1074](https://github.com/nguyenvanhoang0/Lilikan/pull/1074).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #1074 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M26](P-M26-y-tuong-duyet-the.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp); **Mở khóa** [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)

## Mục lục đọc

**6 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E52`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/review.rs` | dòng 20–214 | 20–214 | 670 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/review.rs` | dòng 255–417 | 255–417 | 589 |
| 3 | `src-tauri/src/idea.rs` | dòng 1–63 | 1–63 | 179 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 113–155 | 113–155 | 121 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/tests/m26.rs` | dòng 187–229 | 187–229 | 133 |
| 6 | `docs/phieu/P-M26-y-tuong-duyet-the.md` | dòng 65–75 | 65–75 | 270 |

## Mục tiêu

Cửa sổ thật mở lượt duyệt 12 ý «Mới» của «Mùa gió chướng», giữ hai ý, lưu trữ một ý, hoàn tác bước cuối (về thẻ 3), chấm lại thẻ 3. Dừng ở thẻ 4, đóng app, mở lại: tiếp từ thẻ 4.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/commands.rs` (kiểu `Req`, `Res`) và bộ thử; `src-tauri/src/idea.rs`, `main.rs`, bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. `m01_idea/review.rs`, `mod.rs`: chỉ thêm hàm **đọc**, không đổi hàm ghi nào; được nới chữ ký `verify`, `current` sang `&Connection`. Không migration.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở kho, đổi kiểu, gọi hàm lõi.
- Đọc: `idea_review_open` (lượt đang dở của phạm vi, trống được) trả `session_id`, `lifecycle_code`, `tag_id`, `text`, `position`, `total`, `rated_count`, thẻ hiện tại `card` và `last_step { idea_id, title?, action, returns_to? }`, trong một ảnh chụp, không ghi vị trí. `card` cùng kiểu ba trường hợp với `idea_review_next`: có thẻ, hết thẻ, chỉ mục đang cập nhật. `position` là vị trí của thẻ trả về, hết thẻ thì bằng `total`; chỉ mục chưa kịp thì là vị trí đang lưu. Kho chỉ đọc gặp «đang cập nhật» thì màn nói chưa lọc được, không chờ. Nhờ vậy kho chỉ đọc vẫn xem được thẻ đang dừng.
  - `returns_to`: bước Giữ, Để sau thì về vòng đời của lượt; bước Lưu trữ thì lõi chỉ khôi phục, nên là vòng đời hiện tại của ý; bước Bỏ qua và ý đã mất thì `returns_to` trống, màn chọn câu theo `action`. `last_step` trống nghĩa là không còn gì để hoàn tác.
- Ghi: `idea_review_begin`, `idea_review_next`, `idea_review_rate`, `idea_review_undo` (có `force`), `idea_review_close`; mỗi lệnh ghi có `op_id`, gửi lại theo luật của P-M26. Gửi lại một lượt ghi phải xong **trước** khi gọi lệnh ghi khác của cùng lượt duyệt, kể cả `next`: sau `next`, gửi lại một lượt hoàn tác sẽ hoàn tác thêm một bước.
- Kết quả phân biệt ba trường hợp: có thẻ; hết thẻ; chỉ mục đang cập nhật (gọi lại cùng `op_id`); `begin`, `rate` chỉ có hai: xong, hoặc chỉ mục đang cập nhật. Không gộp «đang cập nhật» với «hết thẻ».
- `idea_review_next` trả kèm `position`, `total`.
- Hoàn tác bị từ chối vì ý đã đổi: giữ nguyên `conflict.state` của lõi; màn ghép câu từ `last_step`, không đọc `detail`. `notfound.object` khi hoàn tác: màn gọi lại `idea_review_open`, còn đúng lượt đó thì là ý đã mất.
- **`idea_review_close` bỏ hẳn lượt,** không còn vị trí và hoàn tác. Dừng để làm tiếp thì không gọi lệnh nào.
- Chỉ `begin`, `rate` cần `idea.review` (Lưu trữ cần thêm `idea.quick`); `open`, `next`, `undo`, `close` chạy cả khi tắt, như P-M26. Không thêm chốt ở adapter. Truyện mới mặc định chưa bật `idea.review`, nên bộ thử phải bật.
- Kho chỉ đọc: `vault.read_only`, `idea_review_open` vẫn đọc được.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.000 ý mỗi lượt.
- **Ngoài miền:** gắn thẻ trong lượt duyệt; hai lượt cùng phạm vi.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] `idea_review_open` ở lượt lọc chữ khi chỉ mục chưa kịp, kho chỉ đọc; khi thẻ đang dừng vừa ra khỏi bộ lọc: `position` khớp `card`; bước cuối là Bỏ qua: `returns_to` trống.
- [x] Hoàn tác khi hết bước; lượt lọc chữ mà chỉ mục chưa kịp; kho chỉ đọc có lượt dở; tắt `idea.review` giữa lượt rồi hoàn tác; Lưu trữ trong lượt, khôi phục và đổi vòng đời ở nơi khác, `force`: `returns_to` đúng điều xảy ra.
- [x] Ca ở Mục tiêu qua IPC thật, gồm đóng và mở lại kho.
- [x] Mỗi lệnh một ca; gửi lại `op_id`; hoàn tác thường và `force`; ý bị xóa giữa lượt; tính năng tắt.
- [x] Các ca của P-M26 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1138 đã duyệt Đạt.

## Không làm

Giao diện; đổi cách chốt danh sách.

## Bàn giao

- **Đã đọc:** 6/6. Đọc thêm báo cáo mô phỏng #1074, `n5_search/query.rs` (`search_status`) và `ideas.rs` (`read_record`) để biết lượt đọc nào lồng được.
- **Đã xong:** sáu lệnh `idea_review_*` chạy qua IPC. Ca ở Mục tiêu đạt: 12 ý, hoàn tác về thẻ 3, chấm lại, đóng app ở thẻ 4, mở lại tiếp từ thẻ 4.
  - Hàm đọc ở `m01_idea/review/view.rs`, kiểu lệnh ở `m01_idea/commands/review.rs` (tệp con vì hai tệp gốc đã trên 400 dòng). Không đổi hàm ghi nào; `verify`, `current` nhận `&Connection` như phiếu cho phép.
  - Kết quả phân biệt bằng `kind`: `card`, `done`, `index_pending` cho `open`, `next`; `ready`, `index_pending` cho `begin`, `rate`.
- **P-E29 cần biết:** sau `idea_review_open` phải gọi `idea_review_next` rồi mới chấm. `open` không ghi vị trí, nên nếu thẻ đang dừng đã nhảy qua ý mất hoặc ra khỏi bộ lọc thì chấm ngay nhận `conflict.state` (luật sẵn có của P-M26, có ca giữ).
- **Kiểm:** `cargo fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py`, `pnpm` check, lint, format:check đạt. `cargo test`: adapter 356 đạt; lõi 2.924 đạt, 3 ca `p_c13_…` đỏ vì máy chạy bằng root, chạy lại bằng người dùng thường thì đạt. Ô cuối Nghiệm thu chờ CI.
- **Còn mở:** #1042 thêm lệnh ở cùng `commands.rs`, `mod.rs`, `idea.rs`, `main.rs`; bên gộp sau lấy `main` và chạy lại `gen_ts.py`.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** `last_step.title` là tiêu đề lưu trong kho như `idea_get`, nên ý không đặt tiêu đề cho chuỗi rỗng. Màn cần dòng đầu nội dung (như `display_title` của danh sách) thì đổi ở đây hay để P-E29 đọc thêm `idea_get`? Đang chọn giữ tiêu đề lưu.

**Đóng phiếu (TL, 29/12):** PR #1138 đã gộp vào `main` qua PR ghép #1177. TL trả lời: giữ tiêu đề lưu; màn đọc thêm `idea_get` khi trống ([P-E61](P-E61-duyet-nhanh-that.md)).
