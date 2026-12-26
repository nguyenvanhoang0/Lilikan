# P-M76 · Nhập gói: «Lấy bản gói» và «Giữ» chạy được với Timeline

- **Tạo lúc** 2026-12-25 09:55 (UTC+07:00)
- **Ảnh hưởng đến** `m04_tl/exchange`; xem trước gói ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)) và phiếu nối nhập gói (dự kiến).
- **Bản sửa của** Không có. Lỗi có sẵn, TL thấy khi thử [P-A67](P-A67-nhap-goi-cau-hinh-theo-lua-chon.md), tái hiện 25/12 trên `204c877` bằng ca tạm. Chủ dự án đồng ý mở phiếu 25/12 09:50. Sửa 25/12 (TL) theo mô phỏng #852, chủ dự án đồng ý 15:37: cho N1 thêm một cửa đọc để codec biết gói có gì, chốt lại ca 9 và 11, Arc mới mang theo thành viên.

- **Làn** D · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #852 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) đã gộp #766, [P-M35](P-M35-codec-goi-timeline.md), [P-M49](P-M49-luu-tru-arc.md) đã gộp); **Mở khóa** [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)

## Mục lục đọc

**15 mục · khoảng 4.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M76`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/exchange/mod.rs` | dòng 52–136 | 52–136 | 268 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 18–46 | 18–46 | 68 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 212–455 | 212–455 | 670 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/exchange/matching.rs` | dòng 1–140 | 1–140 | 471 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/exchange/verify.rs` | dòng 1–143 | 1–143 | 439 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/exchange/wire.rs` | dòng 56–170 | 56–170 | 262 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 50–291 | 50–291 | 699 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/children.rs` | dòng 85–146 | 85–146 | 186 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 168–220 | 168–220 | 247 |
| 10 | `crates/lilikan-core/src/modules/m09_pub/codec/load.rs` | dòng 95–185 | 95–185 | 264 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/timeline.rs` | dòng 80–130 | 80–130 | 168 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/tests/exchange/round_one.rs` | dòng 1–90 | 1–90 | 244 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 113–136 | 113–136 | 128 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 104–239 | 104–239 | 403 |
| 15 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–48 | 1–48 | 199 |


TL tính lại Mục lục khi P-A62 gộp.

## Mục tiêu

Hai máy cùng có «Mùa gió chướng». Ở máy, tác giả đổi tên cảnh «Đêm trước khi đi» và tên Arc «Lá thư gấp tư». Nhập gói từ máy kia, chọn **Lấy bản gói** cho cảnh, Arc và Truyện: cả ba theo gói, nhập chạy hết. Chọn **Giữ** thì máy không đổi, cũng chạy hết.

## Nguyên nhân

Đã tái hiện trên kho thật của bộ thử:

| Tình huống | Hiện nay |
|---|---|
| Gói giống hệt máy, chọn Lấy cho Truyện | `db.integrity`: `UNIQUE constraint failed: tl_timelines…` |
| Chỉ khác tên Timeline, chọn Lấy cho Truyện | như trên |
| Khác tên cảnh, hoặc khác Arc, chọn Lấy cho cảnh hay Arc | `conflict.state`: «Codec cannot replace existing records» |
| Hai máy tự tạo Timeline riêng cho cùng Truyện, gói có cảnh mới, chọn **Giữ** cho Truyện | `io.unreadable`: «Invalid reference from tl_scenes to tl_timelines» |
| Gói có cảnh mới đứng ở làn mới, chọn **Giữ** cho Truyện | `io.unreadable`: «Invalid reference from tl_scenes to tl_lanes» |

- Chọn Lấy cho Truyện thì N1 gửi lại cả nhóm bản ghi con (Timeline, loại cảnh, làn, thành viên Arc, nhắc tới theo Chương) và báo qua `takes_incoming`. Codec không xem dấu này, cứ `INSERT`.
- Cảnh và Arc có lựa chọn riêng, đi qua `load_import_with_replacements`; codec chưa cài.
- Chọn Giữ thì N1 không gửi Timeline và làn của gói xuống codec, còn cảnh mới vẫn được gửi và trỏ tới chúng.

## Bất biến

