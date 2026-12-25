# P-A67 · Nhập gói: cấu hình của Truyện khác nhau thì theo lựa chọn Giữ hay Lấy

- **Tạo lúc** 2026-12-25 08:30 (UTC+07:00)
- **Ảnh hưởng đến** `n1_vault/import`; [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) (xem trước), phiếu nối nhập gói (dự kiến).
- **Bản sửa của** Không có. Mô phỏng #808 của P-A64 chạy thử trên mã 25/12: hai kho cùng Truyện khác một tính năng, nhập với Giữ hay Lấy đều vẫn `conflict.state`. Chủ dự án đồng ý mở phiếu 25/12 08:26.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A67`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 607–655 | 607–655 | 180 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 943–957 | 943–957 | 79 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 664–700 | 664–700 | 134 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 88–160 | 88–160 | 188 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 160–285 | 160–285 | 361 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 505–530 | 505–530 | 233 |
| 7 | `docs/phat-trien/sqlite/workspace/nen/0007_n6_cau_hinh.sql` | dòng 1–86 | 1–86 | 502 |
| 8 | `crates/lilikan-core/tests/import_package/reconciliation.rs` | dòng 92–185 | 92–185 | 253 |


## Mục tiêu

Gói «Mùa gió chướng» xuất lúc Mệnh đề đang tắt. Ở máy, tác giả đã bật Mệnh đề. Nhập lại gói, chọn **Giữ bản ở máy** cho Truyện: Mệnh đề vẫn bật, nhập xong không còn mục nào chưa xử lý. Chọn **Lấy bản gói**: Mệnh đề tắt như trong gói, cũng không còn mục nào chưa xử lý.

Hiện nay chọn cách nào thì dòng tính năng đó vẫn nằm ở `unresolved_items`, nên màn sẽ báo «còn mục chưa xử lý» mãi. Lý do: các dòng cấu hình không có ID riêng (trừ bộ công cụ và ngoại lệ, nhưng cả hai cũng tra theo chủ), nên phép nhập không tìm được lựa chọn nào cho chúng.

## Bất biến

1. **Cấu hình theo chủ của nó.** Dòng cấu hình của Truyện theo lựa chọn của Truyện. Dòng của Quyển theo lựa chọn của Quyển; Quyển không có lựa chọn riêng thì theo Truyện. Quyển đã xóa hẳn ở máy thì dòng cấu hình của nó là `keep_local`, không lùi về Truyện.
2. **Giữ** thì mọi dòng cấu hình khác nhau ở lại như máy. **Lấy** thì các dòng đó nhận giá trị của gói. Kết quả ghi trong biên nhận là `keep_local` hoặc `take_incoming`.
3. **Chưa chọn thì không đoán:** vẫn `conflict.state` ở `unresolved_items` như hiện nay, không ghi dòng đó.
4. **Lấy không xóa; Giữ không thêm.** Với **Lấy**, dòng chỉ có ở máy thì ở lại và dòng chỉ có trong gói thì thêm vào (riêng `kit_apply`: sau khi nhập mỗi đích còn đúng một bộ đang áp, lượt chỉ có ở máy được đánh dấu hoàn tác, áp cả khi gói dừng ở lượt cũ hơn máy). Với Truyện, Quyển đã có ở máy mà chọn **Giữ** thì dòng chỉ có trong gói là `keep_local`, kể cả khi máy chưa có dòng (`kit_apply` chưa áp gì sau lượt chung); chưa chọn thì là `conflict.state`, không tự thêm. Chủ mới từ gói vẫn nạp đủ.
5. **Chỉ khác giờ sửa hoặc thứ tự khóa JSON thì không phải khác.** Hai dòng cùng giá trị mà khác `updated_utc_ms`, `received_utc_ms` được coi là giống, không hỏi, không ghi. Hai cột JSON `value` và `kit` so theo giá trị JSON, không so chuỗi thô.
6. **Cấu hình của Thư viện không đổi.** Nhập gói của một Truyện (hay gói Toàn Thư viện có gửi Lấy cho cả ID Thư viện) không bao giờ sửa cấu hình Thư viện ở máy.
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
| 7 | Gói Toàn Thư viện, cấu hình Thư viện khác nhau, gửi Lấy cho cả ID Thư viện | như hiện nay (cấu hình Thư viện không đổi) |
| 8 | Tạo bản sao riêng của Truyện | bản sao mang cấu hình của gói, bản ở máy không đổi |
| 9 | Khác cả tên Truyện lẫn tính năng, chọn Lấy | tính năng theo gói; tên vẫn ở `unresolved_items` như hiện nay |
| 10 | Ngắt giữa hai lô (`import.after_batch_commit`) sau khi ghi một dòng cấu hình và trước lô chứa `policy_exception` trỏ đối tượng mô-đun, chạy tiếp (`import/tests/`) | cùng kết quả; mỗi dòng một biên nhận |
| 11 | Ngoại lệ quy tắc đã thu hồi ở máy, chưa thu hồi trong gói: Giữ; Lấy | vẫn thu hồi; hết thu hồi |
| 12 | Hai bên cùng áp bộ công cụ mới (`kit_apply`): Giữ, Lấy, chưa chọn; và gói dừng ở lượt cũ hơn máy; và máy chưa áp gì sau lượt chung | mỗi đích còn đúng một bộ đang áp theo bên được chọn; Giữ không nạp lượt gói; chưa chọn báo `conflict.state` |
| 13 | Máy theo cấp trên (không có dòng), gói có dòng: Giữ, chưa chọn, Lấy; chủ mới từ gói | Giữ ra `keep_local`, chưa chọn ra `conflict.state` (không tự thêm); Lấy thêm dòng; chủ mới nạp đủ |
| 14 | Nhập lại gói có `kit_apply`, `scope_setting`, `story_received_default` vào chính kho nguồn (không chọn gì) | mọi dòng cấu hình `reuse`, `unresolved_items` trống |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử (`tests/import_package/`, `n1_vault/import/tests/`), cộng đúng hai tệp theo Quyết định TL #848 mục 4: `crates/lilikan-core/src/foundation/n1_vault/rebuild/rows.rs` và `crates/lilikan-core/src/foundation/n6_framework/configuration/rebuild_rows.rs` (chỉ thêm đường ghi đè cho bảy loại dòng và hoàn tác `kit_applies` chỉ có ở máy khi Lấy; đường phục hồi kho không đổi hành vi). Không migration, không lệnh Tauri, không đổi định dạng gói, không đổi mã lỗi.

