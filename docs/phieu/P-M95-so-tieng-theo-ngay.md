# P-M95 · Số tiếng và số phút viết theo từng ngày cho mục Sản lượng

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** mục Sản lượng của Hành trình viết ([P-B72](P-B72-hanh-trinh-viet.md), [P-B49](P-B49-noi-hanh-trinh-viet.md)).
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15.

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md), [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md), [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md) đã gộp); **Mở khóa** [P-E34](P-E34-noi-san-luong.md)

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M95`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 1–60 | 1–60 | 280 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/sessions.rs` | dòng 60–130 | 60–130 | 310 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 327–345 | 327–345 | 275 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1144–1158 | 1144–1158 | 589 |

## Mục tiêu

Tác giả viết từ 23:30 ngày 19 tới 00:30 ngày 20, thêm 150 tiếng. Lõi trả hai ngày, mỗi ngày đúng phần tiếng và phút của mình, và một phiên tính cho ngày 19. Ngày tắt ghi trả «chưa đo», không phải 0.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`; `src-tauri/src/journey.rs`. Không migration.

## Hợp đồng

- `Journey::output_by_day(scope, from, to)`: tối đa 366 ngày, ngày sau trước `input.invalid`. Mỗi ngày: `words`, `minutes`, `sessions`, `status`; tổng của khoảng tính ở lõi.
- Dùng lại cách chia ở nửa đêm và năm trạng thái ngày của `read_goal_progress`; tách hàm chung, không chép truy vấn.
- Tiếng chỉ tính từ lượt gõ có số; dán, hoàn tác không gộp vào.
- Phạm vi Truyện, Quyển, cả Thư viện; Quyển lọc ở lõi.
- Lệnh `jour_output_get` (query). M8 tắt vẫn đọc được phần đã ghi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 366 ngày, 10.000 phiên.
- **Ngoài miền:** so giữa hai kỳ; theo tuần, tháng.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; phiên thiếu căn cứ thời lượng; khoảng tắt ghi ở phạm vi con.
- [ ] Tổng của `output_by_day` khớp `read_goal_progress` cùng ngày, cùng phạm vi.
- [ ] 10.000 phiên: số câu SQL không tăng theo số ngày.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E34](P-E34-noi-san-luong.md)); mục tiêu theo kỳ.

## Bàn giao

Điền trước khi mở PR.
