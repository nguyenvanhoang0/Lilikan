# P-A25 · Nhập gói: vùng tạm, hòa giải trùng và ghi dữ liệu có biên nhận

- **Tạo lúc** 2026-12-14 17:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-A18](P-A18-nhap-goi-co-xem-truoc.md) (còn bước 1), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (cần có trước thêm P-A25, P-A26), `docs/phieu/README.md`
- **Bản sửa của** Tách từ [P-A18](P-A18-nhap-goi-co-xem-truoc.md) trước khi tách (cỡ L, 20 ca).

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A18](P-A18-nhap-goi-co-xem-truoc.md); **Mở khóa** [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md)

> Tách từ P-A18 (cỡ L, 20 ca, 10 bất biến) ngày 14/12, vì [phieu-viec.md](../quy-trinh/phieu-viec.md) yêu cầu tách phiếu cỡ L trước khi giao. Ba phiếu nối nhau trong cùng mô-đun `n1_vault/import/`: P-A18 kiểm và xem trước (chưa ghi), P-A25 vùng tạm, hòa giải và ghi dữ liệu có biên nhận, P-A26 thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace. Số bất biến và ca trong từng phiếu đánh lại từ 1; chỗ nào ghi «ca gốc» là số của phiếu P-A18 trước khi tách. Phiếu này làm bước 2–3.

## Mục lục đọc

