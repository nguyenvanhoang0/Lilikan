# P-M23 · Hành trình viết: danh sách phiên, ghi chú phiên, cột mốc và ghim

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu mục tiêu theo kỳ (P-M29, dự kiến), lệnh Tauri Hành trình và Tiến độ (P-B44, dự kiến).
- **Bản sửa của** Không có. Bước 7D, HTV-01 đến HTV-03 của 09 M8; danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** không; **Mở khóa** [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md), [P-M31](P-M31-so-ghi-chu-ben-theo-phien.md), P-M29 (dự kiến)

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

`crates/lilikan-core/src/modules/m08_journey/`. Đọc `act_sessions`, `act_spans`, `act_counts` của N6 và tình trạng Doc/phiên bản trong kho. Không ghi bảng `act_*` hay sửa phần nền, DDL, migration, lệnh Tauri. Sửa câu nghiệm thu ghim ở 09 M8 §5 theo quyết định duyệt PR #323.

## Hợp đồng

- **Danh sách phiên.** Lọc phiên `session_kind = writing` đã kết thúc theo khoảng `local_day` và phạm vi lúc bắt đầu (Tất cả, Truyện hoặc Bản thảo độc lập), mới nhất trước. Trả ngày, mốc đầu/cuối, dấu mốc cuối ước lượng, Doc đầu phiên và số ghi chú. Cộng thời lượng các quãng do N6 đo khi có mốc chốt xác định và đủ quãng cho toàn phiên. Khi thiếu căn cứ, trả `active_ms` rỗng và vẫn đọc được phiên, ghi chú cùng dấu ước lượng.
- **Đích đã làm:** trả các cặp Doc/phiên bản phân biệt từ `act_counts`, kèm tình trạng hiện diện và hoạt động. Giữ đích đã lưu trữ, giữ dấu thiếu ID phiên bản. P-B44 cho tác giả chọn khi có nhiều đích đã ghi.
- **Ghi chú phiên.** Thêm, sửa, xóa hàng `journey_session_notes`. Phiên thiếu hoặc sai loại trả `notfound.object`. Số ghi chú mới là `note_no` lớn nhất còn lưu trong phiên cộng 1. Phiên chưa có ghi chú nhận số 1.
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
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Phiên 23:50 ngày 16/12 tới 00:40 ngày 17/12 (múi +07:00): hiện ở 16/12, lọc ngày 17/12 không ra.
- [x] Phiên đóng sạch có hai quãng 20 phút và 15 phút → thời gian viết tích cực 35 phút.
- [x] Phiên chưa kết thúc không vào danh sách; phiên `usage` không vào danh sách.
- [x] Hai ghi chú cho một phiên: `note_no` 1, 2; mở lại kho đọc ra đủ.
- [x] Vòng 2 · Phiên bị ngắt sau khi ghi bền 1.000 ms và còn dấu chưa flush → tổng chưa có dữ liệu. Phiên, ghi chú và dấu kết thúc ước lượng còn đọc được. Đóng sạch cùng bốn lượt gõ → 3.000 ms.
- [x] Dọn một phần hoặc cả hai quãng qua nửa đêm của phiên cũ chưa có tổng lưu bền → tổng chưa có dữ liệu, phiên và ghi chú còn đọc được.
- [x] Lọc riêng hai bản thảo độc lập và một Truyện theo phạm vi đầu phiên.
- [x] Trả đúng đích v1, v2 theo phiên, giữ cả hai đích khi cùng phiên và đánh dấu đích đã Lưu trữ.
- [x] Ghim cột mốc «Xong cảnh chậu mai», mở lại kho tìm được cột mốc. Ẩn cột mốc giữ hàng ghim và bỏ khỏi danh sách hiển thị. Ghim cột mốc ẩn trả `conflict.state`.
- [x] `jour.goal` tắt: ghi chú và cột mốc bị từ chối, danh sách phiên vẫn đọc được.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mục tiêu, kỳ, chuỗi ngày (P-M29); tổng hợp tiến độ Chương (đọc từ P-A31 khi có); lệnh Tauri, giao diện, trang Hành trình viết.

## Bàn giao

- Đã đọc 6/6 mục bước + 5/5 mục phiếu. Đối chiếu báo cáo vòng 3, quyết định TL và phần thay đổi P-M23 trong PR TL #331 đã gộp.
- Đã đưa nhánh lên `main` tại `54ab168` và áp dụng phạm vi đã chốt. Khi chưa có căn cứ về tổng thời lượng, M8 trả `active_ms` rỗng và giữ phiên, ghi chú cùng dấu kết thúc ước lượng. Phiên đóng sạch đủ quãng vẫn trả tổng đã đo.
- Kiểm sau rebase: `cargo test --locked -p lilikan-core modules::m08_journey` đạt 11 ca. Ca đóng sạch đủ hai quãng trả 35 phút. Phiên bị ngắt hoặc đã dọn quãng vẫn đọc được cùng ghi chú khi tổng chưa có dữ liệu. Bộ Cargo fmt/Clippy/test, DDL/hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đều đạt. Bộ kiểm phiếu báo hai cột dòng/số chữ của P-C17 và P-M31 đã lệch. Lệnh in vẫn tìm đúng các mục. Kết quả CI ở tab Checks.
- Đã gộp: PR #323 (`819cd45`), lethihaha Đạt theo phạm vi đã chốt trên `b70a827`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50053997066). Các ca B1 được giao cho [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md). Số ghi chú bền được giao cho [P-M31](P-M31-so-ghi-chu-ben-theo-phien.md). P-B44 chờ hai phiếu này trước khi dùng hai hợp đồng.
- Tiêu hao 1 lượt xác nhận lại phạm vi. Hạn mức 5 giờ và đỉnh ngữ cảnh chưa có số đo.
