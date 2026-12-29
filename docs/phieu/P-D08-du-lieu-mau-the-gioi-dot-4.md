# P-D08 · Dữ liệu mẫu đợt 4: nơi chốn, cấp bậc, kỹ năng và giới tính

- **Tạo lúc** 2026-12-24 08:50 (UTC+07:00)
- **Ảnh hưởng đến** mẫu «Mùa gió chướng» ở `app/src/lib/samples/`, giao diện tab Quan hệ (8A-8 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md)).
- **Bản sửa của** Không có. Phần M3 mà [P-D07](P-D07-du-lieu-mau-dot-4.md) chưa có, vì các phiếu nơi chốn, cấp bậc, kỹ năng, giới tính viết sau. Báo cáo định kì 24/12 03:30 mục 1; chủ dự án đồng ý 08:26 tách phiếu riêng để P-D07 không phải chờ thêm. Sửa 24/12 (TL) theo mô phỏng #749, chủ dự án đồng ý 14:18: phạm vi hai tệp bộ thử giao diện, bảy ca phải sửa, loại quan hệ «nằm trong», ba bảng của giới tính. Sửa 28/12 (TL) theo báo cáo định kì 25/12 07:30, 26/12 15:30, chủ dự án đồng ý 28/12 08:38: thêm phần gia đình; TL thêm thử bốn hồ sơ trên `bf62a3e` và đếm lại các ca phải sửa. Khi mở phiếu, thêm vào Mục lục migration `0005`, `0006` của P-M54, P-M55. Sửa 28/12 (TL) theo mô phỏng #984, chủ dự án đồng ý 28/12 14:00: dạng giá trị giới tính, chiều quan hệ, khoảng hôn nhân, mục lục trỏ DDL mới. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539).

- **Làn** D · **Bước** Đợt 4 (4-D) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #984 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M53](P-M53-cay-noi-chon.md), [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md) đã gộp; [P-M54](P-M54-thang-cap-bac.md) đã gộp #752, [P-D07](P-D07-du-lieu-mau-dot-4.md) đã gộp #986) ([P-M55](P-M55-cay-ky-nang.md) đã gộp #1071); **Mở khóa** 8A-8 (Kế hoạch đợt 4)

## Mục lục đọc

**11 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D08`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-D07-du-lieu-mau-dot-4.md` | dòng 44–51 | 44–51 | 173 |
| 2 | `docs/phieu/P-M53-cay-noi-chon.md` | dòng 31–37 | 31–37 | 331 |
| 3 | `docs/phieu/P-M54-thang-cap-bac.md` | dòng 32–40 | 32–40 | 507 |
| 4 | `docs/phieu/P-M55-cay-ky-nang.md` | dòng 29–39 | 29–39 | 247 |
| 5 | `docs/phieu/P-M60-gioi-tinh-cua-nhan-vat.md` | dòng 32–39 | 32–39 | 283 |
| 6 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 5–118 | 5–118 | 551 |
| 7 | `app/src/lib/samples/workspace-round-three.test.js` | dòng 32–198 | 32–198 | 474 |
| 8 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 31–52 | 31–52 | 155 |
| 9 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 54–62 | 54–62 | 45 |
| 10 | `docs/phat-trien/sqlite/workspace/m02_wiki/0002_dinh_nghia_truong.sql` | dòng 1–47 | 1–47 | 264 |
| 11 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 12–35 | 12–35 | 80 |

## Mục tiêu

Giao diện tab Quan hệ dựng trên mẫu «Mùa gió chướng» mà không phải tự bịa dữ liệu. Mẫu có hai Chương, nên mọi mốc nằm ở «Bên kia mùa nước lớn» (Chương thứ nhất) và «Cầu Bến Gió» (Chương thứ hai).