[P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) (#766) đang sửa cùng `reconcile.rs`, `apply.rs`; PR gộp sau lấy `main`.

## Hợp đồng

- **Loại dòng thuộc phiếu:** `scope_setting`, `module_preference`, `feature_override`, `policy_rule`, `kit_apply` (chủ là `target_id`), `story_received_default` (chủ là `story_id`), `policy_exception` (chủ là Truyện của `context_id`). `kit_apply` và `policy_exception` chỉ tra lựa chọn theo chủ, không tra theo ID riêng của dòng.
- `record_decision` trả lựa chọn của chủ cho các loại này (bỏ qua đích `library`); Quyển tìm về Truyện bằng dòng `volume` trong gói. Quyển đã xóa hẳn ở máy (`purged_stub`): dòng cấu hình trả `keep_local`, không lùi về Truyện. Quyết định vẫn gửi theo ID Truyện, Quyển như hiện nay: không thêm trường vào Req.
- **Lấy** ghi đè mọi cột không thuộc khóa bằng giá trị của gói (qua đường ghi đè của `RestoreRows` và N6), trong cùng giao dịch với phần còn lại; không phát `scope.level_changed` (`import.completed` và tín hiệu dựng lại chỉ mục là đủ). Với `kit_apply`, khi bộ đang áp hai bên khác nhau và chọn **Lấy**, mọi lượt chỉ có ở máy của cùng đích bị đánh dấu `undone_utc_ms = now` qua hàm của N6.
- Cột giờ không so (Bất biến 5) khai ở bảng `metadata` của `records.rs`, không viết riêng trong phép so. Cột JSON `value` và `kit` so theo giá trị JSON.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; gói một Truyện và gói Toàn Thư viện.
- **Ngoài miền:** bật tắt kéo theo giữa các tính năng sau khi lấy bản gói (phép đọc cấu hình tự tính như nay); chọn riêng từng dòng cấu hình; trộn hai bộ cấu hình; «Lấy bản gói» cho Truyện có dữ liệu mô-đun mà codec chưa hỗ trợ lấy: thử 25/12, Truyện có Timeline thì lượt nhập đã dừng với `db.integrity` trước phiếu này ([P-M76](P-M76-nhap-goi-lay-ban-goi-timeline.md)). Các ca chọn Lấy dùng Truyện không có dữ liệu mô-đun.

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ (TL đã xác nhận ở #848)
- [x] Ca đỏ theo Bảng ca
- [x] Lựa chọn theo chủ, ghi bản gói, giờ sửa, JSON, `kit_apply`
- [x] Bộ kiểm đầy đủ (vùng đổi + Python; chờ CI toàn phần Linux/Windows), Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt; ca 1, 3, 4, 6, 9, 10, 11, 12, 13, 14 đỏ trước khi sửa.
- [x] Bộ thử nhập, phục hồi hiện có đạt, không nới kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh (đã đạt cục bộ vùng đổi, `fmt`, `clippy`, toàn bộ bộ kiểm Python; chờ CI toàn phần `cargo test` Linux/Windows trên PR).

## Không làm

Lấy tên, mô tả, vị trí từ gói; màn nhập gói; đếm và đặt tên mục ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)).

