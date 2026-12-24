# P-M55 · Cây kỹ năng tổng và kỹ năng đã học theo mốc

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** cách xem Cây kỹ năng (8A-8), codec `m03_rel` (8A-6).
- **Bản sửa của** Không có. Phần cây kỹ năng của hàng 8A-4, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Sửa 23/12 (TL) theo báo cáo định kì 13:30, chủ dự án đồng ý 14:01: điểm nối gộp hồ sơ.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** Schema · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M54](P-M54-thang-cap-bac.md) (cách xếp mốc, dãy migration); **Mở khóa** 8A-7 (Kế hoạch đợt 4)

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M55`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.5. Hệ cấp bậc và cây kỹ năng | 272–279 | 181 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 153–198 | 153–198 | 242 |
| 3 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 88–118 | 88–118 | 141 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 47–94 | 47–94 | 154 |

## Mục tiêu

Cây «Kiếm thuật» có gốc Cầm kiếm; Kiếm khí cần Cầm kiếm; Ngự kiếm cần cả Kiếm khí lẫn Khinh công. Hạnh học Cầm kiếm ở Chương 2, Kiếm khí ở Chương 4, mất Kiếm khí ở Chương 9. Tại Chương 5 Hạnh có hai kỹ năng; tại Chương 10 chỉ còn Cầm kiếm. Ghi Hạnh học Ngự kiếm ở Chương 6 thì vẫn ghi được, kèm báo còn thiếu Khinh công.

## Bất biến

1. **Mốc** xếp như Bất biến 1 của P-M54, dùng chung một hàm.
2. **Trạng thái tại mốc** của một kỹ năng là hàng có mốc bắt đầu muộn nhất không sau mốc tra: `lost = 0` là đang có, `lost = 1` là đã mất, không hàng nào là chưa học. Học lại sau khi mất là hàng mới.
3. **Một mốc một hàng** cho mỗi người học và kỹ năng, kể cả giá trị trống; ghi lần hai `conflict.state`.
4. **Điều kiện học không có vòng.** Thêm điều kiện khép vòng: `input.invalid` (`cycle`), không ghi. Điều kiện `all` cần đủ mọi kỹ năng; điều kiện `any` cần ít nhất một.
5. **Thiếu điều kiện chỉ báo, không chặn.** Ghi học trả danh sách điều kiện còn thiếu tại đúng mốc đó. Tác giả cố ý thì vẫn được.
6. **Tầng của cây** là đường dài nhất từ gốc; kỹ năng không có điều kiện ở tầng 0. Cây có nhiều gốc là hợp lệ.
7. **Kỹ năng đang dùng không mất lặng lẽ:** bỏ kỹ năng còn hàng đã học hoặc còn là điều kiện của kỹ năng khác: `conflict.state`. Đổi tên giữ `node_id`.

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
| 12 | `wiki.stat` tắt | ghi `module.off`; đọc vẫn chạy |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/`, một migration mới của `m03_rel`, số kỳ vọng ở `foundation/n1_vault/storage/tests.rs`. Không lệnh Tauri.

## Hợp đồng

- Migration dựng lại `rel_skill_learned`: khóa chính `learn_id BLOB` 16 byte (hàng cũ lấy `randomblob(16)`), thêm `lost INTEGER NOT NULL DEFAULT 0 CHECK (lost IN (0, 1))`, chỉ mục duy nhất theo biểu thức cùng kiểu P-M54.
- **Gộp hồ sơ:** [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp thì thêm `rel_skill_learned` vào điểm nối M3, cùng luật trùng mốc và cùng ca như P-M54.
- Cây là đối tượng `rel_skill_tree`: `create_skill_tree`, `rename_skill_tree`, `set_skill_tree_archived`, `upsert_skill`, `remove_skill`, `set_prerequisites(node, mode, ids)` (mỗi kỹ năng một `mode`).
- `record_skill(op_id, context, node, learner, from, lost) -> { learn_id, missing }`, `op_id` là `learn_id`; `delete_skill_record`.
- `skill_tree(tree)` trả kỹ năng, điều kiện, tầng; `skills_at(context, tree, learner, unit)` trả trạng thái và `missing` của từng kỹ năng.
- Danh sách quan hệ của hồ sơ không thêm dòng «đã học» ở phiếu này; tab Quan hệ đọc `skills_at`.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Ngoài miền: xem từng nhánh, màu lai, cảnh dùng kỹ năng, điều kiện theo cảnh giới (Nâng cao).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Migration, cây và điều kiện
- [ ] Đã học theo mốc, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Loại quan hệ «là điều kiện của» (hoãn, TL 22/12); codec gói (8A-6); giao diện.

## Bàn giao
