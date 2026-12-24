# P-A62 · Nhập gói: lúc so trước khi ghi biết Doc nào giữ bản máy

- **Tạo lúc** 2026-12-24 08:20 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói ([P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md), [P-A56](P-A56-kiem-neo-nguon-va-giu-ban-kho-cho-codec.md)), codec Timeline ([P-M35](P-M35-codec-goi-timeline.md)), màn nhập gói khi nối lệnh thật ([P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md)).
- **Bản sửa của** Không có. TL thấy khi đọc mã và dựng thử cho PR #528 (24/12); chủ dự án đồng ý mở phiếu 24/12 08:11. Sửa 24/12 (TL) theo mô phỏng #727, chủ dự án đồng ý 14:18: công thức tính tập Doc, nghĩa của «lần gắn dùng được», bốn ca mới, giữ `reconciled_mention`. P-M35 gộp 24/12: thêm bốn hàng của `m04_tl` vào Mục lục đọc.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #727 đã duyệt 24/12 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-M35](P-M35-codec-goi-timeline.md) (codec Timeline phải có trên `main`); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A62`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 11–169 | 11–169 | 507 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 102–150 | 102–150 | 260 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 233–266 | 233–266 | 94 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 430–444 | 430–444 | 49 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 86–125 | 86–125 | 114 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 709–717 | 709–717 | 30 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 119–128 | 119–128 | 56 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 213–228 | 213–228 | 88 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 216–283 | 216–283 | 305 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 615–662 | 615–662 | 156 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/exchange/matching.rs` | dòng 5–182 | 5–182 | 635 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 118–155 | 118–155 | 168 |
| 13 | `crates/lilikan-core/src/modules/m04_tl/exchange/mod.rs` | dòng 46–125 | 46–125 | 234 |
| 14 | `crates/lilikan-core/src/modules/m04_tl/parts/anchor_save.rs` | dòng 41–80 | 41–80 | 140 |

