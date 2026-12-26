# P-A68 · Nhập được gói có Arc, cảnh, hồ sơ hay ý tưởng đang ở Lưu trữ

- **Tạo lúc** 2026-12-25 09:16 (UTC+07:00)
- **Ảnh hưởng đến** `n1_vault/import`; nhập gói và Sao chép Truyện của mọi mô-đun có dòng `objects`; phiếu nối nhập gói (dự kiến).
- **Bản sửa của** Không có. Câu hỏi 1 ở Bàn giao của [P-M49](P-M49-luu-tru-arc.md) (#818). TL tái hiện 25/12 trên `a3909f7` bằng ca tạm: Arc, cảnh, hồ sơ Wiki đều hỏng. Chủ dự án đồng ý mở phiếu 25/12 08:47. Sửa 25/12 (TL) theo mô phỏng #840, chủ dự án đồng ý 15:37: ca 9 và phần hồ sơ Wiki khi Sao chép tách sang [P-A71](P-A71-nhap-lai-sau-khi-huy-giua-chung.md), [P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md); siết ca 8, 10.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #840 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A54](P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md), [P-A58](P-A58-sao-chep-truyen-mang-du-ban-ghi-con.md), [P-M49](P-M49-luu-tru-arc.md) đã gộp); **Mở khóa** phiếu nối nhập gói (dự kiến)

## Mục lục đọc

**13 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A68`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 402–466 | 402–466 | 223 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 250–300 | 250–300 | 149 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 360–430 | 360–430 | 211 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 720–748 | 720–748 | 101 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/receipts.rs` | dòng 138–175 | 138–175 | 138 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 330–370 | 330–370 | 143 |
| 7 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 46–90 | 46–90 | 317 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/tests/exchange/arcs.rs` | dòng 1–60 | 1–60 | 216 |
| 9 | `docs/phieu/P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md` | dòng 29–50 | 29–50 | 406 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/references.rs` | dòng 243–316 | 243–316 | 223 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 183–196 | 183–196 | 36 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 252–291 | 252–291 | 105 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/tests/outside_package/replacement/matching.rs` | dòng 316–347 | 316–347 | 118 |


## Mục tiêu

«Mùa gió chướng» có Arc «Lá thư gấp tư» đang ở Lưu trữ. Tác giả xuất gói rồi nhập vào máy khác: Truyện vào đủ, Arc vẫn ở Lưu trữ, khôi phục được bằng tay. Hiện nay cả lượt nhập bị từ chối với `io.unreadable`, không có gì được ghi, và câu lỗi làm tác giả tưởng gói hỏng. Chọn Sao chép riêng cho Truyện ở chính máy cũ cũng hỏng như vậy.

Phục hồi bản sao lưu không bị lỗi này, chỉ có đường nhập gói.

## Nguyên nhân

Lô đầu ghi dòng `objects` của mục mô-đun, kèm `archive_op_id`. Dòng `archive_op` thì bị dời tới sau các lô mô-đun, vì `refers_to_module` thấy `root_object_id` là mục mô-đun. Cuối lô đầu, `check_references` thấy `objects` trỏ tới một `archive_ops` chưa có.

TL thử tạm: cho `archive_op`, `archive_op_item` đi cùng lô đầu (hai dòng này chỉ trỏ `objects`, đã có trong lô). Năm ca hỏng đều đạt, và 530 ca nhập, gói, Lưu trữ hiện có vẫn đạt. Người làm được chọn cách khác nếu giữ đủ Bất biến. Với ý tưởng, chỗ treo là `archive_op_items`: gốc là mô-đun còn con là Doc của phần nền, nên chỉ xử lý dòng `objects` sẽ sót.

## Bất biến

1. **Trạng thái đi theo gói.** Mục đang ở Lưu trữ trong gói mà kho chưa có thì vào kho vẫn ở Lưu trữ, cùng lượt, gốc, thành viên và giờ; khôi phục như mục Lưu trữ tại máy.
2. **Mỗi lô bền đều nguyên vẹn.** Sau mỗi lô đã commit không có tham chiếu treo; ngắt ở bất kỳ lô nào rồi chạy tiếp cho cùng kết quả như chạy một mạch.
3. **Không nới phép kiểm.** `check_references` giữ nguyên ở mọi lô. Gói thật sự thiếu `archive_op` vẫn là `io.unreadable`, không ghi gì.
4. **Sao chép có nhóm Lưu trữ riêng** (P-A58): bản sao trỏ lượt mới, nhóm của bản gốc không thêm, không bớt.
5. **Kho đang dùng mục, gói để ở Lưu trữ:** như hiện nay. Chưa chọn thì mục nằm ở `unresolved_items`, máy giữ đang dùng; chọn Giữ cho chính mục đó thì hết. Nhập gói không tự đưa mục đang dùng vào Lưu trữ.
6. **Mục không ở Lưu trữ không đổi hành vi**: cùng tập khóa và cùng kết quả ở biên nhận.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Arc ở Lưu trữ, nhập vào kho trống, mở lại kho, khôi phục | như Mục tiêu; Arc có đủ thành viên |
| 2 | Cảnh ở Lưu trữ; hồ sơ Wiki ở Lưu trữ; ý tưởng ở Lưu trữ | như ca 1 ở từng loại |
| 3 | Ca 1, và ca 2 với cảnh, ý tưởng: chọn Sao chép cho Truyện ở máy cũ | bản sao có Arc ở Lưu trữ với lượt riêng; khôi phục ở bản sao không đụng bản gốc |
| 4 | Quyển ở Lưu trữ cùng Chương, trong Truyện còn có cảnh Lưu trữ riêng | hai lượt tách nhau, khôi phục Quyển không kéo cảnh |
| 5 | Mục đã Lưu trữ, khôi phục, rồi Lưu trữ lại | lượt cuối đúng, hoàn tác theo đúng lượt đó |
| 6 | Kho đã có Arc đang dùng, gói để ở Lưu trữ: không chọn; Giữ cho Arc | theo Bất biến 5 |
| 7 | Nhập lại đúng gói của ca 1 | không ghi thêm, không mục nào cần chọn |
| 8 | Ngắt sau lô đầu, sau một lô mô-đun, sau lô cuối; chạy tiếp | như ca 1, một `archive_op`; ngay sau lô đầu đã có đủ lượt và mọi mục của lượt |
| 9 | Hủy sau lô đầu rồi chạy lại đúng `job_id` cũ | nhập được, đúng trạng thái |
| 10 | Sửa tay gói, bỏ dòng `archive_op` | bộ đọc gói từ chối với `io.unreadable`, chưa tạo việc nhập |
| 11 | Kho có dòng giữ chỗ của hồ sơ, gói có hồ sơ đó ở Lưu trữ | nối lại, ở Lưu trữ, lượt có đủ |
| 12 | Sao lưu và phục hồi gói của ca 1 | như trước phiếu |
| 13 | Tham chiếu treo thật lọt qua bộ đọc (dựng bằng codec giả) | `check_references` vẫn trả `io.unreadable`, kho không đổi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử của nó. Ca của M1, M2, M4 thêm vào bộ thử gói sẵn có của từng mô-đun (ngoài làn A, chỉ thêm ca, phiếu cho phép). Không đổi codec, không migration, không đổi định dạng gói, không lệnh Tauri.

## Hợp đồng

- Không đổi `ImportRequest`, `ImportPreview`, mã lỗi, `format_version`.
- Xem trước của gói ở ca 1 không đổi: hiện đã báo nhập được.
- [P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) (#766) và [P-A67](P-A67-nhap-goi-cau-hinh-theo-lua-chon.md) cũng chạm `reconcile.rs`, `apply.rs`; PR gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; gói Truyện và gói Toàn Thư viện.
- **Ngoài miền:** nhập gói làm mục đang dùng ở máy vào Lưu trữ theo gói; dọn các dòng lịch sử Lưu trữ không còn mục nào trỏ tới; «Lấy bản gói» cho Truyện có mô-đun (codec chưa hỗ trợ); Sao chép Truyện có hồ sơ Wiki, hỏng ở codec Wiki kể cả khi hồ sơ đang dùng ([P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md)); hủy giữa chừng rồi nhập bằng lượt mới ([P-A71](P-A71-nhap-lai-sau-khi-huy-giua-chung.md)).

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ (tự động II không nộp kế hoạch; bảng ca đỏ ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Sửa thứ tự ghi
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ba ca của Bảng ca đạt; ca 1–5, 7–9, 11 đỏ trước khi sửa; ca 6, 10, 12, 13 là hồi quy.
- [x] Bộ thử nhập, phục hồi, gói hiện có đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #881, duyệt vòng 1 Đạt; CI xanh, gộp `585b8be` 25/12)

## Không làm

Màn nhập gói; Sao chép riêng một Arc kèm thành viên; đổi câu lỗi `io.unreadable`.

## Bàn giao

- **Đã đọc:** 12/12 mục bước `bat-dau`, 1/1 mục `ma-rust`, 13/13 mục của phiếu, báo cáo mô phỏng #840. Đọc thêm: `apply.rs` 100–250 và 440–720 (xem `apply_record` ghi lượt ở lô đầu có khác không), `archive.rs` và bộ thử gói của M1, M2, M4 (để viết ca).
- **Đã xong:** gói có Arc, cảnh, hồ sơ, ý tưởng hay Quyển ở Lưu trữ nhập được, mở lại kho vẫn ở Lưu trữ và khôi phục được. `archive_op`, `archive_op_item` không còn bị dời sau lô mô-đun: điều kiện ở `Reconciliation::waits_for_module`. `check_references` giữ nguyên. Hai dòng này chỉ trỏ `objects`, đã có đủ ở lô đầu, kể cả khi đó là dòng giữ chỗ.
- **Bộ thử:** 16 bộ thử mới cho 13 ca và thêm một ca gói Toàn Thư viện. 12 bộ đỏ trên mã cũ, 4 bộ hồi quy (ca 6, 10, 12, 13). Bảng ở thân PR #881. Ca 13 thử tham chiếu treo ở cả lô đầu lẫn lô mô-đun.
- **Kiểm:** `fmt`, `clippy`, hai bộ kiểm tài liệu và mọi `tools/check_*.py` đạt. `cargo test`: 2.555 ca đạt, 3 ca `rebuild_faults` về chỉ mục chỉ đọc hỏng vì máy chạy bằng root; chạy lại bằng người dùng thường thì đạt. Windows chờ CI.
- **Còn mở:** #766 (P-A62) và #848 (P-A67) cũng chạm `reconcile.rs`, `apply.rs`; PR gộp sau lấy `main`. Hủy rồi nhập bằng lượt mới ở P-A71, Sao chép Truyện có hồ sơ Wiki ở P-M79.
- **Tiêu hao:** một phiên; không đo được % hạn mức và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án:** Không có.
