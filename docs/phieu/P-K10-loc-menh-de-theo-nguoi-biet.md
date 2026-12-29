# P-K10 · Lọc danh sách mệnh đề theo người biết đúng, tin sai

- **Tạo lúc** 2026-12-29 07:00 (UTC+07:00)
- **Ảnh hưởng đến** danh sách Mệnh đề ([P-E42](P-E42-noi-man-menh-de.md)).
- **Bản sửa của** Không có. Viết theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080), câu 8 (TL 29/12). Câu lọc của A8 có bốn vai; hai vai này cần bảng câu trả lời của từng mệnh đề. TL sửa theo mô phỏng [#1088](https://github.com/nguyenvanhoang0/Lilikan/pull/1088): dùng đúng luật của A8.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #1088 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M91](P-M91-dong-menh-de-va-goi-y-dong.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K10`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 86–135 | 86–135 | 215 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 44–68 | 44–68 | 122 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 56–138 | 56–138 | 396 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 138–185 | 138–185 | 206 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/answers/load.rs` | dòng 1–60 | 1–60 | 275 |
| 6 | `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` | dòng 30–60 | 30–60 | 593 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 232–262 | 232–262 | 139 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 65–88 | 65–88 | 124 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 9–49 | 9–49 | 116 |

## Mục tiêu

Truyện có 40 mệnh đề. Lọc «mệnh đề đang mở mà ông lão tin sai»: ra đúng những mệnh đề có ô cuối của ông lão là Tin sai, gồm «Ai làm vỡ chậu cây?». Đổi sang «biết đúng»: ra danh sách khác, không trùng.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử. Không migration, không lệnh, trừ trường hợp P-E41 đã gộp trước (xem Hợp đồng).

## Hợp đồng

- `Filter` có thêm `standing: Option<(TurnSubject, Standing)>`, `Standing` gồm `Correct` và `Wrong`. Xét ở **ô sau lượt cuối còn được tính** (chỗ đóng của P-M91 vẫn cắt lượt).
- **Đúng, sai theo A8,** dùng lại `Board::grades` của P-M91 với `ClosingOptions::default()`, không viết luật mới: `Correct` là đủ **hoặc biết một phần**; `Wrong` là sai, tin cứng sai, nghi sai. Cùng nghĩa với «người còn tin sai» ở điểm đóng và với màn P-E21. Mệnh đề chưa có đáp án cuối, người chưa biết: không thuộc nhóm nào.
- Người chưa có hàng ở mệnh đề đó: không khớp.
- Lọc sau các điều kiện rẻ (trạng thái, Chương, người tham gia), rồi mới tính bảng. Thứ tự kể và chỗ đóng đọc **một lần** cho cả danh sách, không đọc lại theo từng mệnh đề: khi có `standing`, `ClosingMap` nạp trước và phần tìm Chương hiện hành dùng chung `map.order` (`apply_current_chapters` nay tự đọc riêng).
- Đưa lên lệnh: phiếu nào gộp **sau** giữa phiếu này và [P-E41](P-E41-lenh-tauri-menh-de.md) thì thêm `standing` vào `Req` của `prop_list`.
- Không bật bộ lọc này thì số câu SQL và kết quả như nay.

## Miền hỗ trợ

- Trong miền: MHT-05; 1.000 mệnh đề, 200 lượt mỗi mệnh đề ở 20 mệnh đề nặng nhất.
- **Ngoài miền:** lọc theo một chỗ trong truyện; lưu kết quả tính.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; kết quả bằng cách đọc `answer_table` từng mệnh đề rồi lọc tay, trên truyện mẫu «Ai làm vỡ chậu cây?» ở `tests/turns/answers.rs`, dựng thêm cho đủ 40 mệnh đề.
- [x] Mệnh đề đã đóng mà lượt sau chỗ đóng đổi ô: lọc theo ô tại chỗ đóng.
- [x] Người giả vờ: theo điều người đó thật sự tin, không theo điều nói ra.
- [x] Độc giả là người được lọc.
- [x] Hai người chỉ biết «Không phải Dũng», một nghe từ lời thật, một từ lời dối: cùng thuộc «biết đúng».
- [x] Người nghi đúng, nghi sai: khớp `still_wrong` của điểm đóng.
- [x] 1.000 mệnh đề: ghi thời gian ở bản phát hành và số lượt đọc thứ tự kể (một, đếm bằng `units_calls` sẵn có).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1110 đã duyệt Đạt.
  Lệnh kiểm tại máy đạt; CI xem trên PR.

## Không làm

Giao diện; lệnh.

## Bàn giao

- **Đã đọc** 9/9. Đọc thêm: phần còn lại của `answers/load.rs`, để tìm chỗ đọc chậm; `replay` trong `answers.rs`, để viết ca thử; báo cáo mô phỏng #1088.
- **Đã xong** `Filter::standing` lọc theo một người hoặc Độc giả, biết đúng hay tin sai, xét ở ô cuối còn được tính. Đúng, sai lấy từ `Board::grades` với tùy chọn mặc định. Thứ tự kể và chỗ đóng đọc một lần. Không bật lọc thì đường đọc danh sách như cũ.
- **Sửa thêm trong phạm vi:** hai câu đọc ở `answers/load.rs` để SQLite tự chọn thứ tự nên mỗi bảng duyệt mọi lượt và đáp án của ngữ cảnh. Nay cố định thứ tự, số câu SQL không đổi. `answer_table` và các hàm đóng cũng dùng câu này.
- **Đo** (bản phát hành, Linux, 1.000 mệnh đề, 20 mệnh đề có 200 lượt): không lọc 10 ms; có lọc 46 ms, trước khi cố định thứ tự là 3,7 giây. Thứ tự kể đọc 1 lần. Chạy lại: `cargo test --release -p lilikan-core lists_1000_propositions -- --ignored --nocapture`.
- **Kiểm** Tám ca mới ở `tests/turns/answers/standing.rs` đều đỏ khi có trường lọc mà chưa lọc. Chín lỗi cố ý khác (đọc điều thể hiện, quên chỗ đóng, bỏ Độc giả, bỏ biết một phần, bỏ đúng nhờ lời dối, bỏ người nghi, đọc ô đầu, tính chưa biết là sai, đọc thứ tự kể hai lần) đều bị ít nhất một ca bắt. Bộ thử Rust: 3.331 ca đạt, 3 ca `p_c13_…read_only…` và `…denies_effective_index_write…` của N5 đỏ chỉ vì máy chạy bằng quyền root; chạy lại bằng người dùng thường thì đạt. fmt, Clippy, bộ kiểm Python, `pnpm check`, `lint`, `format:check` đạt. Chromium của Playwright không tải được ở môi trường này; phiếu không chạm giao diện nên không chạy e2e.
- **Còn mở** `prop_list` chưa có trên `main`: P-E41 gộp sau thì thêm `standing` vào `Req`.
- **Tiêu hao** một phiên; không đo được phần trăm hạn mức.

**Câu hỏi cho chủ dự án:** không có.

**Đóng phiếu (TL, 29/12):** PR #1110 đã gộp vào `main` qua PR ghép #1143.
