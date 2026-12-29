# P-A97 · Bản thảo trong Truyện dời được, đưa nhiều bản một lượt, giữ thứ tự tác giả xếp (lõi)

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** bản thảo ở Thư viện, Truyện, Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-18, MD-19. Lõi chỉ dời được bản thảo đang ở Thư viện. TL sửa 30/12 theo mô phỏng [#1330](https://github.com/nguyenvanhoang0/Lilikan/pull/1330). Nên nhận sau khi #1296 (P-A96) gộp.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Mô phỏng** #1330 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md), [P-A66](P-A66-xoa-quyen-con-ban-thao.md) đã gộp); **Mở khóa** [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md)

## Mục lục đọc

**11 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A97`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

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

## Mục tiêu

Tác giả có 35 bản nháp ở Thư viện. Một lượt đưa cả 35 vào Quyển 1, theo đúng thứ tự đã chọn. Đưa nhầm Quyển thì dời sang Quyển 2, hoặc Hoàn tác cả lượt.

## Bất biến

1. ID, chữ, lịch sử, phiên bản, ghi chú của bản thảo giữ nguyên.
2. Một lượt là một giao dịch: một bản không dời được thì không bản nào dời.
3. Hoàn tác trả **cả lượt** về đúng nơi và đúng chỗ xếp cũ; một bản không trả lại được thì không bản nào về, nêu mọi bản vướng ở `fields`, đúng khuôn Chương.
4. Không đổi thứ tự khi tác giả chỉ sửa chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đúng thứ tự, một lượt, Hoàn tác được |
| 2 | Dời trong cùng Truyện: Quyển sang Quyển, ra ngoài Quyển | giữ ngữ cảnh, không đụng Doc |
| 3 | Đưa vào Truyện rồi Hoàn tác khi chưa sửa; khi đã sửa chữ | về Thư viện; đã sửa thì `conflict.state`, nêu đúng bản đó (mô phỏng: đưa về thì Thư viện không đọc được mốc mới, và gói sao lưu của bản đó hỏng) |
| 4 | Bản thảo đã có cảnh, liên kết của Truyện, rồi Hoàn tác | `conflict.state`, nêu lý do |
| 5 | Lên, xuống, tới một chỗ bất kỳ, trong Truyện và Quyển | thứ tự bền sau khi mở lại |
| 5b | Hai bản trùng khóa xếp (sau khi xóa Quyển, khôi phục) rồi chèn vào giữa | cấp lại khóa cho chỗ chứa đó rồi chèn; nay trả `db.integrity` |
| 5c | Bản chưa có chỗ xếp (tạo thẳng ở Truyện) | đứng sau, theo giờ tạo rồi `doc_id`; lần đầu xếp thì cấp khóa cho cả chỗ chứa trong cùng giao dịch |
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
- Ghi loại lượt `group_move`, và `archive_commands.rs` xét cả loại này khi hoàn tác khôi phục: ghi `move` thì `lib_draft_move` có thể nhận nhầm `op_id`.
- Dời giữa hai ngữ cảnh dùng lại `move_draft`; dời trong một Truyện chỉ đổi chỗ xếp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 2.000 bản thảo.
- **Ngoài miền:** dời sang Truyện khác; đưa bản thảo của Truyện về Thư viện ngoài đường Hoàn tác.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử của P-A52, P-A66 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
