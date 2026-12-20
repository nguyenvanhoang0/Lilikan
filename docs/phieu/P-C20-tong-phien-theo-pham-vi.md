# P-C20 · Bộ ghi phiên giữ tổng thời gian đã chốt theo từng phạm vi

- **Tạo lúc** 2026-12-20 20:15 (UTC+07:00)
- **Ảnh hưởng đến** [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) (mục tiêu theo Truyện đọc bảng mới; ca «một phiên viết ở A rồi B» đang chờ trên #475), danh sách phiên lọc theo Truyện của M8 (phiếu sau), lệnh Tauri Hành trình (P-B44, dự kiến).
- **Bản sửa của** [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) (đã gộp #461). Theo Quyết định TL trên #475 (20/12 19:11, điểm 2): `act_session_day_totals` khóa theo (phiên, ngày), không có phạm vi, mà một phiên có thể viết ở Truyện A rồi B (`observe_doc_change` không khép phiên), nên đọc theo `act_sessions.scope_id` tính phút ở B vào A. Chủ dự án đồng ý mở phiếu 20/12 20:10.

- **Làn** C · **Bước** Đợt 3 (7D) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) đã gộp 20/12, #461); **Mở khóa** [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) (ca phiên chạm hai Truyện)

## Mục lục đọc

**6 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C20`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-C17-tong-phien-da-chot-va-do-phu.md` | Hợp đồng | 31–47 | 317 |
| 2 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 36–96 | 36–96 | 322 |
| 3 | `docs/phat-trien/sqlite/journal/nen/0004_n6_tong_phien_theo_ngay.sql` | dòng 1–10 | 1–10 | 71 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 60–75 | 60–75 | 83 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 300–360 | 300–360 | 186 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 280–340 | 280–340 | 167 |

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
- [ ] Ca đỏ theo Bảng ca
- [ ] Migration và ghi theo phạm vi khi khép
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Tám ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đọc của M8 và mục tiêu (P-M29, phiếu M8 sau); số chữ theo phạm vi (`act_counts` đi theo Doc); lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 6/6 mục phiếu, 1/1 mục Rust. Đọc thêm các mục của P-C20 để lập kế hoạch, đối chiếu N6 và N1 trong `SO_HUU.toml` để kiểm phạm vi, xem mẫu PR để điền đúng khung.
- **Đã xong** [Kế hoạch tám ca](https://github.com/nguyenvanhoang0/Lilikan/pull/485#issuecomment-7887792897).
- **Kiểm** Cổng bắt đầu đạt, chưa có PR khác nhận phiếu. Chưa dựng môi trường hay chạy bộ thử trong phiên kế hoạch.
- **Còn mở** Chờ xác nhận kế hoạch. Phiên tiếp theo chạy tám ca đỏ trước khi sửa, rồi kiểm đầy đủ.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Khi khôi phục phiên ngắt qua nửa đêm, có lấy phạm vi từ quãng bền riêng từng ngày và dùng phạm vi phiên cho ngày thiếu quãng không?
