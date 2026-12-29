# P-M75 · Mục tiêu viết: Lưu trữ, ghim và đọc danh sách

- **Tạo lúc** 2026-12-24 22:17 (UTC+07:00)
- **Ảnh hưởng đến** `m08_journey`; hộp Mục tiêu viết của [P-B72](P-B72-hanh-trinh-viet.md); phiếu nối Hành trình viết (P-B49, dự kiến).
- **Bản sửa của** Không có. Mô phỏng #776 của [P-B72](P-B72-hanh-trinh-viet.md) thấy lõi chưa có Lưu trữ mục tiêu và ghim mục tiêu, dù bảng đã có chỗ; chủ dự án đồng ý 24/12 22:13. Sửa 25/12 (TL) theo mô phỏng #803, chủ dự án đồng ý 08:26: dừng ngay từ ngày bỏ mục tiêu, thêm cột ngày Lưu trữ, thứ tự kiểm ở các ca biên.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #803 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md), [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md) đã gộp); **Mở khóa** P-B49 (dự kiến)

## Mục lục đọc

**6 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M75`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goals.rs` | dòng 50–215 | 50–215 | 618 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/goals.rs` | dòng 365–490 | 365–490 | 399 |
| 3 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 186–230 | 186–230 | 227 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/milestones.rs` | dòng 148–250 | 148–250 | 395 |
| 5 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 13–50 | 13–50 | 201 |
| 6 | `docs/phieu/P-M29-hanh-trinh-muc-tieu-theo-ky.md` | dòng 34–42 | 34–42 | 336 |


## Mục tiêu

Tác giả đặt mục tiêu 800 tiếng mỗi ngày cho «Mùa gió chướng», ghim ra Thư viện. Ngày 20/12 bấm «Bỏ mục tiêu»: mục tiêu rời danh sách và rời chỗ ghim, các ngày đã qua vẫn đọc được. Bấm Hoàn tác ngay: như chưa có gì xảy ra. Để tới 24/12 mới lấy lại: từ 24/12 lại là 800, bốn ngày 20–23/12 không bị tính là trượt.

Hiện lõi tạo, đổi, tạm dừng được mục tiêu, nhưng không bỏ được, không ghim được, và không có hàm đọc danh sách.

## Bất biến