P-M35 đã gộp 24/12 (#528), các hàng 11–14 thuộc phiếu đó.

## Mục tiêu

Gói cũ có Chương 1 và một cảnh neo vào câu «Hạnh đặt kiếm xuống bàn». Ở máy, tác giả viết thêm «Sáng ấy, » trước câu đó, không đụng tới cảnh. Nhập lại gói, chọn «Giữ bản ở máy» cho Chương 1. Kết quả đúng: nhập xong, không hỏi gì về cảnh.

Hiện nay N1 trả `conflict.state` cho cảnh. Lưu Chương làm neo sang lần gắn 2, còn gói ghi lần gắn 1, nên phép so báo cảnh đã khác. Chọn thêm «Giữ» cho cảnh thì qua và không mất dữ liệu, nhưng Chương có hai mươi cảnh sẽ thành hai mươi câu hỏi thừa.

## Bất biến

1. **Số lần gắn thuộc về Doc.** Doc giữ bản máy thì số lần gắn của mọi neo trong Doc đó cũng là của máy, không phải chỗ khác nhau của cảnh. Ví dụ: gói ghi neo A lần 1, máy ở lần 2, giữ Doc → cảnh giống nhau.
2. **Neo nào vẫn là dữ liệu của cảnh.** Đổi cảnh sang neo khác, hoặc bỏ neo khi máy còn lần gắn dùng được, là chỉnh sửa thật và vẫn trả `conflict.state`. Neo trống chỉ được coi là giống khi máy không còn lần gắn nào dùng được cho neo đó. **Lần gắn dùng được** là hàng `anchor_revisions` của đúng neo và Doc đó có mã khác `lost`, kể cả lần cũ. Vì vậy neo đã mất mà tác giả bấm gỡ vẫn là chỉnh sửa thật: `conflict.state`.
3. **Chỉ khi thật sự giữ bản máy.** Quy tắc ở 1 chỉ áp cho Doc có đầu khác gói **và** được chọn Giữ, chọn thẳng Doc hay qua Chương. Chưa chọn, chọn Lấy bản gói, hoặc Doc giống hệt thì so đủ như hiện nay.
4. **Hai lúc nói như nhau.** Tập Doc giữ bản máy đưa cho phép so bằng đúng tập `ImportLoadContext::keeps_local_doc` trả khi nạp, cùng theo ID đích.
5. **Không cần dấu vết.** Phép so không đòi hàng `tl_anchor_issues` hay việc `anchor_relink` để công nhận khác số lần gắn. Việc do lượt lưu ở máy mở cho chính neo đó, mã `lost` hay `ambiguous`, không làm cảnh thành khác. Gói đã mang sẵn việc đang mở mà máy xử lý xong: giữ Doc thì bỏ qua `resolution_code` và `resolved_utc_ms`, vì trạng thái xử lý nói về lần gắn, mà lần gắn thuộc Doc.
6. **Codec khác không đổi.** Codec không khai gì thêm thì kết quả so như trước.

## Bảng ca

Ca 1–9 chạy cả khi chọn Giữ thẳng ở Doc lẫn qua Chương. «Kho không đổi» là so ảnh chụp các bảng `tl_*`, `anchor_revisions`, `review_queue` trước và sau.

| # | Ở máy sau khi có gói | Quyết định | Được |
|---|---|---|---|
| 1 | Chèn chữ trước vùng neo, neo sang lần 2 | Giữ Doc | nhập xong, cảnh dùng lại, kho không đổi |
| 2 | Sửa chữ giữa vùng neo, neo `lost`, có việc gắn lại; thêm một biến thể câu có neo bị lặp lại, việc mang mã `ambiguous` | Giữ Doc | như ca 1; việc còn nguyên, không thêm việc |
| 3 | Xóa cả đoạn chữ có neo | Giữ Doc | như ca 2 |
| 4 | Ca 1–3 có thêm hàng Có mặt cùng neo; thêm một biến thể bộ thử dời Có mặt trong cảnh sang lần 2 | Giữ Doc | như trên |
| 5 | Hàng Có mặt gắn thẳng Chương, có neo, cảnh **không** có Phần neo vào Doc này (có thì lỗi ở cảnh đến trước, ca không chạm `compare_child_groups`); chèn chữ như ca 1 rồi bộ thử dời hàng sang lần 2 (lượt lưu hiện chưa dời Có mặt); Truyện chưa có quyết định | Giữ Doc | nhập xong, không báo xung đột ở Truyện |
| 6 | Như ca 1, rồi đổi Phần hoặc Có mặt sang neo khác | Giữ Doc | `conflict.state` ở cảnh, kho không đổi |
| 7 | Như ca 1, rồi bỏ neo của Phần hoặc Có mặt | Giữ Doc | `conflict.state` ở cảnh |
| 8 | Như ca 1, đổi thêm tên cảnh, chủ thể hoặc loại Có mặt | Giữ Doc | `conflict.state` ở cảnh |
| 9 | Neo không còn lần gắn dùng được, cảnh trống neo, việc đã xóa hoặc trỏ cảnh khác | Giữ Doc | nhập xong, kho không đổi |
| 10 | Như ca 1 | Lấy bản gói | `conflict.state` ở cảnh, như trước |
| 11 | Chỉ gắn lại neo ở máy, không sửa chữ của Doc | Giữ Doc | `conflict.state` ở cảnh, như trước |
| 12 | Ca 1 ngắt sau lô lõi, chạy lại cùng `job_id` | Giữ Doc | xong, một kết quả, kho không đổi |
| 13 | Xem trước ở ca 1 | — | cảnh có xung đột, kèm ID Doc ở `settled_by_keeping` |
| 14 | Xem trước ở ca 8 | — | cảnh có xung đột, `settled_by_keeping` trống |
| 15 | Neo mất rồi tác giả gắn lại bằng tay cùng neo | Giữ Doc | nhập xong, kho không đổi |
| 16 | Neo mất rồi tác giả gỡ neo | Giữ Doc | `conflict.state` ở cảnh |
| 17 | Gói có việc Cần gắn lại đang mở, máy gắn lại xong rồi sửa Doc | Giữ Doc | nhập xong, kho không đổi |
| 18 | Sau ca 9, xem trước lại gói khi chưa có quyết định | — | cảnh không có xung đột, như hiện nay |

## Hợp đồng

- Kiểu mới `ImportCompareContext` ở `import/mod.rs`, chỉ có `keeps_local_doc(doc)`. Không dùng lại `ImportLoadContext`: lúc so chưa biết nhóm nào lấy bản gói, nên `takes_incoming` ở đó sẽ trả lời sai.
- `RestoreCodec` thêm `matches_existing_import(db, record, context)`, mặc định gọi `matches_existing`. `compare_modules` và `compare_child_groups` gọi hàm mới.
- N1 tính tập Doc một lần cho cả lượt so: Doc có quyết định Giữ, **không bị Sao chép**, và có ít nhất một ngữ cảnh nằm trong `changed_heads` mà **không** nằm trong `reused_heads`; đổi sang ID đích bằng `remap_object`. Chỉ lấy `changed_heads` và `doc_decision` thì tập rộng hơn lúc nạp ở hai trường hợp đã đo: gói đã nhận trước đó sang phiên bản khác, và Chương chọn Sao chép còn Doc trong Chương chọn Giữ.
- **Xem trước** chưa có quyết định nên vẫn báo xung đột. `ImportMatch` thêm `settled_by_keeping: Vec<Uuid>`: các Doc mà nếu tác giả giữ bản máy ở **tất cả** thì mục này hết xung đột. Cách tính: mục đang khác được so lại với giả định giữ mọi Doc có đầu khác; ra giống thì liệt kê các Doc đó mà bản ghi trỏ tới qua `anchor_bindings`. Danh sách này đủ nhưng có thể thừa Doc; hậu quả chỉ là một câu hỏi thừa, không ẩn nhầm câu hỏi thật. Màn nhập gói dùng trường này để ẩn câu hỏi thừa ở phiếu nối lệnh.
- Codec Timeline ghi đè hàm mới cho Phần, Có mặt trong cảnh, việc Cần gắn lại và `tl_chapter_mention`.
- Không đổi lệnh, mã lỗi, định dạng gói; không migration.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (`mod.rs`, `preview.rs`, `reconcile.rs`, `reconcile/children.rs`, bộ thử), `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs`; `crates/lilikan-core/src/modules/m04_tl/exchange/` và bộ thử của nó (làn D, phiếu cho phép, ghi lý do trong PR).

Được đổi đúng một kỳ vọng cũ: ca «trace» của `empty_mention_requires_trace_and_unchanged_fields` (P-M35 ca 9j, phần «không còn dấu vết đúng cảnh») nay là ca 9. Ba phần còn lại của ca đó giữ nguyên. Hàm `reconciled_mention` **giữ lại** cho nhánh không giữ Doc: bỏ thì xem trước khi chưa chọn gì sẽ thêm xung đột, trái Bất biến 3 (ca 18).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; gói Truyện và gói Thư viện; Doc giữ qua Chương hoặc chọn thẳng.
- **Ngoài miền:** gộp nội dung hai bản của một Doc; chuyển cảnh sang lần gắn mới hơn khi nhập (P-M35 giữ lần gắn đang có); số lần gắn trùng nhau nhưng khác vùng chữ ở hai máy.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] N1: ngữ cảnh lúc so, trường ở xem trước
- [x] Codec Timeline
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười tám ca của Bảng ca đạt. Ca 1–5, 9, 12, 13, 15, 17 đỏ trước khi sửa; ca 6–8, 10, 11, 14, 16, 18 là hồi quy (riêng trường mới ở ca 14 là phần thêm).
- [ ] Một ca của N1 so tập Doc lúc so với tập lúc nạp trên cùng một lượt nhập, gồm đầu dùng lại qua phiên bản (`with_cross_version`, chọn Giữ), Chương Sao chép còn Doc Giữ, và Doc đã dời (P-A52).
- [ ] Bộ thử nhập gói, Wiki, Ý tưởng, Tiến độ, đối chiếu bản dịch đạt, không sửa kỳ vọng ngoài chỗ nêu ở Phạm vi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện nhập gói; hàng Có mặt theo lần gắn mới khi lưu Doc (hiện lượt lưu chỉ dời Phần, để phiếu Có mặt); đổi quy tắc nạp của P-M35.

