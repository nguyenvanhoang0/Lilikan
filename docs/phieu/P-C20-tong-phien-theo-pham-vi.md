# P-C20 · Bộ ghi phiên giữ tổng thời gian đã chốt theo từng phạm vi

- **Tạo lúc** 2026-12-20 20:15 (UTC+07:00)
- **Ảnh hưởng đến** [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) (mục tiêu theo Truyện đọc bảng mới; ca «một phiên viết ở A rồi B» đang chờ trên #475), danh sách phiên lọc theo Truyện của M8 (phiếu sau), lệnh Tauri Hành trình (P-B44, dự kiến).
- **Bản sửa của** [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) (đã gộp #461). Theo Quyết định TL trên #475 (20/12 19:11, điểm 2): `act_session_day_totals` khóa theo (phiên, ngày), không có phạm vi, mà một phiên có thể viết ở Truyện A rồi B (`observe_doc_change` không khép phiên), nên đọc theo `act_sessions.scope_id` tính phút ở B vào A. Chủ dự án đồng ý mở phiếu 20/12 20:10.

- **Làn** C · **Bước** Đợt 3 (7D) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) đã gộp 20/12, #461); **Mở khóa** [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) (ca phiên chạm hai Truyện)

## Mục lục đọc

**6 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C20`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-C17-tong-phien-da-chot-va-do-phu.md` | Hợp đồng | 31–47 | 317 |
| 2 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 36–96 | 36–96 | 322 |
| 3 | `docs/phat-trien/sqlite/journal/nen/0004_n6_tong_phien_theo_ngay.sql` | dòng 1–10 | 1–10 | 71 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 60–75 | 60–75 | 83 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 300–366 | 300–366 | 192 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 281–389 | 281–389 | 362 |

## Mục tiêu

Một phiên viết 20 phút tích cực ở Truyện A rồi mở Doc của Truyện B viết thêm 10 phút, khép phiên. Đọc tổng theo phạm vi ra A 20 phút, B 10 phút, cùng một ID phiên; tổng cả phiên vẫn 30 phút như P-C17. Hiện chỉ có hàng (phiên, ngày) 30 phút, và mọi bên đọc theo `act_sessions.scope_id` tính cả 30 phút vào A.

## Bất biến

1. Bảng mới của N6 (gợi ý `act_session_day_scope_totals`, quy ước `act_*`): một hàng cho mỗi (phiên đã khép, ngày địa phương của phần quãng, phạm vi), ghi **cùng giao dịch khép** với hàng của `act_session_day_totals`. Phạm vi theo `Scope` của bộ ghi: `scope_kind` thuộc `all`, `story`, `standalone`; `scope_id` là ID Truyện, ID Doc bản thảo độc lập, hoặc `x''` cho `all` (cùng cách mã hóa với `act_daily_totals`).
2. Với mỗi (phiên, ngày): tổng `active_ms` các hàng phạm vi bằng `active_ms` của hàng `act_session_day_totals` cùng ngày. Hàng ngày rỗng (thiếu căn cứ, phiên `interrupted_estimated`) thì mọi hàng phạm vi của ngày đó cũng rỗng; mỗi phạm vi phiên đã chạm (theo quãng bền) có một hàng, không có quãng bền thì một hàng theo phạm vi của phiên.
3. Chia theo phạm vi dùng cùng số đo đơn điệu và cùng biên nửa đêm với `add_interval` (P-C17): mỗi phần quãng cộng vào đúng (ngày, phạm vi) của `Target` lúc đó; không chia lại theo đồng hồ tường.
4. `act_session_day_totals` giữ nguyên hành vi, M8 hiện tại không đổi. Dọn quãng chi tiết không đổi hàng phạm vi.
5. Phiên khép trước migration không có hàng phạm vi; bên đọc theo phạm vi coi phiên đó chỉ thuộc `act_sessions.scope_id`/`doc_id` như trước (ghi trong Hợp đồng để P-M29 dùng).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | hàng A 20 phút, B 10 phút, cùng ID phiên; hàng ngày 30 phút |
| 2 | Phiên chỉ ở Truyện A | một hàng phạm vi A, bằng hàng ngày |
| 3 | 23:50 ở A tới 00:20 ở B, đổi Truyện lúc 00:05 | ngày 1: A; ngày 2: A phần sau nửa đêm và B; tổng mỗi ngày khớp hàng ngày |
| 4 | Phiên `interrupted_estimated` chạm A và B | các hàng phạm vi rỗng, khớp hàng ngày rỗng |
| 5 | Bản thảo độc lập rồi Truyện A | hàng `standalone` theo ID Doc và hàng `story` A |
| 6 | Ghi ở phạm vi `all` (tắt ghi theo Truyện) | một hàng `all`, `scope_id = x''` |
| 7 | Dọn quãng chi tiết sau khép | hàng phạm vi không đổi |
| 8 | Lô khép cũ chạy lại sau khi phiên đã khép `interrupted_estimated` | không thêm hay đổi hàng phạm vi (`changes == 1` như P-C17) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/session_recorder/` (cộng theo phạm vi, ghi khi khép, bộ thử) và migration mới số kế tiếp `docs/phat-trien/sqlite/journal/nen/0005_n6_*.sql`, kèm mục sổ chủ sinh bằng `kiem_tra.py --tao-so` và số kỳ vọng Journal ở `foundation/n1_vault/storage/tests.rs` tăng đúng một bảng, một migration (không ghi số tuyệt đối; bên gộp sau lấy main rồi cộng).

## Hợp đồng

- Không đổi lệnh. Không đổi `act_session_day_totals` (không sửa migration 0004).
- Bên đọc theo phạm vi (P-M29, phiếu M8 sau) đọc bảng mới; phiên không có hàng phạm vi thì dùng `act_sessions.scope_id`/`doc_id` (Bất biến 5). Câu này là lời đáp cho ca chờ của P-M29 trên #475.
- Không thêm mã danh mục; tên bảng theo quy ước `act_*` và ghi vào sổ chủ của N6.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04 (đồng hồ, múi giờ), MHT-05; một tiến trình ghi phiên.
- Ngoài miền: tách lại hàng của phiên khép trước migration; số chữ theo phạm vi; đa tiến trình.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Migration và ghi theo phạm vi khi khép
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #485, Hà Đạt vòng 1, CI 5/5, gộp aaa6943 20/12).

## Không làm

Đọc của M8 và mục tiêu (P-M29, phiếu M8 sau); số chữ theo phạm vi (`act_counts` đi theo Doc); lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 6/6 mục phiếu, 1/1 mục Rust. Đọc thêm phần nhận và nghiệm thu P-C20, mẫu PR, dòng N1/N6 trong `SO_HUU.toml` để kiểm phạm vi. Xem `mod.rs`, `storage.rs` của bộ ghi để nối đường khép, phục hồi và dọn quãng, bộ thử P-C17 để dùng lại đồng hồ và truy vấn, `storage/tests.rs` N1 để chỉnh kỳ vọng Journal. Tra `[n6.journal]` cho dữ liệu thử.
- **Đã xong** N6 cộng từng phần đo theo ngày và phạm vi gốc. Migration 0005 thêm `act_session_day_scope_totals`. Tổng ngày và phạm vi ghi cùng giao dịch khép. Đã thực hiện cả hai điều kiện duyệt trên #485.
  1. Tổng các phần khớp P-C17, kể cả khi 1.001 ms chia 500 và 501 ms. Ngày đã đo thiếu cặp tích cực ghi 0 theo phạm vi phiên.
  2. Lỗi ghi phạm vi thứ hai hoàn tác cả lượt khép. Phát lại lô cũ sau khôi phục giữ nguyên hai bảng tổng. Kho trước 0005 giữ phạm vi và tổng ngày cũ, không sinh hàng phạm vi.
- **Kiểm** 8/8 ca đỏ thật trước sửa. Cả 14 ca P-C20 đạt với migration thật. Đạt fmt, Clippy, cargo test (1.302 đạt, 3 bỏ qua), SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh kiểm app. Máy thiếu sudo nên dùng Rust và thư viện Tauri trong thư mục tạm.
- **Còn mở** P-M29 đọc tổng phạm vi và dùng phạm vi phiên khi chưa có hàng. Không đổi M8 trong phiếu này.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn. Theo chốt #485, phiên ngắt lấy phạm vi từ quãng bền riêng từng ngày P-C17. Ngày thiếu quãng dùng phạm vi phiên. Tất cả các hàng này ghi NULL.
