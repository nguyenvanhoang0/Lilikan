# P-E28 · Nhập gói có xem trước và chọn cách xử lý trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Cài đặt › Dữ liệu.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 10. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 2, 8. TL sửa theo mô phỏng [#1164](https://github.com/nguyenvanhoang0/Lilikan/pull/1164) 29/12. TL sửa theo mô phỏng [#1193](https://github.com/nguyenvanhoang0/Lilikan/pull/1193) 29/12. TL sửa 30/12 theo [đối chiếu mục đích 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). TL sửa 30/12 theo [đối chiếu giao diện 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2112-nhap-xuat.md). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1193 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) #956, [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082) ([P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) đã gộp #1184); **Mở khóa** —

## Mục lục đọc

**13 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E28`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/ImportPackage.svelte` | dòng 1–90 | 1–90 | 368 |
| 2 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 39–43 | 39–43 | 342 |
| 3 | `app/src/lib/features/transfer/transfer.ts` | dòng 1–41 | 1–41 | 276 |
| 4 | `app/src/lib/features/transfer/transfer.ts` | dòng 98–159 | 98–159 | 268 |
| 5 | `src-tauri/src/import_export.rs` | dòng 160–351 | 160–351 | 541 |
| 6 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 160–202 | 160–202 | 394 |
| 7 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 230–274 | 230–274 | 514 |
| 8 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–96 | 1–96 | 433 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/package/conflicts.rs` | dòng 30–64 | 30–64 | 118 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 460–492 | 460–492 | 149 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 432–450 | 432–450 | 73 |
| 12 | `src-tauri/src/main.rs` | dòng 358–378 | 358–378 | 27 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 40–101 | 40–101 | 351 |

## Mục tiêu

Tác giả chọn một gói `.lilikan` xuất từ máy khác. Xem trước nói gói có 1 Truyện, 12 Chương, 3 hồ sơ trùng, kèm tên và hai mốc sửa. Chọn «Nhận từ gói» cho hai mục, «Giữ trong kho» cho một, nhập xong thấy đúng.

## Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/bridge/`, `app/tests/transfer.spec.js`; lõi: xem trước trả thêm số **theo loại** `{ kind, new, same, different, collides }` ở `n1_vault/import/items.rs`, và danh sách trường lệch kiểu ở `m02_wiki/package/conflicts.rs`, `package/load/fields.rs`; `n1_vault/import/mod.rs` (`ImportConflict`, `ImportPreview`), `preview.rs`, bộ thử `import/tests/`; `src-tauri/src/import_export.rs` và bộ thử (`Ready` thêm trường, hộp chọn); bộ thử ở `crates/lilikan-core/tests/import_package/`; tệp sinh (phiếu cho phép).

## Hợp đồng

