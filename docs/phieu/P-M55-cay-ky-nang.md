# P-M55 · Cây kỹ năng tổng và kỹ năng đã học theo mốc

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** cách xem Cây kỹ năng (8A-8), codec `m03_rel` (8A-6).
- **Bản sửa của** Không có. Phần cây kỹ năng của hàng 8A-4, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Sửa 23/12 (TL) theo báo cáo định kì 13:30, chủ dự án đồng ý 14:01: điểm nối gộp hồ sơ. Sửa 24/12 (TL) theo mô phỏng #715, chủ dự án đồng ý 08:26: hình dạng `missing`, nghĩa của mốc `unknown`, người học, gửi lại, cây đang Lưu trữ, điều kiện cùng `mode`, bộ thử migration đúng tệp. Sửa 28/12 (TL) theo báo cáo 28/12 12:30, chủ dự án đồng ý 28/12 14:00: «cùng mốc» khi gộp hồ sơ gồm cả hai hàng `unknown`. Sửa 28/12 (TL) theo mô phỏng #1003, chủ dự án đồng ý 28/12 21:11: tắt `wiki.prof` thì đọc báo `contract.provider_off` như `rank_at`, gộp vào hồ sơ không học được, bỏ kỹ năng có điều kiện đi ra, đọc được nhật ký gộp cũ, chữ ký hàm. Bổ sung 28/12 21:55 (TL) theo báo cáo #539: mã chữ cũ (ca 22), ghi mất khi không có (ca 23).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #1003 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M54](P-M54-thang-cap-bac.md) đã gộp #752, migration `m03_rel` mới nhất là 0005); **Mở khóa** 8A-7 (Kế hoạch đợt 4)

## Mục lục đọc

