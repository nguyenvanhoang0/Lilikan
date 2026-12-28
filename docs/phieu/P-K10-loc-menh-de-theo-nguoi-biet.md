# P-K10 · Lọc danh sách mệnh đề theo người biết đúng, tin sai

- **Tạo lúc** 2026-12-29 07:00 (UTC+07:00)
- **Ảnh hưởng đến** danh sách Mệnh đề ([P-E42](P-E42-noi-man-menh-de.md)).
- **Bản sửa của** Không có. Viết theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080), câu 8 (TL 29/12). Câu lọc của A8 có bốn vai; hai vai này cần bảng câu trả lời của từng mệnh đề.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M91](P-M91-dong-menh-de-va-goi-y-dong.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K10`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 86–135 | 86–135 | 215 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 44–68 | 44–68 | 122 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 56–138 | 56–138 | 396 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 138–185 | 138–185 | 206 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/answers/load.rs` | dòng 1–60 | 1–60 | 275 |
| 6 | `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` | dòng 30–60 | 30–60 | 593 |

## Mục tiêu

Truyện có 40 mệnh đề. Lọc «mệnh đề đang mở mà ông lão tin sai»: ra đúng những mệnh đề có ô cuối của ông lão là Tin sai, gồm «Ai làm vỡ chậu cây?». Đổi sang «biết đúng»: ra danh sách khác, không trùng.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử. Không migration, không lệnh (P-E41 thêm trường vào lệnh có sẵn).

## Hợp đồng

- `Filter` có thêm `standing: Option<(TurnSubject, Standing)>`, `Standing` gồm `Correct` và `Wrong`. Xét ở **ô sau lượt cuối còn được tính** (chỗ đóng của P-M91 vẫn cắt lượt).
- Định nghĩa đúng, sai lấy từ `Verdict` của P-M67, không viết luật mới: `Correct` là `Known`, `RightForWrongReason`; `Wrong` là `Wrong`, `HardWrong`. Các nhãn khác (biết một phần, nghi, chưa biết, chưa xác định): không thuộc nhóm nào. Mệnh đề chưa có đáp án cuối: không thuộc nhóm nào.
- Người chưa có hàng ở mệnh đề đó: không khớp.
- Lọc sau các điều kiện rẻ (trạng thái, Chương, người tham gia), rồi mới tính bảng. Thứ tự kể và chỗ đóng đọc **một lần** cho cả danh sách, không đọc lại theo từng mệnh đề.
- Không bật bộ lọc này thì số câu SQL và kết quả như nay.

## Miền hỗ trợ

- Trong miền: MHT-05; 1.000 mệnh đề, 200 lượt mỗi mệnh đề ở 20 mệnh đề nặng nhất.
- **Ngoài miền:** lọc theo một chỗ trong truyện; lưu kết quả tính.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; kết quả bằng cách đọc `answer_table` từng mệnh đề rồi lọc tay, trên bộ mẫu đợt 4.
- [ ] Mệnh đề đã đóng mà lượt sau chỗ đóng đổi ô: lọc theo ô tại chỗ đóng.
- [ ] Người giả vờ: theo điều người đó thật sự tin, không theo điều nói ra.
- [ ] Độc giả là người được lọc.
- [ ] 1.000 mệnh đề: ghi thời gian ở bản phát hành và số câu SQL đọc thứ tự kể (một).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; lệnh.

## Bàn giao

Điền trước khi mở PR.