1. **Lấy cho Truyện:** Timeline, loại cảnh, làn có trong gói nhận nội dung của gói. Thành viên của mỗi Arc **có trong gói** và nhắc tới của mỗi Chương **có trong gói** đúng bằng gói (gói để trống thì về trống), trừ hàng trỏ tới cảnh hay Chương chỉ có ở máy: hàng đó ở lại.
2. **Lấy không xóa thứ chỉ có ở máy:** cảnh, Arc, làn, loại cảnh, Timeline độc lập.
3. **Lấy cho cảnh:** hàng cảnh và toàn bộ Phần, Có mặt, việc mất neo của nó đúng bằng gói, qua cùng phép hòa giải neo như khi thêm mới. **Lấy cho Arc:** tên, màu, hai mốc; thành viên theo lựa chọn của Truyện.
4. **Giữ thì hàng ở máy không đổi**, cảnh và Arc mới trong gói vẫn vào. Arc **mới** mang theo thành viên của nó, vì không hàng nào ở máy bị đổi.
5. **Mỗi Truyện một Timeline.** Máy đã có Timeline của Truyện mà gói mang ID khác thì mọi cảnh từ gói về Timeline ở máy, ID ở máy giữ nguyên. Lấy thì chỉ lấy tên.
6. **Chỗ đứng không có ở máy thì để trống.** Cảnh nhận từ gói trỏ tới làn hay loại cảnh mà máy không có (vì Truyện chọn Giữ) thì vào không có làn, không có loại. Truyện chưa có Timeline ở máy thì cảnh vào cũng tạo Timeline như gói, cả khi chọn Giữ. Cảnh của Thư viện trỏ Timeline độc lập không có ở máy thì tạo Timeline đó.
7. **Nhập lại đúng gói đó thì cảnh vừa hòa giải theo Bất biến 5, 6 không bị hỏi nữa.** Truyện vẫn được hỏi khi làn, loại cảnh hay tên Timeline của gói thật sự chưa có ở máy: kho không phân biệt được «chưa từng nhập» với «đã chọn Giữ».
8. **Trạng thái Lưu trữ ở máy không đổi** vì chọn Lấy (cùng luật với [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md)).
9. **Gói sai vẫn bị từ chối.** Gói tự nó thiếu làn hay Timeline mà cảnh trỏ tới vẫn là `io.unreadable` như nay.
10. **Dừng giữa chừng rồi chạy tiếp** cho cùng kết quả; mọi thay thế ở trong giao dịch của lô.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, Lấy cả ba; Giữ cả ba; mở lại kho | như Mục tiêu; `unresolved_items` trống |
| 2 | Gói giống hệt máy, Lấy cho Truyện | chạy hết, dữ liệu Timeline không đổi |
| 3 | Lấy cho cảnh, Giữ cho Truyện; và ngược lại | mỗi mục theo lựa chọn của nó |
| 4 | Cảnh ở máy có hai Phần, gói có một Phần khác ID và một Có mặt; Lấy | đúng một Phần, một Có mặt của gói; không còn hàng con cũ |
| 5 | Lấy cho cảnh nhưng Giữ cho Chương chứa neo | Phần theo gói, neo hòa giải theo Doc ở máy, việc mất neo như khi thêm mới |
| 6 | Cảnh, Arc, làn chỉ có ở máy; một Arc của gói có thêm thành viên là cảnh chỉ có ở máy; Lấy cho Truyện | tất cả ở lại, kể cả thành viên đó |
| 7 | Máy đã bỏ một thành viên, gói còn; máy thêm một thành viên là cảnh có trong gói; Lấy | thành viên đúng bằng gói |
| 8 | Hai máy tự tạo Timeline riêng, gói có cảnh mới: Giữ; Lấy | một Timeline với ID ở máy, cảnh mới nằm trong đó; tên theo bên được chọn |
| 9 | Máy chưa có Timeline cho Truyện, gói có: không chọn; Giữ, Lấy | hỏi ở Truyện như nay; cả hai vào đủ cảnh |
| 10 | Cảnh mới ở làn mới, loại cảnh tự đặt mới; Giữ cho Truyện | cảnh vào, không làn, không loại; Lấy thì đủ cả hai |
| 11 | Nhập lại cùng gói sau ca 8 (Giữ, hai Timeline cùng tên), sau ca 10 (Giữ) | không mục nào cần chọn; chỉ còn mục Truyện, không cảnh nào |
| 12 | Arc ở Lưu trữ ở máy, đang dùng trong gói, khác tên; Lấy | tên theo gói, vẫn ở Lưu trữ |
| 13 | Cảnh đã xóa vĩnh viễn ở máy, còn trong gói và là thành viên Arc; Lấy cho Truyện | cảnh không sống lại, thành viên đó bỏ qua, nhập chạy hết |
| 14 | Không chọn gì ở ca 1 | như nay |
| 15 | Sửa tay gói: cảnh trỏ làn không có trong gói | `io.unreadable`, kho không đổi |
| 16 | Ngắt sau một lô có thay thế, chạy tiếp | như chạy một mạch |
| 17 | Sao chép Truyện, Sao chép riêng một cảnh | như trước phiếu |
| 18 | Gói có Arc trống, máy đã thêm một thành viên là cảnh có trong gói; Lấy cho Truyện | Arc về trống |
| 19 | Arc mới có hai thành viên, Giữ cho Truyện | Arc vào kho đủ hai thành viên |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/exchange/` và bộ thử `m04_tl/tests/exchange*`. Ngoài làn D, phiếu cho phép: `n1_vault/import/mod.rs` và `import/apply/modules.rs`, **chỉ** thêm cửa đọc ở Hợp đồng; `n2_library/review.rs`, thêm hàm đóng việc `anchor_relink`. Cần sửa thêm ở `n1_vault/` thì dừng, nêu ở kế hoạch. Không migration, không đổi định dạng gói, không lệnh Tauri.

## Hợp đồng

- Cài `load_import_with_replacements` cho cảnh và Arc; `load_import` xét `takes_incoming(<phạm vi>)` cho nhóm con. Theo khuôn M9 (`m09_pub/codec/load.rs`).
- Hàng cảnh, Arc, Timeline, làn sửa **tại chỗ**, không xóa rồi chèn, vì bảng khác trỏ tới. Hàng con của cảnh thì thay cả nhóm.
- Đổi ID Timeline của Truyện (Bất biến 5) làm ở **một** hàm, dùng chung cho nạp, so (`matching.rs`) và hậu kiểm (`verify.rs`).
- **Cửa đọc của N1:** `ImportLoadContext` cho codec đọc các bản ghi của chính mô-đun này trong gói, đã đổi ID, kể cả dòng N1 không gửi để nạp, và hỏi được gói có Chương này không. Mô phỏng chạy thử thấy ca 6 và ca 7 đưa cho codec cùng một đầu vào nếu thiếu cửa này.
- Việc Cần xử lý mở cho neo của Phần đã bị thay thì đóng qua hàm của N2, không xóa hàng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; gói Truyện và gói Toàn Thư viện; Truyện 3.000 cảnh.
- **Ngoài miền:** thêm làn, loại cảnh của gói khi Truyện chọn Giữ; trộn từng trường của một cảnh; «Lấy bản gói» cho hồ sơ Wiki, ý tưởng (codec chưa hỗ trợ, trả `conflict.state`).

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ
- [x] Ca đỏ theo Bảng ca
- [x] Lấy cho Truyện, cảnh, Arc; hòa giải Timeline và làn
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười chín ca của Bảng ca đạt; ca 1–8, 9 (Giữ), 10–12, 18, 19 đỏ trước khi sửa.
- [x] Bộ thử gói của M4 (P-M35, P-M49, P-A62) đạt, không sửa kỳ vọng.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #921, duyệt vòng 2 Đạt, gộp `a501851` 26/12)

## Không làm

Màn nhập gói; tên và đếm mục ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md)); cấu hình của Truyện ([P-A67](P-A67-nhap-goi-cau-hinh-theo-lua-chon.md)).

## Bàn giao

- **Đã đọc** 6/6 mục bước + 15/15 mục phiếu. Đọc thêm quyết định và góp ý #921, đoạn cuối exchange/load.rs, exchange/incoming.rs và N2 review.rs để lần theo lô thay cảnh. Tra bộ thử exchange, parts/issues.rs, parts/anchor_save.rs, DDL neo, danh mục và review_commands.rs để phân biệt mất neo với dấu vết cũ. Xem Vault::open để kiểm khi mở lại.
- **Đã xong** Lấy và Giữ theo từng đối tượng, dùng chung ánh xạ Timeline khi nạp, so và hậu kiểm. N1 cho đọc Chương và bản ghi đã ánh xạ.
  1. Việc chung lưu căn cứ từng cảnh, Phần, vai trong payload khi mất cặp neo. N2 giữ ID, chuyển đích khi cảnh khác còn cần, đóng khi hết vướng và mở lại khi mất mới. Hậu kiểm lần mất mới đòi việc mở. Giữ nguyên ShiftReview trên main.
  2. Ca 11 nhập lại đúng gói sau 8 và 10. Cùng tên không hỏi, thiếu làn và loại chỉ hỏi Truyện.
  3. Ca 6, 7, 18 kiểm cả ID Chương riêng máy và liên kết khi Arc trống. Ca 19 nhận hai thành viên Arc mới.
- **Kiểm** `cargo test -p lilikan-core --lib review_relink_` đỏ 3/3 trên mã cũ (A đóng sớm, B còn mở, C không mở lại), xanh 3/3 sau sửa. Kiểm ID, đích, trạng thái, số việc sau mở lại và cả hai thứ tự gỡ cảnh. Ca 16 ngắt sau commit thay cảnh rồi tiếp tục đạt. Đạt 100 ca exchange, fmt, Clippy, cargo test, SQLite, hợp đồng, mọi check_*.py và pnpm check, lint, format:check.
- **Còn mở** Chờ duyệt lại. Việc cũ không có payload và không còn dấu vết nào khác thì không thể suy ra Phần đã mất cặp neo.
- **Tiêu hao** 3 phiên. Không có số đo hạn mức 5 giờ trước → sau hay ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn câu hỏi.
