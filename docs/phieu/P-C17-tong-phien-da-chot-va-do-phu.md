# P-C17 · Bộ ghi phiên giữ tổng thời gian viết đã chốt kèm căn cứ độ phủ

- **Tạo lúc** 2026-12-17 18:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md) (B1 chuyển sang đây), lệnh Tauri Hành trình (P-B44, dự kiến).
- **Bản sửa của** Không có. Tách từ B1 của PR #323 theo quyết định TL trên #323 (issuecomment-7798862002) và Dừng vá vòng 3. Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15. Sửa 20/12 theo mô phỏng [#431](https://github.com/nguyenvanhoang0/Lilikan/pull/431), chủ dự án đồng ý 08:37 (mục Chốt 20/12).

- **Làn** C · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md); **Mở khóa** [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md), P-B44 (dự kiến)

## Mục lục đọc

**6 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C17`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1140–1158 | 1140–1158 | 606 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 410–420 | 410–420 | 719 |
| 3 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | toàn tệp | 1–100 | 578 |
| 4 | `docs/phieu/P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md` | Quyết định TL 17/12 (gỡ Dừng vá sau vòng 3, PR #323) | 46–53 | 165 |
| 5 | `docs/phat-trien/sqlite/journal/nen/0002_n6_khoang_chua_do.sql` | dòng 1–24 | 1–24 | 251 |
| 6 | `docs/phat-trien/sqlite/journal/nen/0003_n6_phuc_hoi_khoang_chua_do.sql` | dòng 1–6 | 1–6 | 70 |

## Mục tiêu

M8 phân biệt được **chưa có dữ liệu**, **0 đã đo** và giá trị đo, cả sau khi dọn quãng chi tiết. Kiểm bằng: phiên đóng sạch có hai lượt gõ cách 61 giây → 0 ms; phiên đủ căn cứ 500 ms → vẫn 500 ms sau khi dọn quãng; phiên khôi phục sau ngắt không chứng minh được độ phủ → chưa có dữ liệu.

## Phạm vi sửa

`foundation/n6_framework/session_recorder/` và migration mới số kế tiếp ở `docs/phat-trien/sqlite/journal/nen/` (bảng N6), kèm mục sổ chủ sinh bằng `kiem_tra.py --tao-so` và số kỳ vọng Journal ở `foundation/n1_vault/storage/tests.rs` tăng thêm đúng số bảng, số migration của phiếu này (P-M31 đã gộp: migration mới của N6 là `0004_n6_*.sql`; không ghi số tuyệt đối, bên gộp sau lấy main rồi cộng). `modules/m08_journey/sessions.rs`: chỉ đổi phần đọc tổng sang bảng mới; `modules/m08_journey/tests.rs`: sửa các bộ thử đang khẳng định hành vi cũ (ghi lý do trong PR). Không ghi bảng N6 từ M8.

## Hợp đồng

- Bảng mới của N6 (tên người làm chọn theo quy ước `act_*`): một hàng mỗi (phiên đã khép, ngày địa phương của phần quãng), cùng ID phiên; phiên qua nửa đêm có hai hàng, chia ở nửa đêm như 17 §6.6 và 09 RS-12 (sửa 20/12); `active_ms` có thể rỗng (rỗng = thiếu căn cứ, 0 = đã đo không có quãng tích cực), ghi **cùng giao dịch khép phiên**, tính từ quãng N6 theo đồng hồ đơn điệu.
- Phiên khôi phục sau ngắt: chỉ ghi số khi chứng minh được độ phủ đến mốc khép; không thì `active_ms` rỗng ở mọi hàng của phiên đó.
- Dọn quãng chi tiết theo hạn giữ không đổi hàng tổng phiên; tổng theo ngày gộp như 17 §6.6.
- Phiên cũ trước migration: không có hàng → M8 coi là chưa có dữ liệu.
- M8 đọc hàng này; không suy ngược từ tổng ngày, không tự cộng quãng.

- **Điểm nối (18/12, P-M23 đã gộp `819cd45`):** M8 đọc phiên ở `modules/m08_journey/sessions.rs` `list_sessions` (dòng 78); thay phần tổng thời gian ở đó bằng đọc bảng mới của N6. Bộ ghi phiên khép phiên ở `foundation/n6_framework/session_recorder/`.

**Chốt 20/12** (mô phỏng [#431](https://github.com/nguyenvanhoang0/Lilikan/pull/431), đọc trên `02a5f44` trước #452; ca 5 và Bất biến 1 dự thảo trong báo cáo đã cũ):

- Phiên `interrupted_estimated` ở v0 luôn ghi hàng `active_ms` rỗng cho **mọi** ngày phiên chạm (không tìm cách suy độ phủ sau ngắt). Phiên khép trước migration không có hàng; M8 coi cả hai là chưa có dữ liệu.
- Tên bảng do người làm đặt theo `act_*`; gợi ý `act_session_day_totals` để khỏi nhầm với `act_daily_totals`.
- Khép phiên kiểm `changes == 1` khi `UPDATE act_sessions … WHERE ended_utc_ms IS NULL`, để lượt khép cũ không ghi đè phiên đã khép `interrupted_estimated`.
- Phát hiện đồng hồ nhảy tiến trong `tick()` ngoài phạm vi phiếu này.

## Miền hỗ trợ

MHT-02, MHT-04 (đồng hồ, múi giờ), MHT-05.

## Bất biến

1. Mỗi phiên viết đã khép có tối đa một hàng tổng cho mỗi ngày địa phương nó chạm, ghi cùng giao dịch khép.
2. `active_ms` rỗng khi và chỉ khi không chứng minh được độ phủ.
3. Dọn quãng không đổi `active_ms` đã ghi.

## Bảng ca

| Ca | Phiên | Biến cố | Kết quả M8 |
|---|---|---|---|
| 1 | Đóng sạch, hai lượt gõ cách 61 giây | — | 0 ms |
| 2 | Đóng sạch, quãng 500 ms | dọn quãng | 500 ms |
| 3 | Quãng 1.000 ms bền, ngắt trước lô sau | mở lại | chưa có dữ liệu |
| 4 | Đóng sạch | mất điện trước commit khép | không có hàng, phiên chưa khép |
| 5 | 23:50 đến 00:20, 6 phút tích cực trước và 8 phút sau nửa đêm | — | hàng 03/12 là 6 phút, hàng 04/12 là 8 phút, một ID phiên |
| 6 | Đổi đồng hồ giữa phiên (MHT-04): lùi, đổi múi giờ, và nhảy tiến `utc_ms` +1 giờ trong 2 s đơn điệu | — | tổng theo đồng hồ đơn điệu (2 s, không phải 1 giờ) |

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Migration và ghi tổng khi khép
- [x] M8 đọc tổng mới
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Sáu ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Ca B1 của PR #323 (61 giây → 0 ms) đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #461, CI 5/5, gộp cede84e 20/12).

## Không làm

Số ghi chú (P-M31), mục tiêu (P-M29), lệnh Tauri.

## Bàn giao

- **Đã đọc** 12/12 mục bước `bat-dau`, 5/5 mục `tiep-tuc`, 6/6 mục phiếu và 1/1 mục `ma-rust`. Ngoài mục lục, đọc Bảng ca, Hợp đồng, Phạm vi, Tiến độ và Nghiệm thu của phiếu để làm ca đỏ. Đối chiếu RS-12, PR #431, #452 và quyết định trên #461 về chia ngày và lọc M8. Xem `session_recorder/{mod,storage,tests}.rs`, `m08_journey/{sessions,tests}.rs` và `workspace_marks/durability.rs` để đặt phép đo. Tra danh mục, sổ chủ, `SO_HUU.toml`, mẫu PR, `phieu-viec.md` và `duyet-pr.md` để kiểm phạm vi và bàn giao. Xem `setup_env.sh`, `quick_check.py` và các job trong `kiem.yml` để xác định bộ kiểm tại Cloud và CI.
- **Đã xong** N6 cộng thời lượng đơn điệu theo ngày và ghi `act_session_day_totals` cùng commit khép. Phiên phục hồi có hàng `NULL` cho từng ngày có dấu vết bền. Lô khép cũ giữ nguyên các hàng đó. M8 đọc tổng cả phiên từ N6 và lọc theo ngày bắt đầu. [PR #461](https://github.com/nguyenvanhoang0/Lilikan/pull/461).
- **Kiểm** 11 bài thử đỏ trên mã cũ và xanh sau sửa, bao phủ đủ sáu ô và điều kiện duyệt. Đã kiểm 0 ms, 500 ms sau khi xác nhận xóa quãng, phiên cũ, khép trước commit và lượt đối chứng, hai hàng cùng ID, lùi giờ, đổi múi giờ và nhảy tiến. Rustfmt, Clippy lõi, bộ thử lõi (1.004 đạt, 1 bỏ qua), DDL, hợp đồng, `tools/check_*.py` và ba lệnh pnpm đạt tại Cloud. Cloud thiếu GLib cho Rust toàn workspace. Kết quả Linux và Windows xem ở CI trên PR.
- **Còn mở** Duyệt P-C17. P-M29 và P-B44 (dự kiến) theo phụ thuộc của phiếu.
- **Tiêu hao** 2 phiên. Chưa có số đo hạn mức 5 giờ và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

Không còn câu hỏi mở. [Xác nhận kế hoạch](https://github.com/nguyenvanhoang0/Lilikan/pull/461#issuecomment-7879148798) chốt rằng `list_sessions` giữ lọc theo ngày bắt đầu và trả tổng cả phiên.