- Thêm câu dịch cho hai khóa lõi trả ở P-M88: `in_use` (mục đang được chỗ khác dùng nên không lấy được) và `merge_state` (hồ sơ đã gộp khác nhau ở hai bên); khóa `body_unlinked` của [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) thêm khi phiếu đó gộp.
- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md); bản mẫu đổi ID có đuôi `-sample`, giữ bộ thử trên dữ liệu mẫu. Giữ cách hiện; các hàm ghi đổi sang chờ lõi trả lời, hộp ở lại khi lỗi. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- **Hộp chọn mở đúng một lần:** `Ready` trả `package_path`; Nhập gửi lại đúng đường dẫn đó, tên tệp trên màn lấy từ đó. **Hai nút** «Chọn tệp gói…» (hộp của Windows ghi «Gói Lilikan (.lilikan, .zip)»), «Chọn thư mục gói…»: một hộp của Windows không chọn được cả hai. `VaultImportPreviewReq` thêm `source: "zip" | "folder"`, dùng hai hộp có sẵn ở `state.rs`. Nút thứ hai chưa có ở bản thiết kế, ghi Chỗ lệch.
- **`op_id`:** Chạy lại sau khi hủy hay hết hạn chờ thì cùng `op_id`; đổi lựa chọn hoặc xem trước lại thì `op_id` mới, vì lõi gắn `op_id` với bộ quyết định. Đổi kho khi đang xem trước thì bỏ kết quả.
- Lệnh: `vault_import_preview`, `vault_import`, `vault_job_status`, `vault_job_cancel`. Xem trước đủ số, tên, mốc sửa theo [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Ba lựa chọn cho từng mục và cho cả nhóm; lựa chọn lõi không cho thì mờ kèm lý do (`copy_blocked`, và lý do không lấy được của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md)). Sao chép cả Truyện theo [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md).
- **Trường lệch kiểu** (P-A64): hồ sơ ở máy và ở gói cùng một trường nhưng khác kiểu thì lõi dừng cả lượt nhập, kể cả khi chọn Giữ. Lõi đã có danh sách `conflicts` ([P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md)) nhưng chưa đưa ra kết quả của lệnh: `VaultImportPreviewRes::Ready` trả thêm danh sách đó, dạng `{ module, field_code, field_label, local_kind, incoming_kind, reason_key }`, tên trường lấy ở máy. Màn nêu tên từng trường, khóa nút Nhập, và khuyên: «Xóa giá trị của trường này ở các hồ sơ trên máy kia, kể cả hồ sơ đang Lưu trữ, rồi xuất gói lại», kèm câu nói giá trị đó không đi theo gói nên chép ra chỗ khác trước nếu cần. Không khuyên đổi kiểu: lõi từ chối khi trường đã có giá trị. («Phục hồi thành kho riêng» chưa dùng được: lệnh phục hồi không đọc `.zip`.) Không suy từ nút Lấy bị tắt.
- Đóng thẻ việc nền không hủy việc; hủy là nút riêng. **Hủy giữa chừng giữ phần đã ghi,** như lõi, bản thiết kế và [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md): thẻ nói «Mục đã nhập xong vẫn giữ» và có Chạy lại.
- **Kho đổi sau khi xem trước:** lõi chỉ dừng với mục mô-đun mới khác; Chương, Truyện thì ghi phần còn lại và liệt kê ở `unresolved_items` của biên nhận. Xong việc thì đọc danh sách đó, trừ mục xung đột định danh đã báo trước, gom theo mục rồi mới đếm; còn mục nào thì nêu số và mời xem trước lại.
- Số ở thẻ khi xong tính từ xem trước và lựa chọn; không dùng `item_count` (đếm từng bản ghi).
- «Tạo bản sao cả Truyện» là một nút ở bước xem trước, chỉ khi gói là một Truyện, có cả khi «Không có gì mới»: bản thiết kế chưa vẽ, ghi Chỗ lệch. `Ready` trả thêm lý do chặn của chính Truyện từ `copy_restrictions` (có đích xuất bản đã Sẵn sàng thì lõi chặn): nút mờ kèm lý do. Gửi cả lựa chọn của mọi mục đang hiện: hồ sơ Dùng chung vẫn cần lựa chọn riêng.
- Lý do không lấy được của P-M88 đi tới màn bằng một trường ở `ImportItem`; P-M88 chưa thêm thì phiếu này thêm.
- Gói hỏng, gói mới hơn app, thiếu chỗ trống: mỗi loại một câu theo `loi.toml`.

- **Một câu lý do sai của P-K08:** `m02_wiki/package/incoming.rs` có chỗ trả `in_use` khi lý do thật là `body_unlinked`: sửa ở đây, thêm một ca (phiếu cho phép chạm đúng chỗ này).
- Hộp chọn tệp nhận cả `.lilikan` và `.zip` (MD-150). Mục bị khóa luôn kèm lý do. Có ca «viết rồi đặt tên ở máy kia»: nhận được cả chữ và tên khi P-G28 đã gộp; chưa gộp thì ghi ở Bàn giao.
- Có dấu «Ngôn ngữ giữ như máy này», cạnh dấu về vị trí (P-G28).
- **Thêm theo đối chiếu 21:12:** ngày khác năm hiện tại thì ghi đủ `05/12/2025` ở mọi chỗ của màn, vì hai mốc sửa là căn cứ để chọn Giữ hay Nhận (HD-259, ghi Chỗ lệch với B4). Nhập xong thì khung đổi thành «Đã nhập {n} mục» và là chỗ nêu các mục chưa xử lý, không còn «5 mục cần bạn chọn» (HD-264). Bỏ bóng của `Pane.svelte`, chỉ để viền 1 px (A1.2 #120, HD-265).
- Khi lõi có: mục bị khóa hiện câu theo mã ở `take_incoming_blocked`; dấu «Vị trí giữ như máy này», «Ngôn ngữ giữ như máy này» từ `kept_local` ([P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md)); mục bị kéo theo từ `pulled_by`, chọn sẵn «Giữ bản máy», nêu tên mục kéo nó ([P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md)). Phiếu gộp sau thì nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; gói 2 GB, 500 mục khác nhau (mức của P-A64).
- **Ngoài miền:** xuất một Truyện thành một tệp `.zip` ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md), [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md)); phục hồi từ `.zip`; nhập `.docx`, `.md`, `.txt`; nhập từ thư mục mạng.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chọn thư mục gói rồi nhập. Trường «Tuổi» là số ở máy, là chữ ở gói: làm theo lời khuyên trên màn rồi nhập được. Truyện giống hệt có đích đã Sẵn sàng: nút sao chép mờ kèm lý do. Sao chép cả Truyện khi có hồ sơ Dùng chung khác nhau: có hỏi hồ sơ đó.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1571 đã duyệt Đạt).
- [ ] Đi hết Mục tiêu với thư mục gói do app xuất và với chính thư mục đó nén lại; nhập lại lần hai không nhân đôi. Hộp chọn mở đúng một lần.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1571 đã duyệt Đạt).
- [ ] Hủy sau lô đầu, Chạy lại: xong đủ, không nhập lại từ đầu. Hủy, đổi một lựa chọn rồi Nhập: được.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1571 đã duyệt Đạt).
- [ ] Sửa một Chương sau khi xem trước rồi Nhập: màn nói Chương đó chưa xử lý. Áp «Nhận từ gói» cho tất cả khi có mục bị chặn: mục bị chặn giữ nguyên.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1571 đã duyệt Đạt).
- [ ] 500 mục khác nhau: danh sách không vẽ hết một lượt. Số theo loại bằng số thật sau khi nhập.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1571 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1571 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi định dạng gói; nhập tệp rời.

