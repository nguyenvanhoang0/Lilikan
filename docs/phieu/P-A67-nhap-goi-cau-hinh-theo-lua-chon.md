# P-A67 · Nhập gói: cấu hình của Truyện khác nhau thì theo lựa chọn Giữ hay Lấy

- **Tạo lúc** 2026-12-25 08:30 (UTC+07:00)
- **Ảnh hưởng đến** `n1_vault/import`; [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) (xem trước), phiếu nối nhập gói (dự kiến).
- **Bản sửa của** Không có. Mô phỏng #808 của P-A64 chạy thử trên mã 25/12: hai kho cùng Truyện khác một tính năng, nhập với Giữ hay Lấy đều vẫn `conflict.state`. Chủ dự án đồng ý mở phiếu 25/12 08:26.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A67`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 607–655 | 607–655 | 122 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 943–957 | 943–957 | 40 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 664–700 | 664–700 | 130 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 88–160 | 88–160 | 192 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 160–285 | 160–285 | 401 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 505–530 | 505–530 | 233 |
| 7 | `docs/phat-trien/sqlite/workspace/nen/0007_n6_cau_hinh.sql` | dòng 1–86 | 1–86 | 502 |
| 8 | `crates/lilikan-core/tests/import_package/reconciliation.rs` | dòng 92–185 | 92–185 | 253 |


## Mục tiêu

Gói «Mùa gió chướng» xuất lúc Mệnh đề đang tắt. Ở máy, tác giả đã bật Mệnh đề. Nhập lại gói, chọn **Giữ bản ở máy** cho Truyện: Mệnh đề vẫn bật, nhập xong không còn mục nào chưa xử lý. Chọn **Lấy bản gói**: Mệnh đề tắt như trong gói, cũng không còn mục nào chưa xử lý.

Hiện nay chọn cách nào thì dòng tính năng đó vẫn nằm ở `unresolved_items`, nên màn sẽ báo «còn mục chưa xử lý» mãi. Lý do: các dòng cấu hình không có ID riêng, nên phép nhập không tìm được lựa chọn nào cho chúng.

## Bất biến

1. **Cấu hình theo chủ của nó.** Dòng cấu hình của Truyện theo lựa chọn của Truyện. Dòng của Quyển theo lựa chọn của Quyển; Quyển không có lựa chọn riêng thì theo Truyện.
2. **Giữ** thì mọi dòng cấu hình khác nhau ở lại như máy. **Lấy** thì các dòng đó nhận giá trị của gói. Kết quả ghi trong biên nhận là `keep_local` hoặc `take_incoming`.
3. **Chưa chọn thì không đoán:** vẫn `conflict.state` ở `unresolved_items` như hiện nay, không ghi dòng đó.
4. **Lấy không xóa.** Dòng chỉ có ở máy thì ở lại; dòng chỉ có trong gói thì thêm vào như hiện nay, dù chọn cách nào.
5. **Chỉ khác giờ sửa thì không phải khác.** Hai dòng cùng giá trị mà khác `updated_utc_ms`, `received_utc_ms` được coi là giống, không hỏi, không ghi.
6. **Cấu hình của Thư viện không đổi.** Nhập gói của một Truyện không bao giờ sửa cấu hình Thư viện ở máy.
7. **Chỉ cấu hình.** Tên, mô tả, ảnh bìa của Truyện và tên, vị trí của Chương giữ đúng cách hiện nay, kể cả việc «Lấy bản gói» chưa lấy được chúng.
8. **Dừng giữa chừng rồi chạy tiếp** cho cùng kết quả như chạy một mạch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, Giữ; Lấy; mở lại kho rồi đọc cấu hình | như Mục tiêu; `unresolved_items` trống cả hai lần |
| 2 | Như ca 1, không chọn gì | dòng đó ở `unresolved_items`, máy không đổi |
| 3 | Mỗi loại dòng ở Hợp đồng khác nhau một chỗ, Giữ; Lấy | đúng giá trị của bên được chọn |
| 4 | Quyển 2 có mức Timeline khác: chọn Lấy cho Truyện; chọn Giữ cho Quyển 2, Lấy cho Truyện | Quyển theo gói; Quyển theo máy, Truyện theo gói |
| 5 | Dòng chỉ có ở máy; dòng chỉ có trong gói; chọn Lấy | cả hai đều có sau khi nhập |
| 6 | Cùng giá trị, khác giờ sửa | không hỏi, giờ sửa ở máy giữ nguyên |
| 7 | Gói Toàn Thư viện, cấu hình Thư viện khác nhau | như hiện nay |
| 8 | Tạo bản sao riêng của Truyện | bản sao mang cấu hình của gói, bản ở máy không đổi |
| 9 | Khác cả tên Truyện lẫn tính năng, chọn Lấy | tính năng theo gói; tên vẫn ở `unresolved_items` như hiện nay |
| 10 | Ngắt sau khi ghi một dòng cấu hình, chạy tiếp | cùng kết quả; mỗi dòng một biên nhận |
| 11 | Ngoại lệ quy tắc đã thu hồi ở máy, chưa thu hồi trong gói: Giữ; Lấy | vẫn thu hồi; hết thu hồi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử (`tests/import_package/`). Không migration, không lệnh Tauri, không đổi định dạng gói, không đổi mã lỗi.

[P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) (#766) đang sửa cùng `reconcile.rs`, `apply.rs`; PR gộp sau lấy `main`.

## Hợp đồng

- **Loại dòng thuộc phiếu:** `scope_setting`, `module_preference`, `feature_override`, `policy_rule`, `kit_apply` (chủ là `target_id`), `story_received_default` (chủ là `story_id`), `policy_exception` (chủ là Truyện của `context_id`).
- `record_decision` trả lựa chọn của chủ cho các loại này; Quyển tìm về Truyện bằng dòng `volume` trong gói. Quyết định vẫn gửi theo ID Truyện, Quyển như hiện nay: không thêm trường vào Req.
- **Lấy** ghi đè mọi cột không thuộc khóa bằng giá trị của gói, trong cùng giao dịch với phần còn lại.
- Cột giờ không so (Bất biến 5) khai ở bảng `metadata` của `records.rs`, không viết riêng trong phép so.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; gói một Truyện và gói Toàn Thư viện.
- **Ngoài miền:** bật tắt kéo theo giữa các tính năng sau khi lấy bản gói (phép đọc cấu hình tự tính như nay); chọn riêng từng dòng cấu hình; trộn hai bộ cấu hình; «Lấy bản gói» cho Truyện có dữ liệu mô-đun mà codec chưa hỗ trợ lấy: thử 25/12, Truyện có Timeline thì lượt nhập đã dừng với `db.integrity` trước phiếu này ([P-M76](P-M76-nhap-goi-lay-ban-goi-timeline.md)). Các ca chọn Lấy dùng Truyện không có dữ liệu mô-đun.

## Tiến độ

- [ ] Kế hoạch: bất biến → ca đỏ
- [ ] Ca đỏ theo Bảng ca
- [ ] Lựa chọn theo chủ, ghi bản gói, giờ sửa
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười một ca của Bảng ca đạt; ca 1, 3, 4, 6, 9, 11 đỏ trước khi sửa.
- [ ] Bộ thử nhập, phục hồi hiện có đạt, không nới kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lấy tên, mô tả, vị trí từ gói; màn nhập gói; đếm và đặt tên mục ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)).

## Bàn giao
