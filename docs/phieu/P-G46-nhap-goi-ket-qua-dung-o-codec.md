# P-G46 · Nhập gói: nhập lại gói có lượt gộp hồ sơ, gói đã gỡ giờ cảnh, và kết quả trả đúng Truyện đích (lõi)

- **Tạo lúc** 2026-12-31 01:00 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói, Wiki, Lịch; [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md), [P-E28](P-E28-noi-man-nhap-goi.md).
- **Bản sửa của** Không có. Tách 31/12 từ [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md) theo mô phỏng [#1538](https://github.com/nguyenvanhoang0/Lilikan/pull/1538). Nguồn: duyệt [#1184](https://github.com/nguyenvanhoang0/Lilikan/pull/1184), [#1198](https://github.com/nguyenvanhoang0/Lilikan/pull/1198), [#1226](https://github.com/nguyenvanhoang0/Lilikan/pull/1226). TL sửa 31/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0130.md). TL sửa 31/12 theo [kiểm định mã nguồn 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1748.md). TL sửa 1/1 theo mô phỏng [#1721](https://github.com/nguyenvanhoang0/Lilikan/pull/1721). TL sửa 1/1 theo mô phỏng [#1728](https://github.com/nguyenvanhoang0/Lilikan/pull/1728). TL sửa 1/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0230.md). TL sửa 1/1 theo [kiểm định mã nguồn 1/1 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/1748.md). TL sửa 1/1 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1930.md).

- **Làn** A · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1728 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) đã gộp #1184) ([P-M99](P-M99-codec-goi-lich.md) đã gộp #1198); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G46`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 80–128 | 80–128 | 268 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 277–319 | 277–319 | 114 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 390–429 | 390–429 | 148 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/resume.rs` | dòng 150–185 | 150–185 | 119 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 280–295 | 280–295 | 37 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 420–448 | 420–448 | 135 |
| 7 | `src-tauri/src/import_export.rs` | dòng 320–390 | 320–390 | 254 |
| 8 | `docs/phieu/P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md` | dòng 78–125 | 78–125 | 1.063 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 144–215 | 144–215 | 234 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 215–260 | 215–260 | 156 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/receipts.rs` | dòng 24–70 | 24–70 | 123 |

## Mục tiêu

Máy bàn đã gộp «Lão Lục» vào «Ông Sáu». Chiều nay nhập lại đúng gói đó: lượt nhập xong, không thêm gì. Nay app báo dữ liệu hỏng dù không có gì sai, và tác giả tưởng gói của mình đã mất.

## Bất biến

1. Biên nhận chỉ ghi «đã lấy» cho mục **thật sự đổi** trong kho.
2. Phép kiểm biên nhận không được nới: lượt nhập nói đã ghi mà không ghi thì vẫn `db.integrity`.
3. Không có chuyển hướng gộp nào treo: nhật ký gộp nói đang hiệu lực thì hồ sơ kia phải trỏ tới hồ sơ đích.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Nhập gói có lượt gộp, rồi nhập lại đúng gói đó | xong, không thêm gì |
| 2 | Như trên, chọn Giữ cho mọi mục khác nhau | xong, máy giữ nguyên |
| 2b | Xuất gói khi Lão Lục đang gộp vào Ông Sáu; ở máy **hoàn tác gộp**, rồi nhập lại gói, chọn Giữ hết | xong, theo máy: hai hồ sơ vẫn rời, không dựng chuyển hướng. Nay `conflict.state` dù chữ của gói đã ghi xong |
| 2c | Ngược lại: gói đã hoàn tác gộp, máy còn gộp, Giữ hết | xong, máy vẫn gộp |
| 3 | Lượt nhập thật sự không ghi được gì mà biên nhận nói có | vẫn `db.integrity` |
| 4 | Gói đã gỡ giờ của cảnh, máy còn giờ; Lấy cảnh đó | bỏ giờ ở máy; xem trước báo cảnh đó có khác |
| 4b | Gói xuất trước khi Truyện dùng Lịch; máy này đã đặt giờ cho ba sự kiện; Lấy Truyện | nhập xong, sự kiện còn giờ: **dòng thời gian luôn giữ**, chỉ bỏ mốc gốc. Xem trước không báo khác chỉ vì dòng thời gian |
| 5 | Máy kia gộp Ông Sáu vào Hạnh; máy này Giữ Hạnh | dựng chuyển hướng về Hạnh ở máy, không để Ông Sáu thành hồ sơ rời |
| 6 | Nhập một gói Truyện: vào Truyện mới, vào Truyện có sẵn, Sao chép, chạy tiếp sau khi ngắt | `ImportResult` có `target_scope_id` đúng Truyện đích; gói Thư viện thì trống |
| 7 | Nhập xong, có mục giữ ở máy hay bị trùng định danh | biên nhận trả danh sách **có kiểu**, đã gom theo mục: ID, loại, tên, lý do. Màn chỉ việc hiện |
| 7b | Xem trước xong, sửa, đổi tên rồi **cất** một Chương | «1 mục… Chương 2 · Nước lên», tên đọc từ Lưu trữ (từ P-F88 hàng 11) |
| 8 | Trường «Nghề» có lựa chọn tự thêm «Thợ rèn», hồ sơ đang dùng; xuất gói, đổi tên thành «Thợ lò rèn», nhập lại; Giữ, rồi Nhận (kiểm định 17:48) | hồ sơ không bị báo khác; Nhận cũng không thêm một «Thợ rèn» thứ hai. `resolve` của `m02_wiki/package/load/fields.rs` nhận ra lựa chọn theo mã; `equivalent` coi hai lựa chọn cùng mã là một. Cả ba hàm (`resolve`, `adopt`, `equivalent`) một thứ tự: mã có sẵn, rồi đúng ID ở cùng trường, rồi mới tới tên; chỉ từ chối khi phải dùng tên mà tên trùng nhiều dòng |
| 8b | Như ca 8, rồi ở máy tự thêm một «Thợ rèn» mới; nhập lại, Nhận | hồ sơ vẫn ở «Thợ lò rèn» (đúng mã), không chuyển sang «Thợ rèn» mới |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (cả `apply/`, `ImportResult`), `n1_vault/package/codecs.rs`, `crates/lilikan-core/src/modules/m02_wiki/package/`, `m05_cal/package/` và bộ thử, cả `crates/lilikan-core/tests/import_package/`; `src-tauri/src/import_export.rs` (dùng ID đích thay phép so Kệ trước và sau); `app/src/lib/features/transfer/import-source.ts` (bỏ phần tách khóa bằng biểu thức và phần đọc cả Kệ, ca 7), `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1, 2: bản ghi gộp giống hệt máy thì codec trả «dùng lại» như các bản ghi khác, để biên nhận không tính là đã lấy. Không sửa `resume.rs` để cho qua.
- Nhật ký gộp **không có dòng ở `objects`** nên nay N1 luôn nạp và ghi «đã lấy». N1 hỏi codec qua một hàm mới của `RestoreCodec`, mặc định «không biết» (mô-đun khác giữ như nay): bản ghi này đã có sẵn ở máy chưa; có rồi thì «dùng lại». `load_merge` chỉ dựng chuyển hướng khi lượt gộp còn hiệu lực ở máy.
- Ca 2b, 2c: cùng một lượt gộp mà chỉ khác trạng thái hoàn tác thì theo máy, codec trả «dùng lại», hậu kiểm dùng chung luật đó. **Lấy** bản gói của hồ sơ liên quan thì vẫn chặn bằng `merge_state` như ca 8 của P-M88.
- Ca 4, 4b, theo từng loại con: cảnh được Lấy thì bỏ giờ; Truyện được Lấy thì bỏ mốc gốc; dòng thời gian không bao giờ bị bỏ, vì sự kiện, giờ của máy còn trỏ tới (khóa ngoại làm hỏng cả lượt nhập).
- Ca 4: `RestoreCodec` thêm hai hàm **có sẵn cách làm mặc định**, chỉ M5 viết lại: «cha này ở máy có con mà gói không có không», dùng lúc xem trước; và «bỏ các con đó», gọi cho mọi cha được Lấy **kể cả khi gói không có bản ghi nào của mô-đun**: duyệt mọi codec đã đăng ký, không theo khóa có trong gói. Chỉ bỏ con cũng tính là đã đổi và có biên nhận. Nay `load_import` chỉ được gọi khi có gì để nạp.
- Ca 7: giữ nguyên `unresolved_items`, thêm `leftover_items`: [{ `kind`, `id`, `title?`, `chapter_no?`, `story_title?`, `reason` }], đã gom theo mục; `reason` là `conflict.state` hoặc `identity` như hai loại biên nhận đang lọc, mục tác giả chọn giữ thì không kể. Màn ghép «Chương 2 · Nước lên», lõi không ghép chữ. Tên của Truyện, Quyển, Chương, bản thảo N1 đọc từ bảng lõi, kể cả ở Lưu trữ (ca 7b); tên của mục thuộc mô-đun lấy qua một hàm nữa của `RestoreCodec`, vắng thì để trống và màn ghi theo loại.
- Ca 2b: hậu kiểm ở `m02_wiki/package/load.rs` không đòi chuyển hướng khi máy đã hoàn tác lượt gộp đó.
- Ca 5: Giữ Hạnh mà Hạnh đang có ở máy thì chuyển hướng trỏ về Hạnh của máy.
- Ca 6: lấy từ `import_receipts.target_scope_id` khi chạy tiếp.
- [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md), [P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md), [P-F88](P-F88-don-sau-cac-dot-31-12.md) (#1706) chạm cùng thư mục: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** kiểm chéo quyết định trước khi ghi ([P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md)); hình của màn nhập.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 5 đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1903 đã duyệt Đạt).
- [ ] Bộ thử nhập gói sẵn có đạt, không sửa kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1903 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1903 đã duyệt Đạt.

## Không làm

Đổi bố cục màn nhập (chỉ đổi phần đọc ở `import-source.ts`); phục hồi.

## Bàn giao

- **Đã đọc 11/11**, bước `tiep-tuc` 5/5, `ma-rust` 1/1. Mở thêm `reconcile.rs`, `reconcile/children.rs`, `apply/`, `items.rs`, `copies.rs`, `incoming.rs`, `load/fields.rs`, codec M5: chính là mã phải sửa.
- **Trạng thái:** mã và bộ thử đủ cho mọi ca, đã lấy `main` ở ee4e0461; chờ duyệt.
- **Đã làm:**
  - Ca 1, 2, 2b, 2c, 5: `RestoreCodec::already_stored`; nhật ký gộp đã có thì «dùng lại», hiệu lực theo máy. Giữ Hạnh thì chuyển hướng dựng từ nhật ký. Nguồn đang riêng ở máy thì không nạp lượt gộp, không có nhật ký treo.
  - Ca 4, 4b: `extra_children`, `drop_extra_children`, hỏi mọi codec đã đăng ký; M5 bỏ giờ của cảnh, mốc gốc của Truyện, không bỏ dòng thời gian. Chưa chọn thì giữ con ở máy, kể ở `leftover_items`, không chặn cả gói.
  - Ca 6: `ImportResult::target_scope_id` đọc từ biên nhận; `imported_stories` dùng nó.
  - Ca 7, 7b: `leftover_items` kiểu `ImportLeftover`; `item_title` cho Wiki, Lịch. Màn bỏ phần tách khóa và đọc Kệ. Bản thảo đã thành Chương ở máy kia (P-C46 phần 2, vào `main` sau) mà chưa chọn thì cả Chương là một mục, màn dùng tên lúc xem trước.
  - Ca 8, 8b: một luật mã có sẵn, ID, tên ở `find_local`; `resolve`, `adopt`, `equivalent` dùng chung.
- **Khác phiếu:** Ca 1 và 2 trên `main` không còn báo `db.integrity` (P-K24 đã bỏ phần trùng), ca đỏ nay bắt biên nhận ghi `keep_local` thay vì «dùng lại».
- **Ca cũ đổi dữ liệu dựng, giữ kỳ vọng:** `import_remaps_occupied_option_id_once_and_replays` đặt ID bị chiếm ở phạm vi khác, vì ca 8 nói cùng ID ở cùng trường là một lựa chọn.
- **Ngoài phạm vi:** một dòng ở `tools/ci_scope.sh` cho tệp mẫu `p-g46/import-leftovers.json` (phien-code.md §3 cho phép).
- **Ngoài phạm vi, TL đã cho:** hàng 2 Mục lục đọc của [P-G76](P-G76-kiem-cheo-luc-nhap-cho-menh-de-va-ban-dich.md) thành dòng 95–193, vì `import-source.ts` ngắn đi.
- **Câu hỏi cho TL:** không còn. TL đã trả lời trên [#1903](https://github.com/nguyenvanhoang0/Lilikan/pull/1903): `tl_scene_type` vào P-K44; tên của Ý tưởng, cảnh, quan hệ không làm thêm.
- **Kiểm:** đủ bộ ở `AGENTS.md` sau khi lấy `main`. Ba ca `p_c13` chỉ đỏ khi chạy bằng root, người dùng thường đạt. `the_fallback_exit_reports_a_hung_save` đỏ một lần, chạy riêng đạt 3/3 (chập chờn đã biết, P-F77 ca 8s). Ca màn nhập mới, đã đổi: 10/10.
- **Tiêu hao:** không đo được hạn mức; hai phiên.

**Đóng phiếu (TL, 2/1):** PR #1903 đã gộp vào `main` qua PR ghép #1974. Nhập gói nêu đúng mục nào chưa vào và vì sao. Lỗi có sẵn «hồ sơ chọn Giữ vẫn bị gộp» ở P-K47.
