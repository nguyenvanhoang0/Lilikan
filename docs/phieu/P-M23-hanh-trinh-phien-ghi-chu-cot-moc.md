# P-M23 · Hành trình viết: danh sách phiên, ghi chú phiên, cột mốc và ghim

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu mục tiêu theo kỳ (P-M29, dự kiến), lệnh Tauri Hành trình và Tiến độ (P-B44, dự kiến).
- **Bản sửa của** Không có. Bước 7D, HTV-01 đến HTV-03 của 09 M8; danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** linhLan22
- **Cần có trước** không; **Mở khóa** P-M29, P-B44 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M23`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1110–1118 | 1110–1118 | 158 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1140–1158 | 1140–1158 | 606 |
| 3 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | toàn tệp | 1–68 | 375 |
| 4 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 30–75 | 30–75 | 245 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 420–480 | 420–480 | 253 |

Ngoài bảng: `foundation/n1_vault/storage/mod.rs` (`DbFile::Journal`, `Vault::read`, `Vault::write`), `modules/m02_wiki/mod.rs` (kiểu mô-đun và kiểm tính năng).

## Mục tiêu

Tác giả xem danh sách phiên viết (ngày theo múi giờ lúc bắt đầu, thời gian viết tích cực, Doc đã làm), ghi chú cho một phiên, tạo và đặt tên cột mốc cá nhân hoặc của Truyện, ẩn và ghim cột mốc. Kiểm bằng: một phiên bắt đầu 23:50 ngày 16/12, kết thúc 00:40 ngày 17/12 hiện ở ngày 16/12; ghi chú «Viết xong cảnh chậu mai» đọc lại sau khi mở lại kho.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` (tệp mới theo ca dùng và bộ thử). Đọc `act_sessions`, `act_spans` của N6 bằng SQL chỉ đọc; không ghi bảng `act_*`. Không sửa phần nền, DDL, migration, lệnh Tauri.

## Hợp đồng

- **Danh sách phiên:** phiên `session_kind = writing` đã kết thúc, lọc theo khoảng `local_day` và phạm vi (`scope_id` hoặc không lọc), mới nhất trước; mỗi phiên kèm `local_day`, `started_utc_ms`, `ended_utc_ms`, thời gian viết tích cực (tổng `act_spans.measured_ms` của phiên), `doc_id`, số ghi chú. Phiên chưa kết thúc không hiện.
- **Ghi chú phiên:** thêm (số `note_no` tăng dần trong phiên), sửa, xóa hàng `journey_session_notes`; phiên không có hoặc không phải `writing` → `notfound.object`.
- **Cột mốc:** tạo `journey_milestones` (`scope_kind` `personal` hoặc `story` kèm `scope_id`), đặt tên, đặt `reached_day` (`YYYY-MM-DD`), ẩn và hiện (`hidden`), không xóa cứng.
- **Ghim:** thêm, gỡ, đổi thứ tự hàng `journey_pins` kiểu `milestone`; ghim cột mốc đang ẩn → `conflict.state`.
- Ghi kiểm `jour.goal` bật ở phạm vi Thư viện; tắt thì `conflict.state`. Đọc phiên và cột mốc vẫn chạy khi tắt (lịch sử giữ, 09 M8 «Dừng ghi nhận»).
- Không phát sự kiện mới. Không tính lại thời gian viết theo cách khác bộ ghi.

## Miền hỗ trợ

Chỉ các mã MHT; ranh giới thời gian theo bất biến bộ ghi phiên ở 17 §6.6 (đã có ở N6). Trong miền: vài nghìn phiên. **Ngoài miền:** mục tiêu và kỳ (P-M29), bản ghi thủ công `journey_manual_entries`, chuỗi ngày, ghim mục tiêu và tóm tắt, xuất nhật ký cá nhân.

## Quyết định TL 17/12 (gỡ Dừng vá sau vòng 3, PR #323)

Chủ dự án giao TL gỡ rối. Hướng đã chọn: **gộp phần đã chắc, tách phần còn lỗi** (duyệt PR §7).

- **Tổng thời lượng chính xác (B1)** chuyển sang [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md): N6 ghi tổng mili giây đã chốt kèm độ phủ, M8 đọc. Trong phạm vi P-M23: phiên không chứng minh được độ phủ trả **chưa có dữ liệu** (`active_ms` rỗng), phiên và ghi chú vẫn đọc được. Ca «hai lượt gõ cách 61 giây → 0 ms» và «500 ms vẫn 500 ms sau dọn quãng» là nghiệm thu của P-C17, không phải của P-M23.
- **Số ghi chú bền** chuyển sang [P-M31](P-M31-so-ghi-chu-ben-theo-phien.md); P-M23 giữ cách cấp số hiện tại.
- Ô Nghiệm thu «Phiên có hai quãng 20 phút và 15 phút: 35 phút» giữ cho phiên đóng sạch. #323 gộp sau khi người duyệt xác nhận lại phần M8 đã đạt theo phạm vi này (không tính vòng mới).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Danh sách phiên
- [x] Ghi chú phiên
- [x] Cột mốc và ghim
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Phiên 23:50 ngày 16/12 tới 00:40 ngày 17/12 (múi +07:00): hiện ở 16/12, lọc ngày 17/12 không ra.
- [x] Phiên có hai quãng 20 phút và 15 phút: thời gian viết tích cực 35 phút.
- [x] Phiên chưa kết thúc không vào danh sách; phiên `usage` không vào danh sách.
- [x] Hai ghi chú cho một phiên: `note_no` 1, 2; mở lại kho đọc ra đủ.
- [x] Ẩn cột mốc đã ghim: ghim còn hàng nhưng không trả trong danh sách ghim hiển thị; ghim cột mốc ẩn: `conflict.state`.
- [x] `jour.goal` tắt: ghi chú và cột mốc bị từ chối, danh sách phiên vẫn đọc được.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mục tiêu, kỳ, chuỗi ngày (P-M29); tổng hợp tiến độ Chương (đọc từ P-A31 khi có); lệnh Tauri, giao diện, trang Hành trình viết.

## Bàn giao

