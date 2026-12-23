# P-M50 · Mục tiêu theo Chương: xác nhận lại không dời Chương sang kỳ khác

- **Tạo lúc** 2026-12-23 09:40 (UTC+07:00)
- **Ảnh hưởng đến** số `chapters` của mục tiêu theo kỳ ([P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md)), lệnh mốc ([P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md)).
- **Bản sửa của** Hợp đồng của P-M29, câu «lấy lần xác nhận `draft_done` chưa thu hồi sớm nhất rơi vào kỳ». Chủ dự án đồng ý 23/12 09:08.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M50`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 260–294 | 260–294 | 187 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 187–216 | 187–216 | 83 |
| 3 | `crates/lilikan-core/src/modules/m08_journey/goal_tests.rs` | dòng 83–98 | 83–98 | 52 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/goal_tests.rs` | dòng 205–320 | 205–320 | 447 |

## Mục tiêu

Chương 12 xác nhận Xong nháp hôm thứ Ba tuần này. Tuần sau tác giả sửa vài câu rồi xác nhận lại Xong nháp ở bản mới. Mục tiêu tuần này vẫn đếm Chương 12, tuần sau không đếm thêm.

## Nguyên nhân

Xác nhận lại thu hồi hàng cũ và ghi hàng mới trong một giao dịch (`replace_progress`). `chapter_confirmations` chỉ đọc hàng chưa thu hồi, nên Chương dời sang ngày của lần xác nhận lại và tuần cũ mất một Chương.

## Bất biến

1. **Chuỗi xác nhận lại.** Hàng B nối tiếp hàng A khi cùng ngữ cảnh, Chương, ngôn ngữ, mốc `draft_done` và `A.revoked_utc_ms = B.confirmed_utc_ms`. Ngày của Chương là ngày của hàng **đầu chuỗi**; chuỗi phải kết thúc ở một hàng chưa thu hồi.
2. **Thu hồi thật thì hết.** Tác giả thu hồi rồi sau đó xác nhận lại: chuỗi mới, đếm vào kỳ của lần xác nhận mới; kỳ cũ thôi đếm.
3. **Phần còn lại như P-M29:** mỗi Chương một lần mỗi kỳ, gộp ngôn ngữ, chỉ ngữ cảnh chính, ngày theo múi giờ lúc đọc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | tuần này 1, tuần sau 0 |
| 2 | Xác nhận lại ba lần ở ba tuần | chỉ tuần đầu đếm |
| 3 | Thu hồi, hôm sau của tuần kế xác nhận lại | tuần đầu 0, tuần kế 1 |
| 4 | Xác nhận lại rồi thu hồi hẳn | cả hai tuần 0 |
| 5 | Bản `vi` xong tuần này, bản `en` xong tuần sau | mỗi tuần 1, như P-M29 |
| 6 | Xác nhận lại trong cùng ngày | ngày đó 1 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/goal_progress.rs`, `goal_tests.rs`. Ca `uses_earliest_unrevoked_confirmation_inside_each_period` đang dựng hàng thu hồi đúng lúc hàng mới xác nhận, tức là một chuỗi: sửa dữ liệu của ca theo Bất biến 1 và nêu ở PR. Không sửa N2, không migration.

## Hợp đồng

Không đổi hàm công khai, lệnh, mã lỗi. Chỉ đọc `work_progress`.

## Miền hỗ trợ

MHT-04. Hàng do `confirm_progress` ghi; kho 500 Chương, mỗi Chương tới 20 lần xác nhận lại.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Truy vấn, Bàn giao

## Nghiệm thu

- [x] Sáu ca của Bảng ca đạt; ca 1, 2 đỏ trước khi sửa. Ca 1–4 ghi mốc qua `confirm_progress`, `revoke_progress`, không chèn hàng tay.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #632, duyệt Đạt vòng 1, CI 5/5, gộp `867e93a` 23/12; ca thử thiếu `progress_id` sau khi gộp cùng #629, sửa ở #652)

## Không làm

Đếm theo Đã biên tập, Đã đăng; đổi cách N2 ghi mốc; giao diện.

## Bàn giao

- Đã đọc 12/12 mục bước + 4/4 mục phiếu, 1/1 mục Rust. Đọc thêm phần dựng kho, chữ ký và kiểm tra đầu vào N2 trong tests.rs, goal_tests.rs, progress.rs, storage/mod.rs, ID mẫu workspace.sql để gọi đúng lệnh thật. Tra SO_HUU.toml, danh mục mã, khung Bàn giao, mẫu PR và phần chạy kiểm trong setup_env.sh, quick_check.py, kiem.yml để đối chiếu phạm vi và lệnh.
- Đã xong ở 0690de3e. M8 lần ngược từ mốc còn hiệu lực theo ngữ cảnh, Chương và ngôn ngữ rồi lọc đầu chuỗi theo kỳ. Thu hồi thật ngắt chuỗi. Giữ cách gộp ngôn ngữ và múi giờ lúc đọc. Không đổi N2 hay dữ liệu lưu.
- Kiểm trên mã cũ 27d0f575, ca 1 và 2 đỏ vì chỉ tuần cuối được tính, ca 3–6 hồi quy xanh. Sau sửa đạt 34/34 ca mục tiêu. Thử riêng SQL trên 500 Chương × 20 lần xác nhận lại, kỳ đầu 500, kỳ sau 0. Cargo fmt, clippy, test (1.833 đạt, 4 bỏ qua), kiem_tra.py, kiem_hop_dong.py, mọi check_*.py và pnpm check, lint, format:check đạt. Dùng công cụ và thư viện tạm vì máy thiếu sudo.
- Còn mở — xem CI trên PR #632.
- Tiêu hao — 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án:** đã trả lời trên PR 23/12 10:06: vòng không xác định được đầu thì không đếm, giữ nguyên các hàng; đồng hồ chạy lùi mà vẫn có đầu chuỗi thì đếm theo đầu chuỗi. Hai ca thử cho hai trường hợp này để phiếu dọn dẹp. Câu gốc: nếu đồng hồ quay lại đúng mili giây cũ tạo vòng A → B → A, có cần quy ước chọn đầu chuỗi không? Hiện truy vấn dừng khi gặp lại cùng mốc, không đếm vòng không có đầu. Các lượt liền nhau cùng mili giây được gộp.
