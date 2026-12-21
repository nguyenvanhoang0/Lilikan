# P-A37 · Dấu nguồn và tham chiếu Dùng chung đi qua sao lưu và phục hồi

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** gói phạm vi của N1 (sao lưu, nhập, dựng lại), [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Tách từ Chặn B2 của PR #354 (P-A34) theo quyết định TL 18/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Sửa 19/12 theo mô phỏng #420, chủ dự án đồng ý 19:40 (mục Chốt 19/12). Sửa 20/12 theo báo cáo định kì 23:30–07:30 (#409), chủ dự án đồng ý 08:15. Sửa 20/12 theo mô phỏng [#458](https://github.com/nguyenvanhoang0/Lilikan/pull/458), chủ dự án đồng ý 11:58 (mục Chốt 20/12).

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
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
3. Tham chiếu `scope_shared_refs` của phạm vi đi cùng gói theo đường đã có trên main. `package/snapshot.rs` đóng gói bảng và kéo đối tượng được tham chiếu vào gói, `import/records.rs` nạp lại. Gói cũ thiếu X và kho đích cũng thiếu X thì xem trước liệt kê X thiếu, vẫn nhập Truyện và giữ tham chiếu qua dòng giữ chỗ theo [P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md). Gói hoặc kho báo X đã dọn thì áp ca 4b bên dưới. Thiếu dữ liệu bắt buộc trong phạm vi gói vẫn từ chối theo 17 §7.4.
4. Gói cũ không có bản ghi dấu nguồn vẫn đọc được; kết quả có 0 dấu.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Truyện B có Y (copy từ X ở Thư viện, X ngoài gói) | phục hồi: Y có dấu `copy` đúng ID, loại nguồn |
| 2 | Dấu nguồn có `operation_id` và dữ liệu nguồn `NULL` | đi qua gói giữ nguyên `NULL` |
| 3 | Truyện B tham chiếu X của Thư viện, phục hồi vào kho có X | tham chiếu giữ nguyên |
| 4 | Gói cũ thiếu X; kho đích không có X | xem trước nêu X thiếu; phục hồi Truyện B đủ; `scope_shared_refs` trỏ dòng giữ chỗ X (`outside_package`, chủ là Thư viện đích, `list_shared_refs(B)` có X với `presence = 'outside_package'`, P-A44); một việc `shared_ref_missing`, tự đóng khi X được nối lại |
| 4b | X là `purged_stub` (gói hoặc kho) | gỡ cặp nhập B→X và giữ một việc `shared_ref_missing` mở cho cặp đó. Nếu dòng giữ chỗ X vừa chuyển sang `purged_stub`, gỡ mọi cặp còn trỏ X và mở một việc cho từng cặp |
| 5 | Gói v2 cũ không có dấu nguồn | đọc được, 0 dấu |
| 6 | Sau ca 4, nhập gói Thư viện có X thật (cả khi hai Truyện cùng trỏ X) | dòng giữ chỗ nối lại; cả hai việc `shared_ref_missing` thành `done` |
| 7 | Nhập gói có dấu nguồn trỏ Y, tác giả chọn «Giữ bản máy» cho Y | không thêm dấu nguồn cho Y |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/`, `import/`, `rebuild/` phần đọc ghi gói và bộ thử; `foundation/n1_vault/object_registry.rs` đúng chỗ gọi đóng việc `resolve_shared_ref_missing` trong `reconnect_object` và `library_scope` dùng chung cho `import/`, `rebuild/` (TL 20/12 19:11); `foundation/n2_library/review.rs` chỉ ca dùng ghi, mở lại và đóng việc `shared_ref_missing` (chốt 19/12, 20/12). Mở đúng `foundation/n2_library/shared_refs.rs` để thêm ca dùng `remove_shared_refs_for_object`. N2 gỡ theo ID đích và trả các cặp đã gỡ để N1 gọi ca dùng mở việc trong cùng giao dịch. Ngoại lệ này chỉ dùng khi nhập và dòng giữ chỗ thực sự chuyển sang `purged_stub`.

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

**Chốt ca 4b sau vòng 3** ([duyệt #474](https://github.com/nguyenvanhoang0/Lilikan/pull/474#pullrequestreview-6430679927), MHT-02, MHT-05):

- Kho có X sống với 2 liên kết B→X và C→X. Nhập gói của B báo X đã dọn thì giữ X sống, gỡ B→X, giữ C→X và mở việc của B. Việc của B từng thành `done` khi X nối lại thì mở lại cùng ID và xóa thời điểm đóng.
- Kho có X giữ chỗ với 2 liên kết B→X và C→X, kể cả dấu cũ chưa có chủ. Khi nhập làm X chuyển sang `purged_stub`, N2 gỡ cả 2 liên kết theo ID X và giữ 2 việc mở trong cùng giao dịch. Gói cũ chỉ thiếu X dùng đường ca 4. Thử lại cùng việc giữ số hàng và ID việc.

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
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec Ý tưởng (P-M32); giao diện.

## Bàn giao

- **Đã đọc 3/3** mục của phiếu và **6/6** mục `sua-gop-y`. Đọc ngoài mục lục: `n1_vault/package/`, `import/`, `rebuild/`, `object_registry.rs`, `n2_library/review.rs`, `shared_refs.rs`, `outside_package.rs`.
- **Trạng thái hiện tại:** chụp/nạp `provenance` (`provenance_id AS id`) trong `records/references`; xuất stub tối thiểu `purged_stub`/`outside_package`; `enqueue_shared_ref_missing` và `reopen_shared_ref_missing` (mở lại việc khi gói báo `purged_stub`, xóa `resolved_utc_ms`, giữ `item_id`) cùng `resolve_shared_ref_missing` (gọi một lần trong `object_registry::reconnect_object`); `remove_shared_refs_for_object` trong `n2_library/shared_refs.rs` (ngoại lệ phạm vi đã gộp ở PR #492, chỉ gọi khi nhập làm dòng giữ chỗ thực sự chuyển sang `purged_stub`).
- **Cập nhật sau vòng 3 (21/12):** hợp nhất `origin/main` (`be19bf1`, gồm #492 và P-M34). Giải xung đột `n2_library/review.rs` giữ nguyên cả `OutsideWikiRefReview`/`enqueue_outside_wiki_ref_review`/`close_outside_wiki_ref_reviews` của P-M34 lẫn các hàm `shared_ref_missing` của P-A37; giải xung đột `Bảng ca` và `Phạm vi sửa` của phiếu P-A37 theo #492. Đối chiếu `import/apply.rs:476–481,508–523`: khớp ca 4b mới (X sống chỉ gỡ B→X, giữ C→X; dòng giữ chỗ chuyển `purged_stub` gỡ mọi cặp và mở một việc cho từng cặp; thử lại giữ số hàng và `item_id`).
- **Đỏ trước sửa vòng 2:** `cargo test --locked -p lilikan-core --lib p_a37_04b_r` → 0 đạt, 3 đỏ (`r1_live_target` `1 != 0`; `r1_legacy_placeholder_purge` `1 != 0`; `r2_purged_snapshot` `"done" != "open"`). Sau sửa: 3/3 đạt.
- **Kiểm cục bộ:** `cargo fmt --check`, `cargo clippy --locked -p lilikan-core --all-targets -- -D warnings`, `cargo test --locked -p lilikan-core` (1152/1152 non-ignored lib gồm 14/14 `p_a37` và 131/131 `m02_wiki`; `import_package` 28/28; `rebuild_d03` 1/1; doc-test 1/1; 1 ignored là `recorder_child`), `kiem_tra.py` (2334/0), `kiem_hop_dong.py` (337/0), `check_boundaries.py` (307/0), `check_generated_ts.py` (khớp), `check_phieu_doc.py` (176/0). Chưa chạy `src-tauri`/`app` cục bộ; chờ CI 5/5.
- **Đã gộp** PR #474 (`1de5550`), lethihaha Đạt khi xác nhận sau Dừng vá vòng 3 trên `f13f31d` theo quyết định TL 21/12, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50706877985).
- **Câu hỏi cho TL:** không có.
- **Tiêu hao:** không đo được % hạn mức trong VM · 5 phiên (kế hoạch + viết mã + sửa vòng 1 + sửa vòng 2 + hợp nhất `main` sau #492).
