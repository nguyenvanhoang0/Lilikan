# P-G28 · Nhập gói: nhận được Chương đã viết thêm rồi đổi tên hay đổi chỗ ở máy khác (lõi)

- **Tạo lúc** 2026-12-30 12:45 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-145. TL đã đọc `import/items.rs`: khác `doc_placement`, `chapter_doc` hay tên thì mục bị khóa, dù chữ lấy được. TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 31/12 theo mô phỏng [#1528](https://github.com/nguyenvanhoang0/Lilikan/pull/1528). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL chốt 31/12 theo mô phỏng vòng 2 [#1550](https://github.com/nguyenvanhoang0/Lilikan/pull/1550). Chủ dự án chốt 31/12 08:03, câu 28 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1550 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G28`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 195–265 | 195–265 | 246 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 655–785 | 655–785 | 419 |
| 3 | `docs/phieu/P-A64-xem-truoc-goi-du-du-lieu.md` | dòng 30–70 | 30–70 | 927 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 32–60 | 32–60 | 159 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 100–120 | 100–120 | 76 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 438–470 | 438–470 | 181 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/update.rs` | dòng 288–323 | 288–323 | 121 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/rename.rs` | dòng 28–58 | 28–58 | 83 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/tests/resume.rs` | dòng 849–915 | 849–915 | 211 |

## Mục tiêu

Chương 14 bắt đầu ở nhà, chưa có tên. Tối viết nốt trên máy xách tay rồi đặt tên «Lá thư gấp tư». Về nhà nhập gói, chọn «Nhận từ gói»: có đủ chữ và tên. Nay nút đó mờ đúng ở Chương vừa viết xong, không nói vì sao, và lối còn lại là tạo ra hai Chương 14.

## Bất biến

1. Nhận từ gói lấy **chữ, và tên khi gói có tên** (Quyết định TL 31/12: tên trống không phải một lựa chọn, giữ tên máy này); vị trí, Quyển, nhãn, **ngôn ngữ**, bản chính giữ như máy này; khác ngôn ngữ không làm mục bị khóa.
2. Bản xem trước cho chọn đúng những gì phép nhập làm được, không chặt hơn, không lỏng hơn.
3. Chữ đang có ở máy trước khi nhận vẫn còn thành mốc, xem lại và khôi phục được, như nay.
4. Mục bị khóa luôn có lý do.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | chữ mới và tên mới |
| 2 | Chỉ đổi tên ở máy kia | nhận được tên |
| 3 | Viết thêm rồi đưa lên đầu, hay sang Quyển khác | nhận chữ và tên; mục có dấu «Vị trí giữ như máy này» |
| 4 | Đổi tên ở **cả hai** máy | là khác nhau, tác giả chọn; giữ thì tên ở máy còn nguyên |
| 5 | Chương chia, nhập, đổi Doc chính ở máy kia | vẫn khóa, trả lý do |
| 6 | Bản thảo đổi tên; bản dịch đổi tên | như ca 1, 2 |
| 7 | Nhập lần hai cùng gói | báo không có gì mới |
| 8 | Áp «Nhận từ gói» cho tất cả, có mục bị khóa | mục khóa giữ nguyên, kể tên |
| 9 | Đổi ngôn ngữ ở một máy, viết thêm ở máy kia | nhận chữ và tên; dấu «Ngôn ngữ giữ như máy này» |
| 10 | Gói có liên kết dịch mà ở máy này hai bài nay cùng ngôn ngữ ([P-G24](P-G24-doi-ngon-ngu-tai-lieu.md)) | vẫn nhận chữ và liên kết; bản xem trước có dấu «Bản gốc và bản dịch đang cùng ngôn ngữ». Đổi ngôn ngữ một bên sau thì hết dấu; tab Dịch không hỏng |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử; hàm đổi tên của N2, N3 (một chủ ghi); trường lý do và `kept_local` ở `ImportItem` và tệp sinh; sửa Bất biến 5 của P-A64, ca 3b của P-A25 (ghi một dòng trỏ sang phiếu này). Không migration, không lệnh mới.

## Hợp đồng

- **Mục bị khóa** dùng lại `take_incoming_blocked` của `ImportItem`, nay có cả lý do của N1: `doc_moved` (Chương chia, nhập, đổi Doc chính), `chapter_structure` (cấu trúc Chương khác không giữ được), `identity_conflict` (cùng ID mà là thứ khác), `field_conflict` (trường khác không nhận được). Không để trống khi `take_incoming_allowed` là `false`; codec trả «không hỗ trợ» mà không nêu lý do thì ghi `field_conflict`. Cả phiếu có **bảy** mã riêng của `ImportItem`, không vào `danh_muc_ma.toml`: bốn mã khóa vừa kể, và ba mã giữ nguyên `placement`, `language`, `same_language` ở hai dòng dưới. Màn nhập có câu cho đủ bảy mã; mã lạ thì có câu chung.
- **Dấu giữ nguyên:** trường mới `kept_local: Vec<String>` (rỗng khi không có), mã `placement`, `language` (ca 3, 9); [P-E28](P-E28-noi-man-nhap-goi.md) hiện thành câu.
- **Đổi tên trong giao dịch của lượt nhập:** thêm hàm nhận `&Transaction` ở `n2_library/update.rs` (tên Chương, phát sự kiện như `lib_chapter_update`) và `n3_editor/rename.rs` (tên Doc, nhận cả vai `translation`; `ed_doc_rename` giữ luật cũ).
- Ca của P-A64 ở `import/tests/resume.rs` đổi tên Chương rồi đòi mục bị khóa: đổi kịch bản sang dời Doc, kể tên ở Bàn giao.
- #1487, #1511 chạm cùng vùng: bên gộp sau lấy `main`.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- [P-G19](P-G19-doi-ten-va-bo-phien-ban-vua-tao.md) sửa cách so tên **phiên bản** ở cùng thư mục: bên gộp sau lấy `main`.
- Màn do [P-E28](P-E28-noi-man-nhap-goi.md) làm.
- Thứ tự mốc «Đã đăng» sau khi phục hồi là việc của [P-F71](P-F71-don-sau-dot-1478.md), hàng 10.
- Ca 10: `kept_local` thêm mã `same_language`; đây là ngoại lệ duy nhất của Bất biến 2 ở P-G24, chỉ cho lượt nhập. [P-E28](P-E28-noi-man-nhap-goi.md) đã gộp trước thì phiếu này thêm luôn câu ở màn nhập.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** nhận thứ tự Chương, cấu trúc Quyển từ gói; trộn hai bản chữ.

## Tiến độ

- [x] Kế hoạch (ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1652 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

Đã đọc 9/9. Đọc thêm cả `import/` (`reconcile.rs`, `records.rs`, `apply/children.rs`), codec M10 và `import-source.ts`, vì phép phân loại phải dùng chung cho xem trước và nhập.

**Đã xong**

- `import/reconcile/metadata.rs`: phân loại một lần trước khi ghi; xem trước và nhập đọc cùng kết quả. «Nhận từ gói» lấy chữ và tên; vị trí, nhãn, ngôn ngữ, bản chính giữ như máy này.
- Mục bị khóa giữ trọn bản máy, kể cả chữ, và luôn có lý do. Đủ bốn mã khóa, ba mã `kept_local`; màn nhập có câu cho từng mã.
- Nhập lần hai cùng gói không hỏi lại phần đã giữ, tra từ biên nhận của lượt trước.
- `take_chapter_title` (N2), `take_doc_title` (N3) nhận `&Transaction`.
- Bản thảo đã thành Chương ở nhà mà nhập gói cũ: chỉ nhận chữ; tên, vị trí theo Chương. Trước đây bản thảo trong Quyển mà không đổi chữ làm gãy cả lượt nhập.

**Sửa sau duyệt vòng 1:** đã nhận chữ từ gói mà hai máy khác bản chính thì nhập lại không hỏi nữa (`reconcile.rs`): đầu còn đúng mốc đã nhận là đã quyết. Ca `taking_text_settles_a_different_main_version` (chọn bản chính ở từng máy, trước hay sau khi viết, có phiên bản mới, có đổi tên) và `pinning_the_main_version_after_taking_text_asks_nothing`; cả hai đỏ trên mã cũ với `chapter_structure`.

**Sửa sau duyệt vòng 2** (Quyết định TL 31/12, câu 2): gói có tên trống mà máy này đã đặt tên thì nhận chữ, giữ tên. Chỉ khác có vậy thì không thành mục và không bị kể là chưa xử lý (`metadata.rs`, `Untitled`). Ba ca `an_untitled_…` (Chương, kể cả tên bị xóa ở máy kia; Chương dời chỗ; bản thảo, kể cả khác ngôn ngữ), cả ba đỏ trên mã cũ.

**Ca cũ đã đổi:** P-A64 ở `resume.rs` (đổi tên thành đổi vòng Doc của ba Chương); P-A25 ca 3b (nay nhận tên); P-A45 `does_not_load_children…` (đổi trường khác từ `title` sang `count_rule`); P-A25 `c02_cross_version_replay…` (chọn bản chính sau khi nhận thì nay không hỏi lại); P-E28 `a_library_package_reports_later_edits…` ở `src-tauri/` (đặt tên Chương trước khi xuất gói, kỳ vọng giữ nguyên, vì tên trống trong gói nay không tính là khác).

**Ngoài Phạm vi sửa:** `package/codecs.rs` và `m10_tr/codec.rs`, mỗi nơi một hàm `language_pair`, vì N1 không được biết bản ghi của M10 mà ca 10 cần hai đầu liên kết. `features/transfer/`, `sample-import.ts`: câu ở màn nhập, theo Hợp đồng.

**Chỗ chạm:** #1650 (P-A89) ở `import/`, `ImportItem`, `codecs.rs`: bên gộp sau lấy main.

**Kiểm:** xem thân PR.

**Câu hỏi cho TL** (ba câu trước đã có Quyết định TL 31/12 15:38)

1. P-A25 đòi bản chính và chế độ chọn còn khớp mới dùng lại đầu đã nhận. Phiếu này đổi: chỉ cần đầu còn đúng mốc đã nhận. TL xác nhận?

**Tiêu hao:** 3 phiên.

**Đóng phiếu (TL, 1/1):** PR #1652 đã gộp vào `main` qua PR ghép #1789. Nhập gói nhận được Chương viết thêm rồi đổi tên, đổi chỗ ở máy khác.
