# P-K03 · Mệnh đề và lượt bắt đầu ở «Nền», trước Chương đầu

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** bảng câu trả lời, màn Mệnh đề.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Schema · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md), [P-M86](P-M86-codec-goi-menh-de.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K03`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 85–122 | 85–122 | 378 |
| 2 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 1–60 | 1–60 | 365 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 14–75 | 14–75 | 179 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 1–140 | 1–140 | 519 |

## Mục tiêu

Trước Chương 1, Ông Sáu đã biết lá thư ở đâu. Tác giả ghi lượt «Nền» cho Ông Sáu; ở cột đầu của bảng, Ông Sáu là «Biết» ngay cả khi Chương 1 chưa có lượt nào.

## Bất biến

1. Nền luôn đứng trước Chương đầu, kể cả khi thêm Chương mới lên đầu.
2. Lượt Nền không bao giờ thành lượt mất cảnh.
3. Migration giữ nguyên mọi hàng, khóa ngoại và ID.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hai lượt Nền của cùng một người | xếp theo thứ tự ghi |
| 3 | Thêm Chương mới trước Chương 1 | Nền vẫn đầu bảng |
| 4 | Lưu trữ mọi Chương | lượt Nền còn, bảng có một cột |
| 5 | Mệnh đề bắt đầu ở Chương 3 có lượt Nền | `input.invalid`, vì trước điểm bắt đầu |
| 6 | Đóng tại Nền | `input.invalid` |
| 7 | Kho cũ có mệnh đề, lượt, lượt mất cảnh | migration giữ nguyên |
| 8 | Sao lưu, phục hồi có lượt Nền | như cũ |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m06_prop/` (một migration mới dựng lại `prop_propositions`, `prop_turns`), `crates/lilikan-core/src/modules/m06_prop/` gồm codec, bộ thử.

## Hợp đồng

- Chỗ của mệnh đề và lượt có ba dạng: Nền, Chương, cảnh. Nền là không có cả hai ID, phân biệt với lượt mất chỗ bằng một cột riêng.
- `create_proposition`, `create_turn`, `update_turn` nhận Nền; `answer_table` xếp Nền trước mọi đơn vị kể.
- Codec [P-M86](P-M86-codec-goi-menh-de.md) mang dạng mới; gói cũ đọc như trước.
- Không đóng mệnh đề tại Nền. Khóa ngoại của `prop_closings` ([P-M91](P-M91-dong-menh-de-va-goi-y-dong.md)) trỏ tới `prop_propositions`: dựng lại bảng cha thì dựng lại cả bảng này, giữ nguyên từng hàng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** nhiều mốc trước truyện có thứ tự riêng; giờ của Nền.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đủ 8 ca của Bảng ca, đỏ trước khi sửa.
- [ ] Bộ thử [P-M41](P-M41-menh-de-luot.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md), [P-M70](P-M70-luot-menh-de-mat-canh.md), [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
