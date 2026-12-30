# P-G09 · Một cảnh ghi được nhiều sự việc của một mệnh đề, và giữ câu đã nói (lõi)

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 3:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0314-menh-de.md), MD-73 (đỏ, TL đã đọc `vacant` ở `turns.rs` xác nhận), MD-79 phần 2. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 8.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-K16](P-K16-ghi-chu-cua-menh-de.md) đã gộp #1385); **Mở khóa** [P-E41](P-E41-lenh-tauri-menh-de.md)

## Mục lục đọc

**6 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G09`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 80–279 | 80–279 | 711 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 320–483 | 320–483 | 591 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/answers/load.rs` | dòng 60–140 | 60–140 | 308 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 261–286 | 261–286 | 71 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/tests/turns.rs` | dòng 1548–1637 | 1548–1637 | 329 |
| 6 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 990–1003 | 990–1003 | 333 |

## Mục tiêu

Chương 5 chưa chia cảnh: Lan thấy hung thủ, về nhà nói dối mẹ, em trai cãi lại. Ghi được cả ba việc theo đúng thứ tự, bảng cho thấy Lan «Biết» rồi «Nói dối». Nay lõi chỉ nhận một việc mỗi chỗ: ghi lời nói dối thì app không biết Lan đã thấy, nên báo Lan «Tin sai», ngược với truyện. Chính ví dụ của bản thiết kế A8 (hai việc ở cảnh 22.2) cũng không ghi được.

## Bất biến

1. **Lượt trên màn là một cảnh; trong đó có nhiều sự việc** (A1.2 #66). Mỗi hàng `prop_turns` là một sự việc.
2. Các việc cùng chỗ xếp theo `sort`, rồi theo ID; kết quả không phụ thuộc thứ tự đọc.
3. Dữ liệu đã có giữ nguyên thứ tự và cho đúng bảng câu trả lời như trước.
4. Chữ của câu đã nói giữ nguyên như gõ, không ảnh hưởng bảng, gợi ý đóng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, Chương chưa chia cảnh; rồi cùng ca ở một cảnh | ba việc, đúng thứ tự; Lan «Biết», lời của Lan «Nói dối» |
| 2 | Ví dụ A8: hai việc ở cảnh 22.2 | ghi được, bảng khớp A8 |
| 3 | Đổi thứ tự hai việc trong một cảnh | bảng tính lại; hai lượt đặt cùng `sort` thì vẫn ổn định |
| 4 | Thêm một việc vào cảnh đã có ba việc | đứng cuối cảnh |
| 5 | Một việc đang ẩn ở cùng cảnh | không cản việc khác |
| 6 | Dời, xóa, khôi phục cảnh có ba việc; gắn lại việc mất cảnh vào cảnh đã có việc | cả ba đi theo; gắn được, đứng cuối cảnh |
| 7 | Đóng mệnh đề ở một cảnh có ba việc | cả ba đều tính trước chỗ đóng |
| 8 | Gộp hồ sơ, nhập gói có hai việc cùng cảnh | giữ cả hai (như nay ở phần gói) |
| 9 | Việc có câu «Thằng nhỏ đá bóng làm bể đó bác», sao lưu, phục hồi; gói cũ không có trường | còn nguyên; trống |
| 10 | Gửi lại lượt tạo cùng `op_id`, khác câu | `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (gồm phần gói) và bộ thử; **một** migration mới, số kế tiếp ở `docs/phat-trien/sqlite/workspace/m06_prop/`; `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` (hàng MD-02); `src-tauri/src/tests/module_hooks.rs` (chỉ thêm trường khi dựng dữ liệu). Không lệnh Tauri.

## Hợp đồng

- Bỏ phép cấm `vacant` ở Chương và cảnh, như [P-K03](P-K03-menh-de-bat-dau-o-nen.md) đã bỏ cho «Nền». Kho không có chỉ mục duy nhất nên không cần dựng lại bảng.
- Cột `quote TEXT NOT NULL DEFAULT ''` ở `prop_turns`, thêm bằng `ALTER TABLE`; trong gói chỉ ghi khi khác rỗng, `codec_version` giữ 1, đúng khuôn của [P-K16](P-K16-ghi-chu-cua-menh-de.md).
- Đổi sang chỗ khác, hay gắn lại, mà không gửi `sort` thì việc đứng **cuối** chỗ mới; giữ nguyên chỗ thì giữ `sort` (nay `update_turn` giữ số cũ, nên việc chuyển vào sẽ chen lên đầu cảnh).
- Hàm đặt thứ tự: nhận **cả danh sách** ID việc của một chỗ, gồm việc đang ẩn, theo thứ tự mới, ghi số mới cho cả danh sách, ghi trong một giao dịch; danh sách lệch với kho thì `conflict.state`.
- Hai ca `a_scene_holds_one_turn_per_proposition`, `a_chapter_holds_one_turn_per_proposition` và ca `occupied` của việc mất cảnh đổi kỳ vọng theo Bất biến 1.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 200 việc một mệnh đề, 20 việc một cảnh; câu tới 2.000 chữ.
- **Ngoài miền:** gắn câu vào đúng đoạn văn; «đã biết từ trước» (chờ chủ dự án).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 6 đỏ trước khi sửa.
- [ ] Bộ thử của P-M41, P-M67, P-M70, P-M91, P-M92 đạt; ngoài ba ca nêu trên không đổi kỳ vọng nào.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh ([P-E41](P-E41-lenh-tauri-menh-de.md)), màn ([P-E42](P-E42-noi-man-menh-de.md)).

## Bàn giao

Điền trước khi mở PR.
