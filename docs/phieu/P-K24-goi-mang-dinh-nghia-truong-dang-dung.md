# P-K24 · Gói Truyện mang cả định nghĩa của trường đang có bản ghi theo Chương (lõi)

- **Tạo lúc** 2026-12-31 22:55 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, phục hồi, nhập gói; [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md).
- **Bản sửa của** Không có. Câu 1 của lượt duyệt [#1651](https://github.com/nguyenvanhoang0/Lilikan/pull/1651) ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md)); TL chọn cách A 31/12. Việc «định nghĩa chưa dùng» mà [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) để lại, chưa phiếu nào nhận. TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 1/1 theo mô phỏng [#1751](https://github.com/nguyenvanhoang0/Lilikan/pull/1751). TL sửa 1/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0530.md).

- **Làn** A · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, M2) · **Mô phỏng** #1751 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) đã gộp #1651); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**6 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K24`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 300–400 | 300–400 | 343 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 1–190 | 1–190 | 521 |
| 3 | `docs/phieu/P-M34-codec-goi-wiki.md` | dòng 30–60 | 30–60 | 796 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 140–170 | 140–170 | 91 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/conflicts.rs` | dòng 1–66 | 1–66 | 258 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 1–60 | 1–60 | 209 |

## Mục tiêu

Trường «Tình trạng» của Ông Sáu ghi được nhiều điều cùng lúc: «gãy tay trái» từ Chương 5, «sốt» từ Chương 7, không có giá trị nền. Sao lưu rồi phục hồi: Chương 8 đọc ra đúng như kho gốc. Nay gói chỉ mang định nghĩa của trường có giá trị nền, nên kho phục hồi mất cờ «nhiều điều» và Chương 8 thành việc Cần đối chiếu.

## Bất biến

1. Trường nào còn được dùng ở **bất kỳ** bảng nào trong gói thì định nghĩa đi theo đủ: tên, kiểu, đơn vị, cờ «nhiều điều», và các lựa chọn của trường kiểu chọn.
2. Gói cũ nhập được như nay. Không đè định nghĩa đang có ở máy này, trừ bật «nhiều điều» ở ca 5.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; phục hồi cả kho, phục hồi từ gói Truyện, nhập vào kho khác | — | Chương 8 đọc như kho gốc |
| 2 | Trường tự tạo chỉ có bản ghi theo Chương; trường trỏ tới hồ sơ khác | — | tên, kiểu còn |
| 3 | Trường chỉ còn ở bản ghi đã gỡ, ở lượt gộp có thể hoàn tác | — | đi theo, để hoàn tác sau phục hồi vẫn chạy |
| 4 | Trường tự tạo chưa dùng ở đâu | — | đi theo gói của phạm vi chứa nó; nay mất khi phục hồi |
| 5 | Hai bên cùng mã trường: gói **bật** «nhiều điều», máy này tắt | — | bật theo; không bản ghi nào mất, Chương 8 đọc như máy kia |
| 5b | Gói tắt, máy này bật; khác tên | — | giữ bản máy này |
| 5c | Khác **kiểu** | — | theo luật từ chối sẵn có, không ghi nửa chừng |
| 5d | Hai máy cùng tự thêm lựa chọn «Lái đò» cho trường Nghề, khác ID; nhập gói; Chương 8 có bản ghi dùng lựa chọn đó | — | Chương 8 đọc ra «Lái đò»: giá trị trong bản ghi theo Chương đổi sang ID của máy này. Phục hồi cả kho thì ID giữ nguyên |
| 6 | Gói tạo trước phiếu này | — | nhập như nay |
| 7 | Nhập lại đúng gói; ngắt giữa chừng rồi làm lại | giữa hai lô | không trùng dòng |
| 8 | Hồ sơ Dùng chung có trường tự tạo, dùng ở Truyện | — | định nghĩa theo phạm vi của hồ sơ, không chép sang Truyện |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/`, `package_tests/` và bộ thử nhập gói; `crates/lilikan-core/src/modules/m07_facts/package/` chỉ khi cần đổi thứ tự nạp. Không migration, không lệnh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Phần Wiki của gói chủ ghi định nghĩa; phần Dữ kiện không chép định nghĩa lần hai. Thêm trường tùy chọn `attribute_defs` (kèm lựa chọn) vào bản ghi `wiki_catalog` **sẵn có**, giữ số phiên bản codec: trình đọc cũ bỏ qua trường lạ, gói cũ vắng trường thì như nay. Không thêm loại bản ghi. Chụp theo định nghĩa thuộc phạm vi của gói và phạm vi của các hồ sơ đi cùng, không đọc bảng của `m07_facts`.
- Ca 5c: `conflicts.rs` nay chỉ xét hồ sơ, phải xét cả định nghĩa đứng riêng trước lô đầu.
- Báo «đã bật nhiều điều» trên màn nhập: chưa có chỗ trong kết quả nhập, để ngoài phiếu này.
- Định nghĩa nạp **trước** bản ghi theo mốc.
- Ca 5d: phần Wiki trả bảng đổi ID lựa chọn của lượt nhập, phần Dữ kiện đổi giá trị theo bảng đó trước khi ghi. Bảng giữ được qua lần ngắt (ca 7), ở bảng sẵn có của N1; `crates/lilikan-core/src/foundation/n1_vault/import/` thêm vào Phạm vi đúng cho việc chuyển bảng này (phiếu cho phép).

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** sửa định nghĩa trường trên màn.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 4 đỏ trước khi sửa.
- [x] Bộ thử gói của Wiki, Dữ kiện đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1787 đã duyệt Đạt.

