# P-A97 · Bản thảo trong Truyện dời được, đưa nhiều bản một lượt, giữ thứ tự tác giả xếp (lõi)

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** bản thảo ở Thư viện, Truyện, Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-18, MD-19. Lõi chỉ dời được bản thảo đang ở Thư viện. TL sửa 30/12 theo mô phỏng [#1330](https://github.com/nguyenvanhoang0/Lilikan/pull/1330). Nên nhận sau khi #1296 (P-A96) gộp. TL chốt 30/12 theo mô phỏng vòng 2 [#1342](https://github.com/nguyenvanhoang0/Lilikan/pull/1342).

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Mô phỏng** #1342 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md), [P-A66](P-A66-xoa-quyen-con-ban-thao.md) đã gộp); **Mở khóa** [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md)

## Mục lục đọc

**16 mục · khoảng 4.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A97`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 30–228 | 30–228 | 731 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 70–130 | 70–130 | 243 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/draft_placement.rs` | dòng 1–110 | 1–110 | 388 |
| 4 | `docs/phieu/P-A52-doi-ban-thao-doc-lap-vao-truyen.md` | dòng 30–70 | 30–70 | 898 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 137–222 | 137–222 | 342 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 222–318 | 222–318 | 407 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 478–517 | 478–517 | 135 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/relocation.rs` | dòng 12–51 | 12–51 | 218 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot/document_records.rs` | dòng 20–46 | 20–46 | 230 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/relocation.rs` | dòng 1–40 | 1–40 | 209 |
| 11 | `src-tauri/src/editor.rs` | dòng 185–211 | 185–211 | 151 |
| 12 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 269–337 | 269–337 | 283 |
| 13 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 338–391 | 338–391 | 201 |
| 14 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 167–202 | 167–202 | 103 |
| 15 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 273–309 | 273–309 | 130 |
| 16 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 84–108 | 84–108 | 154 |

## Mục tiêu

Tác giả có 35 bản nháp ở Thư viện. Một lượt đưa cả 35 vào Quyển 1, theo đúng thứ tự đã chọn. Đưa nhầm Quyển thì dời sang Quyển 2, hoặc Hoàn tác cả lượt.

## Bất biến

1. ID, chữ, lịch sử, phiên bản, ghi chú của bản thảo giữ nguyên.
2. Một lượt là một giao dịch: một bản không dời được thì không bản nào dời.
3. Hoàn tác trả **cả lượt** về đúng nơi và đúng chỗ xếp cũ; một bản không trả lại được thì không bản nào về: kiểm hết rồi mới trả, `fields` nêu **mọi** bản vướng (`field` là `doc_id`, `reason_key` là lý do). Hoàn tác của Chương dừng ở mục vướng đầu tiên nên không chép phần này.
4. Không đổi thứ tự khi tác giả chỉ sửa chữ.
5. **Cấp lại khóa xếp không phải là dời:** mọi lượt còn Hoàn tác được (xóa Quyển, khôi phục, lượt dời trước) vẫn hoàn tác đúng như khi chưa cấp lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đúng thứ tự, một lượt, Hoàn tác được |
| 2 | Dời trong cùng Truyện: Quyển sang Quyển, ra ngoài Quyển | giữ ngữ cảnh, không đụng Doc |
| 3 | Đưa vào Truyện rồi Hoàn tác khi chưa sửa; khi Doc đã có mốc mang ngữ cảnh Truyện (sửa rồi gõ lại như cũ vẫn tính) | về Thư viện; có mốc thì `conflict.state`, nêu đúng bản đó (mô phỏng: đưa về thì Thư viện không đọc được mốc mới, và gói sao lưu của bản đó hỏng) |
| 4 | Bản thảo đã có cảnh, liên kết của Truyện, rồi Hoàn tác | `conflict.state`, nêu lý do |
| 5 | Lên, xuống, tới một chỗ bất kỳ, trong Truyện và Quyển | thứ tự bền sau khi mở lại |
| 5b | Hai bản trùng khóa xếp (sau khi xóa Quyển, khôi phục) rồi chèn vào giữa | cấp lại khóa cho chỗ chứa đó rồi chèn; nay trả `db.integrity`. Sau đó Hoàn tác xóa Quyển: bản thảo vẫn về Quyển (mô phỏng: chỉ cấp lại khóa thì báo xong mà bản nằm ngoài) |
| 5b2 | Khôi phục bản thảo, xóa Quyển, rồi Hoàn tác khôi phục | được, như nay |
| 5b3 | Xóa Quyển, dời bản thảo của nó sang Quyển khác, Hoàn tác xóa | bản đã dời ở nguyên chỗ mới |
| 5c | Bản chưa có chỗ xếp (tạo thẳng ở Truyện) | đứng sau, theo giờ tạo rồi `doc_id`; lần đầu xếp, **kể cả đưa vào bằng lệnh mới**, thì cấp khóa cho cả chỗ chứa trong cùng giao dịch, nên bản mới đứng cuối |
| 6 | Danh sách theo «Sửa gần nhất» và «Thứ tự của tôi» | hai cách đọc, phân trang ổn định; «Thứ tự của tôi» chỉ có ở Truyện và Quyển |
| 7 | Dời **giữa hai ngữ cảnh** khi một bản đang mở để viết, hoặc có bản cứu chưa xử lý | từ chối cả lượt, nêu đúng bản đó; bản vừa viết xong rồi rời trang thì adapter trả quyền trước, dời được. Dời trong cùng Truyện không xét quyền |
| 8 | Gửi lại cùng `op_id`; danh sách bản khác | kết quả cũ; `conflict.state` |
| 9 | Sao lưu, phục hồi | giữ thứ tự |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh mới dời nhiều, hoàn tác; `lib_draft_list` thêm cách xếp; phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration: `doc_placements.sort_key` đã có. Thêm `crates/lilikan-core/src/foundation/n3_editor/relocation.rs` (nhận tập Doc), `src-tauri/src/editor.rs`, `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép).

