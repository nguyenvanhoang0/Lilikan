# P-A86 · Lấy bản gói cho một Chương thì các chỗ nối trong gói đi theo

- **Tạo lúc** 2026-12-29 10:20 (UTC+07:00)
- **Ảnh hưởng đến** tên đã nối hồ sơ Wiki, cảnh, ghi chú khi nhập gói.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 09:48, từ câu 7 của mô phỏng [#1086](https://github.com/nguyenvanhoang0/Lilikan/pull/1086): hiện chọn Lấy cho Chương đã sửa ở máy thì N1 chỉ nhận chữ, còn neo của gói bị bỏ. **Bản đầu**: TL kiểm lại số dòng trước khi chuyển `san_sang`. [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1030.md), mục 7. [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 5 (TL 29/12). TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md). TL sửa 31/12 theo [kiểm định mã nguồn 31/12 11:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1148.md), mục 1. TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). TL sửa 1/1 theo mô phỏng [#1742](https://github.com/nguyenvanhoang0/Lilikan/pull/1742). TL sửa 1/1 theo mô phỏng [#1747](https://github.com/nguyenvanhoang0/Lilikan/pull/1747). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md).

- **Làn** A · **Bước** Đợt 5 (nhập gói) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Mô phỏng** #1747 đã duyệt 1/1 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A79](P-A79-neo-khi-chu-trich-lap.md) đã gộp #1112) ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp #1386) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** [P-G94](P-G94-nhap-goi-biet-ben-nao-moi-hon.md)

## Mục lục đọc

**12 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A86`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1342–1385 | 1342–1385 | 118 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 125–232 | 125–232 | 625 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 152–169 | 152–169 | 122 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 63–201 | 63–201 | 417 |
| 5 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 33–63 | 33–63 | 169 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 680–745 | 680–745 | 211 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 240–300 | 240–300 | 168 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/resume.rs` | dòng 140–182 | 140–182 | 145 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot/document_records.rs` | dòng 45–103 | 45–103 | 315 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 109–583 | 109–583 | 1.450 |
| 11 | `src-tauri/src/import_export.rs` | dòng 335–385 | 335–385 | 173 |
| 12 | `crates/lilikan-core/tests/wiki_placed_package.rs` | dòng 835–875 | 835–875 | 126 |

## Mục tiêu

Hai máy cùng có Chương 12, mỗi máy sửa một ít. Ở máy kia, tác giả đã nối tám tên với hồ sơ Wiki. Nhập gói, chọn **Lấy bản gói** cho Chương 12: chữ theo gói, và cả tám tên vẫn nối đúng, không phải xác nhận lại.

## Bất biến

1. **Neo của gói trỏ đúng chữ của gói.** Sau khi Lấy, mỗi neo của gói nằm ở revision vừa tạo. **Chỉ đặt cùng vị trí khi chữ ở đó đúng là chữ trích:** neo không bị chạm lúc lưu vẫn gắn ở revision cũ, neo của phần đang tắt có thể lệch chữ. Không đúng thì dò lại như neo của máy; vẫn không thấy thì giữ dấu mất, gắn vào revision vừa tạo kèm chữ trích.
2. **Neo chỉ có ở máy không mất.** Dò lại trên chữ mới đúng luật của từng vai như lượt lưu (17 §6.1; cảnh theo P-G36): còn chắc chắn thì gắn lại; mơ hồ hay mất thì giữ lần gắn cũ.
   - **Báo cho tác giả theo chủ của neo:** neo của cảnh mở việc «Cần gắn lại»; neo của Wiki thành mất chỗ và hiện ở danh sách liên kết, không mở việc ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md)).
3. **Neo có ở cả hai bên** thì theo gói, thêm lần gắn mới; lần gắn cũ của máy còn nguyên vì là lịch sử.
4. **Bản ghi của mô-đun trỏ đúng lần gắn.** Số lần gắn trong gói khác ở máy thì N1 đổi số theo chỗ codec khai ở `anchor_bindings`, trước khi đưa cho codec. Codec không phải sửa.
5. Giữ, Sao chép, phục hồi, nhập vào kho trống không đổi hành vi, trừ ca 6b.
6. Cả lượt trong giao dịch của N1; ngắt rồi chạy tiếp không thêm lần gắn hay việc thừa.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | tám liên kết nạp đủ, không có `keep_local` |
| 2 | Máy có ba tên nối mà gói không có; chữ của hai tên còn trong bản gói, một tên đã bị xóa; và một cảnh có chữ đã bị xóa | hai neo gắn lại; tên kia mất chỗ, thấy ở danh sách liên kết, không có việc; cảnh có một việc «Cần gắn lại» |
| 3 | Cùng neo ở hai bên, máy ở lần gắn 3, gói ở lần gắn 2 | lần gắn 4 theo gói; bản ghi của gói trỏ 4; lần 1 đến 3 của máy còn |
| 4 | Cảnh neo vào Chương 12: Lấy cả cảnh lẫn Chương; Lấy Chương, Giữ cảnh | cảnh theo gói, đúng chỗ; cảnh của máy được dò lại |
| 5 | Ghi chú của gói gắn vào Chương 12 | ghi chú vào kho, đúng chỗ |
| 6 | Giữ Chương 12, không lấy gì trỏ vào nó (hồi quy) | như nay |
| 6b | Giữ Chương 12 ở máy (đang ở lần gắn 2), **Lấy** cảnh từ gói (lần gắn 1); xong xóa đoạn chứa cảnh rồi lưu | cảnh và hàng Có mặt của cảnh nhận lần gắn hiện hành còn sống của máy; đúng một việc «Cần gắn lại». Nay cảnh giữ số cũ nên không việc nào báo |
| 7 | Chữ trích lặp hai lần trong một đoạn | theo luật của P-A79 |
| 8 | Ngắt sau lô của Chương rồi chạy tiếp; nhập lại cùng gói lần nữa | không thêm lần gắn, không thêm việc |
| 9 | Bản ghi trong gói trỏ một lần gắn cũ, không phải lần hiện hành | trỏ lần gắn mới của neo đó; không vỡ khóa ngoại |
| 10 | Neo của gói đã mất từ trước: một của cảnh, một của tên Wiki | còn dấu mất, có chữ trích; chỉ neo của cảnh có việc «Cần gắn lại» |
| 11 | Timeline tắt ở máy kia, sửa Chương 12 rồi mới xuất gói | neo của cảnh dò lại đúng chữ, không trỏ nhầm |
| 12 | Ca 1 đi qua lệnh nhập thật của app | như ca 1; `WikiAnchorSave` đã đăng ký ở adapter |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử; `crates/lilikan-core/src/foundation/n3_editor/anchor/` chỉ để N1 gọi được phép dò sẵn có (phiếu cho phép). `crates/lilikan-core/src/modules/m04_tl/exchange/` (`load.rs`, `verify.rs`, `matching.rs`) cho ca 6b; `crates/lilikan-core/tests/wiki_placed_package.rs` (hai dòng `keep_local` của P-K04 đổi kỳ vọng). `src-tauri/src/import_export.rs` chỉ để truyền điểm nối neo. Không migration, không sửa codec của mô-đun, trừ `reconcile`, `mention_pair`, `verify_link` của Timeline cho ca 6b; thấy phải sửa chỗ khác thì dừng, nêu ở thân PR.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): cách nhập neo vào revision do `apply_head` tạo, thứ tự với lô mô-đun.
- Dùng lại phép dò của lượt lưu, không viết luật thứ hai. Chủ của neo (M2, M4…) được báo qua cùng điểm nối như khi lưu: lệnh nhập nay không nhận điểm nối neo nào, thêm **một hàm mới** nhận điểm nối, `src-tauri` gọi hàm đó; `vault_import`, `vault_import_with_cancel` giữ nguyên chữ ký vì khoảng năm mươi tệp thử đang gọi.
- **Ca 7:** chữ của bản gốc trong gói lấy thẳng từ gói đang nhập, truyền vào phép dò; không nạp lịch sử bản của gói vào kho.
- **Ca 9:** lần gắn cũ trong gói nối vào **lần gắn mới** vừa tạo của cùng neo. Bảng đổi số giữ bền theo lượt nhập, ghi trước lô mô-đun, ở bảng sẵn có của N1 (`op_item_results` hay `op_jobs.receipt`, người làm chọn, không migration). `resume.rs` kiểm số dòng khớp `item_count`: dòng thêm phải tính vào đó. Tra bảng theo số lần gắn **trong gói**, không theo lần hiện hành.
- [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md) (#1650) sửa cùng `import/`, đã vào `main` ở #1735.
- Neo chủ là phần đã tắt tính năng: vẫn mang theo.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; một Chương 500 neo, gói 3.000 Chương.
- **Ngoài miền:** trộn chữ của hai bản; gói từ bản app mới hơn.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [ ] Phần chính: xong phần N1, N3, M4 và adapter; còn một dòng ở codec Wiki, chờ TL cho phép
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa trừ ca 6.
- [ ] Bộ thử nhập gói của N1 và codec của M1, M2, M4 đạt; ca nào của P-K04 đang chờ `keep_local` khi Lấy thì sửa kỳ vọng, nêu ở PR.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật dò neo; màn nhập gói.

## Bàn giao

**Dừng, chờ TL** (Phạm vi sửa: thấy phải sửa codec khác thì dừng). Phiếu giữ `dang_lam`, PR giữ nháp.

- **Đã đọc:** 12/12, hai báo cáo mô phỏng #1742, #1747. Đọc thêm: codec Wiki (`package/placed.rs`, `cited.rs`), `scan/span.rs`, `scan/follow.rs`, `parts/anchor_save.rs`, `parts/issues.rs`, vì phải biết ai giữ số lần gắn.
- **Đã xong:** lấy Chương thì neo của gói vào đúng bản vừa nhận, lệch chữ thì dò lại từ chữ trong gói, mất thì giữ dấu kèm chữ trích; neo chỉ có ở máy được dò như khi lưu; bản ghi trỏ số mới; ghi chú mới theo vào. Ca 6b. Ngắt, chạy tiếp và nhập lại cùng gói không thêm gì. Mọi ca của Bảng ca có bộ thử.
- **Còn vướng:** tên đã nối ở **cả hai máy** từ trước. `TextLink::load` xóa hàng theo (neo, số lần gắn) rồi chèn lại `link_id` cũ; số đã đổi nên trùng khóa chính, cả lượt nhập lỗi `db.integrity`. Ca `taking_a_changed_chapter_loads_every_link_of_the_package` đỏ vì chỗ này. Thêm `link_id=?3 OR` vào câu `DELETE` thì 28/28 ca của `wiki_placed_package` đạt (đã thử tại máy, không commit).
- **Nơi lưu bảng đổi số:** `op_item_results`, khóa `binding:<neo>:<số trong gói>:<số ở máy>`, tính vào `item_count`.
- **Kiểm:** ở thân PR.
- **Bước kế:** TL trả lời câu 1; sửa dòng đó, chạy lại bộ kiểm, chuyển `cho_duyet`.

**Câu hỏi cho TL:**

1. Cho sửa một dòng ở `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` (`TextLink::load`) không?
2. Một neo có nhiều bản ghi cùng loại trỏ nhiều số (quyết định cũ của tên, việc đã xử lý): hai bảng cấm trùng số, nên số lớn nhất đi với lần hiện hành, mỗi số cũ có một lần gắn riêng đứng trước. Giữ vậy không?
3. Ghi chú có ở cả hai bên mà khác nhau: đang giữ bản của máy. Có theo gói không?
4. Hai máy cùng chữ mà gói là lượt xuất khác: neo khác số nên Chương báo «trường khác», không lấy được. Đọc mã thì có từ trước phiếu này, chưa chạy thử. Viết phiếu riêng không?