## Không làm

Đổi dạng định nghĩa trường.

## Bàn giao

- **Đã đọc:** 6/6 mục của phiếu, `bat-dau`, `ma-rust`, mô phỏng #1751. Ngoài mục lục: `m02_wiki/package/` (`load.rs`, `copies.rs`), `m07_facts/package/`, `m07_facts/merge.rs`, `n1_vault/import/`.
- **Trạng thái:** `cho_duyet`, PR #1787. CI chưa chạy lúc ghi nên ô cuối của Nghiệm thu để trống.
- **Đã làm:** `wiki_catalog` mang `attribute_defs` (định nghĩa kèm mọi lựa chọn) của phạm vi thuộc gói và phạm vi của hồ sơ đi cùng; vẫn `codec_version` 1. Nhập giữ định nghĩa ở máy, chỉ bật «nhiều điều». Lựa chọn cùng tên về ID ở máy; N1 đổi giá trị của Dữ kiện và nhật ký gộp theo bảng ID, ghi bảng ở `op_item_results` (khóa `value:m02_wiki:<ID>`) nên qua được lần ngắt.
- **Ca đỏ → xanh:** 13 ca đỏ trên mã cũ (6 ở `package_tests/definitions.rs`, 7 ở `tests/fact_package/definitions.rs`), 1 ca hồi quy. Hai ca của 5c viết lại khi đã có mã nên chưa chạy trên mã cũ.
- **Ca 5c:** chỉ từ chối khi gói có dùng trường đó, ở hồ sơ hoặc bản ghi theo Chương chưa gỡ. Trường lệch kiểu không ai dùng thì giữ bản ở máy. Lý do: ca sẵn có `field_kind_still_blocks_before_writing` (P-E28) đòi «xóa giá trị ở máy kia rồi xuất lại thì nhập được».
- **Ngoài Phạm vi sửa:** `n1_vault/package/codecs.rs` (bốn hàm mặc định của `RestoreCodec`), `import/preview.rs` và `import/apply.rs` (gom trường đang dùng cho ca 5c).
- **Sửa kèm:** nhập lại đúng gói có lượt gộp trả `db.integrity`, vì lượt gộp đã có vẫn ghi `take_incoming`; nay ghi `keep_local`. Ca 7 cần điều này.
- **Sửa bộ thử cũ:** `rejects_two_sections_sharing_a_body` lấy hồ sơ theo `kind` thay vì dòng đầu tệp; kỳ vọng giữ nguyên.
- **Chạm #1652** ở `import/apply.rs`, `apply/receipts.rs`, `reconcile.rs`, `reconcile/children.rs`: bên gộp sau lấy `main`.
- **Câu hỏi cho TL:** (1) Cách hiểu ca 5c ở trên đúng ý chưa? (2) Gói một Truyện có hồ sơ Dùng chung mang cả từ điển Dùng chung, gồm trường Truyện không dùng, nên kho nhận có thêm các trường đó. Giữ vậy chứ?
- **Bộ kiểm:** đạt. Ba ca chỉ mục chỉ đọc ở `n5_search::tests::rebuild_faults` đỏ khi chạy bằng root, xanh khi chạy lại bằng người dùng thường.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 1/1):** PR #1787 đã gộp vào `main` qua PR ghép #1819. Gói Truyện mang cả định nghĩa của trường đang có bản ghi theo Chương.