**5 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A25`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 644–661 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 666–709 | 2.398 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 4 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Bất biến | 26–36 | 369 |
| 5 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |

Ngoài bảng: Bàn giao của P-A15, P-A17 và P-A18 sau khi gộp (chữ ký hàm lõi, không mở lại mã, theo [phien-code.md](../quy-trinh/phien-code.md) §3); `docs/phat-trien/sqlite/danh_muc_ma.toml` `[n1.package]`; `docs/phat-trien/sqlite/workspace/nen/` bảng `import_receipts`.

## Mục tiêu

Bước 2–3 của nhập: dựng vùng tạm từ gói đã qua bước xem trước (P-A18), xử lý mục trùng theo quyết định của tác giả (`reuse`, `keep_local`, `take_incoming`, `copy`) và ghi dữ liệu qua ca dùng của chủ bảng, mỗi mục kèm biên nhận trong cùng giao dịch. Nhập lại gói giống hệt không nhân đôi. Kiểm bằng: nhập cùng gói hai lần ở chế độ cập nhật → lần hai `reuse` toàn bộ, số bản ghi không đổi.

## Bất biến

1. **Cùng ID, cùng dữ liệu thì dùng lại (`reuse`).** Ví dụ: Doc của Chương `c1` cùng ngữ cảnh, cùng khóa nội dung làm việc và dữ liệu nghiệp vụ tương đương → `reuse` dù ID revision khác. Revision trùng ID khác payload vẫn báo xung đột định danh. (Bất biến gốc 2, duyệt vòng 1.)
2. **Cùng ID, khác dữ liệu cần quyết định.** Chọn một trong `keep_local`, `take_incoming`, `copy`; chưa có quyết định thì không nhập mục đó. `take_incoming` tạo revision mới trên chuỗi hiện có (không ghi đè); `copy` đổi ID ở đúng phạm vi và ánh xạ đích nội bộ. Ví dụ: `c1` khác nội dung, `copy` → `c1'` mới, liên kết nội bộ tới `c1` trong gói trỏ `c1'`. (Bất biến gốc 3.)
3. **Biên nhận cùng giao dịch (sửa 15/12, TL).** Biên nhận từng mục là một dòng `op_item_results` ghi trong cùng giao dịch ghi dữ liệu của mục đó, kể cả mục `keep_local` (kết quả bỏ qua). `import_receipts` là biên nhận của cả lượt: một dòng, ghi trong giao dịch của lô cuối (lô trả `JobBatch::Done`); lượt dừng giữa chừng chưa có dòng này. Ví dụ: nhập 5 mục → 5 dòng `op_item_results`, mỗi dòng cùng giao dịch với dữ liệu của nó, và 1 dòng `import_receipts`. Lô cuối tổng hợp `unresolved_items` từ `op_item_results` của đúng job. Mỗi mục có `item_key` nguồn và `outcome` xung đột, kể cả chi tiết định danh nếu có. `keep_local` giữ kết quả riêng. Lượt `Done` lưu và trả cùng tóm tắt qua `import_receipts.result` và `JobStatus.receipt`. Thử lại theo biên nhận là việc của [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md). (Một nửa bất biến gốc 5.)
4. **Không ghi vượt quyền chủ ghi.** Dữ liệu mô-đun vào qua codec và ca dùng của chủ bảng (một chủ ghi); mô-đun đang tắt vẫn tiếp nhận dữ liệu. Ví dụ: gói có hồ sơ Wiki khi Wiki tắt → hồ sơ vào kho, ẩn khỏi giao diện. (Bất biến gốc 7.)

### Hòa giải theo quyết định TL vòng 2

Hòa giải revision theo đúng Doc, ngữ cảnh và đầu đích hiện tại. Kiểm trùng ID khác payload trước. Với phiên bản khác ID, trong giao dịch lô Workspace đọc `import_receipts` của job `done` theo ID gói và SHA-256 kê khai, rồi nối `op_item_results` của đúng khóa đầu nguồn có kết quả `take_incoming`. ID đích phải đúng đầu đang viết và nội dung, bản chính cùng chế độ chọn phải còn khớp sau đối chiếu phiên bản. Đổi theo [P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md): đầu còn đúng mốc đã nhận thì bản chính theo máy này, khác nhau cũng không hỏi lại. VD R1 ở V1 đã nhận thành R2 ở V2: đóng rồi mở kho, đầu còn R2 thì đầu và phiên bản làm việc tương ứng được báo `reuse`, lịch sử chỉ có ở nguồn giữ nguyên quyết định bỏ qua. Đầu đã chuyển sang R3 thì xét quyết định lượt mới. Chỉ có cùng chữ không đủ chứng minh ánh xạ phiên bản hay mốc phiên.

Revision đích và kết quả theo khóa nguồn đã ghi cùng giao dịch lô. `import_receipts` ghi ở lô cuối như trước. Chỉ biên nhận lượt hoàn tất được dùng làm căn cứ. Vị trí Chương dùng `chapter_placement.chapter_id` của bản ghi nguồn. DDL 0005 dành `doc_placements` cho Doc đặt trực tiếp và bảo vệ quan hệ loại trừ với `chapter_docs` trong cùng ngữ cảnh. `keep_local` giữ vị trí và ghi kết quả bỏ qua, còn thiếu quyết định hoặc `take_incoming` cho metadata vẫn báo xung đột. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/248#issuecomment-7729437685)

## Bảng ca

| # | Ca gốc | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|---|
| 1 | 2 | Nhập gói sạch vào kho trống, mọi mục mới | không ngắt | Dữ liệu vào; biên nhận từng mục; chỉ mục được báo |
| 2 | 3 | Nhập lại cùng gói, cùng quyết định | không ngắt | `reuse` toàn bộ, giữ số dòng nghiệp vụ và hash |
| 2a | 3 | Cùng Doc và ngữ cảnh, hai lượt lưu độc lập sinh revision khác ID nhưng cùng khóa nội dung | không ngắt | Biên nhận `reuse`, giữ đầu và số revision cục bộ |
| 2b | 3 | Nhập lại đúng gói và quyết định `take_incoming` đã áp dụng | không ngắt | Mọi mục `reuse`, giữ đầu và số revision sau lượt đầu |
| 2c | 3 | Cùng nội dung làm việc, gói có mốc phiên mới gắn với ID revision nguồn chưa có ở đích | không ngắt | Dùng lại đầu, nêu mốc chưa xử lý trong biên nhận và giữ lịch sử cục bộ |
| 2d | 3 | Nhận R1 ở phiên bản nguồn V1 thành R2 ở phiên bản đích V2, rồi nhập lại đúng gói | đóng, mở lại kho sau lượt hoàn tất | Đầu và revision đã nhận ghi `reuse`; giữ R2, giữ số revision và phạm vi metadata, không đổi tham chiếu mốc nguồn |
| 2e | 3 | Sau 2d, đầu đích đã chuyển sang R3 có nội dung khác hoặc dùng gói khác có cùng chữ | nhập lượt mới | Kiểm đầu hiện tại và dấu gói, áp quyết định lượt mới, giữ xung đột nếu thiếu căn cứ dùng lại |
| 3 | 4 | Cùng ID khác nội dung, `keep_local` | không ngắt | Giữ bản đang có và ghi `keep_local` |
| 3a | 4 | Cùng ID khác nội dung, chưa có quyết định | lô cuối | Giữ đầu cũ, job `Done` trả mục xung đột với khóa nguồn. Đọc lại job và biên nhận lượt cho cùng kết quả. Lượt `keep_local` có kết quả riêng, không lẫn vào danh sách này |
| 3b | 4 | Cùng ID Chương, khác tên, cùng nội dung Doc | `take_incoming` rồi `keep_local` | `take_incoming` nhận tên mới, `keep_local` giữ tên cũ; không sinh bản chữ mới (đổi theo [P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md)) |
| 3c | 4 | Nguồn dời Chương vào Quyển, đích vẫn ở cấp Truyện | nhập với `keep_local`, thiếu quyết định hoặc `take_incoming` | Giữ vị trí đích trong cả ba lượt; `keep_local` có biên nhận riêng, hai lựa chọn còn lại báo xung đột metadata |
| 4 | 5 | Như 3, `take_incoming` | không ngắt | Revision mới trên chuỗi hiện có |
| 5 | 6 | Như 3, `copy` | không ngắt | ID mới, đích nội bộ ánh xạ đúng |
| 6 | 12 | Gói có codec lạ cho một mô-đun | không ngắt | Nhập phần hiểu được theo lựa chọn; mỗi bản ghi của codec lạ vào `pkg_foreign_records` nguyên payload; báo phạm vi nhập |
| 7 | 18 | Mô-đun Wiki tắt, gói có hồ sơ Wiki | không ngắt | Hồ sơ vào kho; ẩn giao diện; chỉ mục báo |
| 8 | 19 | Gói có Truyện dùng Wiki Dùng chung đã có ở kho | không ngắt | Xem trước (P-A18) nêu các truyện đang dùng; quyết định theo từng mục |
| 9 | — | Gói Toàn Thư viện khác mã kho đích, đối chứng cùng mã | trước tạo job | Khác mã trả `conflict.state`, giữ dữ liệu nghiệp vụ và không tạo biên nhận hay job. Cùng mã tiếp tục hòa giải |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (thêm tệp: vùng tạm, hòa giải, ghi theo mục; không sửa tệp kiểm gói và xem trước của P-A18) và bộ thử. Gọi `package/` (P-A15) và `rebuild/` (P-A17) của cùng phần nền; gọi ca dùng của chủ bảng cho dữ liệu mô-đun (không ghi bảng của phần khác trực tiếp). Không chạm `src-tauri/`, `app/`, migration (bảng `import_receipts` đã có). Được đổi tầm nhìn `RestoreRows::loading` ở `n1_vault/rebuild/rows.rs` từ `pub(super)` sang `pub(in crate::foundation::n1_vault)` để `import/` dùng bộ nạp của chủ bảng (15/12, TL); không đổi hành vi của P-A17, không sửa tệp khác trong `rebuild/`.

## Hợp đồng

Không đổi: lệnh `vault_import` đã có; mã `import_decision`, `import_source`, lỗi `io.unreadable`, `conflict.state` đã có.

## Điểm nối

- `P-A18` (PR #233, đã gộp 2ec7694; TL đã kiểm 15/12 tên và tệp khớp mã trên `main`: `ImportPreview`, `ImportMatch`, chữ ký `vault_import_preview`, `can_reuse` và `conflict` ở `import/mod.rs`, `preview.rs`) → `vault_import_preview(&Vault, &Path, &CodecRegistry) -> Result<ImportPreview, AppError>` ở `n1_vault/import/mod.rs`. **Nghĩa của `ImportMatch.can_reuse` (15/12, TL):** với revision, `true` khi toàn bộ payload trùng; `false` kèm `conflict.state` (`detail.kind = "identity"`) khi khác. Với đối tượng không phải revision, P-A18 không so dữ liệu (so để dùng lại là bước 3 của 17 §7.4, thuộc phiếu này), nên `can_reuse = false` và `conflict = None` nghĩa là «chưa so», không phải «khác»; phiếu này tự so ở vùng tạm và không sửa tệp của P-A18. Ví dụ: nhập lại gói của chính kho, Chương `c1` không đổi → xem trước trả `can_reuse: false`, `conflict: None`; P-A25 so ở vùng tạm thấy trùng → `reuse`, không bản ghi mới (ca 2).

## Dữ liệu

Không migration. Ghi `op_jobs`, `op_item_results` qua `jobs.rs`; ghi `import_receipts` (một dòng mỗi lượt) và `pkg_foreign_records` (bản ghi codec lạ, LT-11) trong giao dịch lô của N1.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; nhập vào kho cùng phiên bản schema; tiếng Việt Unicode hợp lệ.
- **Ngoài miền:** gói phiên bản cũ hoặc mới (báo, không ghi); TCVN3, VNI-Windows (phát hiện và báo, N9); `.docx`, `.md`, `.txt` làm nguồn nhập (phiếu nhập tệp riêng); nhập từ thư mục OneDrive hoặc Dropbox (MHT-09); gói bị chỉnh tay ngoài hợp đồng; đích bị thay lúc nhập (MHT-05).
- **Đã chốt (12/12, TL):**
  1. Dòng MHT cho N9 (TCVN3, VNI-Windows) là **MHT-13** trong `mien-ho-tro.md`.
  2. Giới hạn giải nén là ba tham số `[goi]`: `giai_nen_byte_toi_da` (8 GiB), `giai_nen_so_tep_toi_da` (100.000), `giai_nen_ti_le_toi_da` (20:1); người làm chỉ dùng.
  3. Xung đột định danh dùng `conflict.state` kèm `detail.kind = "identity"`, không thêm mã (mô tả đã ghi ở `loi.toml`).
- **Đã chốt (15/12, TL, chủ dự án đồng ý):**
  1. Biên nhận từng mục là `op_item_results`; `import_receipts` một dòng mỗi lượt (bất biến 3).
  2. Codec lạ: lưu bản ghi vào `pkg_foreign_records` (khóa gói, mã mô-đun, khóa bản ghi; giữ nguyên payload và phiên bản codec) để nhập lại khi app biết codec đó (ca 6).

- **Đã chốt vòng 1 (TL):** Gói Toàn Thư viện chỉ hòa giải khi mã kho trong kê khai khớp mã kho đích. Gói khác mã dành cho luồng phục hồi riêng P-A17. Gói Truyện và mục cấp Thư viện giữ quy tắc nhập hiện hành. Với mục chỉ khác metadata, `take_incoming` hoặc thiếu quyết định trả `conflict.state`. `keep_local` ghi quyết định bỏ qua.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 8 ca, chỗ nghi ngờ
- [x] Vùng tạm và ghi theo mục có biên nhận (ca 1, 2, 7)
- [x] Hòa giải trùng và quyết định (ca 3–5, 8)
- [x] Codec lạ (ca 6)
- [x] Ghi Bàn giao (chữ ký hàm ghi và biên nhận cho P-A26)

## Nghiệm thu

- [x] Tám ca gốc và các ca hồi quy vòng 1 có bộ thử, đã đối chiếu đỏ trước khi sửa
- [x] Nhập hai lần cùng gói: số bản ghi và hash không đổi ở lần hai
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Kiểm gói và xem trước (P-A18); thử lại sau ngắt, hủy, dọn vùng tạm, lỗi hệ tệp, mốc Workspace (P-A26); lệnh Tauri và hộp chọn tệp (P-B24); màn nhập (P-B26, P-B28); dựng kho mới từ gói (P-A17); nhập `.docx`, `.md`, `.txt`.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu. Đối chiếu báo cáo vòng 2 và mọi quyết định chủ dự án. Tra DDL Workspace 0001 và biên giao dịch `run_job` để xác định biên nhận đã chốt. Tra DDL 0002, 0005 và `lib_chapter_move` để xác định hàng giữ vị trí. Tra `ver_create`, `ver_set_main` và đọc đầu N4 cho các ca phiên bản.
- **Đã xong** Ánh xạ đầu đã nhận được lấy trong giao dịch lô qua `import_receipts` của job `done`, cùng ID gói, hash kê khai và khóa mục nguồn có `take_incoming`. Giữ kiểm xung đột định danh trước. Kiểm lại đầu, nội dung và bản chính ở đích trước khi dùng lại. Ca dời Chương dùng `chapter_placement.chapter_id` để ghi quyết định giữ cục bộ. Biên nhận và quy tắc metadata đã chốt ở vòng 1 tiếp tục áp dụng. [Quyết định TL vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/248#issuecomment-7729437685)
- **Kiểm** `cargo test --locked -p lilikan-core --test import_package` với các bộ lọc `c02_reuses_accepted_head_across_versions_after_reopening` và `c03_keep_local_resolves_a_moved_chapter_placement` tái hiện cả hai lỗi Chặn trên mã trước sửa. Ca kề bên kiểm gói khác, đầu hoặc cách chọn bản chính đã đổi và quyết định vị trí sai ID. Tự kiểm L3 theo Bảng ca. Rust đạt 805 ca. Fmt, Clippy, DDL, hợp đồng, các script và ba lệnh pnpm đều đạt. CI theo PR.
- **Còn mở** P-A26 nối thử lại sau ngắt, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace. P-B24 đọc `JobStatus.receipt.unresolved_items`. Hai điểm gọi Core là `stage_import_package(&Vault, &Path, Uuid, &RestoreCodecRegistry)` và `vault_import(&Vault, StagedImport, &RestoreCodecRegistry, &ImportRequest)`.
- **Tiêu hao** 5 phiên. Môi trường không cung cấp % hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Biên nhận hiện có đủ để xác thực ánh xạ của lượt đã hoàn tất.
