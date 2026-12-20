# P-A37 · Dấu nguồn và tham chiếu Dùng chung đi qua sao lưu và phục hồi

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** gói phạm vi của N1 (sao lưu, nhập, dựng lại), [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Tách từ Chặn B2 của PR #354 (P-A34) theo quyết định TL 18/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Sửa 19/12 theo mô phỏng #420, chủ dự án đồng ý 19:40 (mục Chốt 19/12). Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15. Sửa 20/12 theo mô phỏng [#458](https://github.com/nguyenvanhoang0/Lilikan/pull/458), chủ dự án đồng ý 11:58 (mục Chốt 20/12).

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md) đã gộp 20/12, #464; [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md) đã gộp); **Mở khóa** luồng Dùng chung của [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) (cùng P-M32)

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A37`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 644–661 | 725 |
| 2 | `docs/phat-trien/sqlite/so_chu_so_huu.toml` | dòng 462–465 | 462–465 | 10 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 100–130 | 100–130 | 105 |

## Mục tiêu

Bản sao Y (Doc của Truyện B, chép từ X của Thư viện) giữ dấu nguồn sau một vòng sao lưu Truyện B rồi phục hồi: đọc lại thấy `provenance` loại `copy`, cùng ID và loại nguồn của X, kể cả khi X không nằm trong gói. Hiện gói bỏ qua bảng `provenance` (chủ `n1`, `dong_goi = "pham_vi"`) nên phục hồi đọc được 0 dấu.

## Bất biến

1. Dấu nguồn của mọi đối tượng trong gói đi cùng gói phạm vi; ID, loại nguồn, `operation_id` giữ nguyên, kể cả giá trị `NULL` hợp lệ theo DDL.
2. Nguồn nằm ngoài gói không bắt buộc có mặt: dấu vẫn ghi, không bị coi là phụ thuộc thiếu.
3. Tham chiếu `scope_shared_refs` của phạm vi đi cùng gói theo đường đã có trên main: `package/snapshot.rs` đóng gói bảng (dòng 394) và luôn kéo đối tượng được tham chiếu vào gói (dòng 126), `import/records.rs` nạp lại (dòng 71). Phiếu giữ đường này và thêm bộ thử vòng sao lưu–phục hồi. Chỉ khi gói cũ thiếu X hoặc X là `purged_stub`, và kho đích cũng không có X: xem trước liệt kê X thiếu; phục hồi vẫn nhập Truyện; gói cũ thiếu X thì giữ tham chiếu qua dòng giữ chỗ X theo [P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md) (sửa 20/12), X `purged_stub` thì không ghi tham chiếu, và tạo một việc Cần xử lý `shared_ref_missing` cho mỗi X (TL 18/12). Thiếu dữ liệu trong chính phạm vi gói vẫn từ chối theo 17 §7.4.
4. Gói cũ không có bản ghi dấu nguồn vẫn đọc được; kết quả có 0 dấu.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Truyện B có Y (copy từ X ở Thư viện, X ngoài gói) | phục hồi: Y có dấu `copy` đúng ID, loại nguồn |
| 2 | Dấu nguồn có `operation_id` và dữ liệu nguồn `NULL` | đi qua gói giữ nguyên `NULL` |
| 3 | Truyện B tham chiếu X của Thư viện, phục hồi vào kho có X | tham chiếu giữ nguyên |
| 4 | Gói cũ thiếu X; kho đích không có X | xem trước nêu X thiếu; phục hồi Truyện B đủ; `scope_shared_refs` trỏ dòng giữ chỗ X (`outside_package`, chủ là Thư viện đích, `list_shared_refs(B)` có X với `presence = 'outside_package'`, P-A44); một việc `shared_ref_missing`, tự đóng khi X được nối lại |
| 4b | X là `purged_stub` (gói hoặc kho) | không có hàng `scope_shared_refs` tới X (gỡ cả hàng cũ nếu có); một việc `shared_ref_missing` không tự đóng (chỉ đóng tay) |
| 5 | Gói v2 cũ không có dấu nguồn | đọc được, 0 dấu |
| 6 | Sau ca 4, nhập gói Thư viện có X thật (cả khi hai Truyện cùng trỏ X) | dòng giữ chỗ nối lại; cả hai việc `shared_ref_missing` thành `done` |
| 7 | Nhập gói có dấu nguồn trỏ Y, tác giả chọn «Giữ bản máy» cho Y | không thêm dấu nguồn cho Y |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/`, `import/`, `rebuild/` phần đọc ghi gói và bộ thử; `foundation/n1_vault/object_registry.rs` đúng chỗ gọi đóng việc `resolve_shared_ref_missing` trong `reconnect_object` và `library_scope` dùng chung cho `import/`, `rebuild/` (TL 20/12 19:11); `foundation/n2_library/review.rs` chỉ ca dùng ghi và đóng việc `shared_ref_missing` (chốt 19/12, 20/12).

