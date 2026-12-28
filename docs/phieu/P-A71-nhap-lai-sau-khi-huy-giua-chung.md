# P-A71 · Hủy nhập gói giữa chừng rồi nhập lại bằng lượt mới

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** `n1_vault/import`; phiếu nối nhập gói (dự kiến).
- **Bản sửa của** Không có. Mô phỏng #840 (câu 1) chạy thử thấy lỗi, tách khỏi [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md); chủ dự án đồng ý 25/12 15:37. Sửa 25/12 (TL) theo mô phỏng #877, chủ dự án đồng ý 21:22: căn cứ nhận mục dở, con dở vẫn nạp khi chọn Giữ, xem trước bỏ mục dở khỏi `matches`.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #877 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) #766, [P-A67](P-A67-nhap-goi-cau-hinh-theo-lua-chon.md) #848, [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md) #881 đã gộp); **Mở khóa** phiếu nối nhập gói (dự kiến)

## Mục lục đọc

**13 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A71`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 349–366 | 349–366 | 52 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 555–573 | 555–573 | 53 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 37–180 | 37–180 | 461 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 266–305 | 266–305 | 105 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/receipts.rs` | dòng 138–175 | 138–175 | 138 |
| 6 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 150–197 | 150–197 | 222 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/tests/outside_package/replacement/matching.rs` | dòng 316–347 | 316–347 | 118 |
| 8 | `docs/phieu/P-A26-nhap-goi-thu-lai-huy-don-va-moc.md` | dòng 25–45 | 25–45 | 436 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 180–245 | 180–245 | 205 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 130–259 | 130–259 | 339 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/children.rs` | dòng 84–124 | 84–124 | 140 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 95–145 | 95–145 | 123 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 274–293 | 274–293 | 57 |


## Mục tiêu

Tác giả nhập «Mùa gió chướng» vào máy mới, bấm Hủy khi đang chạy, hôm sau chọn lại đúng gói đó. Lượt mới nhập nốt phần còn thiếu và báo xong; không hỏi gì, vì trên máy chưa ai sửa gì.

## Nguyên nhân

Lô đầu ghi dòng `objects` của mục mô-đun trước khi có thân. Chạy lại đúng việc cũ thì biên nhận của việc đó cho biết thân chưa có. App mỗi lần nhập là một việc mới, không có biên nhận đó: mục chỉ có dòng sổ bị coi là «mô-đun đã có» và đem so, nên ra khác.

Mô phỏng hủy đúng sau lô đầu rồi nhập bằng việc mới:

| Lựa chọn ở lượt mới | Kết quả hiện nay |
|---|---|
| Không chọn | `conflict.state` |
| Giữ cho Truyện, Arc, cảnh | `io.unreadable` |
| Lấy, gói có Arc ở Lưu trữ | `conflict.state` |
| Sao chép; hoặc chạy lại việc cũ | đạt |

## Bất biến

1. **Phần dở không phải dữ liệu của tác giả.** Mục có dòng sổ do một lượt nhập dở tạo ra mà thân mô-đun chưa từng được ghi thì lượt mới nạp như mục mới, không hỏi.
2. **Nhóm bản ghi con** (Timeline, danh mục Wiki…) chưa từng được nạp cho Truyện đó cũng vậy.
3. **Không nhận nhầm.** Mục mà tác giả đã có thật, hoặc đã nhập đủ rồi sửa, vẫn được so và hỏi như nay. Không chắc thì hỏi, không ghi đè. Bản ghi con được coi là đã có ở máy khi trùng ID hoặc khi bản ghi khác đã chiếm chỗ duy nhất của nó. Với `tr_source` có `active = 1`, chỉ mục `ux_tr_sources_active` dành chỗ cho một nguồn hiệu lực trên mỗi cặp `context_id`, `translated_version_id` ở đích. Nguồn đã tắt có ID khác không chiếm chỗ.
4. **Kết quả bằng một lượt nhập trọn vẹn** của cùng gói vào cùng kho trước khi hủy, trừ biên nhận.
5. **Chạy lại việc cũ** vẫn như P-A26. Hủy nhiều lần liên tiếp cũng tới được kết quả đó.
6. **Xem trước nói đúng như nhập:** mục dở tính là mới, không phải khác.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hủy sau lô đầu; lượt mới không chọn gì; mở lại kho | bằng nhập một mạch, `unresolved_items` trống |
| 2 | Ca 1 với gói có Arc, ý tưởng, hồ sơ ở Lưu trữ | như ca 1, đúng trạng thái |
| 3 | Hủy sau một lô mô-đun, khi mô-đun khác chưa ghi | phần đã ghi giống hệt, phần còn lại vào |
| 4 | Ca 1, lượt mới chọn Giữ cho Truyện; chọn Sao chép | mục dở, **cả bản ghi con dở** của Truyện, vẫn được nạp; bản sao đủ, Truyện dở giữ nguyên |
| 5 | Hủy, sửa tên một Chương đã vào kho, nhập lại | chỉ hỏi Chương đó; bản ghi con dở vẫn nạp |
| 6 | Kho có sẵn Truyện, tác giả đã sửa một cảnh; nhập, hủy sau lô đầu, nhập lại | cảnh đó vẫn được hỏi, không bị ghi đè |
| 6a | Hủy sau lô đầu, gắn nguồn khác ID cho cùng phiên bản dịch trong cùng ngữ cảnh, nhập lại bằng lượt mới | Không chọn báo `conflict.state` và giữ nguyên nguồn máy. Giữ áp dụng cho cả nhóm nguồn của Doc dịch, kể cả phiên bản khác. Lấy giữ lại nguồn máy đã tắt và chỉ nguồn gói có hiệu lực cho phiên bản đó. |
| 6b | Như 6a nhưng không gắn nguồn hoặc chỉ có nguồn đã tắt khác ID | Nạp thẳng như nhập liền, giữ lịch sử đã tắt. |
| 7 | Nhập trọn, xóa vĩnh viễn một cảnh, nhập lại | cảnh không sống lại, như nay |
| 8 | Hủy hai lần ở hai lô khác nhau, rồi nhập | như ca 1 |
| 9 | Hủy rồi nhập gói **khác** của cùng Truyện | mục dở nạp theo gói mới, mục đã đủ thì so như nay |
| 10 | Xem trước sau khi hủy | mục dở không có trong `matches`, như mục chưa có ở máy. Với ca 6a, Doc dịch có trong `matches` và báo khác. |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử. Ca của M1, M2, M4 thêm vào bộ thử gói từng mô-đun (ngoài làn A, chỉ thêm ca, phiếu cho phép). Không migration, không đổi định dạng gói, không lệnh Tauri.

