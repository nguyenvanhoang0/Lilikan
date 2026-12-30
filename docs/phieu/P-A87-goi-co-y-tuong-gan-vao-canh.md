# P-A87 · Gói có ý tưởng gắn vào cảnh phải phục hồi và nhập được

- **Tạo lúc** 2026-12-29 11:25 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, phục hồi, nhập gói; [P-E28](P-E28-noi-man-nhap-goi.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. Lỗi sẵn có trên `main`, người làm và người duyệt PR [#1082](https://github.com/nguyenvanhoang0/Lilikan/pull/1082) chạy thử thấy (TL 29/12). **Làm sớm:** bản sao lưu của Truyện có ý gắn vào cảnh không phục hồi được. [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 4: TL chốt cách làm 29/12. TL sửa theo mô phỏng [#1219](https://github.com/nguyenvanhoang0/Lilikan/pull/1219) 29/12. TL sửa theo mô phỏng [#1229](https://github.com/nguyenvanhoang0/Lilikan/pull/1229) 29/12.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Mô phỏng** #1229 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082) ([P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) đã gộp #1195); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**14 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A87`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 109–242 | 109–242 | 357 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/package/records.rs` | dòng 151–231 | 151–231 | 234 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 80–104 | 80–104 | 108 |
| 4 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | dòng 30–60 | 30–60 | 174 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 281–305 | 281–305 | 84 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 130–153 | 130–153 | 74 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 178–330 | 178–330 | 436 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 104–200 | 104–200 | 294 |
| 9 | `crates/lilikan-core/src/modules/m01_idea/package/copies.rs` | dòng 16–46 | 16–46 | 131 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/resume.rs` | dòng 150–185 | 150–185 | 120 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/tests/package/reconciliation.rs` | dòng 456–497 | 456–497 | 160 |
| 12 | `docs/phat-trien/sqlite/workspace/m01_idea/0002_vong_doi_va_luot_dung.sql` | dòng 6–14 | 6–14 | 78 |
| 13 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 303–343 | 303–343 | 170 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 244–257 | 244–257 | 138 |

## Mục tiêu

Ý «Lá thư» gắn vào cảnh «Đêm trên đò». Sao lưu, phục hồi vào kho trống; rồi nhập gói vào một máy khác. Cả hai lần đều vào đủ, mở ý vẫn thấy nơi dùng là cảnh đó. Hôm nay cả lượt dừng với `io.unreadable`, `Missing Idea usage target in the object registry`.

## Bất biến

1. Mọi gói mà app chụp được từ một kho lành thì phục hồi và nhập được.
2. **Nơi dùng được nạp sau khi mọi mô-đun đã nạp,** không phụ thuộc thứ tự tên mô-đun. Nay lô nạp theo tên: `m01_idea` trước `m04_tl`, nên cảnh chưa có trong sổ đối tượng, và `idea_uses` có khóa ngoại tới sổ đó.
3. Gói thiếu đích thật sự thì vẫn bị từ chối, không ghi nửa chừng.
4. Ngắt giữa lô rồi chạy tiếp ra cùng kết quả.
5. Nơi dùng ở Chương, bản thảo không đổi hành vi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: phục hồi vào kho trống | đủ ý, cảnh, nơi dùng; chụp lại ra gói giống từng byte ở phần Ý tưởng |
| 2 | Nhập vào kho trống; nhập lần hai cùng gói | như ca 1; lần hai không thêm gì |
| 3 | Sao chép cả Truyện có ý đó; Sao chép riêng ý, Giữ Truyện | nơi dùng trỏ cảnh mới; trỏ cảnh ở máy |
| 4 | Cảnh đang ở Lưu trữ; cảnh đã xóa vĩnh viễn | nơi dùng còn, đúng trạng thái đích |
| 5 | Cảnh có trong gói nhưng đã xóa vĩnh viễn ở máy | giữ nơi dùng, trỏ dòng đã xóa như ca 4; lượt nhập xong bình thường |
| 6 | Ngắt sau lô `m01_idea`, và ngắt giữa bước nạp nơi dùng, rồi chạy tiếp | như ca 1, đủ nơi dùng, không hàng thừa |
| 7 | Gói bị sửa tay: nơi dùng trỏ một cảnh không có trong **gói**, kể cả khi cảnh đó có sẵn ở kho đích | `io.unreadable`, kho không đổi một byte, không có dòng việc nền |
| 8 | Ý của Thư viện dùng ở Truyện, Truyện được Sao chép vào kho **chưa có** Truyện đó; rồi nhập lần hai cùng gói | nhập được, ý không có nơi dùng ấy vì ngữ cảnh gốc không tồn tại ở kho này; lần hai ý dùng lại, không vào mục chưa xử lý; phục hồi vẫn kiểm chặt |
| 9 | Nơi dùng ở Chương, bản thảo (hồi quy) | như nay |
| 10 | Giữ bản máy một ý mà tác giả đã gỡ nơi dùng ở máy | không gắn lại |
| 11 | Sao chép cả Truyện, ngắt sau lô `m01_idea`, chạy tiếp | nơi dùng trỏ cảnh của bản sao, không mang ID nguồn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/package.rs`, `package/` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs`, `n1_vault/rebuild/payload.rs`, `n1_vault/package/codecs.rs`, `n1_vault/import/apply/modules.rs`, `n1_vault/import/mod.rs` (phiếu cho phép, chỉ cho Bất biến 2); `crates/lilikan-core/tests/import_package/` (ca 6, 11 đặt ở đây, ngắt bằng một codec bọc `TimelineCodec`); bộ thử nhập và phục hồi. Không migration, không đổi định dạng gói.

## Hợp đồng

- **Kiểm đích trước, nạp nơi dùng sau** (TL 29/12). Đường nhập chốt riêng từng lô, nên kiểm ở cuối thì chữ, ý, cảnh đã nằm trong kho.
  - Lúc đọc gói, trước `enqueue_job`: nơi dùng không khai `external_target` thì đích phải có bản ghi đúng loại trong gói; thiếu thì dừng, kho chưa đổi gì.
  - Nơi dùng nạp ở một **bước riêng sau khi mọi lô mô-đun đã xong**, có biên nhận riêng (một dòng cho cả bước, cộng vào `item_count`). Duyệt mọi ý **được nhận trong việc này** (`take_incoming`, `copy`), kể cả ý đã có biên nhận từ lượt trước bị ngắt; ý được Giữ bản máy thì không chạm. Chạy tiếp thì dựng lại ánh xạ bản sao cho cả ý đã có biên nhận. Nơi dùng đã có đúng `use_id`, đúng ý thì bỏ qua rồi hậu kiểm, vì `take_incoming` cũng ghi cho ý giống hệt ở máy.
  - Biên nhận của bước dùng khóa cố định `idea_uses`, kết quả `take_incoming`; **không thêm nơi dùng nào thì không ghi dòng nào**, nếu không lượt nhập lại báo `db.integrity`.
  - Phép so ý đã có ở máy bỏ nơi dùng mà ngữ cảnh không có ở máy, đúng luật lúc nạp.
  - Đích loại `context`, `library` không có bản ghi cùng loại trong gói nên không xét
  - `verify_import` của M1 chạy ngay trong lô của M1, lúc nơi dùng chưa có: phần nơi dùng chuyển sang kiểm ở bước sau.
- **Phiên đầu chỉ nộp kế hoạch:** chỗ đặt bước sau ở đường nhập và đường phục hồi, biên nhận của nó.
- [P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) và [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) cũng sửa codec Ý tưởng: thứ tự gộp là P-K11, phiếu này, rồi P-M88 chuyển phần hòa giải nơi dùng sang bước nạp sau (TL 29/12 19:50).
- Hai hàm mới của `RestoreCodec` (khai đích bắt buộc; nạp liên kết sau) là hàm **chung**, thân mặc định rỗng: M3 có khóa ngoại tới cảnh và cũng nạp trước `m04_tl`, [P-M84](P-M84-codec-goi-quan-he.md) dùng lại được. Rà các codec khác, liệt kê ở Bàn giao.
- Đường nhập và đường phục hồi dùng chung cách làm. Phục hồi thử của sao lưu cũng đi qua đường này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 ý, 3.000 Chương, 10.000 cảnh.
- **Ngoài miền:** gói từ bản app mới hơn; mốc gieo, thu hoạch (chưa mã nào ghi, gói không mang; phiếu làm mốc thêm vào gói).

## Tiến độ

- [x] Kế hoạch (làm theo lam-tu-dong.md mục 4: viết mã ngay, bảng ca ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 8 đỏ trước khi sửa.
- [x] Bộ thử gói của M1, M2, M4, bộ thử nhập và phục hồi của N1 đạt; chỉ sửa `a75_resume_keeps_tag_and_use_ids` ở chỗ đọc `use_id` trước lượt chạy tiếp.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1276 đã duyệt Đạt.

## Không làm

Giao diện; đổi định dạng gói.

## Bàn giao

- **Đã đọc** 14/14 mục phiếu, 12/12 mục `bat-dau`, 1/1 mục `ma-rust`, báo cáo mô phỏng #1229. Đọc thêm: cả `m01_idea/package/`, `import/mod.rs`, `apply/receipts.rs`, `jobs.rs` (số đếm và biên nhận của bước mới), `package/reader.rs` (phép kiểm tham chiếu sẵn có).
- **Đã xong**
  - Ý gắn vào cảnh phục hồi, nhập, Sao chép và chạy tiếp được; nơi dùng trỏ đúng cảnh.
  - `RestoreCodec` thêm `required_targets` (kiểm trước khi ghi) và `load_links` (nạp sau mọi mô-đun). Có thêm `links_receipt_key` để N1 biết khóa trước khi gọi: chạy tiếp gặp khóa đã ghi thì bỏ qua bước. Thân mặc định rỗng.
  - Phục hồi gọi `load_links` trong cùng giao dịch, sau vòng `load`. Nhập có lô riêng sau lô mô-đun cuối; không thêm nơi dùng thì không có biên nhận.
  - Vòng 2, ghép P-M88 (Quyết định TL 30/12): hòa giải nơi dùng nằm ở `load_links`. Ý chọn Lấy bản gói thì nơi dùng được sửa hoặc gỡ theo gói; ý khác giữ trạng thái dùng ở máy. Số trả về là số nơi dùng đã thêm, sửa hoặc gỡ, chữ ký không đổi. N1 báo ý được Lấy qua `takes_incoming` sẵn có.
- **Bộ thử** 18 ca `a87_*` ở `tests/import_package/idea_scenes.rs`, gồm 5 ca cho phần ghép; bảng ca ở thân PR. Bộ thử của P-M88 không sửa. `a75_resume_keeps_tag_and_use_ids` chỉ đổi chỗ đọc `use_id`.
- **Kiểm** (vòng 2, sau khi lấy `main`) `cargo fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py` đạt. `cargo test`: 4.149 đạt, 18 bỏ qua, 3 đỏ ở `rebuild_faults` vì máy chạy bằng root; chạy lại nhóm đó bằng tài khoản thường thì đạt cả 8. CI chưa chạy lúc ghi.
- **Đo** (vòng 1) 5.000 ý, 15.000 nơi dùng ở một cảnh (bản debug): nhập 2,6 giây, phục hồi 2,1 giây.
- **Rà codec khác:** M2 chỉ trỏ hồ sơ; M5, M6, M9, M10 nạp sau M4; bản ghi nền trỏ mô-đun đã có lô hoãn. Chỉ M3 cần hai hàm này ([P-M84](P-M84-codec-goi-quan-he.md)).
- **Còn mở** Ý Thư viện đã vào từ lượt Sao chép, sau đó mới nhập Truyện gốc: ý được dùng lại, nơi dùng ở Truyện gốc không được gắn (TL 30/12: không cần phiếu sau).
- **Tiêu hao** 2 phiên; không có số đo hạn mức.

**Câu hỏi cho TL** Không còn. Ba câu của vòng 1 đã được trả lời trên PR (30/12): giữ cách bỏ nơi dùng thiếu đích; câu 2 ghi ở Còn mở; luật ca 5 áp cả cho Chương, bản thảo.

**Đóng phiếu (TL, 30/12):** PR #1276 đã gộp vào `main` qua PR ghép #1355. TL trả lời: không còn câu nào.