## Bàn giao

- **Đọc:** Đã đọc 8/8 mục Mục lục đọc (và 12/12 mục bước `bat-dau` ở phiên 1). Đọc thêm ngoài mục lục để thực hiện Quyết định TL #848 và xác minh API: `n1_vault/rebuild/rows.rs`, `n6_framework/configuration/rebuild_rows.rs`, `n6_framework/configuration/kit.rs:130–175`, `n1_vault/import/reconcile.rs:1–280,350–605,830–1030`, `n1_vault/import/apply.rs:1–765`, `n1_vault/import/apply/receipts.rs:1–160`, `n1_vault/import/apply/children.rs:1–120`, `n1_vault/import/reconcile/copies.rs:1–120`, `n1_vault/import/mod.rs:1–120`, `n1_vault/import/records.rs:1–438`, `n1_vault/import/tests.rs`, `tests/import_package.rs`, `tests/import_package/reconciliation.rs:1–95`, `n1_vault/import/tests/story_copy.rs`, `copy_rules.rs`, `resume.rs`, `n1_vault/object_registry.rs`, `SO_HUU.toml`.
- **Thay đổi (theo 6 quyết định TL ở #848):**
  - `n1_vault/rebuild/rows.rs`: thêm `RestoreRows::replace` (`INSERT ... ON CONFLICT (<pk>) DO UPDATE`, không xóa dòng); `apply`/`verify` giữ nguyên.
  - `n6_framework/configuration/rebuild_rows.rs`: thêm `replace_record` và `undo_kit_applies`; `restore_record` giữ nguyên.
  - `n1_vault/import/records.rs`: khai `metadata` (`received_utc_ms` cho `story_received_default`, `updated_utc_ms` cho 4 bảng cấu hình còn lại); so JSON theo giá trị cho cột `value`, `kit`; thêm `is_config_kind`, `replace`, `undo_kit_applies`.
  - `n1_vault/import/reconcile.rs`: tra chủ cho cả 7 loại (`policy_exception` qua `context` của Truyện, Quyển lùi về Truyện); bỏ qua đích `library` và ID riêng của `kit_apply`/`policy_exception`; ghi nhận chủ hiện có, chủ `purged_stub`, và `kit_divergences` (so tập đầu đang áp).
  - `n1_vault/import/apply.rs`: chủ `purged_stub` trả `keep_local`; chủ hiện có gặp `Match::New` tôn trọng `keep_local` / `conflict.state`; `TakeIncoming` gọi `records::replace` và hoàn tác lượt `kit_apply` chỉ có ở máy (kể cả gói dừng ở lượt cũ hơn); dựng lại `created_objects` khi tiếp tục gồm cả biên nhận `story:` và `volume:` có `changed()`. Không phát `scope.level_changed`.
- **Bộ thử:** `tests/import_package/config.rs` (ca 1–9, 11–14; ca 12 thêm phần c chưa chọn/Lấy, phần d Quyển) và `n1_vault/import/tests/config_resume.rs` (ca 10 + 2 hồi quy). Đỏ trước sửa: `cargo test -p lilikan-core --lib config_resume` → 2 đạt, 1 đỏ (`c10_new_story_interrupted_between_batches_loads_policy_exception`: `policy_exception` → `conflict.state`). Sau sửa: `n1_vault::import` 173/173, `import_package` 41/41, `rebuild`+`configuration` 77/77, doc 1/1; `fmt`, `clippy --all-targets -- -D warnings`, `kiem_tra` 2392/0, `kiem_hop_dong` 520/0, `check_boundaries` 362/0, `check_generated_ts`, `check_phieu_doc` 297/0, 22 unittest `tools/` OK. Chưa chạy gộp toàn bộ `cargo test` (chờ CI).
- **Câu hỏi còn mở:** 2 câu mục 4 báo cáo duyệt vòng 1 PR #848 (chờ TL/chủ dự án).
- **Lưu ý xung đột:** P-A62 (#766) sửa cùng `reconcile.rs`, `apply.rs`; bên gộp sau lấy `main`.
- **Tiêu hao:** không đo được từ Antigravity · phiên 3 · sửa góp ý vòng 1 PR #848.