## Hợp đồng

Không đổi lệnh. Định dạng gói giữ `format_version = 2`; bản ghi mới thêm vào phần lõi của gói theo 17 §7.2.

## Điểm nối

- `P-A34` (#354, `10e6e15`) → `foundation/n2_library/shared_refs.rs` (`add_shared_ref`, `remove_shared_ref`, `list_shared_refs`, `list_using_scopes`), `foundation/n1_vault/provenance.rs` (`record_provenance`, `list_provenance`); gói đã chọn đối tượng được tham chiếu ở `n1_vault/package/snapshot.rs`, nạp lại ở `n2_library/rebuild_rows.rs`, `n1_vault/import/records.rs`.
- `P-A44` (#464) → `object_registry::ensure_external_object`, `reconnect_object`.

**Chốt 19/12** (mô phỏng [#420](https://github.com/nguyenvanhoang0/Lilikan/pull/420), chốt TL 16:14, đưa vào phiếu 19/12 19:40):

- **Chủ ghi `review_queue`:** phạm vi mở thêm một ca dùng ở `n2_library/review.rs` để N2 ghi việc `shared_ref_missing` (khóa `shared:<scope>:<object>`, `source_part = 'n2'`, `target_id` là Truyện B, `target_kind = 'story'`, ID X trong `payload`; danh mục đã sửa `chu = "n2"` 20/12) trong giao dịch do bên nhập hoặc dựng kho đang giữ; N1 chỉ chuyển dữ kiện thiếu. Thử lại cùng lượt chỉ còn một việc cho mỗi cặp.
- **Ca 4 chạy cả hai đường:** `vault_import` (xem trước nêu X thiếu, nhập Truyện B, một việc B→X) và `vault_backup_restore` (dựng kho mới, ghi cùng việc, không có bước xem trước).
- **X đã dọn ở nguồn:** bỏ thân đối tượng `purged_stub` (cả Doc, ảnh) khỏi tập tải qua Dùng chung (`snapshot.rs:122-129`), vẫn giữ đủ dữ kiện để hai đường nhận ra B→X thiếu.
- **«X có ở kho đích»:** xem trước và bước ghi cùng điều kiện: đúng ID, đúng loại, `presence = 'present'`, `lifecycle <> 'purged_stub'` (khớp P-A44).
- **Dấu nguồn khi Copy:** bản ghi `provenance` dùng `id` làm khóa. Phục hồi hay nhập giữ Y thì giữ ID dấu. Copy Y→Y′ thì tạo ID dấu mới ổn định theo ánh xạ của lượt nhập, đổi `dest_object_id` sang Y′, giữ nguyên `source_object_id`, `source_vault_id`, `source_revision_id`, `operation_id` và các `NULL`; thử lại cùng `job_id` giữ một dấu cho Y′. Phép nhận diện tham chiếu theo đuôi `_id` (`import/reconcile.rs:465`) không được đổi nhầm các ID nguồn này.

**Chốt 20/12** (mô phỏng [#458](https://github.com/nguyenvanhoang0/Lilikan/pull/458), chủ dự án đồng ý 11:58):

- **Ca 4 và 4b trong gói:** X đã dọn ở nguồn giữ dòng `object` tối thiểu (`lifecycle = 'purged_stub'`, `presence = 'outside_package'` theo P-A44), bỏ thân Doc, ảnh; không thêm lý do mới vào `external_endpoints`.
- **Đóng việc khi X nối lại:** N2 thêm ca dùng đóng việc `shared_ref_missing` (`state = 'done'`, `resolved_utc_ms`), gọi trong cùng giao dịch khi dòng giữ chỗ X được nối lại thành `present` (đường nối lại của P-A44, cả nhập lẫn dựng lại).
- **Dấu nguồn theo quyết định đích:** bản ghi `provenance` có `dest_object_id` bị `keep_local` hoặc là `purged_stub` ở kho đích thì bỏ cùng quyết định đó.
- **`is_reference`:** ngoại lệ cho bản ghi `provenance` (chỉ `id` và `dest_object_id` là tham chiếu ánh xạ) ở cả ba hàm `remap`, `is_copy`, `refers_to_module` (`import/reconcile.rs`), để không đổi nhầm ID nguồn, không đánh dấu Copy nhầm và không chặn dấu nguồn trỏ Ý tưởng khi M1 tắt.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Ghi và nạp dấu nguồn, tham chiếu Dùng chung
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca (1, 2, 3, 4, 4b, 5, 6, 7) đạt; ca 3 và ca 5 là hồi quy (xanh trên mã cũ), các ca khác đỏ trước khi sửa.
- [x] Ca B2 của PR #354 (Hà) chạy lại qua sao lưu và phục hồi thật: đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (cục bộ `lilikan-core` và các script Python đạt; chờ CI Windows/Linux).

## Không làm

Codec Ý tưởng (P-M32); giao diện.

## Bàn giao

- **Đã đọc 3/3** mục của phiếu và **6/6** mục `sua-gop-y`. Đọc ngoài mục lục: các tệp `n1_vault/package/`, `import/`, `rebuild/`, `object_registry.rs`, `n2_library/review.rs`, `shared_refs.rs`, `outside_package.rs`.
- **Vòng 1 (`07ccb3d`):** chụp/nạp `provenance` (`provenance_id AS id`) trong `records/references`; xuất stub tối thiểu `purged_stub`/`outside_package`; `enqueue_shared_ref_missing` (từ chối `using_scope_id` không phải `story` bằng `io.unreadable`) và `resolve_shared_ref_missing` (chỉ đóng hàng `open`). Lý do sửa `object_registry.rs`: cả năm chỗ gọi nối lại (`apply.rs`, `apply/modules.rs`, `records.rs`, `objects.rs`, `rebuild/payload.rs`) dồn về `reconnect_object`, và `library_scope` dùng chung cho `import/`, `rebuild/`.
- **Sửa vòng 1 & Quyết định TL 20/12 19:11:**
  - **B1** (`import/preview.rs`, `import/apply.rs`, `import/reconcile.rs`): xem trước báo thiếu khi đích Dùng chung là `Purged` tại kho đích dù gói mang thân sống; `apply_record` bỏ qua (`keep_local`) hàng phụ thuộc Doc `Purged` qua `Reconciliation::document` và hàng phụ thuộc ảnh `Purged`.
  - **B2** (`import/apply.rs`): khi `endpoint` là `Purged` (hoặc `Placeholder`/`None` mà gói báo `purged_stub`), gọi `n2_library::shared_refs::remove_shared_ref` cùng giao dịch với `enqueue_shared_ref_missing`.
  - **B3** (`import/apply.rs`, `shared_ref_provenance.rs`): theo dõi `purged_in_package` (`lifecycle == "purged_stub"`); khi kho đích `Present` và gói mang stub thì giữ bản máy, 0 liên kết mới, 1 việc `open`.
  - **B4** (`shared_ref_provenance.rs`): giữ ca B2 #354 và thêm `p_a37_01_library_source_copy_provenance_roundtrips_through_backup_and_restore`.
  - **TL 1–5:** điền chủ Thư viện đích cho dòng giữ chỗ thiếu chủ (`import/apply.rs`, `rebuild/payload.rs`), kiểm `list_shared_refs`/`list_using_scopes` và ca hai Truyện trỏ X đều đóng `done`; dời ngoại lệ `provenance` sang `core_reference_kind` (giữ nguyên `doc_version.source_revision_id`); kiểm việc của `purged_stub` không tự đóng khi nhập lại bản sống; xếp lại Bảng ca, cập nhật Phạm vi sửa và Điểm nối.
- **Đỏ trước sửa:** `cargo test --locked -p lilikan-core --lib p_a37` → 7 đạt, 4 đỏ (`b1`, `b2`, `p_a37_04b`, `p_a37_06_reconnect_assigns_library_owner_and_closes_reviews_for_two_stories`). Sau sửa: 11/11 đạt.
- **Kiểm cục bộ:** `cargo fmt --check`, `cargo clippy --locked -p lilikan-core --all-targets -- -D warnings`, `cargo test --locked -p lilikan-core` (1098 đạt, 0 lỗi, 1 bỏ qua; `import_package` 28/28; `rebuild_d03` 1/1; doc-test 1/1), `kiem_tra.py` (2329/0), `kiem_hop_dong.py` (282/0), `check_boundaries.py` (305/0), `check_generated_ts.py` (khớp), `check_phieu_doc.py` (162/0). Chưa chạy `src-tauri`/`app` cục bộ; chờ CI.
- **Câu hỏi cho TL:** không có.
- **Tiêu hao:** không đo được % hạn mức trong VM · 3 phiên (kế hoạch + viết mã + sửa vòng 1).