## Bàn giao

- **Đã đọc:** 14/14 mục Mục lục đọc P-A62; 5/5 mục `tiep-tuc`.
- **Trạng thái:** Dừng giữ nháp (`dang_lam`) vì vướng mâu thuẫn đặc tả với bộ thử cũ `source_pair_edits` (`both_binding`, `both_part`), chưa tự sửa kỳ vọng ngoài `Phạm vi sửa`.
- **Đã làm:** Thêm `ImportCompareContext`, `ImportMatch::settled_by_keeping` ở `n1_vault/import/mod.rs`; `RestoreCodec::matches_existing_import` mặc định gọi `matches_existing`. `Reconciliation::kept_docs` tính tập Doc giữ bản máy theo ID đích (không `copies_object`, không `blocked_docs`, có ngữ cảnh trong `changed_heads` không thuộc `reused_heads`). `compare_modules`, `compare_child_groups` dùng hàm mới và tính `settled_by_keeping` chỉ ở xem trước (nhóm con chỉ thu con đang khác). `TimelineCodec` ghi đè `matches_existing_import`: chạy `compare` cũ trước (TL mục 4), sau đó xét giữ Doc cho `tl_scene` (`parts`, `mentions`, việc dư `lost`/`ambiguous` đúng vai không so `original_binding_no`, bỏ qua `resolution_code`/`resolved_utc_ms` của việc trong gói) và `tl_chapter_mention`, tái dùng `load::last_live_binding`. Không đổi lệnh Tauri, mã lỗi, định dạng gói, DDL hay kiểu TS sinh tự động.
- **Làn ngoài A:** Chạm `modules/m04_tl/exchange/` và bộ thử của nó (làn D) theo `Phạm vi sửa`; mới cập nhật đúng `edit_trace` ở `tests/exchange/reconcile.rs`.
- **Đọc ngoài mục lục:** `src-tauri/src/import_export.rs`, `import/{preview,reconcile,apply,reference_path}.rs`, `import/reconcile/copies.rs`, `package/{reader,snapshot}.rs`, `package/reader/bindings.rs`, `object_registry.rs`, `n3_editor/anchor.rs`, `m04_tl/exchange/{wire,verify,load}.rs`, `m04_tl/parts.rs`, `m04_tl/parts/{issues,anchor_save}.rs` và tệp bộ thử liên quan.
- **Ca đỏ → xanh:** Đỏ trước sửa: ca 1–5, 9, 12, 13, 15, 17, `edit_trace`, `preview_child_group_settled_by_keeping_two_docs_and_real_edit`; hồi quy xanh sẵn: ca 6–8, 10, 11, 14, 16, 18, TL mục 4, codec cũ. Sau sửa: 24/24 ca P-A62 đạt.
- **Kiểm:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` đạt (0 cảnh báo); Python (`kiem_tra.py`, `kiem_hop_dong.py`, `kiem_bo_tep.py`, `kiem_tim_mau.py`, `check_boundaries.py`, `check_generated_ts.py`, `check_phieu_doc.py`, 22 unittest tools) đạt; N1 import 171/171; integration (`import_package` 28, `profile_merge` 22, `rebuild_d03` 1) đạt; các mô-đun `m04_tl`/`m01_idea`/`m02_wiki`/`m09_pub`/`m10_tr`: 558/559 đạt, lỗi duy nhất ở `source_pair_edits`. Lệnh tổng `cargo test` quá giờ 10 phút sau khi các ca nền đầu đã xanh không lỗi.
- **Câu hỏi cho TL:** `m04_tl::tests::exchange::reconcile::source_pair_edits` (`both_binding`, `both_part`, `reconcile.rs:156,161`) sửa trực tiếp `binding_no`/`prose_binding_no` từ 2 sang 3 trên cùng neo khi `KeepLocal` bật và đầu Doc đã đổi sang `"local content"` — cùng trạng thái DB với Bất biến 1 và ca 1/4/5/15 nên nay trả `Ok(())` thay vì `conflict.state` (`both_unlink`/`both_kind` vẫn là `conflict.state`). Đề nghị TL xác nhận cập nhật kỳ vọng `both_binding` và `both_part` (chỉ để `both_unlink` và `both_kind` báo xung đột) hoặc nêu quy tắc khác.
- **Tiêu hao:** 2 phiên (phiên 1 nộp kế hoạch, phiên 2 viết mã), người làm tự động.