## Hợp đồng

- Theo khuôn `lib_chapters_move`, `lib_chapters_move_undo`. Tên lệnh nêu ở kế hoạch. `lib_draft_move` giữ nguyên.
- Tối đa 200 bản một lượt: một tham số mới ở `tham_so_mac_dinh.toml`, vượt thì `input.invalid`.
- Mỗi bước là bản cần dời và bản đứng ngay sau, như `ChapterMove`; bản làm mốc đã đi chỗ khác thì `conflict.stale`. Không có dấu `stamp`.
- Một hàm cấp lại khóa dùng chung cho ca 5b, 5c: sửa `doc_placements` **và** khóa đã ghi ở các lượt chưa Hoàn tác, trong cùng giao dịch. Không bỏ phép so khóa của P-A66.
- Một lượt vừa có bản đang mở, vừa có bản vướng lý do khác: trả `conflict.edit_rights`, `fields` nêu đủ cả hai loại.
- Ghi loại lượt `group_move`; `archive_commands.rs` xét thêm loại này khi hoàn tác khôi phục, **chỉ lượt có mục đầu là bản thảo**, vì xóa Quyển cũng ghi `group_move`: ghi `move` thì `lib_draft_move` có thể nhận nhầm `op_id`.
- Dời giữa hai ngữ cảnh dùng lại `move_draft`; dời trong một Truyện chỉ đổi chỗ xếp và gọi `invalidate_volume_undo_placement` như `move_draft`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 2.000 bản thảo.
- **Ngoài miền:** dời sang Truyện khác; đưa bản thảo của Truyện về Thư viện ngoài đường Hoàn tác.

## Tiến độ

- [x] Kế hoạch: không nộp, viết mã ngay theo `lam-tu-dong.md` mục 4
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; bộ thử của P-A52, P-A66 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1353 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc:** 16/16; thêm hai báo cáo mô phỏng #1330, #1342, `n5_search/doc.rs` (tải của `structure.moved`), `contracts/doc_references.rs` (dữ liệu mô-đun), `volume_restore_items.rs` (thứ tự khi trùng khóa).
- **Đã xong:** `lib_drafts_move`, `lib_drafts_move_undo`; `lib_draft_list` nhận `sort` (`updated`, `manual`), không gửi thì như cũ. `draft_moves.rs` là lượt dời, `draft_order.rs` là thứ tự và cấp khóa.
- **Cấp lại khóa:** mỗi cặp (khóa cũ, bản thảo), kể cả bản đã rời chỗ chứa mà lượt dời còn hoàn tác được, nhận đúng một khóa mới theo thứ tự cũ. Hoàn tác xóa Quyển và hoàn tác khôi phục ra ngoài Quyển nay trả khóa ghi ở `before`, vì khóa ở ngoài Quyển có thể đã khác.
- **Lý do ở `fields`:** `editing`, `rescue`, `in_use`, `edited`, `moved`, `volume_gone`; một bản vướng nhiều lý do thì có nhiều dòng.
- **Kiểm:** 19 ca và một ca đo giờ ở `tests/volume_drafts_lifecycle/drafts_move.rs`, 3 ca qua IPC. Lệnh mới chưa có trên mã cũ, nên ca đỏ được chứng minh bằng cách tắt từng cơ chế: bảng ở thân PR. Dời 200 bản vào chỗ có 1.800 bản: 0,6 giây, hoàn tác 0,7 giây (bản dựng thử). Bộ thử P-A52, P-A66 giữ kỳ vọng, chỉ thêm `sort: None` vào hai hàm dựng yêu cầu.
- **Còn mở:** giao diện ở [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md); bản mẫu `sample-commands.ts` chưa có hai lệnh này. #1296 cùng sửa `chapter_moves.rs`, `drafts.rs`, `volume_undo.rs`, `mod.rs`, `library.rs`, `lenh_nen_v0.toml`: bên gộp sau lấy `main`.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:**

1. Xóa Quyển 1, dời một bản sang Quyển 2, Hoàn tác lượt dời, rồi Hoàn tác xóa: bản đó ở ngoài Quyển, không về Quyển 1, vì dấu «đã dời tiếp» không được gỡ. Chương nay cũng vậy, nên phiếu giữ nguyên. Có cần gỡ dấu khi Hoàn tác lượt dời không?
2. Nguồn chỉ nhận Thư viện hoặc ngữ cảnh chính của Truyện; nhánh khác trả `input.invalid`. Đủ chưa?

**Đóng phiếu (TL, 30/12):** PR #1353 đã gộp vào `main` qua PR ghép #1377. (1) giữ như Chương, không gỡ dấu khi Hoàn tác lượt dời; (2) đủ. Mục Nên sửa (một bản thảo bị nêu hai lần trong `fields`) giao [P-F08](P-F08-ban-thao-trong-truyen-du-lenh.md).