- **Nơi chốn (P-M53):** thêm hai hồ sơ Nơi chốn «Làng Hạ» và «Châu Hải Đông»; Bến Gió nằm trong Làng Hạ, Làng Hạ nằm trong Châu Hải Đông (`source_id` là nơi nhỏ, `target_id` là nơi chứa). Hạnh ở Bến Gió đã có từ P-D07. Mở cây thấy ba tầng.
- **Cấp bậc (P-M54):** hệ «Tay nghề sông nước» cho Nhân vật, ba bậc Phụ chèo, Tay lái, Lái cả. Ông Sáu giữ bậc Lái cả từ Chương thứ nhất và **rời hệ** ở Chương thứ hai (`rank_id` trống); Hạnh lên Phụ chèo ở Chương thứ hai.
- **Kỹ năng (P-M55):** cây «Nghề sông» bốn kỹ năng, theo hình ca Mục tiêu của P-M55: hai gốc Chèo xuồng và Bơi; Đọc con nước cần Chèo xuồng; Vượt nước lớn cần cả Đọc con nước lẫn Bơi. Hạnh học Chèo xuồng ở Chương thứ nhất, học Vượt nước lớn ở Chương thứ hai khi còn thiếu Đọc con nước và Bơi. Ông Sáu có Đọc con nước ở Chương thứ nhất, mất ở Chương thứ hai.
- **Giới tính (P-M60):** Hạnh `female`, Ông Sáu `male`; «Sáu lái đò» đã gộp để trống. Ba bảng `wiki_attribute_defs`, `wiki_attribute_options`, `wiki_attributes`, chỉ cho Truyện «Mùa gió chướng» và chỉ trường `gender`; giá trị là **ID của lựa chọn** mang mã `female`, `male`, không phải chữ đó. `value` ghi như cột SQLite: chuỗi JSON của UUID (`"\"<uuid>\""`); `section_code` là `overview`; định nghĩa có `builtin` 1, `value_kind` `option`.
- **Gia đình ([P-M71](P-M71-cay-gia-dinh-va-xung-ho.md)):** thêm hai hồ sơ Nhân vật «Cha Hạnh» (`male`) và «Mẹ Hạnh» (`female`). Bốn quan hệ loại mẫu: Cha Hạnh và Mẹ Hạnh đều là `parent` của Hạnh; Ông Sáu là `parent` của Cha Hạnh, biến thể «nuôi»; Cha Hạnh và Mẹ Hạnh là `spouse`, một khoảng `start_mode` `unknown`, `end_mode` `chapter` ở Chương thứ nhất. Quan hệ `parent` có `source_id` là cha hoặc mẹ, `target_id` là con. Từ đó tính ra Ông Sáu là ông nội của Hạnh kèm cờ nuôi, và một hôn nhân đã kết thúc.

## Phạm vi sửa

`app/src/lib/samples/` (dữ liệu và bộ thử dữ liệu); `app/tests/wiki-browse.spec.js`, `wiki-edit.spec.js`, `toolset.spec.js` và `app/src/lib/features/toolset/toolset.test.js`, chỉ sửa con số và danh sách tên của các ca nêu ở Hợp đồng. Thư mục thuộc làn B: ngoại lệ như P-D06, P-D07, chỉ dữ liệu mẫu, ghi lý do trong PR. Không sửa thành phần, cầu hay `types/gen`.

## Hợp đồng

- Giữ mọi quy tắc của P-D07: hình dạng theo cột DDL sau các migration ở Cần có trước, mã từ `danh_muc_ma.toml` (mã loại quan hệ mẫu thì từ `m03_rel/catalog.rs`), biên thời gian thế giới là `world`, không phải `calendar` của DDL cũ, nối đuôi, giữ dữ liệu cũ, mọi ID tham chiếu có trong mẫu, gọi Chương bằng tên.
- `objects` cho hồ sơ mới (`wiki_profile`), hệ (`rel_rank_system`), cây (`rel_skill_tree`), loại quan hệ «nằm trong» (`rel_type`, mã `inside`), hai quan hệ «nằm trong» (`rel_relation`, **không có khoảng**, tức suốt Truyện), hai loại mẫu `parent`, `spouse` nếu P-D07 chưa có, và bốn quan hệ gia đình (chỉ `spouse` có khoảng). Bậc và kỹ năng không có dòng `objects`.
- Số hồ sơ của mẫu tăng từ 6 lên 10. TL đã thêm thử bốn hồ sơ: đúng mười ca đỏ. Sửa số và danh sách tên của mười ca này, nêu trong PR, không sửa ca nào khác:
  - `workspace-round-three.test.js`: «P-D06 provides six wiki profiles…» (6 thành 10).
  - `wiki-browse.spec.js`: «finds a merged name…», «filters by source and by an author-made type» (danh sách tên), «each situation shows its own sentence» (5 thành 9).
  - `wiki-edit.spec.js`: «leaving the name box lists the profile…», «splits a written item into its own profile…» (danh sách tên), «Enter while composing neither names the page…» (3 thành 7).
  - `toolset.test.js`: «counts_the_wiki_profiles_the_story_uses»; `toolset.spec.js`: «choose a way of writing…», «a volume loses its own tool…» («5 hồ sơ» thành «9 hồ sơ»).
- Kết quả suy ra (vai họ hàng, tầng của cây, bậc tại mốc, điều kiện còn thiếu) không lưu thành trường; bộ thử dữ liệu chỉ kiểm hàng gốc.

## Miền hỗ trợ

MHT-02. Ngoài miền: nhiều hệ, luật nối hệ, nhánh ngữ cảnh.

## Tiến độ

- [x] Dữ liệu năm phần
- [x] Bộ thử dữ liệu, Bàn giao

