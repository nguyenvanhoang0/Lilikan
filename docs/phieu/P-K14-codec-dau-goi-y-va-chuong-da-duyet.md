# P-K14 · Gói sao lưu mang dấu «Để sau» và Chương đã duyệt Wiki

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói; [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1144](https://github.com/nguyenvanhoang0/Lilikan/pull/1144). P-M34 để hai bảng cho «phiếu codec sau», P-K04 không nhận. TL sửa 30/12 theo mô phỏng [#1482](https://github.com/nguyenvanhoang0/Lilikan/pull/1482). TL chốt 30/12 theo mô phỏng vòng 2 [#1491](https://github.com/nguyenvanhoang0/Lilikan/pull/1491).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1491 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp #1386); **Mở khóa** [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)

## Mục lục đọc

**7 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K14`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 128–148 | 128–148 | 116 |
| 2 | `docs/phieu/P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md` | dòng 30–85 | 30–85 | 1.049 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 150–240 | 150–240 | 259 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 28–200 | 28–200 | 625 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 50–182 | 50–182 | 348 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 280–312 | 280–312 | 123 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 290–305 | 290–305 | 48 |

## Mục tiêu

Tác giả để «Lan» lại sau ở Chương 20 và đã duyệt Chương 19. Sao lưu rồi phục hồi: Lan vẫn ở phần để sau, Chương 19 vẫn là đã duyệt.

## Bất biến

1. Phục hồi vào kho trống rồi chụp lại ra gói giống từng byte ở hai bảng.
2. Hai bảng đi theo **quyết định của Doc**: Giữ Doc thì giữ dấu của máy; Lấy thì theo gói; Sao chép thì ID ngữ cảnh, Doc, hồ sơ, revision đều đổi theo bản sao.
3. Dấu trỏ hồ sơ không có ở kho đích sau khi áp quyết định: bỏ dấu đó, không làm hỏng lượt nhập.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Nhập lại cùng gói | không nhân đôi, không báo khác |
| 3 | Lấy Chương 20, Giữ Chương 20 | dấu theo gói; dấu của máy còn nguyên |
| 4 | Sao chép cả Truyện | khóa dấu và revision trỏ vào bản sao |
| 5 | Revision đã duyệt không còn trong gói vì đã dọn lịch sử | **bỏ hàng duyệt đó**, không trỏ sang bản khác: thà để «Chưa duyệt» còn hơn báo sai; nêu ở kết quả nhập |
| 6 | Gói cũ không có phần này | nhập như trước |
| 7 | Hồ sơ của dấu đã gộp | giữ ID gốc trong khóa; [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) đi theo chuyển hướng lúc đọc |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/`, `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs`, `n1_vault/package/codecs.rs` (chỉ chỗ ở Hợp đồng, phiếu cho phép) và bộ thử. Không migration, không lệnh.

## Hợp đồng

- Theo khuôn liên kết tên của P-K04. Khóa dấu là `cand:<profile_id>`: đổi ID phải đổi cả phần ID trong chuỗi khóa.
- Bảng dấu không có cột `source`, `mark` chỉ nhận `dismissed`, `later`: theo đúng DDL. Khóa **không** bắt đầu bằng `cand:` (phần «Bỏ qua» của [P-E48](P-E48-man-duyet-wiki-sau-chuong.md)) mang nguyên theo Doc, không tách ID, không áp Bất biến 3.
- `id` của bản ghi trong gói là UUID băm từ khóa chính ghép, như `catalog_id` ở `capture.rs`; kèm `origin_id` để nhận ra bản Sao chép. Kiểm «đã có» theo khóa chính thật.
- **Ca 5 và Bất biến 3 khi mục cha là mới hay bản sao:** N1 nay báo `internal.bug` khi bỏ một bản ghi con. Thêm vào `RestoreCodec` một phương thức có sẵn giá trị «không cho», M2 chỉ cho hai loại bản ghi này; `import/apply/modules.rs` hỏi phương thức đó, không ghi tên bản ghi của M2 vào N1. Biên nhận ghi `keep_local`, `target_id` trống như P-K04, không đặt mã mới. Ca `skipping_a_child_of_a_new_parent_is_still_a_bug` giữ nguyên.
- Không khai hồ sơ của dấu vào `required_targets`: khai thì gói bị từ chối trước khi kịp bỏ dấu theo Bất biến 3.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương, 5.000 dấu.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [x] Kế hoạch (ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa trừ ca 6 (dữ liệu dựng bằng SQL trong bộ thử, vì chưa mã nào ghi hai bảng).
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1547 đã duyệt Đạt).
- [ ] Bộ thử gói của M2 đạt, không sửa kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1547 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1547 đã duyệt Đạt.

## Không làm

Ghi hai bảng (P-K05); giao diện.

## Bàn giao

- **Đã đọc:** 7/7. Đọc thêm: báo cáo mô phỏng #1482, #1491; `package/{capture,copies,load,records,incoming}.rs` và phần còn lại của `placed.rs` vì phiếu sửa codec này; `n1_vault/package/codecs.rs`, `import/reconcile.rs` (đổi ID, `accepted_working_version`), `package/reader.rs` vì ca đỏ trỏ vào đó; `m10_tr/codec.rs` để theo khuôn thay nhóm khi Lấy.
- **Đã xong:** hai loại bản ghi `wiki_suggestion_mark`, `wiki_chapter_review` là con của Doc, ở `package/chapter_marks.rs`; `codec_version` giữ 1. Dấu thiếu hồ sơ và lượt duyệt thiếu revision được bỏ, biên nhận `keep_local`, qua `RestoreCodec::may_skip_child` (mặc định không cho).
- **Lấy** thay cả nhóm của Doc: dấu và lượt duyệt của máy ở Doc đó được gỡ rồi nạp theo gói, như M10.
- **Duyệt ở chính đầu Chương:** Lấy Chương đã đổi thì N1 ghi đầu của gói bằng ID mới. Gói mang thêm `reviewed_content_key`; mốc không có ở máy mà đầu ở máy đúng cùng nội dung thì lượt duyệt theo đầu đó. Không làm vậy thì lượt duyệt mất và lần nhập nào cũng hỏi lại Chương.
- **Khác mô phỏng:** bộ đọc gói **có** kiểm tham chiếu của bản ghi mô-đun, nên `reviewed_revision_id` khai ở `optional_reference_targets`; khai bắt buộc thì ca 5 hỏng ngay lúc chụp.
- **Ngoài Phạm vi sửa:** `n1_vault/import/mod.rs`, chỉ chú thích của `skip_record`.
- **Kiểm:** `tests/wiki_marks_package.rs` 16 ca, bộ thử N1 thêm 1 ca. Trên mã cũ 11 ca đỏ; ca 6 và «chép riêng một hồ sơ» là hồi quy. `cargo fmt`, `clippy`, các bộ kiểm Python đạt. `cargo test`: 4.773 đạt, 3 đỏ ở `rebuild_faults` (N5) vì phiên chạy bằng root nên tệp chỉ đọc vẫn ghi được; cùng bản dựng chạy bằng người dùng thường thì 3 ca đó đạt.
- **Còn mở:** P-K05 ghi và đọc hai bảng.
- **Tiêu hao:** không đo được % hạn mức; 1 phiên.

**Câu hỏi cho TL:**

1. Nhận đầu cùng nội dung như trên có đúng ý ca 5 («không trỏ sang bản khác») không? Đã hiểu «bản khác» là khác chữ.
2. Lấy Chương đã đổi mà gói duyệt một mốc **cũ hơn** đầu: N1 chưa đưa mốc đó vào, nên lượt duyệt bị bỏ và nêu ở biên nhận; nhập lại lần nữa rồi Lấy thì có. Chấp nhận không?
3. Doc đang Lấy mà gói không có hàng nào của hai bảng thì dấu của máy ở lại, vì không phân biệt được với gói cũ (ca 6). Có cần phân biệt không?

**Đóng phiếu (TL, 30/12):** PR #1547 đã gộp vào `main` qua PR ghép #1589. Ba câu ở Bàn giao đã trả lời ở PR.