## Hợp đồng

- Căn cứ để biết mục dở do người làm chọn ở kế hoạch, kèm lý do vì sao không nhận nhầm. Hướng TL nghiêng: biên nhận của **mọi** lượt nhập trước trong kho (`op_item_results`): có biên nhận dòng sổ mà không lượt nào có biên nhận thân. Mô phỏng đã tra: `crates/` không có chỗ nào xóa `op_item_results`, `op_jobs`.
- **So biên nhận thân** theo `target_id`, `target_kind` và tiền tố `{codec}:` của `item_key`, không so cả chuỗi khóa, vì dạng khóa đổi giữa `{codec}:{id}` và `{codec}:{kind}:{id}` theo gói. Chỉ `take_incoming`, `copy`, `reuse` là đã có thân; `unresolved`, `keep_local` thì chưa.
- **Con dở xét trước lựa chọn của cha.** `apply/children.rs` hiện trả `KeepLocal` hay `Unresolved` theo Truyện; với con chưa từng có thân thì nạp, dù Truyện chọn Giữ hay đang có Chương phải hỏi.
- Không đổi `ImportRequest`, `ImportPreview`, mã lỗi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hủy bằng nút Hủy và tắt app giữa chừng.
- Ngoài miền: dọn phần dở khi tác giả không nhập lại; hai lượt nhập cùng lúc.

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ, căn cứ nhận mục dở
- [x] Ca đỏ theo Bảng ca
- [x] Nhận mục dở ở so và ở nạp
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt; ca 1–4, 8–10 đỏ trước khi sửa; ca 5–7 là hồi quy.
- [x] Bộ thử nhập hiện có đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #914, duyệt vòng 3 Đạt, gộp `3c1d158` 26/12)

## Không làm

Nút «Nhập tiếp» trong app; dọn vùng tạm (P-A26).

## Bàn giao

- **Đã đọc 6/6 mục bước + 13/13 mục phiếu**, đối chiếu bản đã đọc. Các bước trước đã đọc 12/12 mục bắt đầu, 5/5 tiếp tục, 1/1 Rust. Đọc thêm quyết định TL, `m10_tr/codec.rs`, `tests/codec.rs`, `tests/fixture.rs` và DDL `tr_sources` để kiểm khóa duy nhất và tái hiện bằng `set_source`. Các phiên trước đã tra lô, việc, biên nhận và hợp đồng codec để kiểm nguồn gốc dữ liệu.
- **Đã xong** — Theo [quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/914#issuecomment-8093629214), vòng sửa này chỉ đổi nhánh `tr_source` của `import_child_present` M10, bộ thử M10 và phiếu. Nguồn trùng ID hoặc trùng chỗ hiệu lực đi qua đối chiếu. Nguồn đã tắt khác ID không ngăn nhập.
- **Chặn B** — `cargo test --locked -p lilikan-core --lib a71_source_` trên mã trước sửa, sau đúng một lần chạm `import.after_batch_commit`, 4/6 đỏ. Xem trước bỏ sót xung đột, ba cách nhập trả `io.unreadable`. Sau sửa 6/6 đạt. Mỗi lựa chọn dùng kho độc lập. Không chọn giữ nguyên nguồn máy và báo `conflict.state`. Giữ áp dụng cho cả Doc có hai phiên bản. Lấy giữ nguồn máy đã tắt, chỉ nguồn gói hiệu lực. Không gắn hoặc chỉ có lịch sử thì tự nạp.
- **Hồi quy** — Ca 3, 8 kiểm hai biên lô và đối chiếu kho mở lại. Ca 4–6 giữ dữ liệu đã sửa, con dở vẫn nạp khi Chương còn khác. Bốn ca thuật ngữ và lỗi đọc của Chặn A đạt.
- **Kiểm** — 93/93 ca M10 và P-A71, gồm 24/24 ca P-A71. Đạt fmt, Clippy, cargo test --no-fail-fast, SQLite, hợp đồng, mọi check_*.py và ba kiểm pnpm.
- **Còn mở** — Duyệt vòng 3 theo phạm vi TL chốt.
- **Tiêu hao** — 4 phiên làm việc và một lần dừng ở cổng. Không có số đo hạn mức 5 giờ và đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** — Không có.
