# P-E07 · Mục tiêu viết mỗi ngày trên kho thật

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** màn Hành trình viết; thanh trạng thái khi nối (dự kiến).
- **Bản sửa của** Không có. Hộp đã vẽ ở [P-B72](P-B72-hanh-trinh-viet.md), lõi có từ [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md), [P-M75](P-M75-luu-tru-va-ghim-muc-tieu.md); mười một tên lệnh đã có ở #871; chủ dự án đồng ý 25/12 17:46. Sửa 25/12 (TL) theo mô phỏng #893, chủ dự án đồng ý 21:22: mã lỗi ghim khớp lõi, lần hẹn trùng số chỉ ẩn trên màn, dấu của độ lệch múi giờ. Sửa 28/12 (TL) theo mô phỏng #950 và báo cáo 28/12 01:30, chủ dự án đồng ý 28/12 07:37: lượt tạo chưa rõ kết quả, dòng hôm nay theo bộ lọc, nhiều mục tiêu ngày, lỗi đọc riêng.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #950 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B49](P-B49-noi-hanh-trinh-viet.md) đã gộp #939); **Mở khóa** phiếu Mục tiêu theo kỳ mức Nâng cao (dự kiến)

## Mục lục đọc

**15 mục · khoảng 6.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E07`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goals.rs` | dòng 18–166 | 18–166 | 600 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/goals.rs` | dòng 167–300 | 167–300 | 588 |
| 3 | `crates/lilikan-core/src/modules/m08_journey/goal_list.rs` | dòng 1–140 | 1–140 | 669 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 20–75 | 20–75 | 305 |
| 5 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 1–60 | 1–60 | 168 |
| 6 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 476–520 | 476–520 | 174 |
| 7 | `app/src/lib/features/journey/GoalDialog.svelte` | dòng 1–185 | 1–185 | 519 |
| 8 | `app/src/lib/features/journey/goals.ts` | dòng 1–56 | 1–56 | 286 |
| 9 | `src-tauri/src/journey.rs` | dòng 1–144 | 1–144 | 341 |
| 10 | `docs/phieu/P-B72-hanh-trinh-viet.md` | dòng 44–52 | 44–52 | 179 |
| 11 | `docs/phieu/P-B49-noi-hanh-trinh-viet.md` | dòng 33–55 | 33–55 | 577 |
| 12 | `crates/lilikan-core/src/modules/m08_journey/goals.rs` | dòng 605–625 | 605–625 | 81 |
| 13 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 265–312 | 265–312 | 243 |
| 14 | `app/src/lib/features/journey/Journal.svelte` | dòng 1–233 | 1–233 | 819 |
| 15 | `app/src/lib/features/journey/journal.ts` | dòng 1–131 | 1–131 | 448 |


## Mục tiêu

Trong Hành trình viết của «Mùa gió chướng», tác giả bấm «Mục tiêu viết…», gõ 800, Lưu. Đầu mục Phiên hiện «Hôm nay 320 trên 800 tiếng». Mở lại hộp, đổi thành 1.000: hôm nay vẫn 800, đã hẹn 1.000 từ ngày mai. Hôm sau số mới có hiệu lực. «Bỏ mục tiêu» rồi Hoàn tác thì mục tiêu và số đo như cũ.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/commands.rs` (tách tệp khi cần) và bộ thử (ngoài làn B, phiếu cho phép); `src-tauri/src/journey.rs`, `main.rs` và bộ thử adapter; `app/src/lib/features/journey/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; kiểu TS sinh lại. Không migration, không thêm tên lệnh.

## Hợp đồng

- **Mười một lệnh `jour_goal_*`** gọi thẳng ca dùng lõi cùng nghĩa; kiểu Req, Res riêng theo khuôn P-B44. Kiểu của lõi (`GoalMeasure`, `GoalScope`, `GoalPeriod`, `GoalState`, `GoalDayStatus`) truyền bằng `snake_case`, đủ mọi giá trị, dù màn chỉ dùng tiếng theo ngày.
- **`jour_goal_create`:** `op_id` là ID mục tiêu, nên gửi lại trả cùng ID như lõi. **`jour_goal_pin_sort`** nhận toàn bộ danh sách ghim, ghi trong một giao dịch, như `jour_pin_sort`: thiếu hoặc thừa ID thì `conflict.state`, không ghi. Danh sách ghim không gồm mục tiêu đã bỏ; hàng ghim của mục tiêu đã bỏ **giữ chỗ cũ**, để lấy lại thì về đúng chỗ. Gọi `pins::set_sort` trong **một** giao dịch, không lặp theo từng ghim.
- **Ngày và múi giờ** do bên gọi gửi: `today`, `day` dạng `YYYY-MM-DD` theo giờ địa phương, `tz_offset_min` cho `jour_goal_progress_get` (UTC+07:00 là `+420`, **ngược dấu** `Date.getTimezoneOffset()`). Không đọc đồng hồ ở lõi.
- **Mục tiêu ngày** của màn: đo tiếng, theo ngày, đúng Truyện này, chưa bỏ (như P-B72). Tìm bằng `jour_goal_list` theo Truyện.
- **Hộp** dùng nguyên `GoalDialog`; mở từ nút «Mục tiêu viết…» ở đầu màn Hành trình viết, chỗ P-B49 đã ẩn. Hộp chỉ đọc mục tiêu khi mở; lưu thất bại thì hộp mở lại với chữ đã gõ và câu lỗi (`GoalDialog` thêm prop cho hai thứ này). **Tạo mà chưa rõ kết quả** (hết hạn chờ, `retry`, `internal.bug`): ô số khóa, nút thành «Thử lại», gửi lại đúng `op_id` và số cũ; đóng hộp thì đọc lại danh sách. Lỗi dứt khoát thì mở ô, lần gửi sau dùng `op_id` mới. Có từ hai mục tiêu ngày trở lên (dữ liệu từ nơi khác): hộp chỉ báo «Truyện này đang có {count} mục tiêu ngày, chưa sửa được ở đây», dòng hôm nay không hiện, và **không** có nút «Mở Hành trình viết › Mục tiêu» vì chưa có màn đó.
- **Đổi chỉ tiêu** gửi `effective_day` trống (kỳ kế tiếp). Đặt lại đúng số hôm nay thì bỏ lần hẹn: gửi chỉ tiêu cũ cho kỳ kế tiếp, màn không hiện lần hẹn trùng số (lõi vẫn giữ đoạn chờ đó, không sửa lõi).
- **Hoàn tác:** tạo → bỏ mục tiêu; đổi chỉ tiêu → đặt lại số trước đó (có lần hẹn cũ thì đặt lại lần hẹn cũ); bỏ → lấy lại. Qua nửa đêm mà Hoàn tác thì vẫn gửi `effective_day` trống theo ngày mới: chỉ tiêu cũ áp từ ngày kế tiếp, hôm nay giữ số mới; thông báo nói rõ. Bỏ mục tiêu trước nửa đêm rồi Hoàn tác sau nửa đêm: những ngày ở giữa là tạm dừng, như lõi.
- **Dòng hôm nay** đứng **trên** danh sách phiên (`JourneyPage` không gắn `SessionList` khi chưa có phiên hay bộ lọc rỗng), chỉ hiện khi bộ lọc Phạm vi là cả Truyện; lấy từ `jour_goal_progress_get`:
  - `measured`: «Hôm nay {a} trên {b} tiếng»; đạt thì «Đã đạt mục tiêu hôm nay: {a} trên {b} tiếng». Không tô đỏ, không nhắc giờ, không có câu chê khi chưa đạt.
  - `recording_off`, `partially_unmeasured`, `unmeasured`: «Hôm nay chưa đo đủ», không hiện số.
  - `paused`: «Mục tiêu đang tạm dừng».
  - Không có mục tiêu ngày: không có dòng.
- **Đọc lại** khi mở màn, khi quay lại cửa sổ (kể cả cùng ngày; nay `focus()` chỉ đọc lại khi đổi ngày) và sau mỗi lượt ghi; ngày đổi khi màn đang mở thì theo ngày mới.
- **Hành trình viết tắt** (đọc bằng `cfg_scope_get` của [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md)): dòng hôm nay vẫn đọc, nút mờ kèm `loi.module.off`. Kho chỉ đọc: nút mờ. Nhật ký không mở được: như P-B49, không chặn phần khác. Riêng mục tiêu đọc lỗi thì Phiên và Cột mốc vẫn hiện, dòng hôm nay thay bằng câu lỗi ngắn kèm Thử lại.

## Miền hỗ trợ

- Trong miền: 100 mục tiêu trong kho; cửa sổ từ 840 px; Telex, VNI; MHT-04, MHT-05, MHT-06.
- Ngoài miền: đo theo phút, phiên, Chương; tuần, tháng; mục tiêu cả kho; danh sách mục tiêu; thanh trạng thái.

## Tiến độ

- [x] Hàm lệnh, adapter và bộ thử
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Hộp, dòng hôm nay, Hoàn tác
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu qua IPC với đồng hồ của bộ thử, và trên màn; mở lại kho giữa các bước.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [x] Hẹn 1.000 rồi đặt lại 800: màn không hiện lần hẹn. Hẹn 1.000 rồi hẹn 1.200: chỉ còn 1.200.
- [x] Hoàn tác từng loại thao tác, kể cả khi đã sang ngày mới.
- [x] Mỗi tình trạng đo một ca; tắt theo dõi giữa ngày thì không hiện số.
- [x] Hết hạn chờ khi tạo rồi gửi lại: một mục tiêu, một hàng ghim; trong lúc đó ô số khóa.
- [x] Chưa có phiên nào mà có mục tiêu: dòng hôm nay vẫn hiện. Đổi bộ lọc sang một Quyển: dòng ẩn.
- [x] Bỏ một mục tiêu đang ghim ở giữa, xếp lại ghim, lấy lại: về đúng chỗ.
- [x] Đọc mục tiêu lỗi: Phiên và Cột mốc vẫn dùng được.
- [x] `1.00`, `0`, chữ: báo tại ô, không gửi lệnh.
- [x] Hai mục tiêu ngày: hộp báo, không có dòng hôm nay; mục tiêu của Truyện khác không lẫn vào.
- [x] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** đặt mục tiêu, viết vài phút, thấy số hôm nay tăng trên Windows. (chờ người kiểm)

## Không làm

Mức Nâng cao (Đo theo, Mỗi, Phạm vi); danh sách mục tiêu; số ở thanh trạng thái ([P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md) khi nối).

## Bàn giao

- **Đã đọc 6/6 mục bước + 15/15 mục phiếu** khi sửa, 12/12 mục bước ban đầu, Rust 1/1, TS 1/1. Đọc thêm các mục thực hiện của P-E07 và trả lời #893, #950 để chốt hành vi. Tra SO_HUU, bốn danh mục, A26 §2, A1.2 #118, M08 và phiên bản thiết kế để lập [bảng khối](https://github.com/nguyenvanhoang0/Lilikan/pull/968#issuecomment-8136407249). Tra mẫu PR, phieu-viec, duyet-pr §§2–6 và mẫu nợ hình để bàn giao. Mở phần nối của JourneyPage, GoalSample, labels, sample, commands và sample-commands để ghép hộp và cầu mẫu. Xem Harness, journal, bộ thử M8, móc IPC và quy trình CI để dựng ca và kiểm.
- **Đã xong** ở `fe906777`. 11 lệnh trên kho thật. Đặt 800, hẹn 1.000, giữ số hôm nay, đổi ngày và Hoàn tác. Lượt tạo mất phản hồi giữ cả ngày, số, ID. Ghim ẩn giữ ô. Sau ghi và Hoàn tác, chỉ danh sách mới nhất đọc thành công mới cho sửa. Giữ số nhập qua nửa đêm, báo theo lịch vừa đọc lại.
- **Kiểm** `pnpm exec playwright test -c /workspace/e07play.mjs daily-goal -g 'B1 focus|open dialog across'` với Chromium hệ thống trên mã cũ đỏ 4/5 (tạo, lấy lại, đọc lỗi, thông báo qua ngày), thứ tự mới về trước xanh hồi quy. Sau sửa, cả daily-goal đạt 30/30. Đạt fmt, Clippy, cargo test, SQLite, hợp đồng, mọi tools/check_*.py, kiểm cầu sinh và pnpm check, lint, format:check. Ô tự động căn cứ CI 8/8 ở e39ed154 và bộ kiểm cục bộ. CI đầu nhánh xem PR #968.
- **Chỗ lệch bản sao** A26 `1798123671-83e7` đặt đường dẫn trên tiêu đề, hộp 520 px, ô 36 px. Giữ Dialog P-B72 có tiêu đề trước, rộng 480 px và TextField 32 px. Theo phiếu, nút ở đầu Hành trình viết, số và lời dẫn ở Phiên, thêm lỗi, Thử lại và câu báo nhiều mục tiêu. [Nợ hình](../phat-trien/no-hinh/P-E07.md).
- **Còn mở** Người kiểm trên Windows (chờ người kiểm). Chưa đối chiếu canvas. Mức Nâng cao và thanh trạng thái thuộc phiếu khác.
- **Tiêu hao** Hạn mức 5 giờ không hiện trước → không hiện sau. 2 phiên, không có số đo đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Không còn. Đã chốt giữ lời dẫn sang Phiên.

**Đóng phiếu (TL, 28/12):** PR #968 đã gộp vào `main`, chủ dự án cho gộp 28/12 17:29. Còn ô Người kiểm trên Windows.