**14 mục · khoảng 4.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M55`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.5. Hệ cấp bậc và cây kỹ năng | 272–279 | 181 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 153–198 | 153–198 | 242 |
| 3 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 88–118 | 88–118 | 141 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 47–94 | 47–94 | 154 |
| 5 | `docs/phieu/P-M54-thang-cap-bac.md` | dòng 32–64 | 32–64 | 921 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/tests/migration.rs` | dòng 404–492 | 404–492 | 247 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 1–246 | 1–246 | 910 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 70–110 | 70–110 | 120 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/tests/migration.rs` | dòng 495–559 | 495–559 | 152 |
| 10 | `docs/phat-trien/sqlite/workspace/m03_rel/0005_rank_holdings.sql` | dòng 1–32 | 1–32 | 184 |
| 11 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 131–371 | 131–371 | 743 |
| 12 | `crates/lilikan-core/src/modules/m03_rel/ranks/mod.rs` | dòng 55–122 | 55–122 | 255 |
| 13 | `crates/lilikan-core/src/modules/m03_rel/ranks/holdings.rs` | dòng 1–162 | 1–162 | 508 |
| 14 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 187–193 | 187–193 | 28 |

## Mục tiêu

Cây «Kiếm thuật» có gốc Cầm kiếm; Kiếm khí cần Cầm kiếm; Ngự kiếm cần cả Kiếm khí lẫn Khinh công. Hạnh học Cầm kiếm ở Chương 2, Kiếm khí ở Chương 4, mất Kiếm khí ở Chương 9. Tại Chương 5 Hạnh có hai kỹ năng; tại Chương 10 chỉ còn Cầm kiếm. Ghi Hạnh học Ngự kiếm ở Chương 6 thì vẫn ghi được, kèm báo còn thiếu Khinh công.

## Bất biến

1. **Mốc** xếp như Bất biến 1 và 2 của P-M54, dùng chung một hàm (mở `Positions`, `bound` và thứ tự hàng của `ranks/` cho cả `m03_rel`, không chép lại), kể cả hai hàng cùng vị trí thì hàng gắn cảnh thắng.
2. **Trạng thái tại mốc** của một kỹ năng là hàng có mốc bắt đầu muộn nhất không sau mốc tra: `lost = 0` là đang có, `lost = 1` là đã mất, không hàng nào là chưa học. Học lại sau khi mất là hàng mới. Ghi mất chỉ nhận khi ngay trước mốc đó đang có kỹ năng; chưa từng học, đã mất, hoặc mốc `unknown`: `input.invalid`, trường `lost`, lý do `not_learned`, không ghi. Về sau xóa hàng học thì hàng mất còn lại vẫn đọc ra «đã mất», không báo lỗi.
3. **Một mốc một hàng** cho mỗi người học và kỹ năng, kể cả giá trị trống; ghi lần hai `conflict.state`.
4. **Điều kiện học không có vòng.** Thêm điều kiện khép vòng: `input.invalid` (`cycle`), không ghi. Tự cần chính mình cũng là `cycle`. Điều kiện `all` cần đủ mọi kỹ năng; điều kiện `any` cần ít nhất một. Mọi hàng điều kiện của một kỹ năng cùng `mode`; `set_prerequisites` ghi đè cả nhóm. Đọc thấy trộn `mode` (kho chép từ gói) thì `db.integrity`.
5. **Thiếu điều kiện chỉ báo, không chặn.** Ghi học trả điều kiện còn thiếu **tại mốc học**; ghi mất (`lost = 1`) không báo thiếu. Học ở mốc `unknown` thì chỉ điều kiện cũng học ở `unknown` với `lost = 0` mới tính là có. Ở `skills_at`: kỹ năng đang có thì tính tại mốc học, chưa học hoặc đã mất thì tính tại mốc tra. Tác giả cố ý thì vẫn được.
6. **Tầng của cây** là đường dài nhất từ gốc; kỹ năng không có điều kiện ở tầng 0. Cây có nhiều gốc là hợp lệ.
7. **Kỹ năng đang dùng không mất lặng lẽ:** bỏ kỹ năng còn hàng đã học hoặc còn là điều kiện của kỹ năng khác: `conflict.state`. Điều kiện **của chính nó** thì xóa theo, trong cùng giao dịch. Đổi tên giữ `node_id`. Mã kỹ năng mới là UUID do bên gọi cấp; mã chữ cũ trong kho vẫn đọc, sửa, học và làm điều kiện được, như Bất biến 6 của P-M54.
8. **Người học là hồ sơ Nhân vật hoặc Sinh vật**; hồ sơ nhiều nhãn thì chỉ cần một trong hai. Loại khác: `profile_type_mismatch`. Tổ chức không học kỹ năng (đặc tả Wiki 30/11 dòng 251 sửa theo). Hồ sơ đã gộp thì lưu ID hiện hành.
9. **Cây là đối tượng** (`rel_skill_tree`), Lưu trữ và khôi phục qua N1. Cây đang Lưu trữ không nhận lượt ghi nào ngoài khôi phục (`notfound.archived`); hàng đã học vẫn đọc được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Học lại Kiếm khí ở Chương 12; tra Chương 10, 12 | đã mất; đang có |
| 3 | Cầm kiếm cần Ngự kiếm | `cycle` |
| 4 | Điều kiện `any` gồm hai kỹ năng, đã có một | không báo thiếu |
| 5 | Đã có rồi mất điều kiện trước mốc học | báo thiếu |
| 6 | Hai hàng cùng Chương cho cùng kỹ năng | lần sau `conflict.state` |
| 7 | Bỏ Kiếm khí khi còn là điều kiện | `conflict.state` |
| 8 | Hồ sơ Nơi chốn học kỹ năng | `profile_type_mismatch`; Nhân vật và Sinh vật thì được |
| 9 | Kỹ năng có hồ sơ Wiki riêng, hồ sơ đó bị gộp | đọc ra ID hiện hành |
| 10 | Migration trên kho có hàng ở `rel_skill_learned` | mỗi hàng có `learn_id`, `lost = 0`, dữ liệu cũ nguyên |
| 11 | Cây 300 kỹ năng, 12 tầng | tầng đúng, đọc trạng thái của một người trong một lượt |
| 12 | `wiki.stat` tắt; `wiki.prof` tắt | ghi `module.off` ở cả hai, kể cả khi `wiki.rel` bật. Tắt `wiki.stat`: đọc vẫn chạy. Tắt `wiki.prof`: `skill_tree`, `skills_at` trả `contract.provider_off`, như `rank_at` và quan hệ, vì ID hồ sơ đã gộp chỉ phân giải được qua Wiki; bật lại thì đọc đủ |
| 13 | Cây đang Lưu trữ: ghi học, đổi tên, thêm điều kiện | `notfound.archived`, không ghi; `skills_at` vẫn đọc được |
| 14 | `record_skill` gửi lại cùng `op_id`: cùng nội dung; khác nội dung | trả `learn_id` cũ; `conflict.state` |
| 15 | Lưu trữ Chương 4 rồi tra Chương 5 | Kiếm khí chưa học, `uncertain = true` |
| 16 | Chèn thẳng một hàng điều kiện khác `mode`, đọc cây | `db.integrity` |
| 17 | Học Kiếm khí ở `unknown`, Cầm kiếm học ở Chương 2 | báo thiếu Cầm kiếm |
| 18 | Hạnh và Lão Lục đều học Kiếm khí ở `unknown`, gộp Lão Lục vào Hạnh; hoàn tác. Lão Lục còn học Khinh công ở Chương 3 | hàng `unknown` của Hạnh ở lại, hàng kia vào `needs_review`; Khinh công chuyển sang Hạnh; hoàn tác trả đủ cả hai |
| 19 | Gộp hồ sơ có hàng đã học vào hồ sơ không phải Nhân vật, Sinh vật; hoàn tác | hàng ở lại hồ sơ nguồn và vào `needs_review`; hoàn tác trả đủ |
| 20 | Hoàn tác một lượt gộp ghi trước phiếu này: nhật ký dạng mảng của P-M57, dạng `relations`, `holdings` của P-M54 | chạy như trước phiếu |
| 21 | Bỏ Ngự kiếm khi nó cần Kiếm khí, Khinh công nhưng chưa ai học và không kỹ năng nào cần nó | bỏ được, điều kiện của nó đi theo |
| 22 | Kho có kỹ năng mã chữ cũ (`cam_kiem`): đọc cây, đổi tên, ghi học, đặt làm điều kiện; thêm mới bằng mã chữ | chạy như mã UUID, mã không đổi; `input.invalid` |
| 23 | Ghi mất Khinh công khi chưa học; ghi mất Kiếm khí lần hai ở Chương 10; ghi mất ở `unknown`; ghi mất ở Chương 3 khi học từ Chương 4 | cả bốn `not_learned`, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/`, một migration mới của `m03_rel`. `m03_rel/tests/migration.rs` ghi cứng số thứ tự và so hàng, khóa ngoại, chỉ mục của `rel_skill_learned`: giữ các ca cũ bằng cách chỉ mở tới số của chúng (`upgrades_rank_holdings` đang mở tới mới nhất và đòi đúng 5), viết ca riêng cho bước mới, như P-M54. Không lệnh Tauri.

