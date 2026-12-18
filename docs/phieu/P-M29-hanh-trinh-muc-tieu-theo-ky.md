# P-M29 · Hành trình viết: mục tiêu theo kỳ, tạm dừng và đổi chỉ tiêu giữ kỳ cũ

- **Tạo lúc** 2026-12-18 11:20 (UTC+07:00)
- **Ảnh hưởng đến** `modules/m08_journey/`, lệnh Hành trình (P-B44), trang Hành trình (P-B49).
- **Bản sửa của** Không có. Dự kiến đợt 3 (7D bước 3), viết 18/12 sau khi P-M23 gộp.

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) (đo theo phút); **Mở khóa** P-B44, P-B49 (dự kiến)

## Mục lục đọc

**3 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M29`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 3. Chức năng và mức | 1110–1139 | 808 |
| 2 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 13–33 | 13–33 | 123 |
| 3 | `docs/phieu/P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md` | Hợp đồng | 32–41 | 258 |

## Mục tiêu

Tác giả đặt mục tiêu 500 chữ mỗi ngày cho Truyện A từ 01/12; ngày 05/12 đổi thành 800 thì 01–04/12 vẫn đọc theo 500, từ 05/12 theo 800; tạm dừng 10–12/12 thì ba ngày đó hiện «Tạm dừng», không tính là trượt. Đo theo chữ, phút, số phiên hoặc số Chương đã xác nhận mốc trong kỳ.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` (tệp mới cho mục tiêu, bộ thử).

## Hợp đồng

- Bảng `journey_goals`, `journey_goal_periods` có sẵn. Đổi chỉ tiêu đóng kỳ hiện hành (`end_day`) và mở kỳ mới số kế tiếp; không sửa kỳ cũ.
- Tạm dừng và tiếp tục là kỳ có `paused = 1`; `state` của mục tiêu theo DDL (`active`, `paused`, `done`, `archived`).
- Đo: `words` từ số đếm của bộ ghi phiên N6 theo ngày bắt đầu phiên; `minutes` từ tổng phiên đã chốt của P-C17 (rỗng là chưa có dữ liệu, không tính 0); `sessions` đếm phiên đã khép; `chapters` đếm Chương xác nhận mốc trong kỳ qua tiến độ N2 (P-A31), mỗi Chương một lần mỗi kỳ.
- Ngày theo múi giờ lúc bắt đầu phiên (17 §6.6); phiên qua nửa đêm tính cho ngày bắt đầu.
- Khi theo dõi tắt ở phạm vi: không tạo phiên mới, mục tiêu hiện «Tạm dừng do tắt theo dõi», không tính trượt.

## Miền hỗ trợ

MHT-02, MHT-04 (đồng hồ, múi giờ).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Tạo, sửa, tạm dừng, đổi chỉ tiêu
- [ ] Đọc tiến độ theo kỳ cho bốn cách đo
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu: kỳ 1 (01–04/12, 500), kỳ 2 (từ 05/12, 800), tạm dừng 10–12/12 đọc đúng từng ngày.
- [ ] Phiên bắt đầu 23:50 ngày 03/12, kết thúc 00:20 ngày 04/12: chữ và phút tính cho 03/12.
- [ ] Phiên thiếu căn cứ (tổng P-C17 rỗng): mục tiêu theo phút hiện «Chưa có dữ liệu» cho ngày đó, không tính 0.
- [ ] Một Chương xác nhận mốc hai lần trong cùng kỳ: đếm 1.
- [ ] Tắt theo dõi rồi bật lại: lịch sử kỳ giữ nguyên.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chuỗi ngày (`journey.streak`); ghim mục tiêu lên Thư viện; lệnh Tauri (P-B44); giao diện (P-B49).

## Bàn giao