## Bàn giao

Đã đọc 13/13. Phiên đầu làm lõi và lệnh, phiên hai nối màn, phiên ba sửa theo duyệt vòng 1.

**Sửa vòng 1** (đỏ trên mã cũ: chạy `import-package.spec.js`, `transfer.spec.js` với mã ở `ebca3b63`)

- Gói cả Thư viện: `import-source.ts` hỏi chỗ của từng Doc rồi đọc Chương của Truyện đó, nên một Chương đổi chữ và tên là một mục có tên. Chỉ đổi tên, đổi tên Truyện, sửa bản thảo cũng nêu đúng tên. Không đọc được tên thì vẫn gom theo Doc.
- Gói cả Thư viện của kho khác: `VaultImportReady` thêm `other_library`; bước xem trước nói lý do và chỉ còn «Chọn tệp khác…».
- Xung đột định danh có sau khi xem trước không còn bị giấu vì một mục khác đã báo.
- `package_jobs/library.rs` giữ dạng khóa lõi ghi trên kho thật.

**Đã có**

- Cài đặt › Dữ liệu › «Nhập gói…» mở màn: chọn tệp hoặc thư mục, xem trước theo loại, chọn cách xử lý, thẻ việc nền, khung «Đã nhập {n} mục».
- `import-session.ts` giữ gói và việc ngoài màn. Chạy lại cùng lựa chọn thì cùng `op_id`; đổi lựa chọn hay xem trước lại thì `op_id` mới; đổi kho thì bỏ hết.
- `import-source.ts` dựng dữ liệu màn từ `VaultImportReady` và đọc `unresolved_items`.
- Trường lệch kiểu nêu từng tên và khóa Nhập, khóa cả chép Truyện. Mục bị khóa có lý do.
- Chép cả Truyện chỉ hỏi mục Dùng chung (mục có `using_stories`).

**Điểm nối:** `importSession(app)`; `importPreview(ready)`; `importResult(app, preview, request, receipt)`. Màn thật là `import-package`, bản mẫu là `import-package-sample`.

**Chỗ lệch bản sao B4:** nút «Chọn thư mục gói…», nút «Tạo bản sao cả Truyện», dòng «Theo loại», khung kết quả, câu gói của kho khác đều chưa có ở B4. Ngày khác năm ghi đủ năm (HD-259). Hồ sơ Dùng chung nêu cả hai mốc sửa lẫn câu ảnh hưởng. Khung bỏ bóng (HD-265).

**Ngoài Phạm vi sửa:** `App.svelte`, `SettingsPage.svelte`, `i18n/vi.json` vì không có nút «Nhập gói…» thì không vào được màn; `export-markdown.spec.js` một dòng, vì khối «Nhập và xuất» có thêm nút; `import-package.spec.js` mới.

**Chưa làm được vì phiếu khác chưa gộp:** `kept_local`, dấu vị trí và ngôn ngữ, ca «viết rồi đặt tên ở máy kia» (P-G28); `pulled_by` (P-A89). Hôm nay Chương đổi cả tên lẫn chữ thì «Nhận từ gói» mờ kèm lý do chung.

**Chưa kiểm:** gói 2 GB; hủy rồi chạy lại trên kho thật từ màn (mới có ca `op_id` ở cầu mẫu và ca tiếp tục ở lõi); Windows.

**Chỗ chạm:** #1523 ở `features/transfer/` (`transfer.ts`, `vi.json`); #1547, #1461 ở `import/mod.rs`; #1547 ở `package/incoming.rs`. Bên gộp sau lấy main.

**Quyết định TL 31/12:** nhập gói luôn dùng được, không gắn mã tính năng, nên màn không có trạng thái «công cụ tắt».

**Tiêu hao:** 3 phiên, hai phiên đầu quanh mốc 150k ngữ cảnh.

**Đóng phiếu (TL, 31/12):** PR #1571 đã gộp vào `main` qua PR ghép #1612. Mục Nên sửa còn lại nằm ở P-F88.