## Hợp đồng

- Migration dựng lại `rel_skill_learned`: khóa chính `learn_id BLOB` 16 byte (hàng cũ lấy `randomblob(16)`), thêm `lost INTEGER NOT NULL DEFAULT 0 CHECK (lost IN (0, 1))`, `CHECK` khớp `from_mode` với ba cột biên và chỉ mục duy nhất theo biểu thức, cùng kiểu P-M54.
- **Gộp hồ sơ:** [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp (#731): thêm `rel_skill_learned` vào điểm nối M3, cùng luật trùng mốc: trùng khóa của chỉ mục duy nhất, **gồm cả hai hàng `unknown`**, thì hàng của đích ở lại, hàng kia vào `needs_review`, và cùng ca như P-M54. Đích không có nhãn Nhân vật hay Sinh vật thì mọi hàng ở lại nguồn và vào `needs_review` (Bất biến 8). `MergeLog` thêm `learned` với `#[serde(default)]`; lượt gộp chỉ có hàng đã học vẫn phải ghi nhật ký, vì `merge` nay chỉ xét `holdings` khi chọn dạng nhật ký.
- Cây: `create_skill_tree` (`op_id` là `tree_id`), `rename_skill_tree`, `set_skill_tree_archived`, `upsert_skill(tree, node, name, profile, sort)` (`node` mới là UUID, `node` đã có thì nhận cả mã chữ cũ; `is_branch_root`, `color` để mặc định, sửa thì giữ nguyên), `remove_skill(tree, node)`, `set_prerequisites(tree, node, mode, ids)`; `ids` rỗng là bỏ hết điều kiện, ID trùng hoặc không có trong cây là `input.invalid` trường `ids`. `profile` trống được; có thì phải đang dùng, cùng phạm vi hoặc của Thư viện, và lưu ID hiện hành. Khép vòng thì `input.invalid`, trường `ids`, lý do `cycle`.
- `record_skill(op_id, context, tree, node, learner, from, lost) -> { learn_id, missing }`, `op_id` là `learn_id`; `delete_skill_record`. `missing` là `null` khi đủ, hoặc `{ mode, node_ids }`: `all` nêu các kỹ năng còn thiếu, `any` nêu cả nhóm; `node_ids` xếp theo `sort` rồi `node_id`. Gửi lại cùng `op_id` thì so nội dung trước khi kiểm hồ sơ (MHT-06) và tính lại `missing` tại mốc đã lưu.
- `skill_tree(tree)` trả kỹ năng, điều kiện, tầng; `skills_at(context, tree, learner, unit)` trả trạng thái và `missing` của từng kỹ năng, kèm `uncertain` chung như `rank_at`.
- Danh sách quan hệ của hồ sơ không thêm dòng «đã học» ở phiếu này; tab Quan hệ đọc `skills_at`.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Ngoài miền: xem từng nhánh, màu lai, cảnh dùng kỹ năng, điều kiện theo cảnh giới (Nâng cao).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Migration, cây và điều kiện
- [x] Đã học theo mốc, Bàn giao

## Nghiệm thu

- [x] Hai mươi ba ca của Bảng ca đạt, đỏ trước khi sửa; ca 20 xanh sẵn.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1071 đã duyệt Đạt, PR ghép #1126 CI xanh.

## Không làm

Loại quan hệ «là điều kiện của» (hoãn, TL 22/12); codec gói (8A-6); giao diện.

## Bàn giao

- **Đã đọc:** 14/14. Đọc thêm: phần còn lại của `ranks/`, `direct/merge.rs` và bộ thử của chúng, vì phiếu mở các hàm này ra dùng chung; `resolve_profile_in` và `require_provider` của M2, để trả cùng mã và `detail` khi tắt `wiki.prof`.
- **Đã xong:** migration `0006_skill_learned.sql`; cổng `Skills` ở `m03_rel/skills/`; gộp hồ sơ chuyển cả hàng đã học. Cách xếp mốc, phép «đã có hiệu lực», kiểm mốc và kiểm hồ sơ dùng chung với `ranks/`, không chép lại.
- **Kiểm:** 23 ca có bộ thử ở `tests/direct/skills.rs`, `tests/migration.rs`, `tests/direct/ranks.rs` (ca 20). Ca 10 chạy đỏ trên mã `main`; ca 20 xanh trên `main` như phiếu ghi. Các ca khác gọi hàm chưa có trên `main` nên không chạy được ở đó: thay bằng 25 lỗi cài sẵn từng cái một, lỗi nào cũng bị ca của nó bắt. Bảng ở thân PR. Bộ kiểm ở `AGENTS.md` đạt trên Linux; ba ca `p_c13_…read_only…` của N5 đỏ khi chạy bằng root, đạt khi chạy lại bằng người dùng thường.
- **Còn mở:** 8A-7. Lệnh Tauri và codec gói chưa có, như phiếu ghi.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Học ở mốc **chưa có vị trí** (cảnh dự kiến, Chương rời mạch, hàng gắn cảnh khi Timeline tắt): `missing` tính như mốc `unknown`, tức là chỉ điều kiện học ở `unknown` mới tính là có. Đúng ý không?
2. Ghi mất ở mốc chưa có vị trí: từ chối `not_learned`, vì không chứng minh được ngay trước đó đang có kỹ năng. Tác giả sẽ chưa ghi được «mất ở cảnh dự kiến». Có cần cho ghi không?
3. Ghi mất đúng vào mốc đã có hàng của kỹ năng đó: trả `conflict.state` (Bất biến 3) trước `not_learned`. Riêng `unknown` luôn là `not_learned` (ca 23).
4. Lý do `not_learned` chưa có trong mô tả `input.invalid` ở `hop-dong/loi.toml`. Tệp này ngoài Phạm vi sửa nên chưa thêm; nhờ TL bổ sung.

**Đóng phiếu (TL, 29/12):** PR #1071 đã gộp vào `main` qua PR ghép #1126. TL trả lời: học ở mốc chưa có vị trí tính như `unknown`; ghi mất ở mốc chưa có vị trí vẫn từ chối `not_learned`; thứ tự lỗi giữ như đã làm. Mô tả `not_learned` ở `loi.toml` vào PR danh mục kế.