## Nghiệm thu

- [x] Đủ các mục ở Mục tiêu, tên hồ sơ, hệ, bậc, kỹ năng đúng như ghi.
- [x] Bộ thử dữ liệu đỏ khi đổi một ID tham chiếu thành ID không có, thử ở từng bảng mới; khi hai lần giữ bậc, hoặc hai hàng đã học cùng người và kỹ năng, trùng mốc; khi điều kiện của một kỹ năng trộn «tất cả» với «một trong»; khi điều kiện học khép vòng qua ba kỹ năng; khi «nằm trong» hay cha mẹ khép vòng; khi `rank_id` thuộc hệ khác; khi giá trị `gender` là chữ thay vì ID lựa chọn.
- [x] Tên cột từng bảng mới khớp DDL sau migration, kiểm bằng cách **chạy các migration** trong SQLite của Node, không tách câu `CREATE TABLE` (cách đó bỏ sót cột thêm sau).
- [ ] `pnpm` lint, check, test và các lệnh kiểm ở `AGENTS.md` đạt, CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1152 đã duyệt Đạt.

## Không làm

Lưu sẵn kết quả xưng hô; cầu mẫu cho lệnh; giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục `bat-dau`, 11/11 mục của phiếu, mô phỏng #984. Đọc thêm ngoài mục lục để khớp cột và giá trị của loại có sẵn: `m03_rel/0001` (phần bậc, kỹ năng), `0004`–`0006`, `m02_wiki/0003`, `m03_rel/catalog.rs` (cờ của loại mẫu), `m02_wiki/catalog.rs` (tên trường và ba lựa chọn giới tính).
- **Đã xong** `workspace.json` chỉ nối thêm, không đổi dòng cũ: 4 hồ sơ, 3 loại quan hệ (`inside`, `parent`, `spouse`), 6 quan hệ, 1 khoảng (hôn nhân), và mười bảng mới của giới tính, cấp bậc, kỹ năng. Bậc và kỹ năng dùng UUID.
- **Bộ thử** `workspace-world.test.js`: chạy mọi migration trong SQLite của Node rồi **nạp nguyên văn** các hàng, nên tên cột, kiểu, `CHECK` và chỉ mục duy nhất theo mốc do schema thật kiểm. Tham chiếu, vòng, điều kiện trộn, bậc khác hệ, giới tính ghi bằng chữ kiểm riêng; mỗi ca phá một chỗ và so đúng thông báo lỗi. Cả tệp đỏ khi chưa có dữ liệu.
- **Ca cũ phải sửa** Đúng mười ca phiếu nêu (hai ca node, tám ca Playwright, đã thấy đỏ trước khi sửa). Thêm **một ca ngoài danh sách**: «P-D07 provides five M3 relations…» đếm cả bảng quan hệ, nên 5 thành 11 quan hệ, 5 thành 6 khoảng, 4 thành 10 quan hệ đang dùng; bỏ chữ «five» ở tên ca. Ca «Enter while composing…» sửa hai chỗ: 3 thành 7, và tìm «Ông» ra thêm «Châu Hải Đông» vì ô tìm bỏ dấu và khớp giữa chữ.
- **Kiểm** node 518/518; Playwright cả bộ 1.684 ca, lượt đầu đỏ 9: một ca `wiki-edit` đã sửa (dưới), tám ca `scrollbar` vì máy thiếu đúng bản Chromium, chạy lại đều đạt. `check`, `lint`, `format:check`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, ba `check_*.py` đạt. `cargo test`: ba ca `p_c13_round_*` đỏ vì máy chạy bằng root nên tệp chỉ đọc vẫn ghi được; chạy bằng tài khoản thường thì đạt. PR không đổi Rust.
- **Chỗ lệch bản sao** Không có: phiếu không đổi giao diện, không có phần nợ hình.
- **Còn mở** Chạm #937 và đợt #1143 ở `app/tests/wiki-browse.spec.js`: bên gộp sau lấy `main`.
- **Tiêu hao** 1 phiên tự động; không đo được hạn mức.

**Câu hỏi cho TL**

1. Cha Hạnh, Mẹ Hạnh là `parent` của Hạnh: phiếu không nêu biến thể, đã để trống thay vì tự ghi «ruột». Có cần ghi «ruột» không?
2. Bốn câu tóm tắt của hồ sơ mới do người làm viết, phiếu không cho sẵn. TL xem có hợp truyện mẫu không.

**Đóng phiếu (TL, 29/12):** PR #1152 đã gộp vào `main` qua PR ghép #1177. TL trả lời: để trống biến thể của quan hệ cha mẹ là đúng; bốn câu tóm tắt hợp truyện mẫu.