1. **Không mất lịch sử.** Lưu trữ không xóa hàng nào; đọc tiến độ của các ngày trước ngày Lưu trữ cho cùng kết quả như trước khi Lưu trữ.
2. **Mục tiêu ở Lưu trữ không chạy tiếp.** Từ **chính ngày** Lưu trữ trở đi không có chỉ tiêu, không tính trượt (chủ dự án chốt 25/12: bỏ hôm nay thì hôm nay không tính).
3. **Khoảng ở Lưu trữ như tạm dừng.** Lấy lại sau vài ngày thì các ngày ở giữa là tạm dừng; chỉ tiêu và trạng thái tạm dừng trước đó được giữ. Lần hẹn đang chờ vẫn còn, tới hạn trong lúc ở Lưu trữ thì áp từ ngày lấy lại, như luật tiếp tục của P-M29; mục tiêu đang tạm dừng thì lần hẹn tiếp tục chờ. Lưu trữ không tự áp lần hẹn tới hạn đúng ngày đó.
4. **Hoàn tác trong ngày trả đúng từng hàng.** Lưu trữ rồi lấy lại cùng ngày: `journey_goal_periods` giống hệt trước, kể cả khi Lưu trữ đúng ngày đầu của đoạn.
5. **`state = 'paused'` khi và chỉ khi** đoạn đang áp dụng có `paused = 1`, trừ lúc ở Lưu trữ. Mục tiêu ở Lưu trữ không đổi chỉ tiêu, không tạm dừng, không ghim được: `conflict.state`.
6. **Ghim như cột mốc.** Lưu trữ giữ hàng ghim, danh sách ghim bỏ qua; lấy lại thì hiện đúng thứ tự cũ. Ghim mục tiêu và ghim cột mốc xếp riêng, không đụng số thứ tự của nhau.
7. **Đồng hồ lùi** về trước ngày đã ghi: `conflict.state`, không ghi.
8. **Gửi lại không tạo hai.** Tạo mục tiêu nhận `goal_id` từ bên gọi; gửi lại cùng nội dung trả cùng ID, khác nội dung thì `conflict.state`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Lưu trữ rồi lấy lại cùng ngày: không có lần hẹn; có lần hẹn chờ; lần hẹn tới hạn đúng ngày đó; đúng ngày đầu của đoạn | các hàng đoạn giống hệt trước |
| 3 | Lưu trữ khi đang tạm dừng, lấy lại hai ngày sau | vẫn tạm dừng, cùng chỉ tiêu |
| 4 | Hẹn 1.000 từ 22/12, Lưu trữ 20/12, lấy lại 24/12 | 1.000 từ 24/12; 20–23/12 tạm dừng |
| 5 | Hẹn 1.000 từ 28/12, Lưu trữ 20/12, lấy lại 24/12 | 800 từ 24/12, 1.000 từ 28/12 |
| 6 | Mục tiêu theo tuần, Lưu trữ giữa tuần rồi lấy lại cùng tuần | chỉ tiêu của tuần theo tỷ lệ ngày không tạm dừng |
| 7 | Đọc tiến độ tuần trước, tuần có ngày Lưu trữ, tuần sau đó | như cũ; tới hết ngày **trước** ngày Lưu trữ; không chỉ tiêu |
| 8 | Đổi chỉ tiêu, tạm dừng, ghim khi ở Lưu trữ | `conflict.state` |
| 9 | Lưu trữ hai lần; lấy lại mục tiêu đang dùng, kể cả khi giờ đã lùi | không ghi, không lỗi (xét trước ca 10) |
| 10 | Lùi giờ về 18/12 rồi Lưu trữ hoặc lấy lại | `conflict.state` |
| 11 | Ghim mục tiêu khi đã có hai cột mốc ghim; đổi thứ tự; bỏ ghim | danh sách cột mốc không đổi |
| 12 | Ghim, Lưu trữ, lấy lại | rời danh sách ghim, rồi về đúng thứ tự |
| 13 | Tạo kèm ghim; lỗi khi ghim (trigger tạm ở bộ thử) | một giao dịch: có cả hai hoặc không gì |
| 14 | Gửi lại lượt tạo; cùng `goal_id` khác chỉ tiêu | cùng ID; `conflict.state` |
| 15 | Đọc danh sách: theo Truyện, cả kho; có mục tiêu tạm dừng, có lần hẹn, ở Lưu trữ | đủ trường, ở Lưu trữ chỉ khi yêu cầu |
| 16 | `jour.goal` tắt | đọc được; mọi lượt ghi trả `module.off` |
| 17 | Mục tiêu của Truyện đã Lưu trữ hoặc đã xóa | vẫn đọc và Lưu trữ được |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` và bộ thử của nó. `docs/phat-trien/sqlite/journal/m08_journey/0005_ngay_luu_tru_muc_tieu.sql` (mới). `state = 'archived'`, `pin_kind = 'goal'` đã có ở DDL. Không lệnh Tauri.

## Hợp đồng

- **Migration:** `ALTER TABLE journey_goals ADD COLUMN archived_day TEXT`. Lưu trữ chỉ đặt `state` và cột này, **không** đụng bảng đoạn: hàng có `end_day` trước `start_day` đang là ký hiệu của lần hẹn chờ, nên cắt đoạn đúng ngày đầu sẽ bị đọc nhầm. Lấy lại cùng ngày thì xóa cột; lấy lại sau thì lúc đó mới chèn đoạn tạm dừng từ `archived_day` tới hết hôm trước.
- `archive_goal(id, today)`, `restore_goal(id, today)`; `pin_goal`, `unpin_goal`, `set_goal_pin_sort`, `list_pinned_goals` theo khuôn của cột mốc.
- `CreateGoal` thêm `goal_id: Uuid` và `pin: bool`. Mọi chỗ gọi trong bộ thử thêm hai trường; không giữ bản cũ.
- `list_goals(scope, today, include_archived) -> [GoalItem { goal_id, measure, scope, period, state, target, waiting: Option<{ start_day, target }>, pinned, created_utc_ms }]`, xếp theo thời điểm tạo rồi ID. `target` là chỉ tiêu đang áp ở `today`; ở Lưu trữ là chỉ tiêu cuối, và vẫn trả `waiting`.
- `scope: Option<StoryId>`: một Truyện (chỉ mục tiêu của đúng Truyện đó), hoặc trống là mọi mục tiêu.
- Gửi lại lượt tạo so số đo, phạm vi, kỳ, ngày bắt đầu và chỉ tiêu của đoạn đầu; **không** so `pin`, và chỉ nhận khi đoạn đầu chưa bị sửa.
- Tên lệnh `jour_goal_*` do TL thêm vào danh mục khi viết P-B49.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- Ngoài miền: xóa hẳn mục tiêu; kỳ tùy chọn; trạng thái `done`; ghim tóm tắt.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Lưu trữ, lấy lại, đọc tiến độ
- [x] Ghim, danh sách, tạo có `goal_id`
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bảy ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bộ thử của P-M23, P-M29, P-B44 đạt; chỉ thêm hai trường ở chỗ tạo mục tiêu.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #843, duyệt vòng 1 về mã 0 Chặn; Tauri Windows chạy lại một lần thì xanh; CI xanh ở `3a6da4d`, gộp `0ea2f48` 25/12)

## Không làm

Lệnh Tauri và giao diện (P-B49); mục Mục tiêu theo kỳ (A27); chuỗi ngày viết.

## Bàn giao

- **Đã đọc** 6/6. Đọc thêm phần còn lại của `goals.rs`, `goal_progress.rs`, `milestones.rs` (phiếu sửa chính các tệp này), `jour_pin_sort` ở `commands.rs` (kiểm ghim mục tiêu không lọt vào danh sách cột mốc) và mô phỏng #803.
- **Đã xong** Bỏ mục tiêu ngày 20/12 thì từ 20/12 không còn chỉ tiêu, các ngày trước đọc như cũ; lấy lại cùng ngày thì mọi hàng như chưa bỏ; lấy lại 24/12 thì 20–23/12 thành tạm dừng. Có ghim, đọc danh sách, tạo kèm `goal_id` và ghim. Lần hẹn đã chạy trước ngày Lưu trữ mà chưa lượt ghi nào chốt vẫn được giữ là lịch sử (ca kề Bất biến 1).
- **Chỗ cần biết khi nối P-B49** `list_pinned_goals(today)` nhận ngày đọc vì mỗi ghim trả cả `GoalItem` có `target`. `list_goals` và `list_pinned_goals` không ghi: tới ngày hẹn thì trả chỉ tiêu mới và `waiting` trống. Gửi lại lượt tạo không ghim lại.
- **Kiểm** Kết quả ở thân PR.
- **Còn mở** Tên lệnh `jour_goal_*` và giao diện: P-B49.
- **Tiêu hao** 1 phiên. Phiên không cung cấp số đo hạn mức hay đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Mục tiêu tạo với ngày bắt đầu ở tương lai (tạo hôm nay, bắt đầu 25/12) thì trước ngày đó chưa bỏ được: trả `conflict.state` như đồng hồ lùi, giống Tạm dừng hiện nay. Có cần cho bỏ trước ngày bắt đầu không? Đã giữ cách hẹp theo Bất biến 7.

**Trả lời (chủ dự án 25/12 14:56).** Giữ như đang làm. Chưa có màn chọn ngày bắt đầu thì không cho bỏ mục tiêu trước ngày đó; xét lại khi có màn.
